use std::collections::{HashMap, HashSet};
use std::time::Duration;

use cosmic::Element;
use cosmic::app::{Core, Task};
use cosmic::cosmic_config::Config;
use cosmic::iced::window::Id;
use cosmic::iced::{Rectangle, Subscription, time};
use cosmic::surface::action::{app_popup, destroy_popup};
use cosmic::widget::icon;

use crate::config::{self, AppConfig, EntityFilter, MAX_REFRESH_SECS, MIN_REFRESH_SECS};
use crate::fl;
use crate::ha::{EntityAction, EntityState, HaClient, normalize_base_url};
use crate::ui;

const SYMBOLIC_ICON: &[u8] =
    include_bytes!("../resources/icons/io.github.ice.CosmicAppletHomeAssistant-symbolic.svg");

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConnectionStatus {
    Unconfigured,
    Connecting,
    Connected,
    Error(String),
}

pub struct HomeAssistantApplet {
    pub core: Core,
    pub popup: Option<Id>,
    pub config_handler: Option<Config>,
    pub config: AppConfig,
    pub token: String,
    pub entities: Vec<EntityState>,
    pub status: ConnectionStatus,
    pub is_loading: bool,
    pub pending_entities: HashSet<String>,
    pub brightness_drafts: HashMap<String, u8>,
    pub search_query: String,
    pub show_settings: bool,
    pub draft_url: String,
    pub draft_token: String,
    pub draft_token_hidden: bool,
    pub draft_refresh_secs: String,
    pub draft_accept_invalid_certs: bool,
    pub settings_feedback: Option<Result<String, String>>,
    pub is_testing: bool,
}

#[derive(Clone, Debug)]
pub enum Message {
    PopupClosed(Id),
    Surface(cosmic::surface::Action<Message>),
    ConfigChanged(AppConfig),
    RefreshStates,
    StatesLoaded(Result<Vec<EntityState>, String>),
    TriggerAction(EntityAction),
    BrightnessSlide {
        entity_id: String,
        pct: u8,
    },
    BrightnessCommit(String),
    ActionCompleted {
        entity_id: String,
        result: Result<Vec<EntityState>, String>,
    },
    ToggleFavorite(String),
    SetFilter(EntityFilter),
    SearchChanged(String),
    ToggleSettings,
    DraftUrlChanged(String),
    DraftTokenChanged(String),
    ToggleTokenVisibility,
    DraftRefreshChanged(String),
    DraftAcceptInvalidCerts(bool),
    SaveAndTestSettings,
    SettingsTestCompleted(Result<Vec<EntityState>, String>),
}

impl HomeAssistantApplet {
    pub fn is_configured(&self) -> bool {
        !self.config.base_url.trim().is_empty() && !self.token.trim().is_empty()
    }

    pub fn view_popup(&self) -> Element<'_, Message> {
        ui::popup::view_popup(self)
    }

    fn sync_drafts_from_config(&mut self) {
        self.draft_url = self.config.base_url.clone();
        self.draft_token = self.token.clone();
        self.draft_refresh_secs = self.config.clamped_refresh_secs().to_string();
        self.draft_accept_invalid_certs = self.config.accept_invalid_certs;
        self.draft_token_hidden = true;
        self.settings_feedback = None;
    }

    fn save_config(&self) {
        if let Some(handler) = &self.config_handler
            && let Err(err) = self.config.save(handler)
        {
            tracing::warn!("Failed to persist config: {err}");
        }
    }

    fn build_client(&self) -> Result<HaClient, String> {
        HaClient::new(
            &self.config.base_url,
            &self.token,
            self.config.accept_invalid_certs,
        )
        .map_err(|err| err.to_string())
    }

    fn fetch_states_task(&mut self) -> Task<Message> {
        if !self.is_configured() {
            self.status = ConnectionStatus::Unconfigured;
            self.is_loading = false;
            return Task::none();
        }
        if self.is_loading {
            return Task::none();
        }

        let client = match self.build_client() {
            Ok(client) => client,
            Err(err) => {
                self.status = ConnectionStatus::Error(err);
                return Task::none();
            }
        };

        self.is_loading = true;
        if !matches!(self.status, ConnectionStatus::Connected) {
            self.status = ConnectionStatus::Connecting;
        }

        cosmic::task::future(async move {
            let result = client.fetch_states().await.map_err(|err| err.to_string());
            cosmic::Action::App(Message::StatesLoaded(result))
        })
    }

    fn call_action_task(&mut self, action: EntityAction) -> Task<Message> {
        let client = match self.build_client() {
            Ok(client) => client,
            Err(err) => {
                self.status = ConnectionStatus::Error(err);
                return Task::none();
            }
        };

        let entity_id = action.entity_id().to_owned();
        self.pending_entities.insert(entity_id.clone());

        cosmic::task::future(async move {
            let result = client
                .call_service(&action)
                .await
                .map_err(|err| err.to_string());
            cosmic::Action::App(Message::ActionCompleted { entity_id, result })
        })
    }

    fn merge_updated_states(&mut self, updated: Vec<EntityState>) {
        for new_state in updated {
            if let Some(existing) = self
                .entities
                .iter_mut()
                .find(|entity| entity.entity_id == new_state.entity_id)
            {
                *existing = new_state;
            } else {
                self.entities.push(new_state);
            }
        }
    }

    fn tooltip_text(&self) -> String {
        match &self.status {
            ConnectionStatus::Unconfigured => fl!("tooltip-unconfigured"),
            ConnectionStatus::Connecting => fl!("tooltip-connecting"),
            ConnectionStatus::Connected => fl!("tooltip-connected", count = self.entities.len()),
            ConnectionStatus::Error(_) => fl!("tooltip-error"),
        }
    }
}

