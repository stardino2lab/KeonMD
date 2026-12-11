use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub theme: String,       // "auto" | "light" | "dark"
    pub body_font: String,   // "pretendard" | "malgun" | "system"
    pub code_font: String,   // "d2coding" | "cascadia" | "consolas"
    pub font_size: f64,      // 12.0 ~ 24.0
    pub max_width: String,   // "720px" | "840px" | "1080px" | "100%"
    pub line_height: String, // "1.55" | "1.78" | "2.0"
    pub show_toc: bool,
    pub auto_reload: bool,
    pub recent_files: Vec<String>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            theme: "auto".to_string(),
            body_font: "pretendard".to_string(),
            code_font: "d2coding".to_string(),
            font_size: 15.5,
            max_width: "840px".to_string(),
            line_height: "1.78".to_string(),
            show_toc: true,
            auto_reload: true,
            recent_files: Vec::new(),
        }
    }
}

impl AppConfig {
    pub fn config_path() -> PathBuf {
        if let Ok(appdata) = std::env::var("APPDATA") {
            let dir = PathBuf::from(appdata).join("KeonMD");
            let _ = fs::create_dir_all(&dir);
            return dir.join("config.json");
        }
        std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.join("config.json")))
            .unwrap_or_else(|| PathBuf::from("config.json"))
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str::<AppConfig>(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let path = Self::config_path();
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, json);
        }
    }

    pub fn push_recent(&mut self, file: &Path) {
        let s = file.to_string_lossy().to_string();
        self.recent_files.retain(|x| !x.eq_ignore_ascii_case(&s));
        self.recent_files.insert(0, s);
        self.recent_files.truncate(8);
    }
}
