pub mod clipboard;

use anyhow::{Context, Result};
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub dark_mode: bool,
    pub favorites: HashSet<String>,
    pub last_updated: Option<String>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            dark_mode: true,
            favorites: HashSet::new(),
            last_updated: None,
        }
    }
}

impl AppConfig {
    /// Returns the OS-appropriate config directory (works on Linux, macOS, Windows, Termux).
    pub fn config_dir() -> Result<PathBuf> {
        if let Some(proj) = ProjectDirs::from("com", "geeks-osint", "geeks-osint") {
            let dir = proj.config_dir().to_path_buf();
            fs::create_dir_all(&dir).ok();
            return Ok(dir);
        }
        let fallback = dirs::home_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join(".config")
            .join("geeks-osint");
        fs::create_dir_all(&fallback).ok();
        Ok(fallback)
    }

    pub fn config_file() -> Result<PathBuf> {
        Ok(Self::config_dir()?.join("config.json"))
    }

    pub fn local_arf_file() -> Result<PathBuf> {
        Ok(Self::config_dir()?.join("arf.json"))
    }

    pub fn load() -> Self {
        let Ok(path) = Self::config_file() else {
            return Self::default();
        };
        if !path.exists() {
            return Self::default();
        }
        fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::config_file()?;
        let data = serde_json::to_string_pretty(self)?;
        fs::write(&path, data)
            .with_context(|| format!("فشل حفظ الإعدادات في / Failed to save config: {:?}", path))?;
        Ok(())
    }

    pub fn toggle_favorite(&mut self, id: &str) -> bool {
        if self.favorites.contains(id) {
            self.favorites.remove(id);
            false
        } else {
            self.favorites.insert(id.to_string());
            true
        }
    }

    pub fn is_favorite(&self, id: &str) -> bool {
        self.favorites.contains(id)
    }
}
