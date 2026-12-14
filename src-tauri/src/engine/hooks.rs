use super::{
    actions,
    chord::{ChordAction, ChordStateMachine},
    macro_runner::{MacroCommand, MacroRunner},
    per_app::{self, EffectiveEngineMode},
    raw_hid::{self, RawHid},
};
use crate::{config::model::*, AppState};
use serde::{Deserialize, Serialize};
use std::{
    cell::RefCell,
    collections::{HashMap, VecDeque},
    io,
    mem::zeroed,
    panic::{catch_unwind, AssertUnwindSafe},
    ptr::{null, null_mut},
    sync::{
        atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicU8, Ordering},
        mpsc, Arc, Mutex,
    },
    thread::{self, JoinHandle},
    time::{Instant, SystemTime, UNIX_EPOCH},
};
use tauri::{AppHandle, Emitter, Manager};
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM},
    System::{
        LibraryLoader::GetModuleHandleW,
        RemoteDesktop::{
            WTSRegisterSessionNotification, WTSUnRegisterSessionNotification,
            NOTIFY_FOR_THIS_SESSION,
        },
        Threading::GetCurrentThreadId,
    },
    UI::{
        Accessibility::{UnhookWinEvent, HWINEVENTHOOK},
        Input::{KeyboardAndMouse::GetAsyncKeyState, HRAWINPUT},
        WindowsAndMessaging::*,
    },
};

const REFRESH: u32 = WM_APP + 1;
const RETRY_WORK: u32 = WM_APP + 2;
const WTS_SESSION_LOCK: usize = 0x7;
const WTS_SESSION_UNLOCK: usize = 0x8;
const TIMER: usize = 1;
#[derive(Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[repr(u8)]
pub enum CaptureMode {
    #[default]
    All,
    Mouse,
    Keyboard,
    RawHid,
    Combo,
}
#[derive(Default)]
struct Capture {
    active: AtomicBool,
    mode: AtomicU8,
}
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct CaptureEvent {
    trigger: InputTrigger,
    timestamp_ms: u64,
}

#[derive(Default)]
struct WorkerSignal {
    hook_id: AtomicU32,
    retry: AtomicBool,
    panic: AtomicBool,
    generation: AtomicU64,
}

enum Work {
    Replay(InputTrigger, bool),
    ReplayTap(InputTrigger),
    PanicDisable,
    Action(OutputAction, u64),
    Macro(MacroCommand, u64),
    Shift(bool, u64),
    Reset { enabled: bool },
    Capture(CaptureEvent),
}
enum Release {
    None,
    StopMacro(String),
    Shift,
}

pub struct EngineHandle {
    id: u32,
    capture: Arc<Capture>,
    config_updates: mpsc::Sender<AppConfig>,
    hook: Mutex<Option<JoinHandle<()>>>,
    worker: Mutex<Option<JoinHandle<()>>>,
}
impl EngineHandle {
    pub fn start(app: AppHandle, config: AppConfig) -> Result<Self, String> {
        let capture = Arc::new(Capture::default());
        let (work, receiver) = mpsc::sync_channel(256);
        let signal = Arc::new(WorkerSignal::default());
        let worker_signal = Arc::clone(&signal);
        let macros = MacroRunner::start().map_err(|err| err.to_string())?;
        let worker_app = app.clone();
        let worker = thread::Builder::new()
            .name("anybind-actions".into())
            .spawn(move || run_actions(worker_app, receiver, macros, worker_signal))
            .map_err(|err| err.to_string())?;
        let (config_updates, updates) = mpsc::channel();
        let hook_capture = Arc::clone(&capture);
        let (ready, result) = mpsc::sync_channel(1);
        let hook = thread::Builder::new()
            .name("anybind-hooks".into())
            .spawn(move || {
                run_hooks(
                    Runtime::new(config, hook_capture, work, signal),
                    updates,
                    ready,
                )
            })
            .map_err(|err| err.to_string())?;
        match result.recv() {
            Ok(Ok(id)) => Ok(Self {
                id,
                capture,
                config_updates,
                hook: Mutex::new(Some(hook)),
                worker: Mutex::new(Some(worker)),
            }),
            error => {
                let _ = hook.join();
                let _ = worker.join();
                Err(error
                    .ok()
                    .and_then(Result::err)
                    .unwrap_or_else(|| "Hook thread stopped during initialization".into()))
            }
        }
    }
    pub fn update_config(&self, config: AppConfig) {
        if self.config_updates.send(config).is_ok() {
            self.refresh();
        }
    }
    fn refresh(&self) {
        unsafe { PostThreadMessageW(self.id, REFRESH, 0, 0) };
    }
    pub fn start_capture(&self, mode: CaptureMode) {
        self.capture.mode.store(mode as u8, Ordering::Release);
        self.capture.active.store(true, Ordering::Release);
        self.refresh();
    }
    pub fn stop_capture(&self) {
        self.capture.active.store(false, Ordering::Release);
        self.refresh();
    }
    pub fn shutdown(&self) {
        if let Some(hook) = self.hook.lock().unwrap().take() {
            unsafe { PostThreadMessageW(self.id, WM_QUIT, 0, 0) };
            let _ = hook.join();
        }
        if let Some(worker) = self.worker.lock().unwrap().take() {
            let _ = worker.join();
        }
    }
}
impl Drop for EngineHandle {
    fn drop(&mut self) {
        self.shutdown();
    }
}

