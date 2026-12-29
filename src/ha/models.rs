use serde::Deserialize;
use serde_json::{Map, Value, json};

use crate::config::EntityFilter;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntityDomain {
    Light,
    Switch,
    InputBoolean,
    Fan,
    Climate,
    Cover,
    Lock,
    Scene,
    Script,
    Automation,
    Button,
    MediaPlayer,
    Sensor,
    BinarySensor,
    Other(String),
}

impl EntityDomain {
    pub fn from_entity_id(entity_id: &str) -> Self {
        let domain = entity_id.split('.').next().unwrap_or("");
        match domain {
            "light" => Self::Light,
            "switch" => Self::Switch,
            "input_boolean" => Self::InputBoolean,
            "fan" => Self::Fan,
            "climate" => Self::Climate,
            "cover" => Self::Cover,
            "lock" => Self::Lock,
            "scene" => Self::Scene,
            "script" => Self::Script,
            "automation" => Self::Automation,
            "button" => Self::Button,
            "media_player" => Self::MediaPlayer,
            "sensor" => Self::Sensor,
            "binary_sensor" => Self::BinarySensor,
            other => Self::Other(other.to_owned()),
        }
    }

    pub fn is_controllable(&self) -> bool {
        matches!(
            self,
            Self::Light
                | Self::Switch
                | Self::InputBoolean
                | Self::Fan
                | Self::Climate
                | Self::Cover
                | Self::Lock
                | Self::Scene
                | Self::Script
                | Self::Automation
                | Self::Button
                | Self::MediaPlayer
        )
    }

    pub fn matches_filter(&self, filter: EntityFilter) -> bool {
        match filter {
            EntityFilter::Favorites => true,
            EntityFilter::All => !matches!(self, Self::Other(_)),
            EntityFilter::Lights => matches!(self, Self::Light),
            EntityFilter::Switches => {
                matches!(
                    self,
                    Self::Switch | Self::InputBoolean | Self::Fan | Self::Automation
                )
            }
            EntityFilter::Climate => matches!(self, Self::Climate),
            EntityFilter::Scenes => matches!(self, Self::Scene | Self::Script | Self::Button),
        }
    }

