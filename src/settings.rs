//! Load and save `settings.json` (design §3.5 and §6). Ticket 006.

use std::path::{Path, PathBuf};

use crate::install;

use serde::{Deserialize, Serialize};

/// Default volume used when no value is present.
fn default_volume() -> f32 {
    0.5
}

/// Persisted mute and volume state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default)]
    pub muted: bool,
    #[serde(default = "default_volume")]
    pub volume: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            muted: false,
            volume: 0.5,
        }
    }
}

impl Settings {
    /// Resolve the default settings path.
    pub fn default_path() -> PathBuf {
        default_settings_path()
    }
    /// Alias.
    pub fn settings_path() -> PathBuf {
        default_settings_path()
    }
    /// Load settings from `path`. Returns defaults on any failure.
    pub fn load(path: impl AsRef<Path>) -> Self {
        SettingsStore::with_path(path).load()
    }

    /// Save settings to `path` atomically. Creates parent directories.
    pub fn save(&self, path: impl AsRef<Path>) -> Result<(), String> {
        SettingsStore::with_path(path).save(self)
    }

    /// Set volume with clamping: negative -> 0.0, >1.0 -> 1.0, NaN -> 0.5.
    pub fn set_volume(&mut self, volume: f32) {
        self.volume = if volume.is_nan() {
            0.5
        } else {
            volume.clamp(0.0, 1.0)
        };
    }
}

impl AsRef<Settings> for Settings {
    fn as_ref(&self) -> &Settings {
        self
    }
}

/// Store bound to a settings file path.
#[derive(Debug, Clone)]
pub struct SettingsStore {
    pub path: PathBuf,
}

impl SettingsStore {
    /// Create a store bound to `path`.
    pub fn with_path(path: impl AsRef<Path>) -> Self {
        Self {
            path: path.as_ref().to_path_buf(),
        }
    }

    /// Alias for `with_path`.
    pub fn new(path: impl AsRef<Path>) -> Self {
        Self::with_path(path)
    }

    /// The resolved path for this store.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Resolve the default settings path, honoring `KOKEYBOARD_SETTINGS_PATH`.
    pub fn default_path() -> PathBuf {
        default_settings_path()
    }
    /// Alias.
    pub fn settings_path() -> PathBuf {
        default_settings_path()
    }

    /// Load settings from this store's path. Returns defaults on any failure.
    pub fn load(&self) -> Settings {
        let content = match std::fs::read_to_string(&self.path) {
            Ok(c) => c,
            Err(_) => return Settings::default(),
        };
        let mut settings: Settings = match serde_json::from_str(&content) {
            Ok(s) => s,
            Err(_) => return Settings::default(),
        };
        if settings.volume.is_nan() {
            settings.volume = 0.5;
        } else {
            settings.volume = settings.volume.clamp(0.0, 1.0);
        }
        settings
    }

    /// Save settings to this store's path atomically.
    pub fn save(&self, settings: impl AsRef<Settings>) -> Result<(), String> {
        let settings = settings.as_ref();
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("cannot create {}: {e}", parent.display()))?;
        }
        let json = serde_json::to_string_pretty(settings)
            .map_err(|e| format!("cannot serialize settings: {e}"))?;
        let file_name = self
            .path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "settings.json".to_string());
        let tmp = self.path.with_file_name(format!("{file_name}.tmp"));
        std::fs::write(&tmp, format!("{json}\n"))
            .map_err(|e| format!("cannot write {}: {e}", tmp.display()))?;
        std::fs::rename(&tmp, &self.path)
            .map_err(|e| format!("cannot rename {}: {e}", self.path.display()))?;
        Ok(())
    }
}

impl Default for SettingsStore {
    fn default() -> Self {
        Self::with_path(default_settings_path())
    }
}

/// Resolve the default settings path, honoring `KOKEYBOARD_SETTINGS_PATH`.
/// Alias for `default_settings_path`.
pub fn settings_path() -> PathBuf {
    default_settings_path()
}

