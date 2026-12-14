use crate::config::model::*;
use serde::Serialize;

#[derive(Serialize)]
pub struct CatalogEntry {
    pub label: String,
    pub trigger: Option<InputTrigger>,
    pub action: Option<OutputAction>,
}
#[derive(Serialize)]
pub struct CatalogCategory {
    pub name: &'static str,
    pub entries: Vec<CatalogEntry>,
    pub subcategories: Vec<CatalogCategory>,
}
#[derive(Serialize)]
pub struct CatalogData {
    pub inputs: Vec<CatalogCategory>,
    pub outputs: Vec<CatalogCategory>,
}

fn category(name: &'static str, entries: Vec<CatalogEntry>) -> CatalogCategory {
    CatalogCategory {
        name,
        entries,
        subcategories: vec![],
    }
}
fn section(name: &'static str, subcategories: Vec<CatalogCategory>) -> CatalogCategory {
    CatalogCategory {
        name,
        entries: vec![],
        subcategories,
    }
}
fn input(label: &str, trigger: InputTrigger) -> CatalogEntry {
    CatalogEntry {
        label: label.into(),
        trigger: Some(trigger),
        action: None,
    }
}
fn output(label: impl Into<String>, action: OutputAction) -> CatalogEntry {
    CatalogEntry {
        label: label.into(),
        trigger: None,
        action: Some(action),
    }
}
fn key(label: &str, vk: u16, extended: bool) -> CatalogEntry {
    CatalogEntry {
        label: label.into(),
        trigger: Some(InputTrigger::Key {
            vk,
            scan: 0,
            extended,
            label: label.into(),
        }),
        action: Some(OutputAction::KeyboardKey {
            vk,
            scan: 0,
            extended,
            label: label.into(),
        }),
    }
}
fn keys(name: &'static str, rows: &[(&str, u16, bool)]) -> CatalogCategory {
    category(
        name,
        rows.iter()
            .map(|&(label, vk, extended)| key(label, vk, extended))
            .collect(),
    )
}
fn mouse_actions() -> CatalogCategory {
    category(
        "MouseActions",
        [
            MouseOutput::LeftClick,
            MouseOutput::RightClick,
            MouseOutput::MiddleClick,
            MouseOutput::DoubleClick,
            MouseOutput::ScrollUp,
            MouseOutput::ScrollDown,
            MouseOutput::ScrollLeft,
            MouseOutput::ScrollRight,
            MouseOutput::Forward,
            MouseOutput::Backward,
            MouseOutput::DpiStageUp,
            MouseOutput::DpiStageDown,
            MouseOutput::DpiCycleUp,
            MouseOutput::DpiCycleDown,
            MouseOutput::DpiShift,
        ]
        .into_iter()
        .map(|action| output(format!("{action:?}"), OutputAction::MouseAction { action }))
        .collect(),
    )
}
fn system() -> CatalogCategory {
    category(
        "System",
        [
            SystemOutputAction::Sleep,
            SystemOutputAction::LockScreen,
            SystemOutputAction::TaskManager,
            SystemOutputAction::ShowDesktop,
            SystemOutputAction::ScreenshotSnip,
            SystemOutputAction::TaskView,
            SystemOutputAction::VirtualDesktopLeft,
            SystemOutputAction::VirtualDesktopRight,
            SystemOutputAction::SwitchWindow,
        ]
        .into_iter()
        .map(|action| output(format!("{action:?}"), OutputAction::SystemAction { action }))
        .collect(),
    )
}
fn multimedia() -> CatalogCategory {
    category(
        "Multimedia",
        [
            MediaAction::PlayPause,
            MediaAction::Stop,
            MediaAction::NextTrack,
            MediaAction::PrevTrack,
            MediaAction::VolumeUp,
            MediaAction::VolumeDown,
            MediaAction::Mute,
        ]
        .into_iter()
        .map(|action| output(format!("{action:?}"), OutputAction::Multimedia { action }))
        .collect(),
    )
}

