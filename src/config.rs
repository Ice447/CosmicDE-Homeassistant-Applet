use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use cosmic::cosmic_config::{
    self, Config, CosmicConfigEntry, cosmic_config_derive::CosmicConfigEntry,
};
use serde::{Deserialize, Serialize};

pub const APP_ID: &str = "io.github.ice.CosmicAppletHomeAssistant";
pub const CONFIG_VERSION: u64 = 1;
pub const MIN_REFRESH_SECS: u64 = 5;
pub const MAX_REFRESH_SECS: u64 = 3600;
pub const DEFAULT_REFRESH_SECS: u64 = 30;
pub const TOKEN_ENV_VAR: &str = "HOMEASSISTANT_TOKEN";

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EntityFilter {
    #[default]
    Favorites,
    All,
    Lights,
    Switches,
    Climate,
    Scenes,
}

impl EntityFilter {
    pub const ALL: [Self; 6] = [
        Self::Favorites,
        Self::All,
        Self::Lights,
        Self::Switches,
        Self::Climate,
        Self::Scenes,
    ];
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SecondaryClickAction {
    None,
    ShortcutEntity,
    #[default]
    TogglePanelButtons,
}

impl SecondaryClickAction {
    pub const ALL: [Self; 3] = [Self::None, Self::ShortcutEntity, Self::TogglePanelButtons];
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, CosmicConfigEntry)]
#[version = 1]
pub struct AppConfig {
    pub base_url: String,
    pub favorites: Vec<String>,
    pub panel_entities: Vec<String>,
    pub panel_buttons_collapsed: bool,
    pub secondary_click_action: SecondaryClickAction,
    pub shortcut_entity: String,
    pub click_row_to_trigger: bool,
    pub custom_main_icon: String,
    pub entity_icons: BTreeMap<String, String>,
    pub active_filter: EntityFilter,
    pub refresh_interval_secs: u64,
    pub accept_invalid_certs: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            base_url: String::new(),
            favorites: Vec::new(),
            panel_entities: Vec::new(),
            panel_buttons_collapsed: false,
            secondary_click_action: SecondaryClickAction::TogglePanelButtons,
            shortcut_entity: String::new(),
            click_row_to_trigger: false,
            custom_main_icon: String::new(),
            entity_icons: BTreeMap::new(),
            active_filter: EntityFilter::All,
            refresh_interval_secs: DEFAULT_REFRESH_SECS,
            accept_invalid_certs: false,
        }
    }
}

impl AppConfig {
    pub fn load() -> (Option<Config>, Self) {
        match Config::new(APP_ID, CONFIG_VERSION) {
            Ok(handler) => {
                let config = match Self::get_entry(&handler) {
                    Ok(cfg) => cfg,
                    Err((errors, cfg)) => {
                        for err in errors {
                            tracing::warn!("Config load issue: {err}");
                        }
                        cfg
                    }
                };
                (Some(handler), config)
            }
            Err(err) => {
                tracing::warn!("Could not open cosmic-config handler: {err}");
                (None, Self::default())
            }
        }
    }

    pub fn save(&self, handler: &Config) -> Result<(), cosmic_config::Error> {
        self.write_entry(handler)
    }

    pub fn clamped_refresh_secs(&self) -> u64 {
        self.refresh_interval_secs
            .clamp(MIN_REFRESH_SECS, MAX_REFRESH_SECS)
    }

    pub fn is_favorite(&self, entity_id: &str) -> bool {
        self.favorites.iter().any(|fav| fav == entity_id)
    }

    /// Toggles `entity_id` in favorites. Returns `true` if it is now a favorite.
    pub fn toggle_favorite(&mut self, entity_id: &str) -> bool {
        if let Some(pos) = self.favorites.iter().position(|fav| fav == entity_id) {
            self.favorites.remove(pos);
            false
        } else {
            self.favorites.push(entity_id.to_owned());
            true
        }
    }

    pub fn is_panel_entity(&self, entity_id: &str) -> bool {
        self.panel_entities.iter().any(|id| id == entity_id)
    }

    /// Toggles `entity_id` as a dynamic panel button. Returns `true` if pinned.
    pub fn entity_icon(&self, entity_id: &str) -> Option<&str> {
        self.entity_icons
            .get(entity_id)
            .map(String::as_str)
            .filter(|name| !name.is_empty())
    }

