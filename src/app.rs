use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::{Duration, Instant};

use cosmic::app::{Core, Task};
use cosmic::cosmic_config::Config;
use cosmic::iced::window::Id;
use cosmic::iced::{Length, Rectangle, Subscription, time};
use cosmic::surface::action::{app_popup, destroy_popup};
use cosmic::widget::{icon, mouse_area};
use cosmic::{Element, applet, theme};

use crate::config::{
    self, AppConfig, EntityFilter, MAX_REFRESH_SECS, MIN_REFRESH_SECS, SecondaryClickAction,
};
use crate::fl;
use crate::ha::{
    EntityAction, EntityDomain, EntityState, HaClient, normalize_base_url, quick_action_for_entity,
};
use crate::{icons, ui};

const MUTATION_GRACE_PERIOD: Duration = Duration::from_secs(3);
const CONFIRM_DELAY: Duration = Duration::from_millis(800);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConnectionStatus {
    Unconfigured,
    Connecting,
    Connected,
    Error(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IconPickerTarget {
    MainApplet,
    Entity {
        entity_id: String,
        friendly_name: String,
    },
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
    pub state_epoch: u64,
    pub recent_mutations: HashMap<String, (Instant, String)>,
    pub pending_entities: HashSet<String>,
    pub brightness_drafts: HashMap<String, u8>,
    pub search_query: String,
    pub show_settings: bool,
    pub icon_picker: Option<IconPickerTarget>,
    pub draft_icon_input: String,
    pub draft_url: String,
    pub draft_token: String,
    pub draft_token_hidden: bool,
    pub draft_refresh_secs: String,
    pub draft_accept_invalid_certs: bool,
    pub draft_secondary_click_action: SecondaryClickAction,
    pub draft_shortcut_entity: String,
    pub draft_click_row_to_trigger: bool,
    pub settings_feedback: Option<Result<String, String>>,
    pub is_testing: bool,
}

#[derive(Clone, Debug)]
pub enum Message {
    PopupClosed(Id),
    TogglePopup,
    MainIconSecondaryClick,
    Surface(cosmic::surface::Action<Message>),
    ConfigChanged(AppConfig),
    RefreshStates,
    StatesLoaded {
        epoch: u64,
        result: Result<Vec<EntityState>, String>,
    },
    TriggerAction(EntityAction),
    BrightnessSlide {
        entity_id: String,
        pct: u8,
    },
    BrightnessCommit(String),
    ActionCompleted {
        entity_id: String,
        epoch: u64,
        previous_state: Option<String>,
        result: Result<Vec<EntityState>, String>,
    },
    ToggleFavorite(String),
    TogglePanelEntity(String),
    TogglePanelButtonsCollapsed,
    SetFilter(EntityFilter),
    SearchChanged(String),
    ToggleSettings,
    OpenIconPicker(IconPickerTarget),
    CloseIconPicker,
    SelectIcon(String),
    ResetIcon,
    DraftIconInputChanged(String),
    ApplyCustomIcon,
    DraftUrlChanged(String),
    DraftTokenChanged(String),
    ToggleTokenVisibility,
    DraftRefreshChanged(String),
    DraftAcceptInvalidCerts(bool),
    DraftSecondaryClickAction(SecondaryClickAction),
    DraftShortcutEntity(String),
    DraftClickRowToTrigger(bool),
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

    pub fn main_icon_handle(&self) -> icon::Handle {
        if self.config.custom_main_icon.is_empty() {
            icon::from_svg_bytes(icons::HOME_ASSISTANT_SYMBOLIC).symbolic(true)
        } else {
            icons::icon_handle(&self.config.custom_main_icon, 24)
        }
    }

    pub fn resolved_entity_icon<'a>(&'a self, entity: &'a EntityState) -> &'a str {
        self.config
            .entity_icon(&entity.entity_id)
            .unwrap_or_else(|| entity.domain().icon_name(&entity.state))
    }

    fn apply_icon_to_target(&mut self, icon_name: &str) {
        let Some(target) = &self.icon_picker else {
            return;
        };
        match target {
            IconPickerTarget::MainApplet => self.config.set_main_icon(icon_name),
            IconPickerTarget::Entity { entity_id, .. } => {
                self.config.set_entity_icon(entity_id, icon_name);
            }
        }
        self.draft_icon_input = icon_name.trim().to_owned();
        self.save_config();
    }

    fn sync_drafts_from_config(&mut self) {
        self.draft_url = self.config.base_url.clone();
        self.draft_token = self.token.clone();
        self.draft_refresh_secs = self.config.clamped_refresh_secs().to_string();
        self.draft_accept_invalid_certs = self.config.accept_invalid_certs;
        self.draft_secondary_click_action = self.config.secondary_click_action;
        self.draft_shortcut_entity = self.config.shortcut_entity.clone();
        self.draft_click_row_to_trigger = self.config.click_row_to_trigger;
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
        let epoch = self.state_epoch;

        cosmic::task::future(async move {
            let result = client.fetch_states().await.map_err(|err| err.to_string());
            cosmic::Action::App(Message::StatesLoaded { epoch, result })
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

        self.state_epoch = self.state_epoch.wrapping_add(1);
        let epoch = self.state_epoch;
        let entity_id = action.entity_id().to_owned();
        let expected_state = action.expected_state().map(str::to_owned);

        let previous_state = self
            .entities
            .iter()
            .find(|entity| entity.entity_id == entity_id)
            .map(|entity| entity.state.clone());

        if let Some(expected) = &expected_state {
            self.recent_mutations
                .insert(entity_id.clone(), (Instant::now(), expected.clone()));
            if let Some(entity) = self
                .entities
                .iter_mut()
                .find(|entity| entity.entity_id == entity_id)
            {
                entity.state = expected.clone();
                if let EntityAction::SetLightBrightness { brightness_pct, .. } = &action {
                    let raw =
                        (f32::from((*brightness_pct).clamp(1, 100)) / 100.0 * 255.0).round() as u8;
                    entity
                        .attributes
                        .insert("brightness".to_owned(), serde_json::json!(raw));
                }
            }
        }

        self.pending_entities.insert(entity_id.clone());

        cosmic::task::future(async move {
            let result = match client.call_service(&action).await {
                Ok(mut updated) => {
                    let needs_confirm = if let Some(expected) = &expected_state {
                        updated
                            .iter()
                            .find(|s| s.entity_id == entity_id)
                            .is_none_or(|s| s.state != *expected)
                    } else {
                        updated.is_empty()
                    };

                    if needs_confirm {
                        tokio::time::sleep(CONFIRM_DELAY).await;
                        if let Ok(fresh) = client.fetch_state(&entity_id).await {
                            updated.retain(|s| s.entity_id != entity_id);
                            updated.push(fresh);
                        }
                    }

                    Ok(updated)
                }
                Err(err) => Err(err.to_string()),
            };

            cosmic::Action::App(Message::ActionCompleted {
                entity_id,
                epoch,
                previous_state,
                result,
            })
        })
    }

    fn apply_polled_states(&mut self, polled: Vec<EntityState>) {
        let now = Instant::now();
        self.recent_mutations
            .retain(|_, (ts, _)| now.saturating_duration_since(*ts) < MUTATION_GRACE_PERIOD);

        let mut merged = polled;
        for entity in &mut merged {
            if let Some((_, expected)) = self.recent_mutations.get(&entity.entity_id) {
                if entity.state == *expected {
                    self.recent_mutations.remove(&entity.entity_id);
                } else {
                    // Keep the optimistic state while HA propagates the change.
                    entity.state = expected.clone();
                }
            }
        }

        self.entities = merged;
    }

    fn merge_updated_states(&mut self, updated: Vec<EntityState>) {
        for new_state in updated {
            if let Some((_, expected)) = self.recent_mutations.get(&new_state.entity_id)
                && new_state.state == *expected
            {
                self.recent_mutations.remove(&new_state.entity_id);
            }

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

    fn toggle_popup_action(
        have_popup: Option<Id>,
        anchor_rect: Option<Rectangle>,
    ) -> cosmic::surface::Action<Message> {
        if let Some(id) = have_popup {
            destroy_popup(id)
        } else {
            app_popup::<HomeAssistantApplet>(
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

                    if let Some(rect) = anchor_rect {
                        popup_settings.positioner.anchor_rect = Rectangle {
                            x: rect.x as i32,
                            y: rect.y as i32,
                            width: rect.width as i32,
                            height: rect.height as i32,
                        };
                    }

                    popup_settings
                },
                Some(Box::new(|state: &HomeAssistantApplet| {
                    state.view_popup().map(cosmic::Action::App)
                })),
            )
        }
    }

    fn tooltip_text(&self) -> String {
        match &self.status {
            ConnectionStatus::Unconfigured => fl!("tooltip-unconfigured"),
            ConnectionStatus::Connecting => fl!("tooltip-connecting"),
            ConnectionStatus::Connected => fl!("tooltip-connected"),
            ConnectionStatus::Error(_) => fl!("tooltip-error"),
        }
    }

    fn view_panel_entity_button(&self, entity_id: &str) -> Element<'_, Message> {
        let entity = self.entities.iter().find(|e| e.entity_id == entity_id);
        let (icon_name, tooltip, action, is_dimmed) = if let Some(entity) = entity {
            let icon_name = self.resolved_entity_icon(entity).to_owned();
            let tooltip = if entity.is_unavailable() {
                format!("{}: {}", entity.friendly_name(), fl!("entity-unavailable"))
            } else {
                format!("{}: {}", entity.friendly_name(), entity.display_state())
            };
            let action = (!entity.is_unavailable())
                .then(|| quick_action_for_entity(entity))
                .flatten();
            let is_dimmed = entity.is_unavailable()
                || (!entity.is_on()
                    && !matches!(
                        entity.domain(),
                        EntityDomain::Scene | EntityDomain::Script | EntityDomain::Button
                    ));
            (icon_name, tooltip, action, is_dimmed)
        } else {
            let icon_name = self
                .config
                .entity_icon(entity_id)
                .unwrap_or_else(|| EntityDomain::from_entity_id(entity_id).icon_name("unknown"))
                .to_owned();
            (icon_name, entity_id.to_owned(), None, true)
        };

        let suggested = self.core.applet.suggested_size(true);
        let handle = icons::icon_handle(&icon_name, suggested.0);
        let icon_widget = icon::icon(handle)
            .class(theme::Svg::Custom(Rc::new(move |t| {
                let mut color: cosmic::iced::Color = t.cosmic().background(t.transparent).on.into();
                if is_dimmed {
                    color.a *= 0.42;
                }
                cosmic::iced::widget::svg::Style { color: Some(color) }
            })))
            .width(Length::Fixed(suggested.0 as f32))
            .height(Length::Fixed(suggested.1 as f32));

        let mut btn = self.core.applet.button_from_element(icon_widget, true);
        if let Some(action) = action {
            btn = btn.on_press(Message::TriggerAction(action));
        }

        let wrapped = mouse_area(btn).on_right_press(Message::TogglePopup);

        Element::from(self.core.applet.applet_tooltip::<Message>(
            wrapped,
            tooltip,
            self.popup.is_some(),
            Message::Surface,
            None,
        ))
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
            draft_secondary_click_action: config.secondary_click_action,
            draft_shortcut_entity: config.shortcut_entity.clone(),
            draft_click_row_to_trigger: config.click_row_to_trigger,
            config,
            token,
            entities: Vec::new(),
            status: if configured {
                ConnectionStatus::Connecting
            } else {
                ConnectionStatus::Unconfigured
            },
            is_loading: false,
            state_epoch: 0,
            recent_mutations: HashMap::new(),
            pending_entities: HashSet::new(),
            brightness_drafts: HashMap::new(),
            search_query: String::new(),
            show_settings: !configured,
            icon_picker: None,
            draft_icon_input: String::new(),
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
            Message::TogglePopup => {
                return cosmic::task::message(cosmic::Action::Surface(Self::toggle_popup_action(
                    self.popup, None,
                )));
            }
            Message::MainIconSecondaryClick => match self.config.secondary_click_action {
                SecondaryClickAction::None => {}
                SecondaryClickAction::TogglePanelButtons => {
                    self.config.panel_buttons_collapsed = !self.config.panel_buttons_collapsed;
                    self.save_config();
                }
                SecondaryClickAction::ShortcutEntity => {
                    let target_id = self.config.shortcut_entity.trim().to_owned();
                    if !target_id.is_empty() {
                        if let Some(entity) =
                            self.entities.iter().find(|e| e.entity_id == target_id)
                        {
                            if let Some(action) = quick_action_for_entity(entity) {
                                return self.call_action_task(action);
                            }
                        } else {
                            return self.call_action_task(EntityAction::Trigger(target_id));
                        }
                    }
                }
            },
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
            Message::StatesLoaded { epoch, result } => {
                self.is_loading = false;
                if epoch < self.state_epoch {
                    return Task::none();
                }
                match result {
                    Ok(entities) => {
                        self.apply_polled_states(entities);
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
            Message::ActionCompleted {
                entity_id,
                epoch,
                previous_state,
                result,
            } => {
                self.pending_entities.remove(&entity_id);
                self.brightness_drafts.remove(&entity_id);
                match result {
                    Ok(updated) => {
                        self.status = ConnectionStatus::Connected;
                        if epoch == self.state_epoch {
                            if updated.is_empty() {
                                return self.fetch_states_task();
                            }
                            self.merge_updated_states(updated);
                        }
                    }
                    Err(err) => {
                        tracing::warn!("Service call failed for {entity_id}: {err}");
                        if epoch == self.state_epoch {
                            self.recent_mutations.remove(&entity_id);
                            if let Some(prev) = previous_state
                                && let Some(entity) =
                                    self.entities.iter_mut().find(|e| e.entity_id == entity_id)
                            {
                                entity.state = prev;
                            }
                        }
                        self.status = ConnectionStatus::Error(err);
                    }
                }
            }
            Message::ToggleFavorite(entity_id) => {
                self.config.toggle_favorite(&entity_id);
                self.save_config();
            }
            Message::TogglePanelEntity(entity_id) => {
                self.config.toggle_panel_entity(&entity_id);
                self.save_config();
            }
            Message::TogglePanelButtonsCollapsed => {
                self.config.panel_buttons_collapsed = !self.config.panel_buttons_collapsed;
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
                self.icon_picker = None;
                if self.show_settings {
                    self.show_settings = false;
                    self.settings_feedback = None;
                } else {
                    self.sync_drafts_from_config();
                    self.show_settings = true;
                }
            }
            Message::OpenIconPicker(target) => {
                self.show_settings = false;
                self.draft_icon_input = match &target {
                    IconPickerTarget::MainApplet => self.config.custom_main_icon.clone(),
                    IconPickerTarget::Entity { entity_id, .. } => self
                        .config
                        .entity_icon(entity_id)
                        .unwrap_or_default()
                        .to_owned(),
                };
                self.icon_picker = Some(target);
            }
            Message::CloseIconPicker => {
                self.icon_picker = None;
                self.draft_icon_input.clear();
            }
            Message::SelectIcon(name) => {
                self.apply_icon_to_target(&name);
            }
            Message::ResetIcon => {
                self.apply_icon_to_target("");
            }
            Message::DraftIconInputChanged(val) => {
                self.draft_icon_input = val;
            }
            Message::ApplyCustomIcon => {
                let input = self.draft_icon_input.clone();
                self.apply_icon_to_target(&input);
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
            Message::DraftSecondaryClickAction(action) => {
                self.draft_secondary_click_action = action;
                self.settings_feedback = None;
            }
            Message::DraftShortcutEntity(entity_id) => {
                self.draft_shortcut_entity = entity_id;
                self.settings_feedback = None;
            }
            Message::DraftClickRowToTrigger(enabled) => {
                self.draft_click_row_to_trigger = enabled;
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
                let connection_unchanged = self.config.base_url == normalized_url
                    && self.token == trimmed_token
                    && self.config.accept_invalid_certs == accept_invalid
                    && matches!(self.status, ConnectionStatus::Connected);

                self.config.base_url = normalized_url.clone();
                self.config.refresh_interval_secs = refresh_secs;
                self.config.accept_invalid_certs = accept_invalid;
                self.config.secondary_click_action = self.draft_secondary_click_action;
                self.config.shortcut_entity = self.draft_shortcut_entity.trim().to_owned();
                self.config.click_row_to_trigger = self.draft_click_row_to_trigger;
                self.token = trimmed_token.clone();
                self.save_config();

                if let Err(err) = config::save_token(&trimmed_token) {
                    tracing::warn!("Failed to save token file: {err}");
                    self.settings_feedback = Some(Err(err.to_string()));
                    return Task::none();
                }

                if connection_unchanged {
                    self.settings_feedback = Some(Ok(fl!("settings-test-ok")));
                    self.show_settings = false;
                    return Task::none();
                }

                let client = match HaClient::new(&normalized_url, &trimmed_token, accept_invalid) {
                    Ok(client) => client,
                    Err(err) => {
                        self.settings_feedback = Some(Err(err.to_string()));
                        return Task::none();
                    }
                };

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
                        self.apply_polled_states(entities);
                        self.status = ConnectionStatus::Connected;
                        self.settings_feedback = Some(Ok(fl!("settings-test-ok")));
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
        let icon_handle = self.main_icon_handle();
        let main_btn = self
            .core
            .applet
            .icon_button_from_handle(icon_handle)
            .on_press_with_rectangle(move |offset, bounds| {
                Message::Surface(Self::toggle_popup_action(
                    have_popup,
                    Some(Rectangle {
                        x: bounds.x - offset.x,
                        y: bounds.y - offset.y,
                        width: bounds.width,
                        height: bounds.height,
                    }),
                ))
            });

        let main_interactive = mouse_area(main_btn)
            .on_right_press(Message::MainIconSecondaryClick)
            .on_middle_press(Message::MainIconSecondaryClick);

        let main_with_tooltip: Element<'_, Message> =
            Element::from(self.core.applet.applet_tooltip::<Message>(
                main_interactive,
                self.tooltip_text(),
                self.popup.is_some(),
                Message::Surface,
                None,
            ));

        let mut items: Vec<Element<'_, Message>> = Vec::new();
        if !self.config.panel_buttons_collapsed {
            for entity_id in &self.config.panel_entities {
                items.push(self.view_panel_entity_button(entity_id));
            }
        }
        items.push(main_with_tooltip);

        let spacing = if items.len() > 1 {
            self.core.applet.spacing as f32
        } else {
            0.0
        };

        let bar: Element<'_, Message> = if self.core.applet.is_horizontal() {
            applet::row::Row::with_children(items)
                .spacing(spacing)
                .into()
        } else {
            applet::column::Column::with_children(items)
                .spacing(spacing)
                .into()
        };

        self.core.applet.autosize_window(bar).into()
    }

    fn view_window(&self, _id: Id) -> Element<'_, Message> {
        self.view_popup()
    }

    fn style(&self) -> Option<cosmic::iced::theme::Style> {
        Some(cosmic::applet::style())
    }
}
