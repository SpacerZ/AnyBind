use serde::{Deserialize, Serialize};
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
    pub version: u32,
    pub language: String,
    #[serde(default = "default_theme")]
    pub theme: String,
    pub global_enabled: bool,
    pub active_profile_id: String,
    pub startup_enabled: bool,
    #[serde(default)]
    pub allow_app_launch: bool,
    #[serde(default)]
    pub ignore_injected_events: bool,
    #[serde(default = "default_true")]
    pub auto_check_updates: bool,
    pub dpi: DpiConfig,
    pub profiles: Vec<Profile>,
    pub macros: Vec<MacroSequence>,
    pub per_app_rules: Vec<PerAppRule>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DpiConfig {
    pub stages: Vec<u8>,
    pub current_stage_index: usize,
    pub shift_speed: u8,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub bindings: Vec<BindingRule>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BindingRule {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub group: BindingGroup,
    pub trigger: InputTrigger,
    pub action: OutputAction,
    pub chord_options: Option<ChordOptions>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ChordOptions {
    pub drag_threshold_px: i32,
    pub hold_timeout_ms: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MacroSequence {
    pub id: String,
    pub name: String,
    pub steps: Vec<MacroStep>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PerAppRule {
    pub id: String,
    pub app_name: String,
    pub exe_path: String,
    pub enabled: bool,
    pub mode: PerAppMode,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GeneralDpi {
    pub dpi: DpiConfig,
    pub language: String,
    #[serde(default = "default_theme")]
    pub theme: String,
    pub startup_enabled: bool,
    #[serde(default)]
    pub allow_app_launch: bool,
    #[serde(default)]
    pub ignore_injected_events: bool,
    #[serde(default = "default_true")]
    pub auto_check_updates: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ExportBundle {
    pub version: u32,
    pub exported_at: String,
    pub groups: Vec<ExportGroup>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mouse_rules: Option<Vec<BindingRule>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keyboard_rules: Option<Vec<BindingRule>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub combo_rules: Option<Vec<BindingRule>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub macros: Option<Vec<MacroSequence>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub per_app_rules: Option<Vec<PerAppRule>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub general_dpi: Option<GeneralDpi>,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Copy, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum BindingGroup {
    Mouse,
    Keyboard,
    Combo,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Copy, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum MouseButtonId {
    Left,
    Right,
    Middle,
    X1,
    X2,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Copy, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum ScrollDir {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Copy, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum MouseOutput {
    LeftClick,
    RightClick,
    MiddleClick,
    DoubleClick,
    ScrollUp,
    ScrollDown,
    ScrollLeft,
    ScrollRight,
    Forward,
    Backward,
    DpiStageUp,
    DpiStageDown,
    DpiCycleUp,
    DpiCycleDown,
    DpiShift,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Copy, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum MediaAction {
    PlayPause,
    Stop,
    NextTrack,
    PrevTrack,
    VolumeUp,
    VolumeDown,
    Mute,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Copy, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum BrowserAction {
    Back,
    Forward,
    Refresh,
    Stop,
    Search,
    Favorites,
    Home,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Copy, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum SystemOutputAction {
    LockScreen,
    Sleep,
    TaskManager,
    ShowDesktop,
    ScreenshotSnip,
    SwitchWindow,
    VirtualDesktopLeft,
    VirtualDesktopRight,
    TaskView,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Copy, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum MacroRepeatMode {
    Once,
    WhileHeld,
    Toggle,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Copy, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum ExportGroup {
    MouseRules,
    KeyboardRules,
    ComboRules,
    Macros,
    PerAppRules,
    GeneralDpi,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Copy, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum ImportMode {
    Merge,
    Overwrite,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum InputTrigger {
    MouseButton {
        button: MouseButtonId,
    },
    MouseScroll {
        dir: ScrollDir,
    },
    Key {
        vk: u16,
        scan: u16,
        extended: bool,
        label: String,
    },
    Combo {
        hold: Box<InputTrigger>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        extra_holds: Vec<InputTrigger>,
        press: Box<InputTrigger>,
    },
    RawHid {
        usage_page: u16,
        usage: u16,
        vendor_id: u16,
        product_id: u16,
        button_index: u16,
        label: String,
    },
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum OutputAction {
    MouseAction {
        action: MouseOutput,
    },
    KeyboardKey {
        vk: u16,
        scan: u16,
        extended: bool,
        label: String,
    },
    ShortcutKeys {
        modifiers: Vec<u16>,
        key: u16,
        label: String,
    },
    Disable,
    Macro {
        macro_id: String,
        mode: MacroRepeatMode,
    },
    ProfileSwitch {
        profile_id: Option<String>,
        cycle_next: bool,
    },
    Multimedia {
        action: MediaAction,
    },
    WebBrowser {
        action: BrowserAction,
    },
    WebLink {
        url: String,
    },
    Email {
        address: String,
    },
    Calculator,
    MyComputer,
    LaunchApp {
        path: String,
        args: String,
    },
    SystemAction {
        action: SystemOutputAction,
    },
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum MacroStep {
    KeyDown {
        vk: u16,
        scan: u16,
        extended: bool,
        label: String,
    },
    KeyUp {
        vk: u16,
        scan: u16,
        extended: bool,
        label: String,
    },
    MouseDown {
        button: MouseButtonId,
    },
    MouseUp {
        button: MouseButtonId,
    },
    DelayMs {
        ms: u64,
    },
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum PerAppMode {
    DisableApp,
    UseProfile { profile_id: String },
}

fn default_theme() -> String {
    "system".into()
}
fn default_true() -> bool {
    true
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            version: 1,
            language: "vi".into(),
            theme: default_theme(),
            global_enabled: true,
            active_profile_id: "default".into(),
            startup_enabled: false,
            allow_app_launch: false,
            ignore_injected_events: false,
            auto_check_updates: true,
            dpi: DpiConfig::default(),
            profiles: vec![Profile {
                id: "default".into(),
                name: "Default".into(),
                bindings: vec![],
            }],
            macros: vec![],
            per_app_rules: vec![],
        }
    }
}
impl Default for DpiConfig {
    fn default() -> Self {
        Self {
            stages: vec![4, 8, 10, 14, 18],
            current_stage_index: 2,
            shift_speed: 4,
        }
    }
}
impl Default for ChordOptions {
    fn default() -> Self {
        Self {
            drag_threshold_px: 6,
            hold_timeout_ms: 250,
        }
    }
}
impl InputTrigger {
    pub fn matches(&self, other: &Self) -> bool {
        match (self, other) {
            (
                Self::Key {
                    vk, scan, extended, ..
                },
                Self::Key {
                    vk: v,
                    scan: s,
                    extended: e,
                    ..
                },
            ) => vk == v && extended == e && (*scan == 0 || *s == 0 || scan == s),
            (
                Self::RawHid {
                    usage_page,
                    usage,
                    vendor_id,
                    product_id,
                    button_index,
                    ..
                },
                Self::RawHid {
                    usage_page: p,
                    usage: u,
                    vendor_id: v,
                    product_id: d,
                    button_index: i,
                    ..
                },
            ) => (usage_page, usage, vendor_id, product_id, button_index) == (p, u, v, d, i),
            _ => self == other,
        }
    }
    pub fn has_release(&self) -> bool {
        !matches!(self, Self::MouseScroll { .. })
    }
}

impl BindingRule {
    pub fn blocks_left_click(&self) -> bool {
        matches!(
            self.trigger,
            InputTrigger::MouseButton {
                button: MouseButtonId::Left
            }
        ) && matches!(self.action, OutputAction::Disable)
    }
}

impl OutputAction {
    pub fn requires_app_launch_permission(&self) -> bool {
        matches!(
            self,
            Self::LaunchApp { .. } | Self::WebLink { .. } | Self::Email { .. }
        )
    }
}