/// Resolve the default settings path, honoring `KOKEYBOARD_SETTINGS_PATH`.
pub fn default_settings_path() -> PathBuf {
    if let Ok(p) = std::env::var("KOKEYBOARD_SETTINGS_PATH") {
        if !p.is_empty() {
            return PathBuf::from(p);
        }
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    install::settings_path(home)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    fn unique_temp_dir(tag: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        std::env::temp_dir().join(format!(
            "kokeyboard-settings-{}-{}-{nanos}",
            tag,
            std::process::id()
        ))
    }

    #[test]
    fn default_values() {
        let s = Settings::default();
        assert!(!s.muted);
        assert!((s.volume - 0.5).abs() < f32::EPSILON);
    }

    #[test]
    fn missing_file_returns_defaults() {
        let dir = unique_temp_dir("missing");
        let path = dir.join("settings.json");
        let s = Settings::load(&path);
        assert!(!s.muted);
        assert!((s.volume - 0.5).abs() < f32::EPSILON);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn save_then_load_round_trip() {
        let dir = unique_temp_dir("rt");
        let path = dir.join("settings.json");
        let s = Settings {
            muted: true,
            volume: 0.3,
        };
        s.save(&path).unwrap();
        let loaded = Settings::load(&path);
        assert_eq!(loaded, s);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn save_creates_missing_parent() {
        let dir = unique_temp_dir("parent");
        let path = dir.join("nested").join("settings.json");
        let s = Settings::default();
        s.save(&path).unwrap();
        assert!(path.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn corrupt_json_returns_defaults() {
        let dir = unique_temp_dir("corrupt");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.json");
        std::fs::write(&path, b"{not json").unwrap();
        let s = Settings::load(&path);
        assert!(!s.muted);
        assert!((s.volume - 0.5).abs() < f32::EPSILON);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn bad_field_type_returns_defaults() {
        let dir = unique_temp_dir("badtype");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.json");
        std::fs::write(&path, br#"{"muted": "yes"}"#).unwrap();
        let s = Settings::load(&path);
        assert!(!s.muted);
        assert!((s.volume - 0.5).abs() < f32::EPSILON);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn out_of_range_volume_clamped_on_load() {
        let dir = unique_temp_dir("oor");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.json");
        std::fs::write(&path, br#"{"muted": false, "volume": 9.0}"#).unwrap();
        let s = Settings::load(&path);
        assert!((s.volume - 1.0).abs() < f32::EPSILON);
        std::fs::write(&path, br#"{"muted": false, "volume": -3.0}"#).unwrap();
        let s = Settings::load(&path);
        assert!((s.volume - 0.0).abs() < f32::EPSILON);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn unknown_field_ignored() {
        let dir = unique_temp_dir("unknown");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.json");
        std::fs::write(&path, br#"{"muted": true, "x": 1}"#).unwrap();
        let s = Settings::load(&path);
        assert!(s.muted);
        assert!((s.volume - 0.5).abs() < f32::EPSILON);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn set_volume_clamping() {
        let mut s = Settings::default();
        s.set_volume(-1.0);
        assert!((s.volume - 0.0).abs() < f32::EPSILON);
        s.set_volume(2.0);
        assert!((s.volume - 1.0).abs() < f32::EPSILON);
        s.set_volume(f32::NAN);
        assert!((s.volume - 0.5).abs() < f32::EPSILON);
    }

    #[test]
    fn no_tmp_remains_after_save() {
        let dir = unique_temp_dir("tmp");
        let path = dir.join("settings.json");
        let s = Settings::default();
        s.save(&path).unwrap();
        let tmp = dir.join("settings.json.tmp");
        assert!(!tmp.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn store_with_path_load_save() {
        let dir = unique_temp_dir("store");
        let path = dir.join("settings.json");
        let store = SettingsStore::with_path(&path);
        let s = Settings {
            muted: true,
            volume: 0.7,
        };
        store.save(&s).unwrap();
        let loaded = store.load();
        assert_eq!(loaded, s);
        assert_eq!(store.path(), path.as_path());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn env_override_path() {
        let _lock = ENV_LOCK.lock().unwrap();
        let dir = unique_temp_dir("env");
        let path = dir.join("qa.json");
        std::env::set_var("KOKEYBOARD_SETTINGS_PATH", &path);
        assert_eq!(default_settings_path(), path);
        assert_eq!(SettingsStore::default_path(), path);
        std::env::remove_var("KOKEYBOARD_SETTINGS_PATH");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    #[test]
    fn settings_path_matches_install_helper() {
        let _lock = ENV_LOCK.lock().unwrap();
        std::env::remove_var("KOKEYBOARD_SETTINGS_PATH");
        let home = "/tmp/kokeyboard-install-helper-home";
        std::env::set_var("HOME", home);
        assert_eq!(default_settings_path(), crate::install::settings_path(home));
        assert_eq!(settings_path(), crate::install::settings_path(home));
        std::env::remove_var("HOME");
    }

    fn store_default_loads() {
        let _lock = ENV_LOCK.lock().unwrap();
        std::env::set_var(
            "KOKEYBOARD_SETTINGS_PATH",
            "/tmp/kokeyboard-default-test.json",
        );
        let store = SettingsStore::default();
        assert_eq!(
            store.path().to_string_lossy(),
            "/tmp/kokeyboard-default-test.json"
        );
        std::env::remove_var("KOKEYBOARD_SETTINGS_PATH");
    }
}
