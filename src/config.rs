use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Settings live in their own `config` folder beside `runtime`, i.e. next to
/// Flux.exe, so the two large binaries and the small JSON file stay separated.
pub fn config_path(data: &Path) -> PathBuf {
    data.join("config").join("settings.json")
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Config {
    pub output_dir: String,
    pub parallel: u32,
    pub naming: String,
    pub conflict: String,
    pub open_after: bool,
    /// 全局硬件加速开关（启动时由探测结果自动决定，用户手动改过之后以用户为准）
    pub hw_accel: bool,
    /// 用户是否手动调整过硬件加速开关；false 时每次启动按探测结果自动开启/关闭
    pub hw_manual: bool,
    pub lang: String,
    pub theme: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            output_dir: String::new(),
            parallel: 2,
            naming: "keep".to_string(),
            conflict: "rename".to_string(),
            open_after: false,
            hw_accel: false,
            hw_manual: false,
            lang: "zh".to_string(),
            theme: "system".to_string(),
        }
    }
}

impl Config {
    pub fn load(path: &Path) -> Self {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, path: &Path) {
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(raw) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(path, raw);
        }
    }
}