    pub fn set_entity_icon(&mut self, entity_id: &str, icon_name: &str) {
        let trimmed = icon_name.trim();
        if trimmed.is_empty() {
            self.entity_icons.remove(entity_id);
        } else {
            self.entity_icons
                .insert(entity_id.to_owned(), trimmed.to_owned());
        }
    }

    pub fn set_main_icon(&mut self, icon_name: &str) {
        self.custom_main_icon = icon_name.trim().to_owned();
    }

    pub fn toggle_panel_entity(&mut self, entity_id: &str) -> bool {
        if let Some(pos) = self.panel_entities.iter().position(|id| id == entity_id) {
            self.panel_entities.remove(pos);
            false
        } else {
            self.panel_entities.push(entity_id.to_owned());
            true
        }
    }
}

pub fn token_file_path() -> Option<PathBuf> {
    dirs::config_dir().map(|dir| dir.join("cosmic").join(APP_ID).join("token"))
}

pub fn load_token() -> String {
    if let Ok(env_token) = std::env::var(TOKEN_ENV_VAR) {
        let trimmed = env_token.trim();
        if !trimmed.is_empty() {
            return trimmed.to_owned();
        }
    }

    let Some(path) = token_file_path() else {
        return String::new();
    };

    match fs::read_to_string(&path) {
        Ok(contents) => contents.trim().to_owned(),
        Err(err) if err.kind() == io::ErrorKind::NotFound => String::new(),
        Err(err) => {
            tracing::warn!("Failed to read token file {}: {err}", path.display());
            String::new()
        }
    }
}

pub fn save_token(token: &str) -> io::Result<()> {
    let Some(path) = token_file_path() else {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "Could not determine XDG config directory",
        ));
    };

    save_token_to_path(&path, token)
}

fn save_token_to_path(path: &std::path::Path, token: &str) -> io::Result<()> {
    let trimmed = token.trim();
    if trimmed.is_empty() {
        return match fs::remove_file(path) {
            Ok(()) => Ok(()),
            Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(err) => Err(err),
        };
    }

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
        fs::set_permissions(parent, fs::Permissions::from_mode(0o700))?;
    }

    fs::write(path, trimmed)?;
    fs::set_permissions(path, fs::Permissions::from_mode(0o600))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggle_favorite_adds_and_removes() {
        let mut cfg = AppConfig::default();
        assert!(!cfg.is_favorite("light.desk"));

        assert!(cfg.toggle_favorite("light.desk"));
        assert!(cfg.is_favorite("light.desk"));

        assert!(!cfg.toggle_favorite("light.desk"));
        assert!(!cfg.is_favorite("light.desk"));
    }

    #[test]
    fn toggle_panel_entity_adds_and_removes() {
        let mut cfg = AppConfig::default();
        assert_eq!(
            cfg.secondary_click_action,
            SecondaryClickAction::TogglePanelButtons
        );
        assert!(!cfg.is_panel_entity("scene.movie"));

        assert!(cfg.toggle_panel_entity("scene.movie"));
        assert!(cfg.is_panel_entity("scene.movie"));

        assert!(!cfg.toggle_panel_entity("scene.movie"));
        assert!(!cfg.is_panel_entity("scene.movie"));
    }

    #[test]
    fn custom_icons_set_and_reset() {
        let mut cfg = AppConfig::default();
        assert_eq!(cfg.entity_icon("light.desk"), None);
        cfg.set_entity_icon("light.desk", "  night-light-symbolic  ");
        assert_eq!(cfg.entity_icon("light.desk"), Some("night-light-symbolic"));
        cfg.set_entity_icon("light.desk", "   ");
        assert_eq!(cfg.entity_icon("light.desk"), None);

        cfg.set_main_icon("  user-home-symbolic ");
        assert_eq!(cfg.custom_main_icon, "user-home-symbolic");
        cfg.set_main_icon("");
        assert!(cfg.custom_main_icon.is_empty());
    }

    #[test]
    fn clamped_refresh_enforces_bounds() {
        let mut cfg = AppConfig {
            refresh_interval_secs: 1,
            ..Default::default()
        };
        assert_eq!(cfg.clamped_refresh_secs(), MIN_REFRESH_SECS);

        cfg.refresh_interval_secs = 9999;
        assert_eq!(cfg.clamped_refresh_secs(), MAX_REFRESH_SECS);

        cfg.refresh_interval_secs = 45;
        assert_eq!(cfg.clamped_refresh_secs(), 45);
    }
}