impl cosmic::Application for HomeAssistantApplet {
    type Executor = cosmic::executor::Default;
    type Flags = ();
    type Message = Message;
    const APP_ID: &'static str = config::APP_ID;

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn init(core: Core, _flags: Self::Flags) -> (Self, Task<Message>) {
        let (config_handler, config) = AppConfig::load();
        let token = config::load_token();
        let configured = !config.base_url.trim().is_empty() && !token.trim().is_empty();

        let mut app = Self {
            core,
            popup: None,
            config_handler,
            draft_url: config.base_url.clone(),
            draft_token: token.clone(),
            draft_token_hidden: true,
            draft_refresh_secs: config.clamped_refresh_secs().to_string(),
            draft_accept_invalid_certs: config.accept_invalid_certs,
            config,
            token,
            entities: Vec::new(),
            status: if configured {
                ConnectionStatus::Connecting
            } else {
                ConnectionStatus::Unconfigured
            },
            is_loading: false,
            pending_entities: HashSet::new(),
            brightness_drafts: HashMap::new(),
            search_query: String::new(),
            show_settings: !configured,
            settings_feedback: None,
            is_testing: false,
        };

        let task = if configured {
            app.fetch_states_task()
        } else {
            Task::none()
        };

        (app, task)
    }

    fn on_close_requested(&self, id: Id) -> Option<Message> {
        Some(Message::PopupClosed(id))
    }

