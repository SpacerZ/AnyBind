use super::actions;
use crate::config::model::{MacroSequence, MacroStep, MouseButtonId};
use std::{
    collections::{HashSet, VecDeque},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Arc,
    },
    thread,
    time::{Duration, Instant},
};

pub enum MacroCommand {
    RunOnce(Arc<MacroSequence>),
    StartHold(String, Arc<MacroSequence>),
    StopHold(String),
    Toggle(String, Arc<MacroSequence>),
    StopAll,
    Shutdown,
}

pub struct MacroRunner {
    sender: mpsc::Sender<MacroCommand>,
    thread: Option<thread::JoinHandle<()>>,
    cancel: Arc<AtomicBool>,
}

impl MacroRunner {
    pub fn start() -> std::io::Result<Self> {
        let (sender, receiver) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        let worker_cancel = Arc::clone(&cancel);
        let thread = thread::Builder::new()
            .name("anybind-macros".into())
            .spawn(move || Worker::run(receiver, worker_cancel))?;
        Ok(Self {
            sender,
            cancel,
            thread: Some(thread),
        })
    }
    pub fn send(&self, command: MacroCommand) {
        if matches!(command, MacroCommand::StopAll | MacroCommand::Shutdown) {
            self.cancel.store(true, Ordering::Release);
        }
        let _ = self.sender.send(command);
    }
}

impl Drop for MacroRunner {
    fn drop(&mut self) {
        self.send(MacroCommand::Shutdown);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

struct Job {
    id: Option<String>,
    sequence: Arc<MacroSequence>,
}
#[derive(Default)]
struct Worker {
    active: Option<Job>,
    queue: VecDeque<Job>,
    keys: HashSet<(u16, u16, bool)>,
    buttons: HashSet<MouseButtonId>,
    next: usize,
    delay: Duration,
}

impl Worker {
    fn run(receiver: mpsc::Receiver<MacroCommand>, cancel: Arc<AtomicBool>) {
        let mut worker = Self::default();
        loop {
            let command = if worker.active.is_none() && worker.queue.is_empty() {
                receiver
                    .recv()
                    .map_err(|_| mpsc::RecvTimeoutError::Disconnected)
            } else if worker.delay.is_zero() {
                receiver.try_recv().map_err(|err| match err {
                    mpsc::TryRecvError::Empty => mpsc::RecvTimeoutError::Timeout,
                    mpsc::TryRecvError::Disconnected => mpsc::RecvTimeoutError::Disconnected,
                })
            } else {
                let start = Instant::now();
                let result = receiver.recv_timeout(worker.delay.min(Duration::from_millis(10)));
                worker.delay = worker.delay.saturating_sub(start.elapsed());
                result
            };
            match command {
                Ok(MacroCommand::Shutdown) | Err(mpsc::RecvTimeoutError::Disconnected) => {
                    worker.release();
                    return;
                }
                Ok(command) => worker.command(command, &cancel),
                Err(mpsc::RecvTimeoutError::Timeout)
                    if !cancel.load(Ordering::Acquire) && worker.delay.is_zero() =>
                {
                    worker.step()
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {}
            }
        }
    }

    fn command(&mut self, command: MacroCommand, cancel: &AtomicBool) {
        match command {
            MacroCommand::RunOnce(sequence) => self.queue.push_back(Job { id: None, sequence }),
            MacroCommand::StartHold(id, sequence) => {
                if !self.contains(&id) {
                    self.queue.push_back(Job {
                        id: Some(id),
                        sequence,
                    });
                }
            }
            MacroCommand::StopHold(id) => self.stop(&id),
            MacroCommand::Toggle(id, sequence) => {
                if self.contains(&id) {
                    self.stop(&id);
                } else {
                    self.queue.push_back(Job {
                        id: Some(id),
                        sequence,
                    });
                }
            }
            MacroCommand::StopAll | MacroCommand::Shutdown => {
                self.queue.clear();
                self.release();
                self.active = None;
                cancel.store(false, Ordering::Release);
            }
        }
    }

    fn contains(&self, id: &str) -> bool {
        self.active
            .iter()
            .chain(&self.queue)
            .any(|job| job.id.as_deref() == Some(id))
    }
    fn stop(&mut self, id: &str) {
        self.queue.retain(|job| job.id.as_deref() != Some(id));
        if self
            .active
            .as_ref()
            .is_some_and(|job| job.id.as_deref() == Some(id))
        {
            self.release();
            self.active = None;
        }
    }
    fn step(&mut self) {
        if self.active.is_none() {
            self.active = self.queue.pop_front();
        }
        let Some(job) = &self.active else { return };
        let Some(step) = job.sequence.steps.get(self.next) else {
            let repeat = job.id.is_some() && !job.sequence.steps.is_empty();
            self.release();
            let finished = self.active.take().unwrap();
            if repeat {
                self.queue.push_back(finished);
                self.delay = Duration::from_millis(10);
            }
            return;
        };
        self.next += 1;
        match step {
            MacroStep::KeyDown {
                vk, scan, extended, ..
            } => {
                self.keys.insert((*vk, *scan, *extended));
                actions::key(*vk, *scan, *extended, true);
            }
            MacroStep::KeyUp {
                vk, scan, extended, ..
            } => {
                self.keys.remove(&(*vk, *scan, *extended));
                actions::key(*vk, *scan, *extended, false);
            }
            MacroStep::MouseDown { button } => {
                self.buttons.insert(*button);
                actions::button(*button, true);
            }
            MacroStep::MouseUp { button } => {
                self.buttons.remove(button);
                actions::button(*button, false);
            }
            MacroStep::DelayMs { ms } => self.delay = Duration::from_millis(*ms),
        }
    }
    fn release(&mut self) {
        for (vk, scan, extended) in self.keys.drain() {
            actions::key(vk, scan, extended, false);
        }
        for button in self.buttons.drain() {
            actions::button(button, false);
        }
        self.next = 0;
        self.delay = Duration::ZERO;
    }
}