    pub fn icon_name(&self, state: &str) -> &'static str {
        match self {
            Self::Light => {
                if state == "on" {
                    "display-brightness-high-symbolic"
                } else {
                    "display-brightness-off-symbolic"
                }
            }
            Self::Switch | Self::InputBoolean => "system-shutdown-symbolic",
            Self::Fan => "weather-windy-symbolic",
            Self::Climate => "weather-clear-symbolic",
            Self::Cover => {
                if matches!(state, "open" | "opening") {
                    "go-up-symbolic"
                } else {
                    "go-down-symbolic"
                }
            }
            Self::Lock => {
                if state == "unlocked" {
                    "changes-allow-symbolic"
                } else {
                    "changes-prevent-symbolic"
                }
            }
            Self::Scene => "applications-graphics-symbolic",
            Self::Script => "system-run-symbolic",
            Self::Automation => "preferences-system-time-symbolic",
            Self::Button => "media-record-symbolic",
            Self::MediaPlayer => {
                if state == "playing" {
                    "media-playback-pause-symbolic"
                } else {
                    "media-playback-start-symbolic"
                }
            }
            Self::Sensor | Self::BinarySensor => "utilities-system-monitor-symbolic",
            Self::Other(_) => "emblem-system-symbolic",
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct EntityState {
    pub entity_id: String,
    pub state: String,
    #[serde(default)]
    pub attributes: Map<String, Value>,
    #[serde(default)]
    #[allow(dead_code)]
    pub last_changed: Option<String>,
    #[serde(default)]
    #[allow(dead_code)]
    pub last_updated: Option<String>,
}

impl EntityState {
    pub fn domain(&self) -> EntityDomain {
        EntityDomain::from_entity_id(&self.entity_id)
    }

    pub fn friendly_name(&self) -> &str {
        self.attributes
            .get("friendly_name")
            .and_then(Value::as_str)
            .filter(|name| !name.is_empty())
            .unwrap_or(&self.entity_id)
    }

    pub fn is_on(&self) -> bool {
        matches!(
            self.state.as_str(),
            "on" | "open"
                | "opening"
                | "unlocked"
                | "playing"
                | "heat"
                | "cool"
                | "heat_cool"
                | "auto"
                | "dry"
                | "fan_only"
        )
    }

    pub fn is_unavailable(&self) -> bool {
        matches!(self.state.as_str(), "unavailable" | "unknown")
    }

    pub fn brightness_pct(&self) -> Option<u8> {
        let raw = self.attributes.get("brightness")?.as_f64()?;
        let pct = (raw / 255.0 * 100.0).round().clamp(0.0, 100.0) as u8;
        Some(pct)
    }

    pub fn supports_brightness(&self) -> bool {
        if self.attributes.contains_key("brightness") {
            return true;
        }
        let Some(modes) = self
            .attributes
            .get("supported_color_modes")
            .and_then(Value::as_array)
        else {
            return false;
        };
        modes.iter().filter_map(Value::as_str).any(|mode| {
            matches!(
                mode,
                "brightness" | "color_temp" | "hs" | "rgb" | "rgbw" | "rgbww" | "xy" | "white"
            )
        })
    }

    pub fn current_temperature(&self) -> Option<f64> {
        self.attributes
            .get("current_temperature")
            .and_then(Value::as_f64)
    }

    pub fn target_temperature(&self) -> Option<f64> {
        self.attributes.get("temperature").and_then(Value::as_f64)
    }

    pub fn temperature_unit(&self) -> &str {
        self.attributes
            .get("temperature_unit")
            .and_then(Value::as_str)
            .unwrap_or("°C")
    }

    pub fn cover_position(&self) -> Option<u8> {
        let pos = self.attributes.get("current_position")?.as_f64()?;
        Some(pos.round().clamp(0.0, 100.0) as u8)
    }

    pub fn media_title(&self) -> Option<&str> {
        self.attributes
            .get("media_title")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
    }

    pub fn unit_of_measurement(&self) -> Option<&str> {
        self.attributes
            .get("unit_of_measurement")
            .and_then(Value::as_str)
    }

    pub fn display_state(&self) -> String {
        if self.is_unavailable() {
            return self.state.clone();
        }

        match self.domain() {
            EntityDomain::Light => {
                if self.is_on()
                    && let Some(pct) = self.brightness_pct()
                {
                    return format!("{pct}%");
                }
                self.state.clone()
            }
            EntityDomain::Climate => {
                let unit = self.temperature_unit();
                match (self.current_temperature(), self.target_temperature()) {
                    (Some(cur), Some(target)) => format!("{cur:.1} {unit} → {target:.1} {unit}"),
                    (Some(cur), None) => format!("{cur:.1} {unit}"),
                    (None, Some(target)) => format!("→ {target:.1} {unit}"),
                    (None, None) => self.state.clone(),
                }
            }
            EntityDomain::Cover => {
                if let Some(pos) = self.cover_position() {
                    format!("{} ({pos}%)", self.state)
                } else {
                    self.state.clone()
                }
            }
            EntityDomain::MediaPlayer => {
                if let Some(title) = self.media_title() {
                    format!("{} — {title}", self.state)
                } else {
                    self.state.clone()
                }
            }
            EntityDomain::Sensor => {
                if let Some(unit) = self.unit_of_measurement() {
                    format!("{} {unit}", self.state)
                } else {
                    self.state.clone()
                }
            }
            _ => self.state.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum EntityAction {
    SetPower {
        entity_id: String,
        turn_on: bool,
    },
    SetLightBrightness {
        entity_id: String,
        brightness_pct: u8,
    },
    Trigger(String),
    CoverOpen(String),
    CoverStop(String),
    CoverClose(String),
    LockToggle {
        entity_id: String,
        currently_locked: bool,
    },
    ClimateStepTemp {
        entity_id: String,
        target_temp: f64,
    },
    MediaPlayPause(String),
}

impl EntityAction {
    pub fn entity_id(&self) -> &str {
        match self {
            Self::SetPower { entity_id: id, .. }
            | Self::SetLightBrightness { entity_id: id, .. }
            | Self::Trigger(id)
            | Self::CoverOpen(id)
            | Self::CoverStop(id)
            | Self::CoverClose(id)
            | Self::LockToggle { entity_id: id, .. }
            | Self::ClimateStepTemp { entity_id: id, .. }
            | Self::MediaPlayPause(id) => id,
        }
    }

    /// Expected resulting HA state string for optimistic UI updates.
    pub fn expected_state(&self) -> Option<&'static str> {
        match self {
            Self::SetPower { turn_on: true, .. } | Self::SetLightBrightness { .. } => Some("on"),
            Self::SetPower { turn_on: false, .. } => Some("off"),
            Self::LockToggle {
                currently_locked: true,
                ..
            } => Some("unlocked"),
            Self::LockToggle {
                currently_locked: false,
                ..
            } => Some("locked"),
            Self::Trigger(_)
            | Self::CoverOpen(_)
            | Self::CoverStop(_)
            | Self::CoverClose(_)
            | Self::ClimateStepTemp { .. }
            | Self::MediaPlayPause(_) => None,
        }
    }
}

/// Returns the default one-click action for an entity (used for dynamic panel buttons,
/// main icon shortcuts, and optional row left-click triggering).
pub fn quick_action_for_entity(entity: &EntityState) -> Option<EntityAction> {
    let entity_id = entity.entity_id.clone();
    match entity.domain() {
        EntityDomain::Light
        | EntityDomain::Switch
        | EntityDomain::InputBoolean
        | EntityDomain::Fan
        | EntityDomain::Automation => Some(EntityAction::SetPower {
            entity_id,
            turn_on: !entity.is_on(),
        }),
        EntityDomain::Climate => Some(EntityAction::SetPower {
            entity_id,
            turn_on: entity.state == "off",
        }),
        EntityDomain::Scene | EntityDomain::Script | EntityDomain::Button => {
            Some(EntityAction::Trigger(entity_id))
        }
        EntityDomain::Cover => Some(if entity.is_on() {
            EntityAction::CoverClose(entity_id)
        } else {
            EntityAction::CoverOpen(entity_id)
        }),
        EntityDomain::Lock => Some(EntityAction::LockToggle {
            entity_id,
            currently_locked: entity.state == "locked",
        }),
        EntityDomain::MediaPlayer => Some(EntityAction::MediaPlayPause(entity_id)),
        EntityDomain::Sensor | EntityDomain::BinarySensor | EntityDomain::Other(_) => None,
    }
}

/// Maps an [`EntityAction`] to `(domain, service, json_payload)` for Home Assistant's REST API.
pub fn build_service_call(action: &EntityAction) -> (&'static str, &'static str, Value) {
    match action {
        EntityAction::SetPower { entity_id, turn_on } => {
            let domain = match EntityDomain::from_entity_id(entity_id) {
                EntityDomain::Light => "light",
                EntityDomain::Switch => "switch",
                EntityDomain::InputBoolean => "input_boolean",
                EntityDomain::Fan => "fan",
                EntityDomain::Automation => "automation",
                EntityDomain::Climate => "climate",
                _ => "homeassistant",
            };
            let service = if *turn_on { "turn_on" } else { "turn_off" };
            (domain, service, json!({ "entity_id": entity_id }))
        }
        EntityAction::SetLightBrightness {
            entity_id,
            brightness_pct,
        } => {
            let clamped = (*brightness_pct).clamp(1, 100);
            let brightness = (f32::from(clamped) / 100.0 * 255.0).round() as u8;
            (
                "light",
                "turn_on",
                json!({
                    "entity_id": entity_id,
                    "brightness": brightness,
                }),
            )
        }
        EntityAction::Trigger(entity_id) => match EntityDomain::from_entity_id(entity_id) {
            EntityDomain::Scene => ("scene", "turn_on", json!({ "entity_id": entity_id })),
            EntityDomain::Script => ("script", "turn_on", json!({ "entity_id": entity_id })),
            EntityDomain::Button => ("button", "press", json!({ "entity_id": entity_id })),
            _ => (
                "homeassistant",
                "turn_on",
                json!({ "entity_id": entity_id }),
            ),
        },
        EntityAction::CoverOpen(entity_id) => {
            ("cover", "open_cover", json!({ "entity_id": entity_id }))
        }
        EntityAction::CoverStop(entity_id) => {
            ("cover", "stop_cover", json!({ "entity_id": entity_id }))
        }
        EntityAction::CoverClose(entity_id) => {
            ("cover", "close_cover", json!({ "entity_id": entity_id }))
        }
        EntityAction::LockToggle {
            entity_id,
            currently_locked,
        } => {
            let service = if *currently_locked { "unlock" } else { "lock" };
            ("lock", service, json!({ "entity_id": entity_id }))
        }
        EntityAction::ClimateStepTemp {
            entity_id,
            target_temp,
        } => (
            "climate",
            "set_temperature",
            json!({
                "entity_id": entity_id,
                "temperature": (*target_temp * 10.0).round() / 10.0,
            }),
        ),
        EntityAction::MediaPlayPause(entity_id) => (
            "media_player",
            "media_play_pause",
            json!({ "entity_id": entity_id }),
        ),
    }
}

pub fn filter_and_sort_entities<'a>(
    entities: &'a [EntityState],
    favorites: &[String],
    filter: EntityFilter,
    query: &str,
) -> Vec<&'a EntityState> {
    let query_lower = query.trim().to_lowercase();

    let mut result: Vec<&EntityState> = entities
        .iter()
        .filter(|entity| {
            let is_fav = favorites.iter().any(|fav| fav == &entity.entity_id);
            let matches_tab = if filter == EntityFilter::Favorites {
                is_fav
            } else {
                entity.domain().matches_filter(filter)
            };
            if !matches_tab {
                return false;
            }
            if query_lower.is_empty() {
                return true;
            }
            entity.friendly_name().to_lowercase().contains(&query_lower)
                || entity.entity_id.to_lowercase().contains(&query_lower)
        })
        .collect();

    result.sort_by(|a, b| {
        let a_fav = favorites.iter().any(|fav| fav == &a.entity_id);
        let b_fav = favorites.iter().any(|fav| fav == &b.entity_id);
        let a_ctrl = a.domain().is_controllable();
        let b_ctrl = b.domain().is_controllable();

        b_fav
            .cmp(&a_fav)
            .then_with(|| b_ctrl.cmp(&a_ctrl))
            .then_with(|| {
                a.friendly_name()
                    .to_lowercase()
                    .cmp(&b.friendly_name().to_lowercase())
            })
            .then_with(|| a.entity_id.cmp(&b.entity_id))
    });

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_entity(entity_id: &str, state: &str, attrs: Value) -> EntityState {
        EntityState {
            entity_id: entity_id.to_owned(),
            state: state.to_owned(),
            attributes: attrs.as_object().cloned().unwrap_or_default(),
            last_changed: None,
            last_updated: None,
        }
    }

    #[test]
    fn domain_parsing_and_filters() {
        assert_eq!(
            EntityDomain::from_entity_id("light.kitchen"),
            EntityDomain::Light
        );
        assert_eq!(
            EntityDomain::from_entity_id("input_boolean.guest"),
            EntityDomain::InputBoolean
        );
        assert_eq!(
            EntityDomain::from_entity_id("climate.living"),
            EntityDomain::Climate
        );
        assert_eq!(
            EntityDomain::from_entity_id("custom.thing"),
            EntityDomain::Other("custom".to_owned())
        );

        assert!(EntityDomain::Light.matches_filter(EntityFilter::Lights));
        assert!(!EntityDomain::Switch.matches_filter(EntityFilter::Lights));
        assert!(EntityDomain::InputBoolean.matches_filter(EntityFilter::Switches));
        assert!(EntityDomain::Automation.matches_filter(EntityFilter::Switches));
        assert!(EntityDomain::Scene.matches_filter(EntityFilter::Scenes));
        assert!(EntityDomain::Script.matches_filter(EntityFilter::Scenes));
        assert!(EntityDomain::Button.matches_filter(EntityFilter::Scenes));
        assert!(!EntityDomain::Other("zone".to_owned()).matches_filter(EntityFilter::All));
    }

    #[test]
    fn entity_state_helpers() {
        let light = sample_entity(
            "light.desk",
            "on",
            json!({
                "friendly_name": "Desk Lamp",
                "brightness": 128,
                "supported_color_modes": ["brightness"]
            }),
        );
        assert!(light.is_on());
        assert_eq!(light.friendly_name(), "Desk Lamp");
        assert!(light.supports_brightness());
        assert_eq!(light.brightness_pct(), Some(50));
        assert_eq!(light.display_state(), "50%");

        let climate = sample_entity(
            "climate.living",
            "heat",
            json!({
                "current_temperature": 21.5,
                "temperature": 22.0,
                "temperature_unit": "°C"
            }),
        );
        assert_eq!(climate.display_state(), "21.5 °C → 22.0 °C");

        let cover = sample_entity("cover.blinds", "open", json!({ "current_position": 75 }));
        assert_eq!(cover.display_state(), "open (75%)");

        let sensor = sample_entity(
            "sensor.power",
            "23.4",
            json!({ "unit_of_measurement": "W" }),
        );
        assert_eq!(sensor.display_state(), "23.4 W");

        let unavailable = sample_entity("switch.old", "unavailable", json!({}));
        assert!(unavailable.is_unavailable());
        assert!(!unavailable.is_on());
    }

    #[test]
    fn build_service_calls_match_home_assistant_api() {
        assert_eq!(
            build_service_call(&EntityAction::SetPower {
                entity_id: "light.desk".to_owned(),
                turn_on: true,
            }),
            ("light", "turn_on", json!({ "entity_id": "light.desk" }))
        );
        assert_eq!(
            build_service_call(&EntityAction::SetPower {
                entity_id: "switch.fan".to_owned(),
                turn_on: false,
            }),
            ("switch", "turn_off", json!({ "entity_id": "switch.fan" }))
        );
        assert_eq!(
            build_service_call(&EntityAction::SetPower {
                entity_id: "climate.living".to_owned(),
                turn_on: true,
            }),
            (
                "climate",
                "turn_on",
                json!({ "entity_id": "climate.living" })
            )
        );
        assert_eq!(
            build_service_call(&EntityAction::SetLightBrightness {
                entity_id: "light.desk".to_owned(),
                brightness_pct: 100,
            }),
            (
                "light",
                "turn_on",
                json!({ "entity_id": "light.desk", "brightness": 255 })
            )
        );
        assert_eq!(
            build_service_call(&EntityAction::Trigger("scene.movie".to_owned())),
            ("scene", "turn_on", json!({ "entity_id": "scene.movie" }))
        );
        assert_eq!(
            build_service_call(&EntityAction::Trigger("button.reboot".to_owned())),
            ("button", "press", json!({ "entity_id": "button.reboot" }))
        );
        assert_eq!(
            build_service_call(&EntityAction::CoverOpen("cover.living".to_owned())),
            (
                "cover",
                "open_cover",
                json!({ "entity_id": "cover.living" })
            )
        );
        assert_eq!(
            build_service_call(&EntityAction::CoverStop("cover.living".to_owned())),
            (
                "cover",
                "stop_cover",
                json!({ "entity_id": "cover.living" })
            )
        );
        assert_eq!(
            build_service_call(&EntityAction::CoverClose("cover.living".to_owned())),
            (
                "cover",
                "close_cover",
                json!({ "entity_id": "cover.living" })
            )
        );
        assert_eq!(
            build_service_call(&EntityAction::LockToggle {
                entity_id: "lock.front".to_owned(),
                currently_locked: true,
            }),
            ("lock", "unlock", json!({ "entity_id": "lock.front" }))
        );
        assert_eq!(
            build_service_call(&EntityAction::ClimateStepTemp {
                entity_id: "climate.living".to_owned(),
                target_temp: 22.5,
            }),
            (
                "climate",
                "set_temperature",
                json!({ "entity_id": "climate.living", "temperature": 22.5 })
            )
        );
        assert_eq!(
            build_service_call(&EntityAction::MediaPlayPause("media_player.tv".to_owned())),
            (
                "media_player",
                "media_play_pause",
                json!({ "entity_id": "media_player.tv" })
            )
        );
    }

    #[test]
    fn quick_action_maps_domains_cleanly() {
        let light_on = sample_entity("light.desk", "on", json!({}));
        assert_eq!(
            quick_action_for_entity(&light_on),
            Some(EntityAction::SetPower {
                entity_id: "light.desk".to_owned(),
                turn_on: false,
            })
        );
        assert_eq!(
            quick_action_for_entity(&sample_entity("light.desk", "off", json!({}))),
            Some(EntityAction::SetPower {
                entity_id: "light.desk".to_owned(),
                turn_on: true,
            })
        );
        assert_eq!(
            quick_action_for_entity(&sample_entity("scene.evening", "scening", json!({}))),
            Some(EntityAction::Trigger("scene.evening".to_owned()))
        );
        assert_eq!(
            quick_action_for_entity(&sample_entity("cover.blind", "open", json!({}))),
            Some(EntityAction::CoverClose("cover.blind".to_owned()))
        );
        assert_eq!(
            quick_action_for_entity(&sample_entity("lock.door", "locked", json!({}))),
            Some(EntityAction::LockToggle {
                entity_id: "lock.door".to_owned(),
                currently_locked: true,
            })
        );
        assert_eq!(
            quick_action_for_entity(&sample_entity("sensor.temp", "21.0", json!({}))),
            None
        );
    }

    #[test]
    fn filter_and_sort_orders_favorites_then_controllable() {
        let entities = vec![
            sample_entity(
                "sensor.zeta",
                "1",
                json!({ "friendly_name": "Alpha Sensor" }),
            ),
            sample_entity("light.beta", "on", json!({ "friendly_name": "Beta Light" })),
            sample_entity(
                "switch.gamma",
                "off",
                json!({ "friendly_name": "Gamma Switch" }),
            ),
            sample_entity("zone.home", "zoning", json!({ "friendly_name": "Home" })),
        ];
        let favorites = vec!["switch.gamma".to_owned()];

        let all = filter_and_sort_entities(&entities, &favorites, EntityFilter::All, "");
        let ids: Vec<&str> = all.iter().map(|e| e.entity_id.as_str()).collect();
        assert_eq!(ids, vec!["switch.gamma", "light.beta", "sensor.zeta"]);

        let favs = filter_and_sort_entities(&entities, &favorites, EntityFilter::Favorites, "");
        assert_eq!(favs.len(), 1);
        assert_eq!(favs[0].entity_id, "switch.gamma");

        let searched = filter_and_sort_entities(&entities, &favorites, EntityFilter::All, "BETA");
        assert_eq!(searched.len(), 1);
        assert_eq!(searched[0].entity_id, "light.beta");
    }
}