fn run_actions(
    app: AppHandle,
    receiver: mpsc::Receiver<Work>,
    macros: MacroRunner,
    signal: Arc<WorkerSignal>,
) {
    let mut shifts = 0usize;
    while let Ok(work) = receiver.recv() {
        let state = app.state::<AppState>();
        if signal.retry.load(Ordering::Acquire) {
            unsafe { PostThreadMessageW(signal.hook_id.load(Ordering::Relaxed), RETRY_WORK, 0, 0) };
        }
        if signal.panic.swap(false, Ordering::AcqRel) {
            shifts = 0;
            macros.send(MacroCommand::StopAll);
            state.panic_disable(&app);
        }
        match work {
            Work::Replay(trigger, down) => actions::replay(&trigger, down),
            Work::ReplayTap(trigger) => actions::replay_tap(&trigger),
            Work::PanicDisable => {}
            Work::Action(action, generation)
                if generation == signal.generation.load(Ordering::Acquire) =>
            {
                if let Err(error) = state.execute_action(&app, action) {
                    eprintln!("AnyBind action: {error}");
                }
            }
            Work::Macro(command, generation)
                if generation == signal.generation.load(Ordering::Acquire) =>
            {
                macros.send(command);
            }
            Work::Shift(down, generation)
                if generation == signal.generation.load(Ordering::Acquire) =>
            {
                shifts = if down {
                    shifts.saturating_add(1)
                } else {
                    shifts.saturating_sub(1)
                };
                state.set_dpi_shift(shifts != 0);
            }
            Work::Reset { enabled } => {
                shifts = 0;
                macros.send(MacroCommand::StopAll);
                state.set_effective_enabled(enabled);
            }
            Work::Capture(event) => {
                if let Err(error) = app.emit("anybind://capture", event) {
                    eprintln!("AnyBind capture emit: {error}");
                }
            }
            Work::Action(..) | Work::Macro(..) | Work::Shift(..) => {}
        }
    }
    macros.send(MacroCommand::StopAll);
    app.state::<AppState>().set_effective_enabled(false);
}
type HidKey = (u16, u16, u16, u16, u16);

struct Runtime {
    config: AppConfig,
    macros: HashMap<String, Arc<MacroSequence>>,
    combo_press: Option<InputTrigger>,
    foreground: Option<String>,
    self_pid: u32,
    foreground_pid: Option<u32>,
    session_locked: bool,
    panic_latched: bool,
    window: HWND,
    timer_active: bool,
    combo_holds: Vec<(InputTrigger, ChordOptions)>,
    combo_rules: HashMap<String, BindingRule>,
    mouse_map: HashMap<MouseButtonId, BindingRule>,
    scroll_map: HashMap<ScrollDir, BindingRule>,
    key_map: HashMap<(u16, bool), Vec<BindingRule>>,
    hid_map: HashMap<HidKey, BindingRule>,
    signal: Arc<WorkerSignal>,
    deferred: VecDeque<Work>,
    mode: EffectiveEngineMode,
    chord: ChordStateMachine,
    capture: Arc<Capture>,
    capture_hold: Option<InputTrigger>,
    swallowed: Vec<(InputTrigger, Release)>,
    held_triggers: Vec<InputTrigger>,
    position: POINT,
    work: mpsc::SyncSender<Work>,
    start: Instant,
    raw: RawHid,
    generation: u64,
}
impl Runtime {
    fn new(
        config: AppConfig,
        capture: Arc<Capture>,
        work: mpsc::SyncSender<Work>,
        signal: Arc<WorkerSignal>,
    ) -> Self {
        let mut state = Self {
            config,
            macros: HashMap::new(),
            combo_press: None,
            foreground: None,
            self_pid: std::process::id(),
            foreground_pid: None,
            session_locked: false,
            panic_latched: false,
            window: null_mut(),
            timer_active: false,
            combo_holds: vec![],
            combo_rules: HashMap::new(),
            mouse_map: HashMap::new(),
            scroll_map: HashMap::new(),
            key_map: HashMap::new(),
            hid_map: HashMap::new(),
            signal,
            deferred: VecDeque::new(),
            mode: EffectiveEngineMode::Disabled,
            chord: ChordStateMachine::default(),
            capture,
            capture_hold: None,
            swallowed: vec![],
            held_triggers: vec![],
            position: POINT { x: 0, y: 0 },
            work,
            start: Instant::now(),
            raw: RawHid::default(),
            generation: 0,
        };
        state.index_macros();
        state
    }

