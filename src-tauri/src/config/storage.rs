use super::model::*;
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::Mutex,
};
use time::{format_description::well_known::Rfc3339, OffsetDateTime};

static SAVE_LOCK: Mutex<()> = Mutex::new(());
pub fn config_path() -> PathBuf {
    std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("AnyBind")
        .join("config.json")
}
pub fn load_config() -> AppConfig {
    load_config_at(&config_path())
}

fn load_config_at(path: &Path) -> AppConfig {
    let Ok(data) = fs::read(path) else {
        return AppConfig::default();
    };
    if let Ok(cfg) = serde_json::from_slice::<AppConfig>(&data) {
        if has_active_profile(&cfg) {
            return cfg;
        }
    }
    let mut seconds = OffsetDateTime::now_utc().unix_timestamp();
    loop {
        let backup = path.with_extension(format!("json.corrupt.{seconds}.bak"));
        if !backup.exists() {
            if let Err(error) = fs::rename(path, &backup) {
                eprintln!("AnyBind corrupt configuration backup: {error}");
            }
            break;
        }
        seconds += 1;
    }
    AppConfig::default()
}

fn has_active_profile(cfg: &AppConfig) -> bool {
    cfg.profiles
        .iter()
        .any(|profile| profile.id == cfg.active_profile_id)
}

pub fn validate_profiles(cfg: &AppConfig) -> Result<(), String> {
    if cfg.version != 1 || !has_active_profile(cfg) {
        return Err("Configuration version or active profile is invalid".into());
    }
    Ok(())
}

pub const MAX_IMPORT_BYTES: usize = 5 * 1024 * 1024;

pub fn read_import_bundle(path: &Path) -> Result<ExportBundle, String> {
    let file = fs::File::open(path).map_err(|err| err.to_string())?;
    let metadata = file.metadata().map_err(|err| err.to_string())?;
    if !metadata.is_file() {
        return Err("Import path must be a regular file".into());
    }
    let too_large = || format!("Import file exceeds {MAX_IMPORT_BYTES} bytes");
    if metadata.len() > MAX_IMPORT_BYTES as u64 {
        return Err(too_large());
    }
    let mut data = Vec::with_capacity(metadata.len() as usize);
    file.take(MAX_IMPORT_BYTES as u64 + 1)
        .read_to_end(&mut data)
        .map_err(|err| err.to_string())?;
    if data.len() > MAX_IMPORT_BYTES {
        return Err(too_large());
    }
    let bundle: ExportBundle = serde_json::from_slice(&data).map_err(|err| err.to_string())?;
    validate_bundle(&bundle)?;
    Ok(bundle)
}

