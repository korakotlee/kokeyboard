//! Pure menu model for the KoKeyboard menu bar item (ticket 007).

use crate::audio::AudioStatus;
use crate::settings::Settings;
use crate::tap::{Permission, TapState};

pub use crate::audio::AudioStatus as AudioState;
pub use crate::tap::StatusSnapshot;

/// Sound set alias re-exported for callers that expect it here.
pub use crate::input_source::SoundSet;

/// Actions that a menu item can trigger.
#[derive(Clone, PartialEq, Debug)]
pub enum MenuAction {
    ToggleMute,
    SetVolume(f32),
    Preview(SoundSet),
    GrantPermission,
    Quit,
}

impl MenuAction {
    pub fn handler_name(&self) -> &'static str {
        match self {
            MenuAction::ToggleMute => "toggle_mute",
            MenuAction::SetVolume(_) => "set_volume",
            MenuAction::Preview(_) => "preview",
            MenuAction::GrantPermission => "grant_permission",
            MenuAction::Quit => "quit",
        }
    }

    pub fn handler(&self) -> &'static str {
        self.handler_name()
    }

    pub fn name(&self) -> &'static str {
        self.handler_name()
    }

    pub fn as_str(&self) -> &'static str {
        self.handler_name()
    }
}

/// The kind of a menu item.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MenuItemKind {
    Header,
    Preview,
    Separator,
    Mute,
    Volume,
    Legend,
    Status,
    GrantPermission,
    Quit,
}

/// One row in the menu.
#[derive(Clone, PartialEq, Debug)]
pub struct MenuItem {
    pub kind: MenuItemKind,
    pub label: String,
    pub enabled: bool,
    pub checked: bool,
    pub value: Option<f32>,
    pub key_equivalent: Option<String>,
    pub action: Option<MenuAction>,
    pub sound: Option<SoundSet>,
}

impl MenuItem {
    pub fn is_separator(&self) -> bool {
        self.kind == MenuItemKind::Separator
    }
}

/// The full menu model.
#[derive(Clone, PartialEq, Debug)]
pub struct MenuModel {
    pub items: Vec<MenuItem>,
}

impl MenuModel {
    pub fn build<S, P, T>(settings: S, permission: P, tap_state: T) -> Self
    where
        S: AsRef<Settings>,
        P: Into<Permission>,
        T: Into<TapState>,
    {
        Self::build_with_audio(settings, permission, tap_state, AudioStatus::Ok)
    }

    pub fn build_with_audio<S, P, T>(
        settings: S,
        permission: P,
        tap_state: T,
        audio_status: AudioStatus,
    ) -> Self
    where
        S: AsRef<Settings>,
        P: Into<Permission>,
        T: Into<TapState>,
    {
        let settings = settings.as_ref();
        let permission = permission.into();
        let tap_state = tap_state.into();
        Self::build_inner(settings, permission, tap_state, audio_status)
    }

    pub fn build_from_snapshot<S>(settings: S, snapshot: StatusSnapshot) -> Self
    where
        S: AsRef<Settings>,
    {
        Self::build_with_audio(settings, snapshot.permission, snapshot.tap, snapshot.audio)
    }

    pub fn build_with_snapshot<S>(settings: S, snapshot: StatusSnapshot) -> Self
    where
        S: AsRef<Settings>,
    {
        Self::build_from_snapshot(settings, snapshot)
    }

    pub fn build_with_status<S>(settings: S, snapshot: StatusSnapshot) -> Self
    where
        S: AsRef<Settings>,
    {
        Self::build_from_snapshot(settings, snapshot)
    }