    fn index_macros(&mut self) {
        self.macros = std::mem::take(&mut self.config.macros)
            .into_iter()
            .map(|sequence| (sequence.id.clone(), Arc::new(sequence)))
            .collect();
    }
    fn now(&self) -> u64 {
        self.start.elapsed().as_millis() as u64
    }
    fn try_work(&self, work: Work) -> bool {
        self.deferred.is_empty() && self.work.try_send(work).is_ok()
    }
    // Committed releases and resets must survive a full worker queue. While these
    // wait, ordinary actions fail open and no new chords start.
    fn send_required(&mut self, work: Work) {
        if matches!(work, Work::Reset { .. })
            && matches!(self.deferred.back(), Some(Work::Reset { .. }))
        {
            self.deferred.pop_back();
        }
        self.deferred.push_back(work);
        self.drain_required();
    }
    fn drain_required(&mut self) {
        self.signal.retry.store(true, Ordering::Release);
        while let Some(work) = self.deferred.pop_front() {
            match self.work.try_send(work) {
                Ok(()) => {}
                Err(mpsc::TrySendError::Full(work)) => {
                    self.deferred.push_front(work);
                    return;
                }
                Err(mpsc::TrySendError::Disconnected(_)) => {
                    self.deferred.clear();
                    break;
                }
            }
        }
        self.signal.retry.store(false, Ordering::Release);
    }
    fn send_replay(&mut self, action: ChordAction) {
        if let ChordAction::FlushHoldDown(trigger) = action {
            self.send_required(Work::Replay(trigger, true));
        }
        self.sync_timer();
    }
    fn sync_timer(&mut self) {
        if self.window.is_null() {
            return;
        }
        match (self.timer_active, self.chord.is_pending()) {
            (false, true) => {
                self.timer_active = unsafe { SetTimer(self.window, TIMER, 10, None) } != 0;
                if !self.timer_active {
                    let action = self.chord.flush();
                    self.send_replay(action);
                }
            }
            (true, false) => {
                unsafe { KillTimer(self.window, TIMER) };
                self.timer_active = false;
            }
            _ => {}
        }
    }
    fn tick(&mut self) {
        let action = self.chord.on_timeout(self.now());
        self.send_replay(action);
    }
    fn effective_mode(&self) -> EffectiveEngineMode {
        if self.session_locked
            || self.panic_latched
            || (self.foreground_pid == Some(self.self_pid)
                && !self.capture.active.load(Ordering::Acquire))
        {
            EffectiveEngineMode::Disabled
        } else {
            per_app::resolve_effective_state(&self.config, self.foreground.as_deref())
        }
    }
    fn reset_bindings(&mut self) {
        self.generation = self.generation.wrapping_add(1);
        self.signal
            .generation
            .store(self.generation, Ordering::Release);
        let action = self.chord.flush();
        self.send_replay(action);
        if let Some(trigger) = self.chord.passthrough_trigger().cloned() {
            self.send_required(Work::Replay(trigger, false));
        }
        self.chord = ChordStateMachine::default();
        self.held_triggers.clear();
        self.swallowed.clear();
        self.combo_press = None;
        self.capture_hold = None;
        // The worker stops all macros, releases their held outputs and resets DPI shift.
        self.send_required(Work::Reset {
            enabled: self.mode != EffectiveEngineMode::Disabled,
        });
    }
    fn refresh(&mut self) {
        self.mode = self.effective_mode();
        self.reset_bindings();
        self.index_bindings();
    }
    fn bindings(&self) -> &[BindingRule] {
        let EffectiveEngineMode::ActiveProfile(id) = &self.mode else {
            return &[];
        };
        self.config
            .profiles
            .iter()
            .find(|profile| &profile.id == id)
            .map_or(&[], |profile| profile.bindings.as_slice())
    }
    fn index_bindings(&mut self) {
        let mut combos = vec![];
        let mut combo_holds = vec![];
        let mut combo_rules = HashMap::new();
        let mut mouse_map = HashMap::new();
        let mut scroll_map = HashMap::new();
        let mut key_map = HashMap::<_, Vec<_>>::new();
        let mut hid_map = HashMap::new();
        for rule in self
            .bindings()
            .iter()
            .filter(|rule| rule.enabled && !rule.blocks_left_click())
        {
            match rule.trigger {
                InputTrigger::MouseButton { button } => {
                    mouse_map.entry(button).or_insert_with(|| rule.clone());
                }
                InputTrigger::MouseScroll { dir } => {
                    scroll_map.entry(dir).or_insert_with(|| rule.clone());
                }
                InputTrigger::Key { vk, extended, .. } => {
                    key_map
                        .entry((vk, extended))
                        .or_default()
                        .push(rule.clone());
                }
                InputTrigger::RawHid {
                    usage_page,
                    usage,
                    vendor_id,
                    product_id,
                    button_index,
                    ..
                } => {
                    hid_map
                        .entry((usage_page, usage, vendor_id, product_id, button_index))
                        .or_insert_with(|| rule.clone());
                }
                InputTrigger::Combo {
                    ref hold,
                    ref extra_holds,
                    ref press,
                } if hold.has_release() && extra_holds.iter().all(InputTrigger::has_release) => {
                    combos.push((
                        hold.as_ref().clone(),
                        extra_holds.clone(),
                        press.as_ref().clone(),
                        rule.id.clone(),
                    ));
                    combo_holds.push((
                        hold.as_ref().clone(),
                        rule.chord_options.clone().unwrap_or_default(),
                    ));
                    combo_rules
                        .entry(rule.id.clone())
                        .or_insert_with(|| rule.clone());
                }
                InputTrigger::Combo { .. } => {}
            }
        }
        self.chord.set_combos(combos);
        self.combo_holds = combo_holds;
        self.combo_rules = combo_rules;
        self.mouse_map = mouse_map;
        self.scroll_map = scroll_map;
        self.key_map = key_map;
        self.hid_map = hid_map;
    }
    fn single(&self, trigger: &InputTrigger) -> Option<BindingRule> {
        match *trigger {
            InputTrigger::MouseButton { button } => self.mouse_map.get(&button),
            InputTrigger::MouseScroll { dir } => self.scroll_map.get(&dir),
            InputTrigger::Key { vk, extended, .. } => self
                .key_map
                .get(&(vk, extended))?
                .iter()
                .find(|rule| rule.trigger.matches(trigger)),
            InputTrigger::RawHid {
                usage_page,
                usage,
                vendor_id,
                product_id,
                button_index,
                ..
            } => self
                .hid_map
                .get(&(usage_page, usage, vendor_id, product_id, button_index)),
            InputTrigger::Combo { .. } => None,
        }
        .cloned()
    }
    fn emit_capture(&mut self, trigger: InputTrigger) {
        let mode = self.capture.mode.load(Ordering::Acquire);
        let trigger = match mode {
            n if n == CaptureMode::Mouse as u8
                && !matches!(
                    trigger,
                    InputTrigger::MouseButton { .. } | InputTrigger::MouseScroll { .. }
                ) =>
            {
                return
            }
            n if n == CaptureMode::Keyboard as u8
                && !matches!(trigger, InputTrigger::Key { .. }) =>
            {
                return
            }
            n if n == CaptureMode::RawHid as u8
                && !matches!(trigger, InputTrigger::RawHid { .. }) =>
            {
                return
            }
            n if n == CaptureMode::Combo as u8 => match &self.capture_hold {
                Some(hold) if !hold.matches(&trigger) => InputTrigger::Combo {
                    hold: Box::new(hold.clone()),
                    extra_holds: vec![],
                    press: Box::new(trigger),
                },
                Some(_) => return,
                None => {
                    if trigger.has_release() {
                        self.capture_hold = Some(trigger);
                    }
                    return;
                }
            },
            _ => trigger,
        };
        let timestamp_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;
        self.try_work(Work::Capture(CaptureEvent {
            trigger,
            timestamp_ms,
        }));
    }
    fn input(&mut self, trigger: InputTrigger, down: bool) -> bool {
        let capture = self.capture.active.load(Ordering::Acquire);
        if self.session_locked
            || self.panic_latched
            || (down && !capture && self.foreground_pid == Some(self.self_pid))
        {
            return false;
        }
        if self.chord.is_pending() {
            self.tick();
        }
        if !down {
            self.held_triggers.retain(|held| !held.matches(&trigger));
            return self.release(&trigger, capture);
        }
        if matches!(trigger, InputTrigger::MouseButton { .. }) {
            // Mouse buttons do not auto-repeat; a fresh down means any prior up was lost.
            self.held_triggers.retain(|held| !held.matches(&trigger));
            if self.chord.is_tracking(&trigger) {
                let _ = self.chord.on_primary_up(&trigger);
                self.sync_timer();
            }
            if let Some(index) = self
                .swallowed
                .iter()
                .position(|(held, _)| held.matches(&trigger))
            {
                let (_, release) = self.swallowed.swap_remove(index);
                self.finish_release(release);
            }
            if self
                .combo_press
                .as_ref()
                .is_some_and(|press| press.matches(&trigger))
            {
                self.combo_press = None;
            }
        }
        let repeated = matches!(trigger, InputTrigger::Key { .. })
            && self.held_triggers.iter().any(|held| held.matches(&trigger));
        if trigger.has_release() && !repeated {
            self.held_triggers.push(trigger.clone());
        }
        if self
            .swallowed
            .iter()
            .any(|(held, _)| held.matches(&trigger))
        {
            return true;
        }
        if self.chord.is_tracking(&trigger) {
            return !self.chord.passthrough();
        }
        if capture {
            let suppress_key = matches!(trigger, InputTrigger::Key { vk, .. } if vk != 0x1b);
            self.emit_capture(trigger);
            return suppress_key;
        }
        if repeated || self.mode == EffectiveEngineMode::Disabled || !self.deferred.is_empty() {
            return false;
        }
        let chord_action = self.chord.on_secondary_down(&trigger, &self.held_triggers);
        if let ChordAction::ExecuteCombo(id) = chord_action {
            if let Some(rule) = self.combo_rules.get(&id).cloned() {
                let activated = self.activate(rule, &trigger, trigger.has_release());
                if activated && trigger.has_release() {
                    self.combo_press = Some(trigger);
                }
                self.sync_timer();
                return activated;
            }
            self.sync_timer();
            return false;
        }
        if trigger.has_release() && self.chord.can_start() {
            let options = self
                .combo_holds
                .iter()
                .find_map(|(hold, options)| hold.matches(&trigger).then_some(options));
            if let Some(options) = options {
                self.chord.on_primary_down(
                    trigger,
                    self.position.x,
                    self.position.y,
                    self.now(),
                    options.drag_threshold_px,
                    options.hold_timeout_ms,
                );
                self.sync_timer();
                return true;
            }
        }
        if let Some(rule) = self.single(&trigger) {
            return self.activate(rule, &trigger, trigger.has_release());
        }
        false
    }
    fn release(&mut self, trigger: &InputTrigger, capture: bool) -> bool {
        if self
            .capture_hold
            .as_ref()
            .is_some_and(|hold| hold.matches(trigger))
        {
            self.capture_hold = None;
        }
        if let Some(index) = self
            .swallowed
            .iter()
            .position(|(held, _)| held.matches(trigger))
        {
            let (_, release) = self.swallowed.swap_remove(index);
            self.finish_release(release);
            return true;
        }
        let action = self.chord.on_primary_up(trigger);
        self.sync_timer();
        match action {
            ChordAction::ReplayTap(tap) => {
                let activated = !capture
                    && self
                        .single(&tap)
                        .is_some_and(|rule| self.activate(rule, &tap, false));
                if !activated {
                    self.send_required(Work::ReplayTap(tap));
                }
                true
            }
            ChordAction::PassthroughUp => {
                // The queued down must reach Windows before the matching up.
                self.send_required(Work::Replay(trigger.clone(), false));
                true
            }
            ChordAction::SuppressUp => {
                if let Some(press) = self.combo_press.take() {
                    if let Some((_, release)) = self
                        .swallowed
                        .iter_mut()
                        .find(|(held, _)| held.matches(&press))
                    {
                        let release = std::mem::replace(release, Release::None);
                        self.finish_release(release);
                    }
                }
                true
            }
            _ => false,
        }
    }
    fn finish_release(&mut self, release: Release) {
        match release {
            Release::StopMacro(id) => {
                self.send_required(Work::Macro(MacroCommand::StopHold(id), self.generation))
            }
            Release::Shift => self.send_required(Work::Shift(false, self.generation)),
            Release::None => {}
        }
    }
    fn activate(&mut self, rule: BindingRule, trigger: &InputTrigger, held: bool) -> bool {
        let mut release = Release::None;
        let accepted = match rule.action {
            OutputAction::Macro { macro_id, mode } => {
                if let Some(sequence) = self.macros.get(&macro_id).cloned() {
                    let command = match mode {
                        MacroRepeatMode::WhileHeld if held => {
                            release = Release::StopMacro(rule.id.clone());
                            MacroCommand::StartHold(rule.id, sequence)
                        }
                        MacroRepeatMode::Toggle => MacroCommand::Toggle(rule.id, sequence),
                        _ => MacroCommand::RunOnce(sequence),
                    };
                    self.try_work(Work::Macro(command, self.generation))
                } else {
                    true
                }
            }
            OutputAction::MouseAction {
                action: MouseOutput::DpiShift,
            } => {
                release = Release::Shift;
                !held || self.try_work(Work::Shift(true, self.generation))
            }
            OutputAction::Disable => true,
            action => self.try_work(Work::Action(action, self.generation)),
        };
        if accepted && held {
            self.swallowed.push((trigger.clone(), release));
        }
        accepted
    }
}

