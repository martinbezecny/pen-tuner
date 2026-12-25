//! Remembers the last selection, because the app cannot read it from the pen.

use pen_tuner_core::Settings;
use serde::{Deserialize, Serialize};
use std::{fs, io, path::PathBuf};

#[derive(Clone)]
pub struct Folders {
    pub config: PathBuf,
    pub cache: PathBuf,
}

impl Folders {
    pub fn of_user() -> Self {
        let app = |folder: Option<PathBuf>| folder.unwrap_or_default().join("pen-tuner");
        Self {
            config: app(dirs::config_dir()),
            cache: app(dirs::cache_dir()),
        }
    }
}

const FILE: &str = "settings.toml";

#[derive(Serialize, Deserialize)]
pub struct Saved {
    pub czech: bool,
    pub pen: String,
    pub settings: Settings,
}

impl Saved {
    pub fn load(folders: &Folders) -> Self {
        fs::read_to_string(folders.config.join(FILE))
            .ok()
            .and_then(|text| toml::from_str(&text).ok())
            .unwrap_or_else(|| Self {
                czech: sys_locale::get_locale().is_some_and(|l| l.starts_with("cs")),
                pen: "pen-2.0".into(),
                settings: Settings::default(),
            })
    }

    pub fn store(&self, folders: &Folders) -> io::Result<()> {
        fs::create_dir_all(&folders.config)?;
        let text = toml::to_string(self).map_err(io::Error::other)?;
        fs::write(folders.config.join(FILE), text)
    }
}