    fn subscription(&self) -> Subscription<Message> {
        let mut subs = vec![
            self.core()
                .watch_config::<AppConfig>(Self::APP_ID)
                .map(|update| Message::ConfigChanged(update.config)),
        ];

        if self.is_configured() && !self.show_settings {
            let interval = Duration::from_secs(self.config.clamped_refresh_secs());
            subs.push(time::every(interval).map(|_| Message::RefreshStates));
        }

        Subscription::batch(subs)
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::PopupClosed(id) => {
                if self.popup.as_ref() == Some(&id) {
                    self.popup = None;
                }
            }
            Message::Surface(action) => {
                return cosmic::task::message(cosmic::Action::Surface(action));
            }
            Message::ConfigChanged(new_config) => {
                let connection_changed = self.config.base_url != new_config.base_url
                    || self.config.accept_invalid_certs != new_config.accept_invalid_certs;
                self.config = new_config;
                if connection_changed && self.is_configured() {
                    return self.fetch_states_task();
                }
            }
            Message::RefreshStates => {
                return self.fetch_states_task();
            }
            Message::StatesLoaded(result) => {
                self.is_loading = false;
                match result {
                    Ok(entities) => {
                        self.entities = entities;
                        self.status = ConnectionStatus::Connected;
                    }
                    Err(err) => {
                        tracing::warn!("Failed to fetch Home Assistant states: {err}");
                        self.status = ConnectionStatus::Error(err);
                    }
                }
            }
            Message::TriggerAction(action) => {
                return self.call_action_task(action);
            }
            Message::BrightnessSlide { entity_id, pct } => {
                self.brightness_drafts.insert(entity_id, pct);
            }
            Message::BrightnessCommit(entity_id) => {
                if let Some(pct) = self.brightness_drafts.remove(&entity_id) {
                    return self.call_action_task(EntityAction::SetLightBrightness {
                        entity_id,
                        brightness_pct: pct,
                    });
                }
            }
            Message::ActionCompleted { entity_id, result } => {
                self.pending_entities.remove(&entity_id);
                self.brightness_drafts.remove(&entity_id);
                match result {
                    Ok(updated) => {
                        self.status = ConnectionStatus::Connected;
                        if updated.is_empty() {
                            return self.fetch_states_task();
                        }
                        self.merge_updated_states(updated);
                    }
                    Err(err) => {
                        tracing::warn!("Service call failed for {entity_id}: {err}");
                        self.status = ConnectionStatus::Error(err);
                    }
                }
            }
            Message::ToggleFavorite(entity_id) => {
                self.config.toggle_favorite(&entity_id);
                self.save_config();
            }
            Message::SetFilter(filter) => {
                self.config.active_filter = filter;
                self.save_config();
            }
            Message::SearchChanged(query) => {
                self.search_query = query;
            }
            Message::ToggleSettings => {
                if self.show_settings {
                    self.show_settings = false;
                    self.settings_feedback = None;
                } else {
                    self.sync_drafts_from_config();
                    self.show_settings = true;
                }
            }
            Message::DraftUrlChanged(url) => {
                self.draft_url = url;
                self.settings_feedback = None;
            }
            Message::DraftTokenChanged(token) => {
                self.draft_token = token;
                self.settings_feedback = None;
            }
            Message::ToggleTokenVisibility => {
                self.draft_token_hidden = !self.draft_token_hidden;
            }
            Message::DraftRefreshChanged(val) => {
                self.draft_refresh_secs = val;
                self.settings_feedback = None;
            }
            Message::DraftAcceptInvalidCerts(accept) => {
                self.draft_accept_invalid_certs = accept;
                self.settings_feedback = None;
            }
            Message::SaveAndTestSettings => {
                if self.is_testing {
                    return Task::none();
                }

                let normalized_url = match normalize_base_url(&self.draft_url) {
                    Ok(url) => url,
                    Err(_) => {
                        self.settings_feedback = Some(Err(fl!("settings-err-url")));
                        return Task::none();
                    }
                };

                let trimmed_token = self.draft_token.trim().to_owned();
                if trimmed_token.is_empty() {
                    self.settings_feedback = Some(Err(fl!("settings-err-token")));
                    return Task::none();
                }

                let refresh_secs = match self.draft_refresh_secs.trim().parse::<u64>() {
                    Ok(val) if (MIN_REFRESH_SECS..=MAX_REFRESH_SECS).contains(&val) => val,
                    _ => {
                        self.settings_feedback = Some(Err(fl!("settings-err-refresh")));
                        return Task::none();
                    }
                };

                let accept_invalid = self.draft_accept_invalid_certs;
                let client = match HaClient::new(&normalized_url, &trimmed_token, accept_invalid) {
                    Ok(client) => client,
                    Err(err) => {
                        self.settings_feedback = Some(Err(err.to_string()));
                        return Task::none();
                    }
                };

                self.config.base_url = normalized_url;
                self.config.refresh_interval_secs = refresh_secs;
                self.config.accept_invalid_certs = accept_invalid;
                self.token = trimmed_token.clone();
                self.save_config();

                if let Err(err) = config::save_token(&trimmed_token) {
                    tracing::warn!("Failed to save token file: {err}");
                    self.settings_feedback = Some(Err(err.to_string()));
                    return Task::none();
                }

                self.is_testing = true;
                self.settings_feedback = None;
                self.status = ConnectionStatus::Connecting;

                return cosmic::task::future(async move {
                    let result = match client.test_connection().await {
                        Ok(_) => client.fetch_states().await.map_err(|err| err.to_string()),
                        Err(err) => Err(err.to_string()),
                    };
                    cosmic::Action::App(Message::SettingsTestCompleted(result))
                });
            }
            Message::SettingsTestCompleted(result) => {
                self.is_testing = false;
                match result {
                    Ok(entities) => {
                        let count = entities.len();
                        self.entities = entities;
                        self.status = ConnectionStatus::Connected;
                        self.settings_feedback = Some(Ok(fl!("settings-test-ok", count = count)));
                        self.show_settings = false;
                    }
                    Err(err) => {
                        self.status = ConnectionStatus::Error(err.clone());
                        self.settings_feedback = Some(Err(err));
                    }
                }
            }
        }

        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        let have_popup = self.popup;
        let icon_handle = icon::from_svg_bytes(SYMBOLIC_ICON).symbolic(true);
        let btn = self
            .core
            .applet
            .icon_button_from_handle(icon_handle)
            .on_press_with_rectangle(move |offset, bounds| {
                if let Some(id) = have_popup {
                    Message::Surface(destroy_popup(id))
                } else {
                    Message::Surface(app_popup::<HomeAssistantApplet>(
                        |_| Default::default(),
                        move |state: &mut HomeAssistantApplet| {
                            let new_id = Id::unique();
                            state.popup = Some(new_id);
                            let mut popup_settings = state.core.applet.get_popup_settings(
                                state.core.main_window_id().unwrap(),
                                new_id,
                                None,
                                None,
                                None,
                            );

                            popup_settings.positioner.anchor_rect = Rectangle {
                                x: (bounds.x - offset.x) as i32,
                                y: (bounds.y - offset.y) as i32,
                                width: bounds.width as i32,
                                height: bounds.height as i32,
                            };

                            popup_settings
                        },
                        Some(Box::new(|state: &HomeAssistantApplet| {
                            state.view_popup().map(cosmic::Action::App)
                        })),
                    ))
                }
            });

        Element::from(self.core.applet.applet_tooltip::<Message>(
            btn,
            self.tooltip_text(),
            self.popup.is_some(),
            Message::Surface,
            None,
        ))
    }

    fn view_window(&self, _id: Id) -> Element<'_, Message> {
        self.view_popup()
    }

    fn style(&self) -> Option<cosmic::iced::theme::Style> {
        Some(cosmic::applet::style())
    }
}