thread_local! {static RUNTIME:RefCell<Option<Runtime>> = const {RefCell::new(None)};}
fn runtime<T>(callback: impl FnOnce(&mut Runtime) -> T) -> Option<T> {
    match catch_unwind(AssertUnwindSafe(|| {
        RUNTIME.with(|value| value.try_borrow_mut().ok()?.as_mut().map(callback))
    })) {
        Ok(result) => result,
        Err(_) => {
            unsafe { PostQuitMessage(1) };
            None
        }
    }
}

struct HookResources {
    window: HWND,
    keyboard: HHOOK,
    mouse: HHOOK,
    foreground: HWINEVENTHOOK,
}

impl Drop for HookResources {
    fn drop(&mut self) {
        unsafe {
            if !self.keyboard.is_null() {
                UnhookWindowsHookEx(self.keyboard);
            }
            if !self.mouse.is_null() {
                UnhookWindowsHookEx(self.mouse);
            }
            if !self.foreground.is_null() {
                UnhookWinEvent(self.foreground);
            }
            if !self.window.is_null() {
                KillTimer(self.window, TIMER);
                raw_hid::destroy_window(self.window);
            }
        }
        if let Some(mut state) = RUNTIME.with(|value| value.borrow_mut().take()) {
            state.window = null_mut();
            state.mode = EffectiveEngineMode::Disabled;
            state.reset_bindings();
            // The hooks are gone, so the worker can complete SendInput while we drain.
            for work in state.deferred.drain(..) {
                if state.work.send(work).is_err() {
                    break;
                }
            }
        }
    }
}