fn keyboard() -> Vec<CatalogCategory> {
    let mut symbols = keys(
        "NumSymbol",
        &[
            ("-", 0xbd, false),
            ("=", 0xbb, false),
            ("[", 0xdb, false),
            ("]", 0xdd, false),
            ("\\", 0xdc, false),
            (";", 0xba, false),
            ("'", 0xde, false),
            (",", 0xbc, false),
            (".", 0xbe, false),
            ("/", 0xbf, false),
            ("\x60", 0xc0, false),
        ],
    );
    symbols.entries.splice(
        0..0,
        (b'0'..=b'9').map(|vk| key(&(vk as char).to_string(), vk.into(), false)),
    );
    let mut keypad = keys(
        "Keypad",
        &[
            ("NumLock", 0x90, true),
            ("Numpad +", 0x6b, false),
            ("Numpad -", 0x6d, false),
            ("Numpad *", 0x6a, false),
            ("Numpad /", 0x6f, true),
            ("Numpad .", 0x6e, false),
            ("Numpad Enter", 13, true),
        ],
    );
    keypad.entries.splice(
        1..1,
        (0..=9).map(|digit| key(&format!("Numpad {digit}"), 0x60 + digit, false)),
    );
    vec![
        category(
            "Character",
            (b'A'..=b'Z')
                .map(|vk| key(&(vk as char).to_string(), vk.into(), false))
                .collect(),
        ),
        symbols,
        keys(
            "Edit",
            &[
                ("Tab", 9, false),
                ("Space", 32, false),
                ("Enter", 13, false),
                ("Backspace", 8, false),
                ("Delete", 46, true),
                ("Insert", 45, true),
                ("Escape", 27, false),
                ("CapsLock", 20, false),
                ("LShift", 0xa0, false),
                ("RShift", 0xa1, false),
                ("LCtrl", 0xa2, false),
                ("RCtrl", 0xa3, true),
                ("LAlt", 0xa4, false),
                ("RAlt", 0xa5, true),
                ("LWin", 0x5b, true),
                ("RWin", 0x5c, true),
                ("Apps/Menu", 0x5d, true),
            ],
        ),
        category(
            "Function",
            (1..=24)
                .map(|n| key(&format!("F{n}"), 0x6f + n, false))
                .collect(),
        ),
        keypad,
        keys(
            "Navigate",
            &[
                ("Up", 38, true),
                ("Down", 40, true),
                ("Left", 37, true),
                ("Right", 39, true),
                ("Home", 36, true),
                ("End", 35, true),
                ("PageUp", 33, true),
                ("PageDown", 34, true),
                ("PrintScreen", 44, true),
                ("ScrollLock", 145, false),
                ("Pause", 19, false),
            ],
        ),
    ]
}
pub fn get_catalog() -> CatalogData {
    use MouseButtonId::*;
    let mouse = [Left, Right, Middle, X1, X2]
        .into_iter()
        .map(|button| input(&format!("{button:?}"), InputTrigger::MouseButton { button }))
        .chain(
            [
                ScrollDir::Up,
                ScrollDir::Down,
                ScrollDir::Left,
                ScrollDir::Right,
            ]
            .into_iter()
            .map(|dir| input(&format!("Scroll{dir:?}"), InputTrigger::MouseScroll { dir })),
        )
        .collect();
    let mut remap = keyboard();
    remap.push(system());
    CatalogData {
        inputs: vec![
            category("Mouse", mouse),
            section("Keyboard", keyboard()),
            category(
                "Combo",
                vec![input(
                    "Combo",
                    InputTrigger::Combo {
                        hold: Box::new(InputTrigger::MouseButton { button: X1 }),
                        extra_holds: vec![],
                        press: Box::new(InputTrigger::MouseButton { button: X2 }),
                    },
                )],
            ),
            category(
                "RawHid",
                vec![input(
                    "Raw HID",
                    InputTrigger::RawHid {
                        usage_page: 0,
                        usage: 0,
                        vendor_id: 0,
                        product_id: 0,
                        button_index: 0,
                        label: String::new(),
                    },
                )],
            ),
        ],
        outputs: vec![
            mouse_actions(),
            section("KeyboardRemap", remap),
            multimedia(),
            category(
                "Shortcut",
                vec![
                    output(
                        "Key chord",
                        OutputAction::ShortcutKeys {
                            modifiers: vec![],
                            key: 0,
                            label: String::new(),
                        },
                    ),
                    output(
                        "Launch app",
                        OutputAction::LaunchApp {
                            path: String::new(),
                            args: String::new(),
                        },
                    ),
                ],
            ),
            category(
                "Macro",
                vec![output(
                    "Macro",
                    OutputAction::Macro {
                        macro_id: String::new(),
                        mode: MacroRepeatMode::Once,
                    },
                )],
            ),
            category("Disable", vec![output("Disable", OutputAction::Disable)]),
        ],
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn required_catalog_entries_are_present() {
        let catalog = get_catalog();
        for (name, count) in [
            ("MouseActions", 15),
            ("Multimedia", 7),
            ("Shortcut", 2),
            ("Macro", 1),
            ("Disable", 1),
        ] {
            assert_eq!(
                catalog
                    .outputs
                    .iter()
                    .find(|item| item.name == name)
                    .unwrap()
                    .entries
                    .len(),
                count
            );
        }
        let remap = catalog
            .outputs
            .iter()
            .find(|item| item.name == "KeyboardRemap")
            .unwrap();
        for (name, count) in [
            ("Character", 26),
            ("NumSymbol", 21),
            ("Edit", 17),
            ("Function", 24),
            ("Keypad", 17),
            ("Navigate", 11),
            ("System", 9),
        ] {
            assert_eq!(
                remap
                    .subcategories
                    .iter()
                    .find(|item| item.name == name)
                    .unwrap()
                    .entries
                    .len(),
                count
            );
        }
        assert_eq!(
            catalog
                .inputs
                .iter()
                .map(|item| item.name)
                .collect::<Vec<_>>(),
            ["Mouse", "Keyboard", "Combo", "RawHid"]
        );
    }
}
