use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Serialize};

static NEXT_CMD_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstalledAppInfo {
    pub package_id: String,
    pub display_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AndroidHostStatus {
    pub platform: String,
    pub sdk_int: u32,
    pub package_name: String,
    pub notification_access_granted: bool,
    pub keep_alive_enabled: bool,
    pub listener_killed: bool,
    pub listener_exit_reason: String,
    pub listener_exit_description: String,
    pub listener_exit_timestamp_ms: i64,
    pub oem_manufacturer: String,
    pub dontkillmyapp_url: String,
    pub oem_checklist: Vec<String>,
    pub adb_fallback_cmd: String,
    pub installed_apps: Vec<InstalledAppInfo>,
    #[serde(default)]
    pub tilt_available: bool,
}

impl Default for AndroidHostStatus {
    fn default() -> Self {
        Self {
            platform: if cfg!(target_os = "android") {
                "android".into()
            } else {
                "desktop".into()
            },
            sdk_int: if cfg!(target_os = "android") { 35 } else { 0 },
            package_name: silver_core::APP_PACKAGE_ID.into(),
            notification_access_granted: !cfg!(target_os = "android"),
            keep_alive_enabled: false,
            listener_killed: false,
            listener_exit_reason: String::new(),
            listener_exit_description: String::new(),
            listener_exit_timestamp_ms: 0,
            oem_manufacturer: if cfg!(target_os = "android") {
                "Android".into()
            } else {
                "Desktop Preview".into()
            },
            dontkillmyapp_url: "https://dontkillmyapp.com/".into(),
            oem_checklist: vec![
                "Enable Background Autostart for Silver".into(),
                "Set Battery saver to Unrestricted / No restrictions".into(),
                "Lock Silver in Recents and enable silent keep-alive notification".into(),
            ],
            adb_fallback_cmd: format!(
                "adb shell cmd notification allow_listener {}/.SilverNotificationListener",
                silver_core::APP_PACKAGE_ID
            ),
            installed_apps: Vec::new(),
            tilt_available: false,
        }
    }
}

/// Resolves the app's local data directory (shared with Kotlin `:listener` on Android).
pub fn resolve_data_dir() -> PathBuf {
    #[cfg(target_os = "android")]
    {
        if let Some(dir) = rune::android::files_dir() {
            return dir;
        }
    }

    if let Ok(custom) = std::env::var("SILVER_DATA_DIR")
        && !custom.trim().is_empty()
    {
        return PathBuf::from(custom);
    }

    if let Ok(home) = std::env::var("HOME") {
        return PathBuf::from(home).join(".local/share/silver");
    }

    PathBuf::from(".silver-data")
}

pub fn default_db_path(data_dir: &Path) -> PathBuf {
    if let Ok(custom) = std::env::var("SILVER_DB_PATH")
        && !custom.trim().is_empty()
    {
        return PathBuf::from(custom);
    }
    data_dir.join("silver.db")
}

pub fn read_host_status(data_dir: &Path) -> AndroidHostStatus {
    let status_path = data_dir.join("silver_status.json");
    if let Ok(raw) = std::fs::read_to_string(&status_path)
        && let Ok(parsed) = serde_json::from_str::<AndroidHostStatus>(&raw)
    {
        return parsed;
    }
    AndroidHostStatus::default()
}

pub fn send_android_command(data_dir: &Path, action: &str, payload: serde_json::Value) {
    let id = NEXT_CMD_ID.fetch_add(1, Ordering::Relaxed);
    let mut obj = match payload {
        serde_json::Value::Object(map) => map,
        _ => serde_json::Map::new(),
    };
    obj.insert("id".into(), serde_json::Value::from(id));
    obj.insert("action".into(), serde_json::Value::from(action));

    let tmp = data_dir.join(format!("silver_cmd.{id}.tmp"));
    let dst = data_dir.join("silver_cmd.json");
    let _ = std::fs::create_dir_all(data_dir);
    if let Ok(bytes) = serde_json::to_vec(&serde_json::Value::Object(obj))
        && std::fs::write(&tmp, bytes).is_ok()
    {
        let _ = std::fs::rename(&tmp, &dst);
    }
}

/// Reads the latest device gravity/tilt light vector published by `SilverActivity` on Android.
/// Returns `Some([x, y])` normalized direction if fresh data is present.
pub fn read_tilt_vector(data_dir: &Path) -> Option<[f32; 2]> {
    let path = data_dir.join("silver_tilt.json");
    let raw = std::fs::read_to_string(&path).ok()?;
    let val: serde_json::Value = serde_json::from_str(&raw).ok()?;
    let x = val.get("x")?.as_f64()? as f32;
    let y = val.get("y")?.as_f64()? as f32;
    if !x.is_finite() || !y.is_finite() {
        return None;
    }
    let len = (x * x + y * y).sqrt();
    if len < 0.05 {
        return None;
    }
    Some([x / len, y / len])
}