fn run_hooks(
    mut state: Runtime,
    updates: mpsc::Receiver<AppConfig>,
    ready: mpsc::SyncSender<Result<u32, String>>,
) {
    let mut message: MSG = unsafe { zeroed() };
    unsafe { PeekMessageW(&mut message, null_mut(), 0, 0, PM_NOREMOVE) };
    let id = unsafe { GetCurrentThreadId() };
    state.signal.hook_id.store(id, Ordering::Relaxed);
    state.foreground_pid = per_app::foreground_pid();
    if state.foreground_pid != Some(state.self_pid) {
        state.foreground = per_app::window_path(unsafe { GetForegroundWindow() });
    }
    RUNTIME.with(|value| *value.borrow_mut() = Some(state));
    let mut resources = HookResources {
        window: match raw_hid::create_window(Some(window_proc)) {
            Ok(window) => window,
            Err(error) => {
                let _ = ready.send(Err(error.to_string()));
                return;
            }
        },
        keyboard: null_mut(),
        mouse: null_mut(),
        foreground: null_mut(),
    };
    runtime(|state| {
        state.window = resources.window;
        state.refresh();
    });
    let module = unsafe { GetModuleHandleW(null()) };
    resources.keyboard =
        unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_proc), module, 0) };
    resources.mouse = unsafe { SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_proc), module, 0) };
    resources.foreground = per_app::install_listener(Some(foreground_proc));
    if resources.keyboard.is_null() || resources.mouse.is_null() || resources.foreground.is_null() {
        let _ = ready.send(Err(io::Error::last_os_error().to_string()));
    } else if ready.send(Ok(id)).is_ok() {
        while unsafe { GetMessageW(&mut message, null_mut(), 0, 0) } > 0 {
            match (message.hwnd.is_null(), message.message) {
                (true, REFRESH) => {
                    runtime(|state| {
                        let config = updates
                            .try_iter()
                            .inspect(|config| {
                                if !config.global_enabled {
                                    state.panic_latched = false;
                                }
                            })
                            .last();
                        if let Some(config) = config {
                            state.config = config;
                            state.index_macros();
                        }
                        state.refresh();
                    });
                }
                (true, RETRY_WORK) => {
                    runtime(Runtime::drain_required);
                }
                _ => unsafe {
                    TranslateMessage(&message);
                    DispatchMessageW(&message);
                },
            }
        }
    }
}
unsafe extern "system" fn foreground_proc(
    _: HWINEVENTHOOK,
    _: u32,
    _: HWND,
    _: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    runtime(|state| {
        let window = unsafe { GetForegroundWindow() };
        state.foreground_pid = per_app::window_pid(window);
        state.foreground = if state.foreground_pid == Some(state.self_pid) {
            None
        } else {
            per_app::window_path(window)
        };
        if state.mode != state.effective_mode() {
            state.refresh();
        }
    });
}
unsafe extern "system" fn window_proc(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match message {
        WM_CREATE => {
            if unsafe { WTSRegisterSessionNotification(window, NOTIFY_FOR_THIS_SESSION) } == 0 {
                eprintln!(
                    "AnyBind session registration: {}",
                    io::Error::last_os_error()
                );
                return -1;
            }
        }
        WM_DESTROY => {
            unsafe { WTSUnRegisterSessionNotification(window) };
        }
        WM_WTSSESSION_CHANGE if matches!(w, WTS_SESSION_LOCK | WTS_SESSION_UNLOCK) => {
            runtime(|state| {
                state.session_locked = w == WTS_SESSION_LOCK;
                if state.session_locked {
                    state.raw = RawHid::default();
                }
                state.refresh();
            });
            return 0;
        }
        WM_INPUT => {
            runtime(|state| {
                if !state.session_locked {
                    for (trigger, down) in state.raw.read(l as HRAWINPUT) {
                        state.input(trigger, down);
                    }
                }
            });
        }
        WM_INPUT_DEVICE_CHANGE if w == GIDC_REMOVAL as usize => {
            runtime(|state| {
                for (trigger, down) in state.raw.remove(l as usize) {
                    state.input(trigger, down);
                }
            });
        }
        WM_TIMER if w == TIMER => {
            runtime(Runtime::tick);
            return 0;
        }
        _ => {}
    }
    unsafe { DefWindowProcW(window, message, w, l) }
}