pub fn validate_bundle(bundle: &ExportBundle) -> Result<(), String> {
    if bundle.version != 1 {
        return Err(format!(
            "Unsupported configuration version {}",
            bundle.version
        ));
    }
    Ok(())
}
pub fn save_config(cfg: &AppConfig) -> Result<(), String> {
    fn write(cfg: &AppConfig) -> Result<(), Box<dyn std::error::Error>> {
        let _guard = SAVE_LOCK.lock().unwrap();
        let path = config_path();
        let temp = path.with_extension("json.tmp");
        fs::create_dir_all(path.parent().unwrap())?;
        {
            let mut file = fs::File::create(&temp)?;
            file.write_all(&serde_json::to_vec_pretty(cfg)?)?;
            file.sync_all()?;
        }
        fs::rename(temp, path)?;
        Ok(())
    }
    write(cfg).map_err(|err| err.to_string())
}
pub fn export_groups(cfg: &AppConfig, groups: &[ExportGroup]) -> ExportBundle {
    use ExportGroup::*;
    let rules = |group| {
        cfg.profiles
            .iter()
            .find(|p| p.id == cfg.active_profile_id)
            .into_iter()
            .flat_map(|p| &p.bindings)
            .filter(|rule| rule.group == group)
            .cloned()
            .collect()
    };
    ExportBundle {
        version: cfg.version,
        exported_at: OffsetDateTime::now_utc().format(&Rfc3339).unwrap(),
        groups: groups.to_vec(),
        mouse_rules: groups
            .contains(&MouseRules)
            .then(|| rules(BindingGroup::Mouse)),
        keyboard_rules: groups
            .contains(&KeyboardRules)
            .then(|| rules(BindingGroup::Keyboard)),
        combo_rules: groups
            .contains(&ComboRules)
            .then(|| rules(BindingGroup::Combo)),
        macros: groups.contains(&Macros).then(|| cfg.macros.clone()),
        per_app_rules: groups
            .contains(&PerAppRules)
            .then(|| cfg.per_app_rules.clone()),
        general_dpi: groups
            .contains(&GeneralDpi)
            .then(|| super::model::GeneralDpi {
                dpi: cfg.dpi.clone(),
                language: cfg.language.clone(),
                theme: cfg.theme.clone(),
                startup_enabled: cfg.startup_enabled,
                allow_app_launch: cfg.allow_app_launch,
                ignore_injected_events: cfg.ignore_injected_events,
                auto_check_updates: cfg.auto_check_updates,
            }),
    }
}
fn merge<T: Clone>(items: &mut Vec<T>, item: &T, matches: impl Fn(&T) -> bool) {
    if let Some(existing) = items.iter_mut().find(|existing| matches(existing)) {
        *existing = item.clone();
    } else {
        items.push(item.clone());
    }
}
#[derive(Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportPreview {
    pub total_rules: usize,
    pub macros_count: usize,
    pub per_app_count: usize,
    pub has_general_dpi: bool,
    pub dangerous_rule_names: Vec<String>,
    pub blocked_left_disable_names: Vec<String>,
}

pub fn preview_import(
    cfg: &AppConfig,
    bundle: &ExportBundle,
    selected_groups: &[ExportGroup],
    mode: ImportMode,
) -> ImportPreview {
    let mut preview = ImportPreview::default();
    // Count the incoming items after applying the same selection and ID merging as import.
    let mut incoming = AppConfig {
        active_profile_id: cfg.active_profile_id.clone(),
        profiles: cfg
            .profiles
            .iter()
            .find(|p| p.id == cfg.active_profile_id)
            .map(|p| Profile {
                id: p.id.clone(),
                name: p.name.clone(),
                bindings: vec![],
            })
            .into_iter()
            .collect(),
        ..AppConfig::default()
    };
    import_groups(&mut incoming, bundle, selected_groups, mode);
    for rule in incoming
        .profiles
        .iter()
        .flat_map(|profile| &profile.bindings)
    {
        preview.total_rules += 1;
        if rule.action.requires_app_launch_permission() {
            preview.dangerous_rule_names.push(rule.name.clone());
        }
        if rule.blocks_left_click() {
            preview.blocked_left_disable_names.push(rule.name.clone());
        }
    }
    preview.macros_count = incoming.macros.len();
    preview.per_app_count = incoming.per_app_rules.len();
    preview.has_general_dpi = selected_groups.contains(&ExportGroup::GeneralDpi)
        && bundle.groups.contains(&ExportGroup::GeneralDpi)
        && bundle.general_dpi.is_some();
    preview
}