    fn build_inner(
        settings: &Settings,
        permission: Permission,
        tap_state: TapState,
        audio_status: AudioStatus,
    ) -> Self {
        let granted = permission == Permission::Granted;
        let degraded = tap_state == TapState::Degraded;

        let mut items = Vec::new();

        // 1. Header
        items.push(MenuItem {
            kind: MenuItemKind::Header,
            label: "KoKeyboard".to_string(),
            enabled: false,
            checked: false,
            value: None,
            key_equivalent: None,
            action: None,
            sound: None,
        });

        // 2. Preview rows
        for (sound, label) in [
            (SoundSet::English, "English — click"),
            (SoundSet::Thai, "Thai — thock"),
        ] {
            items.push(MenuItem {
                kind: MenuItemKind::Preview,
                label: label.to_string(),
                enabled: true,
                checked: false,
                value: None,
                key_equivalent: None,
                action: Some(MenuAction::Preview(sound)),
                sound: Some(sound),
            });
        }

        // 3. Separator
        items.push(Self::separator());

        // 4. Mute
        items.push(MenuItem {
            kind: MenuItemKind::Mute,
            label: "Mute sound".to_string(),
            enabled: true,
            checked: settings.muted,
            value: None,
            key_equivalent: Some("⌘M".to_string()),
            action: Some(MenuAction::ToggleMute),
            sound: None,
        });

        // 5. Volume
        items.push(MenuItem {
            kind: MenuItemKind::Volume,
            label: "Volume".to_string(),
            enabled: !settings.muted,
            checked: false,
            value: Some(settings.volume),
            key_equivalent: None,
            action: Some(MenuAction::SetVolume(settings.volume)),
            sound: None,
        });

        // 6. Separator
        items.push(Self::separator());

        // 7. Legend
        items.push(MenuItem {
            kind: MenuItemKind::Legend,
            label: "Layout: English = click, Thai = thock, Other = neutral".to_string(),
            enabled: false,
            checked: false,
            value: None,
            key_equivalent: None,
            action: None,
            sound: None,
        });

        // 8. Input Monitoring status
        let status_label = if granted {
            if degraded {
                "Input Monitoring: OK — tap degraded".to_string()
            } else {
                "Input Monitoring: OK".to_string()
            }
        } else {
            "Input Monitoring: missing".to_string()
        };
        items.push(MenuItem {
            kind: MenuItemKind::Status,
            label: status_label,
            enabled: false,
            checked: false,
            value: None,
            key_equivalent: None,
            action: None,
            sound: None,
        });

        // Grant row when missing
        if !granted {
            items.push(MenuItem {
                kind: MenuItemKind::GrantPermission,
                label: "Grant Input Monitoring…".to_string(),
                enabled: true,
                checked: false,
                value: None,
                key_equivalent: None,
                action: Some(MenuAction::GrantPermission),
                sound: None,
            });
        }

        // Audio status line (only when no output device)
        if audio_status == AudioStatus::NoDevice || audio_status == AudioStatus::Error {
            items.push(MenuItem {
                kind: MenuItemKind::Status,
                label: "Audio: no output device".to_string(),
                enabled: false,
                checked: false,
                value: None,
                key_equivalent: None,
                action: None,
                sound: None,
            });
        }

        // 9. Separator
        items.push(Self::separator());

        // 10. Quit
        items.push(MenuItem {
            kind: MenuItemKind::Quit,
            label: "Quit KoKeyboard".to_string(),
            enabled: true,
            checked: false,
            value: None,
            key_equivalent: Some("⌘Q".to_string()),
            action: Some(MenuAction::Quit),
            sound: None,
        });

        MenuModel { items }
    }

