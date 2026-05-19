use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Config {
    pub progress_file: String,
    pub words_per_game: usize,
    pub single_letter_probability: f64,
    pub morse_display_mode: String,
    pub morse_volume: f64,
    pub braille_grade: u8,
    pub semaphore_compact: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            progress_file: default_progress_path().to_string_lossy().into_owned(),
            words_per_game: 15,
            single_letter_probability: 0.3,
            morse_display_mode: "both".into(),
            morse_volume: 1.0,
            braille_grade: 1,
            semaphore_compact: false,
        }
    }
}

impl Config {
    fn normalized(mut self) -> Self {
        if !matches!(
            self.morse_display_mode.as_str(),
            "both" | "visual" | "audio"
        ) {
            self.morse_display_mode = "both".into();
        }
        self.morse_volume = self.morse_volume.clamp(0.0, 1.0);
        if self.braille_grade != 2 {
            self.braille_grade = 1;
        }
        self
    }
}

pub fn default_config_dir() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| dirs::home_dir().map(|home| home.join(".config")))
        .unwrap_or_else(|| PathBuf::from("."))
        .join("borse")
}

pub fn default_config_path() -> PathBuf {
    default_config_dir().join("config.toml")
}

pub fn default_data_dir() -> PathBuf {
    std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| dirs::home_dir().map(|home| home.join(".local").join("share")))
        .unwrap_or_else(|| PathBuf::from("."))
        .join("borse")
}

pub fn default_progress_path() -> PathBuf {
    default_data_dir().join("progress.json")
}

pub fn load_config() -> Config {
    load_config_from(default_config_path())
}

pub fn load_config_from(path: impl Into<PathBuf>) -> Config {
    let path = path.into();
    let Ok(text) = fs::read_to_string(path) else {
        return Config::default();
    };
    toml::from_str::<Config>(&text)
        .map(Config::normalized)
        .unwrap_or_default()
}

pub fn save_config(config: &Config) -> anyhow::Result<()> {
    let path = default_config_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, toml::to_string_pretty(config)?)?;
    Ok(())
}