const PANIC_MODIFIERS: [[u16; 3]; 3] = [[0xa2, 0xa3, 0x11], [0xa4, 0xa5, 0x12], [0xa0, 0xa1, 0x10]];

fn held_modifier(keys: &[u16], held: &[InputTrigger]) -> bool {
    held.iter()
        .any(|trigger| matches!(trigger, InputTrigger::Key { vk, .. } if keys.contains(vk)))
}

fn is_panic_hotkey(vk: u16, down: bool, held_triggers: &[InputTrigger]) -> bool {
    down && vk == 0x13
        && PANIC_MODIFIERS
            .iter()
            .all(|keys| held_modifier(keys, held_triggers))
}

fn async_panic_modifiers(held: &[InputTrigger]) -> bool {
    PANIC_MODIFIERS.iter().all(|keys| {
        held_modifier(keys, held)
            || keys
                .iter()
                .any(|&vk| (unsafe { GetAsyncKeyState(i32::from(vk)) }) < 0)
    })
}

unsafe extern "system" fn keyboard_proc(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let event = unsafe { &*(l as *const KBDLLHOOKSTRUCT) };
        if event.dwExtraInfo == actions::ANYBIND_EXTRA_INFO {
            return unsafe { CallNextHookEx(null_mut(), code, w, l) };
        }
        let blocked = runtime(|state| {
            let capture_active = state.capture.active.load(Ordering::Acquire);
            let down = matches!(w as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
            let vk = event.vkCode as u16;
            if !capture_active
                && state.config.ignore_injected_events
                && event.flags & LLKHF_INJECTED != 0
            {
                return false;
            }
            if down
                && vk == 0x13
                && (is_panic_hotkey(vk, down, &state.held_triggers)
                    || async_panic_modifiers(&state.held_triggers))
            {
                if !state.panic_latched && state.config.global_enabled {
                    state.panic_latched = true;
                    state.signal.panic.store(true, Ordering::Release);
                    state.refresh();
                    state.send_required(Work::PanicDisable);
                }
                return false;
            }
            if down
                && !state.capture.active.load(Ordering::Acquire)
                && per_app::foreground_pid() == Some(state.self_pid)
            {
                return false;
            }
            let scan = event.scanCode as u16;
            let extended = event.flags & LLKHF_EXTENDED != 0;
            let label = if state.capture.active.load(Ordering::Relaxed) {
                let mut name = [0u16; 64];
                let len = unsafe {
                    windows_sys::Win32::UI::Input::KeyboardAndMouse::GetKeyNameTextW(
                        (i32::from(scan) << 16) | (i32::from(extended) << 24),
                        name.as_mut_ptr(),
                        name.len() as i32,
                    )
                };
                if len > 0 {
                    String::from_utf16_lossy(&name[..len as usize])
                } else {
                    format!("VK {vk:02X}")
                }
            } else {
                String::new()
            };
            state.input(
                InputTrigger::Key {
                    vk,
                    scan,
                    extended,
                    label,
                },
                down,
            )
        })
        .unwrap_or(false);
        if blocked {
            return 1;
        }
    }
    unsafe { CallNextHookEx(null_mut(), code, w, l) }
}
unsafe extern "system" fn mouse_proc(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let event = unsafe { &*(l as *const MSLLHOOKSTRUCT) };
        if event.dwExtraInfo == actions::ANYBIND_EXTRA_INFO {
            return unsafe { CallNextHookEx(null_mut(), code, w, l) };
        }
        let blocked = runtime(|state| {
            let capture_active = state.capture.active.load(Ordering::Acquire);
            if !capture_active
                && state.config.ignore_injected_events
                && event.flags & LLMHF_INJECTED != 0
            {
                return false;
            }
            state.position = event.pt;
            let message = w as u32;
            if message == WM_MOUSEMOVE && !state.chord.is_pending() {
                return false;
            }
            if message != WM_MOUSEMOVE
                && !matches!(
                    message,
                    WM_LBUTTONUP | WM_RBUTTONUP | WM_MBUTTONUP | WM_XBUTTONUP
                )
                && !state.capture.active.load(Ordering::Acquire)
                && per_app::foreground_pid() == Some(state.self_pid)
            {
                return false;
            }
            if message == WM_MOUSEMOVE {
                let action = state.chord.on_mouse_move(event.pt.x, event.pt.y);
                state.send_replay(action);
                return false;
            }
            let delta = (event.mouseData >> 16) as i16;
            use MouseButtonId::*;
            let (button, down) = match message {
                WM_LBUTTONDOWN => (Left, true),
                WM_LBUTTONUP => (Left, false),
                WM_RBUTTONDOWN => (Right, true),
                WM_RBUTTONUP => (Right, false),
                WM_MBUTTONDOWN => (Middle, true),
                WM_MBUTTONUP => (Middle, false),
                WM_XBUTTONDOWN | WM_XBUTTONUP => {
                    (if delta == 1 { X1 } else { X2 }, message == WM_XBUTTONDOWN)
                }
                WM_MOUSEWHEEL | WM_MOUSEHWHEEL if delta != 0 => {
                    let dir = match (message, delta > 0) {
                        (WM_MOUSEWHEEL, true) => ScrollDir::Up,
                        (WM_MOUSEWHEEL, false) => ScrollDir::Down,
                        (_, true) => ScrollDir::Right,
                        (_, false) => ScrollDir::Left,
                    };
                    return state.input(InputTrigger::MouseScroll { dir }, true);
                }
                _ => return false,
            };
            state.input(InputTrigger::MouseButton { button }, down)
        })
        .unwrap_or(false);
        if blocked {
            return 1;
        }
    }
    unsafe { CallNextHookEx(null_mut(), code, w, l) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(vk: u16) -> InputTrigger {
        InputTrigger::Key {
            vk,
            scan: 0,
            extended: false,
            label: String::new(),
        }
    }

    #[test]
    fn panic_hotkey_requires_pause_down_and_all_three_modifier_groups() {
        let held = [key(0xa3), key(0x12), key(0xa0)];
        assert!(is_panic_hotkey(0x13, true, &held));
        assert!(!is_panic_hotkey(0x13, false, &held));
        assert!(!is_panic_hotkey(0x14, true, &held));
        assert!(!is_panic_hotkey(0x13, true, &held[..2]));
        assert!(is_panic_hotkey(
            0x13,
            true,
            &[key(0x11), key(0xa5), key(0x10)]
        ));
    }

    #[test]
    fn reset_clears_bindings_and_preserves_replay_order_even_when_full() {
        let (work, rx) = mpsc::sync_channel(1);
        let mut state = Runtime::new(AppConfig::default(), Arc::default(), work, Arc::default());
        let hold = key(0x41);
        state.held_triggers.push(hold.clone());
        state.swallowed.push((key(0x42), Release::Shift));
        state.combo_press = Some(key(0x42));
        state.capture_hold = Some(hold.clone());
        state.chord.on_primary_down(hold.clone(), 0, 0, 0, 6, 250);
        state.reset_bindings();
        assert!(state.held_triggers.is_empty());
        assert!(state.swallowed.is_empty());
        assert!(state.combo_press.is_none());
        assert!(state.capture_hold.is_none());
        assert!(state.chord.can_start());
        assert!(matches!(rx.try_recv().unwrap(), Work::Replay(trigger, true) if trigger == hold));
        state.drain_required();
        assert!(matches!(rx.try_recv().unwrap(), Work::Replay(trigger, false) if trigger == hold));
        state.drain_required();
        assert!(matches!(
            rx.try_recv().unwrap(),
            Work::Reset { enabled: false }
        ));
    }

    #[test]
    fn key_index_preserves_rule_order_and_scan_wildcards() {
        let binding = |id: &str, scan, extended| BindingRule {
            id: id.into(),
            name: id.into(),
            enabled: true,
            group: BindingGroup::Keyboard,
            trigger: InputTrigger::Key {
                vk: 0x41,
                scan,
                extended,
                label: id.into(),
            },
            action: OutputAction::Disable,
            chord_options: None,
        };
        let mut cfg = AppConfig::default();
        cfg.profiles[0].bindings = vec![
            binding("exact", 0x1e, false),
            binding("wildcard", 0, false),
            binding("extended", 0, true),
        ];
        let (work, _rx) = mpsc::sync_channel(256);
        let mut state = Runtime::new(cfg, Arc::default(), work, Arc::default());
        state.refresh();
        for (scan, extended, expected) in [
            (0x1e, false, "exact"),
            (0x20, false, "wildcard"),
            (0, false, "exact"),
            (0x1e, true, "extended"),
        ] {
            let event = binding("event", scan, extended).trigger;
            assert_eq!(state.single(&event).unwrap().id, expected);
        }
    }

    #[test]
    fn mouse_combo_recovers_after_missed_release() {
        let mut cfg = AppConfig::default();
        let hold = InputTrigger::MouseButton {
            button: MouseButtonId::Right,
        };
        let press = InputTrigger::MouseButton {
            button: MouseButtonId::Left,
        };
        cfg.profiles[0].bindings.push(BindingRule {
            id: "snip".into(),
            name: "snip".into(),
            enabled: true,
            group: BindingGroup::Combo,
            trigger: InputTrigger::Combo {
                hold: Box::new(hold.clone()),
                extra_holds: vec![],
                press: Box::new(press.clone()),
            },
            action: OutputAction::SystemAction {
                action: SystemOutputAction::ScreenshotSnip,
            },
            chord_options: Some(ChordOptions::default()),
        });
        let (work, rx) = mpsc::sync_channel(256);
        let mut state = Runtime::new(cfg, Arc::default(), work, Arc::default());
        state.mode = EffectiveEngineMode::ActiveProfile("default".into());
        state.index_bindings();

        // First combo triggers and emits action, then release events are lost (e.g. Snipping Tool focus steal)
        assert!(state.input(hold.clone(), true));
        assert!(state.input(press.clone(), true));
        let mut actions = 0;
        while let Ok(work) = rx.try_recv() {
            if matches!(work, Work::Action(..)) {
                actions += 1;
            }
        }
        assert_eq!(actions, 1);

        // Next combo immediately after without prior up events must still trigger
        assert!(state.input(hold, true));
        assert!(state.input(press, true));
        while let Ok(work) = rx.try_recv() {
            if matches!(work, Work::Action(..)) {
                actions += 1;
            }
        }
        assert_eq!(actions, 2);
    }
}
