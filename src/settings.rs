use serde::{Deserialize, Serialize};
use std::{collections::HashMap, env, fs, io, path::PathBuf};

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub step: u32,
    pub hotkey_up: String,
    pub hotkey_down: String,
    pub link_all: bool,
    pub scroll_enabled: bool,
    pub show_osd: bool,
    pub names: HashMap<String, String>,
    pub hidden: Vec<String>,
    pub autostart: bool,
    pub theme: String,
    pub language: String,
    pub show_power_controls: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            step: 5,
            hotkey_up: "Ctrl+Alt+Up".into(),
            hotkey_down: "Ctrl+Alt+Down".into(),
            link_all: false,
            scroll_enabled: true,
            show_osd: true,
            names: HashMap::new(),
            hidden: Vec::new(),
            autostart: false,
            theme: "system".into(),
            language: "tr".into(),
            show_power_controls: true,
        }
    }
}

/// A settings file is a few KB; refuse absurd sizes instead of exhausting memory.
const MAX_SETTINGS_BYTES: u64 = 1024 * 1024;

fn read_bounded(path: &std::path::Path) -> io::Result<Vec<u8>> {
    if fs::metadata(path)?.len() > MAX_SETTINGS_BYTES {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "settings.json too large"));
    }
    fs::read(path)
}

impl Settings {
    pub fn load() -> Self {
        let mut settings: Self = settings_dir()
            .and_then(|dir| read_bounded(&dir.join("settings.json")))
            .and_then(|contents| serde_json::from_slice(&contents).map_err(io::Error::from))
            .unwrap_or_default();
        settings.normalize();
        settings
    }

    pub fn normalize(&mut self) {
        if !matches!(
            self.theme.as_str(),
            "system" | "light" | "dark" | "sakura" | "forest" | "sunset" | "ocean"
        ) {
            self.theme = "system".into();
        }
        if !matches!(self.language.as_str(), "tr" | "en") {
            self.language = "tr".into();
        }
    }

    pub fn save(&self) -> io::Result<()> {
        let dir = settings_dir()?;
        fs::create_dir_all(&dir)?;
        let temp = dir.join("settings.json.tmp");
        fs::write(&temp, serde_json::to_vec_pretty(self)?)?;
        fs::rename(temp, dir.join("settings.json"))
    }
}

fn settings_dir() -> io::Result<PathBuf> {
    env::var_os("APPDATA")
        .map(|path| PathBuf::from(path).join("BrightnessTray"))
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "APPDATA is unavailable"))
}