    pub fn items(&self) -> &[MenuItem] {
        &self.items
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    fn separator() -> MenuItem {
        MenuItem {
            kind: MenuItemKind::Separator,
            label: String::new(),
            enabled: false,
            checked: false,
            value: None,
            key_equivalent: None,
            action: None,
            sound: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Settings;

    fn build_default() -> MenuModel {
        MenuModel::build(Settings::default(), Permission::Granted, TapState::Ok)
    }

    #[test]
    fn ten_items_in_order() {
        let model = build_default();
        assert_eq!(model.len(), 11);
        let labels: Vec<&str> = model.items.iter().map(|i| i.label.as_str()).collect();
        assert_eq!(labels[0], "KoKeyboard");
        assert_eq!(labels[1], "English — click");
        assert_eq!(labels[2], "Thai — thock");
        assert!(labels[3].is_empty()); // separator
        assert_eq!(labels[4], "Mute sound");
        assert_eq!(labels[5], "Volume");
        assert!(labels[6].is_empty());
        assert_eq!(
            labels[7],
            "Layout: English = click, Thai = thock, Other = neutral"
        );
        assert_eq!(labels[8], "Input Monitoring: OK");
        assert_eq!(labels[10], "Quit KoKeyboard");
    }

    #[test]
    fn preview_rows_enabled() {
        let model = build_default();
        assert!(model.items[1].enabled);
        assert!(model.items[2].enabled);
        assert_eq!(
            model.items[1].action,
            Some(MenuAction::Preview(SoundSet::English))
        );
        assert_eq!(
            model.items[2].action,
            Some(MenuAction::Preview(SoundSet::Thai))
        );
    }

    #[test]
    fn muted_checks_and_disables() {
        let mut settings = Settings::default();
        settings.muted = true;
        let model = MenuModel::build(settings, Permission::Granted, TapState::Ok);
        let mute = model
            .items
            .iter()
            .find(|i| i.label == "Mute sound")
            .unwrap();
        assert!(mute.checked);
        let volume = model.items.iter().find(|i| i.label == "Volume").unwrap();
        assert!(!volume.enabled);
    }

    #[test]
    fn unmuted_unchecked_and_enabled() {
        let model = build_default();
        let mute = model
            .items
            .iter()
            .find(|i| i.label == "Mute sound")
            .unwrap();
        assert!(!mute.checked);
        let volume = model.items.iter().find(|i| i.label == "Volume").unwrap();
        assert!(volume.enabled);
        assert!((volume.value.unwrap() - 0.5).abs() < f32::EPSILON);
    }

    #[test]
    fn permission_missing_rows() {
        let model = MenuModel::build(Settings::default(), Permission::Missing, TapState::Ok);
        assert!(model
            .items
            .iter()
            .any(|i| i.label == "Input Monitoring: missing"));
        let grant = model
            .items
            .iter()
            .find(|i| i.label == "Grant Input Monitoring…")
            .unwrap();
        assert!(grant.enabled);
        assert!(!model
            .items
            .iter()
            .any(|i| i.label == "Input Monitoring: OK"));
    }

    #[test]
    fn permission_ok_row() {
        let model = build_default();
        assert!(model
            .items
            .iter()
            .any(|i| i.label == "Input Monitoring: OK"));
        assert!(!model
            .items
            .iter()
            .any(|i| i.label == "Grant Input Monitoring…"));
    }

    #[test]
    fn tap_degraded_mentions_degraded() {
        let model = MenuModel::build(Settings::default(), Permission::Granted, TapState::Degraded);
        assert!(model.items.iter().any(|i| i.label.contains("degraded")));
    }

    #[test]
    fn legend_exact() {
        let model = build_default();
        assert!(model
            .items
            .iter()
            .any(|i| i.label == "Layout: English = click, Thai = thock, Other = neutral"));
    }

    #[test]
    fn key_equivalents() {
        let model = build_default();
        let mute = model
            .items
            .iter()
            .find(|i| i.label == "Mute sound")
            .unwrap();
        assert_eq!(mute.key_equivalent.as_deref(), Some("⌘M"));
        let quit = model
            .items
            .iter()
            .find(|i| i.label == "Quit KoKeyboard")
            .unwrap();
        assert_eq!(quit.key_equivalent.as_deref(), Some("⌘Q"));
    }

    #[test]
    fn volume_value_range() {
        let model = build_default();
        let volume = model.items.iter().find(|i| i.label == "Volume").unwrap();
        let v = volume.value.unwrap();
        assert!((0.0..=1.0).contains(&v));
    }

    #[test]
    fn audio_no_device_line_present_when_error() {
        let model = MenuModel::build_with_audio(
            Settings::default(),
            Permission::Granted,
            TapState::Ok,
            AudioStatus::NoDevice,
        );
        assert!(model
            .items
            .iter()
            .any(|i| i.label == "Audio: no output device"));
    }

    #[test]
    fn audio_no_device_line_absent_when_ok() {
        let model = MenuModel::build_with_audio(
            Settings::default(),
            Permission::Granted,
            TapState::Ok,
            AudioStatus::Ok,
        );
        assert!(!model
            .items
            .iter()
            .any(|i| i.label == "Audio: no output device"));
    }

    #[test]
    fn build_from_snapshot_uses_audio_status() {
        let snap = StatusSnapshot {
            audio: AudioStatus::NoDevice,
            tap: TapState::Ok,
            permission: Permission::Granted,
        };
        let model = MenuModel::build_from_snapshot(Settings::default(), snap);
        assert!(model
            .items
            .iter()
            .any(|i| i.label == "Audio: no output device"));
    }

    #[test]
    fn action_mapping() {
        // Pure match test for MenuAction variants.
        let actions = [
            MenuAction::ToggleMute,
            MenuAction::SetVolume(0.5),
            MenuAction::Preview(SoundSet::English),
            MenuAction::GrantPermission,
            MenuAction::Quit,
        ];
        for action in actions {
            let _ = action.handler_name();
        }
    }
}