pub fn import_groups(
    cfg: &mut AppConfig,
    bundle: &ExportBundle,
    selected_groups: &[ExportGroup],
    mode: ImportMode,
) {
    use ExportGroup::*;
    let selected = |group| selected_groups.contains(&group) && bundle.groups.contains(&group);
    let overwrite = mode == ImportMode::Overwrite;
    if let Some(profile) = cfg
        .profiles
        .iter_mut()
        .find(|p| p.id == cfg.active_profile_id)
    {
        for (export, group, data) in [
            (MouseRules, BindingGroup::Mouse, &bundle.mouse_rules),
            (
                KeyboardRules,
                BindingGroup::Keyboard,
                &bundle.keyboard_rules,
            ),
            (ComboRules, BindingGroup::Combo, &bundle.combo_rules),
        ] {
            if let Some(data) = data.as_ref().filter(|_| selected(export)) {
                if overwrite {
                    profile.bindings.retain(|rule| rule.group != group);
                }
                for item in data.iter().filter(|item| item.group == group) {
                    let mut item = item.clone();
                    if item.action.requires_app_launch_permission() || item.blocks_left_click() {
                        item.enabled = false;
                    }
                    merge(&mut profile.bindings, &item, |rule| {
                        rule.group == group && rule.id == item.id
                    });
                }
            }
        }
    }
    if let Some(data) = bundle.macros.as_ref().filter(|_| selected(Macros)) {
        if overwrite {
            cfg.macros.clear();
        }
        for item in data {
            merge(&mut cfg.macros, item, |old| old.id == item.id);
        }
    }
    if let Some(data) = bundle
        .per_app_rules
        .as_ref()
        .filter(|_| selected(PerAppRules))
    {
        if overwrite {
            cfg.per_app_rules.clear();
        }
        for item in data {
            merge(&mut cfg.per_app_rules, item, |old| old.id == item.id);
        }
    }
    if let Some(data) = bundle.general_dpi.as_ref().filter(|_| selected(GeneralDpi)) {
        cfg.dpi = data.dpi.clone();
        cfg.language = data.language.clone();
        cfg.theme = data.theme.clone();
        cfg.startup_enabled = data.startup_enabled;
        cfg.allow_app_launch = data.allow_app_launch;
        cfg.ignore_injected_events = data.ignore_injected_events;
        cfg.auto_check_updates = data.auto_check_updates;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn rule(id: &str, group: BindingGroup) -> BindingRule {
        BindingRule {
            id: id.into(),
            name: id.into(),
            enabled: true,
            group,
            trigger: InputTrigger::MouseButton {
                button: MouseButtonId::X1,
            },
            action: OutputAction::Disable,
            chord_options: None,
        }
    }
    #[test]
    fn selective_export_omits_other_groups() {
        let cfg = AppConfig::default();
        let json = serde_json::to_value(export_groups(&cfg, &[ExportGroup::MouseRules])).unwrap();
        assert_eq!(json.as_object().unwrap().len(), 4);
        assert_eq!(json["mouseRules"], serde_json::json!([]));
    }
    #[test]
    fn merge_updates_and_retains_items() {
        let mut cfg = AppConfig::default();
        let keep = rule("keep", BindingGroup::Mouse);
        let mut update = rule("update", BindingGroup::Mouse);
        cfg.profiles[0].bindings = vec![keep.clone(), update.clone()];
        let mut source = AppConfig::default();
        update.enabled = false;
        source.profiles[0].bindings = vec![update.clone(), rule("new", BindingGroup::Mouse)];
        let groups = [ExportGroup::MouseRules];
        import_groups(
            &mut cfg,
            &export_groups(&source, &groups),
            &groups,
            ImportMode::Merge,
        );
        assert_eq!(
            cfg.profiles[0].bindings,
            vec![keep, update, rule("new", BindingGroup::Mouse)]
        );
    }
    #[test]
    fn overwrite_preserves_unselected_bindings() {
        let mut cfg = AppConfig::default();
        let keyboard = rule("keyboard", BindingGroup::Keyboard);
        let combo = rule("combo", BindingGroup::Combo);
        cfg.profiles[0].bindings = vec![
            rule("old", BindingGroup::Mouse),
            keyboard.clone(),
            combo.clone(),
        ];
        let mut source = AppConfig::default();
        let mouse = rule("new", BindingGroup::Mouse);
        source.profiles[0].bindings = vec![mouse.clone()];
        let bundle = export_groups(
            &source,
            &[ExportGroup::MouseRules, ExportGroup::KeyboardRules],
        );
        import_groups(
            &mut cfg,
            &bundle,
            &[ExportGroup::MouseRules],
            ImportMode::Overwrite,
        );
        assert_eq!(cfg.profiles[0].bindings, vec![keyboard, combo, mouse]);
    }

    #[test]
    fn preview_and_import_disable_unsafe_rules_by_display_name() {
        let mut cfg = AppConfig::default();
        let mut source = AppConfig::default();
        let mut launch = rule("launch-id", BindingGroup::Mouse);
        launch.name = "Launch editor".into();
        launch.action = OutputAction::LaunchApp {
            path: "editor.exe".into(),
            args: String::new(),
        };
        let mut web = rule("web-id", BindingGroup::Mouse);
        web.name = "Open website".into();
        web.action = OutputAction::WebLink {
            url: "https://example.com".into(),
        };
        let mut email = rule("email-id", BindingGroup::Mouse);
        email.name = "Send email".into();
        email.action = OutputAction::Email {
            address: "user@example.com".into(),
        };
        let mut left = rule("left-id", BindingGroup::Mouse);
        left.name = "Disable left button".into();
        left.trigger = InputTrigger::MouseButton {
            button: MouseButtonId::Left,
        };
        let safe = rule("Safe rule", BindingGroup::Mouse);
        source.profiles[0].bindings = vec![launch, web, email, left, safe.clone()];
        source.ignore_injected_events = true;
        source.allow_app_launch = true;
        let groups = [ExportGroup::MouseRules, ExportGroup::GeneralDpi];
        let bundle = export_groups(&source, &groups);
        let preview = preview_import(&cfg, &bundle, &groups, ImportMode::Merge);
        assert_eq!(preview.total_rules, 5);
        assert_eq!(
            preview.dangerous_rule_names,
            ["Launch editor", "Open website", "Send email"]
        );
        assert_eq!(preview.blocked_left_disable_names, ["Disable left button"]);
        assert!(preview.has_general_dpi);
        assert_eq!(
            preview_import(
                &cfg,
                &bundle,
                &[ExportGroup::GeneralDpi],
                ImportMode::Overwrite
            )
            .total_rules,
            0
        );
        import_groups(&mut cfg, &bundle, &groups, ImportMode::Merge);
        let imported = &cfg.profiles[0].bindings;
        assert!(imported[..4].iter().all(|rule| !rule.enabled));
        assert_eq!(imported[0].id, "launch-id");
        assert_eq!(imported[0].name, "Launch editor");
        assert_eq!(imported[4], safe);
        assert!(cfg.ignore_injected_events && cfg.allow_app_launch);
    }

    #[test]
    fn corrupt_config_is_backed_up_for_json_and_profile_errors() {
        let dir = std::env::temp_dir().join(format!(
            "anybind-config-{}-{}",
            std::process::id(),
            OffsetDateTime::now_utc().unix_timestamp_nanos()
        ));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("config.json");
        let invalid_profile = AppConfig {
            active_profile_id: "missing".into(),
            ..AppConfig::default()
        };
        let invalid_json = b"{broken".to_vec();
        let invalid_profile = serde_json::to_vec(&invalid_profile).unwrap();
        for content in [&invalid_json, &invalid_profile] {
            fs::write(&path, content).unwrap();
            assert_eq!(load_config_at(&path), AppConfig::default());
            assert!(!path.exists());
            assert!(fs::read_dir(&dir).unwrap().any(|entry| {
                let path = entry.unwrap().path();
                let name = path.file_name().unwrap().to_str().unwrap();
                name.strip_prefix("config.json.corrupt.")
                    .and_then(|suffix| suffix.strip_suffix(".bak"))
                    .is_some_and(|seconds| seconds.parse::<u64>().is_ok())
                    && fs::read(path).unwrap() == *content
            }));
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn file_import_rejects_files_larger_than_the_limit() {
        let path = std::env::temp_dir().join(format!(
            "anybind-import-{}-{}.json",
            std::process::id(),
            OffsetDateTime::now_utc().unix_timestamp_nanos(),
        ));
        {
            let file = fs::File::create(&path).unwrap();
            file.set_len(MAX_IMPORT_BYTES as u64 + 1).unwrap();
        }
        let result = read_import_bundle(&path);
        fs::remove_file(path).unwrap();
        assert_eq!(
            result.unwrap_err(),
            format!("Import file exceeds {MAX_IMPORT_BYTES} bytes")
        );
    }
}
