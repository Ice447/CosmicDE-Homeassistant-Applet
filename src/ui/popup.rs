use cosmic::Element;
use cosmic::applet::padded_control;
use cosmic::iced::{Alignment, Length, mouse};
use cosmic::theme;
use cosmic::widget::{
    Column, Row, button, container, divider, flex_row, icon, mouse_area, scrollable, slider, text,
    text_input, toggler,
};

use crate::app::{ConnectionStatus, HomeAssistantApplet, IconPickerTarget, Message};
use crate::config::EntityFilter;
use crate::fl;
use crate::ha::{
    EntityAction, EntityDomain, EntityState, filter_and_sort_entities, quick_action_for_entity,
};
use crate::icons;
use crate::ui::{icon_picker, settings};

pub fn view_popup(app: &HomeAssistantApplet) -> Element<'_, Message> {
    let spacing = theme::active().cosmic().spacing;

    let mut content = Column::new().spacing(0).width(Length::Fill);

    content = content.push(view_header(app, spacing.space_xxs));
    content = content.push(divider::horizontal::default());

    if let Some(target) = &app.icon_picker {
        content = content.push(icon_picker::view_icon_picker(app, target));
    } else if app.show_settings {
        content = content.push(settings::view_settings(app));
    } else {
        content = content.push(view_main_body(app, spacing.space_xxs, spacing.space_xs));
    }

    app.core.applet.popup_container(content).into()
}

fn view_header(app: &HomeAssistantApplet, gap: u16) -> Element<'_, Message> {
    let subtitle = match &app.status {
        ConnectionStatus::Unconfigured => fl!("status-unconfigured"),
        ConnectionStatus::Connecting => fl!("status-connecting"),
        ConnectionStatus::Connected => fl!("status-connected"),
        ConnectionStatus::Error(_) => fl!("status-error"),
    };

    let title_col = Column::new()
        .spacing(0)
        .push(text::title4(fl!("app-title")))
        .push(text::caption(subtitle))
        .width(Length::Fill);

    let mut actions = Row::new().spacing(gap).align_y(Alignment::Center);

    if app.icon_picker.is_some() {
        actions = actions.push(
            button::icon(icon::from_name("go-previous-symbolic").size(16))
                .on_press(Message::CloseIconPicker),
        );
    } else {
        if !app.show_settings && !app.config.panel_entities.is_empty() {
            let collapse_icon = if app.config.panel_buttons_collapsed {
                "pan-end-symbolic"
            } else {
                "pan-start-symbolic"
            };
            actions = actions.push(
                button::icon(icon::from_name(collapse_icon).size(16))
                    .on_press(Message::TogglePanelButtonsCollapsed),
            );
        }

        if !app.show_settings {
            actions = actions.push(
                button::icon(icon::from_name("applications-graphics-symbolic").size(16))
                    .on_press(Message::OpenIconPicker(IconPickerTarget::MainApplet)),
            );
        }

        if !app.show_settings && app.is_configured() {
            let mut refresh_btn = button::icon(icon::from_name("view-refresh-symbolic").size(16));
            if !app.is_loading {
                refresh_btn = refresh_btn.on_press(Message::RefreshStates);
            }
            actions = actions.push(refresh_btn);
        }
    }

    let settings_icon = if app.show_settings {
        "go-previous-symbolic"
    } else {
        "emblem-system-symbolic"
    };
    let settings_btn =
        button::icon(icon::from_name(settings_icon).size(16)).on_press(Message::ToggleSettings);
    actions = actions.push(settings_btn);

    padded_control(
        Row::new()
            .spacing(gap)
            .align_y(Alignment::Center)
            .push(title_col)
            .push(actions),
    )
    .into()
}

fn view_main_body(app: &HomeAssistantApplet, gap_xxs: u16, gap_xs: u16) -> Element<'_, Message> {
    let mut body = Column::new().spacing(0).width(Length::Fill);

    if !app.is_configured() {
        body = body.push(
            padded_control(
                Column::new()
                    .spacing(gap_xs)
                    .align_x(Alignment::Center)
                    .push(text::body(fl!("empty-unconfigured")))
                    .push(
                        button::suggested(fl!("action-open-settings"))
                            .on_press(Message::ToggleSettings),
                    ),
            )
            .width(Length::Fill),
        );
        return body.into();
    }

    if let ConnectionStatus::Error(err) = &app.status {
        body = body.push(
            padded_control(
                Column::new()
                    .spacing(gap_xxs)
                    .push(text::caption(err.clone()))
                    .push(
                        button::standard(fl!("action-open-settings"))
                            .on_press(Message::ToggleSettings),
                    ),
            )
            .width(Length::Fill),
        );
        body = body.push(divider::horizontal::light());
    }

    let search = text_input::search_input(fl!("search-placeholder"), &app.search_query)
        .on_input(Message::SearchChanged)
        .width(Length::Fill);

    let filter_pills: Vec<Element<'_, Message>> = EntityFilter::ALL
        .into_iter()
        .map(|filter| {
            let label = match filter {
                EntityFilter::Favorites => fl!("filter-favorites"),
                EntityFilter::All => fl!("filter-all"),
                EntityFilter::Lights => fl!("filter-lights"),
                EntityFilter::Switches => fl!("filter-switches"),
                EntityFilter::Climate => fl!("filter-climate"),
                EntityFilter::Scenes => fl!("filter-scenes"),
            };
            let btn = if app.config.active_filter == filter {
                button::suggested(label)
            } else {
                button::standard(label)
            };
            btn.on_press(Message::SetFilter(filter)).into()
        })
        .collect();

    let filters = flex_row(filter_pills)
        .column_spacing(gap_xxs)
        .row_spacing(gap_xxs);

    body = body.push(
        padded_control(Column::new().spacing(gap_xs).push(search).push(filters))
            .width(Length::Fill),
    );
    body = body.push(divider::horizontal::light());

    let filtered = filter_and_sort_entities(
        &app.entities,
        &app.config.favorites,
        app.config.active_filter,
        &app.search_query,
    );

    if filtered.is_empty() {
        let empty_msg = if app.config.active_filter == EntityFilter::Favorites
            && app.search_query.trim().is_empty()
        {
            fl!("empty-favorites")
        } else {
            fl!("empty-entities")
        };
        body = body.push(
            padded_control(container(text::body(empty_msg)).center_x(Length::Fill))
                .padding([gap_xs * 3, gap_xs * 2]),
        );
        return body.into();
    }

    let mut list = Column::new().spacing(0).width(Length::Fill);
    for (idx, entity) in filtered.into_iter().enumerate() {
        if idx > 0 {
            list = list.push(divider::horizontal::light());
        }
        list = list.push(view_entity_row(app, entity, gap_xxs));
    }

    body = body.push(
        container(scrollable(list).height(Length::Shrink))
            .max_height(460.0)
            .width(Length::Fill),
    );

    body.into()
}

fn view_entity_row<'a>(
    app: &'a HomeAssistantApplet,
    entity: &'a EntityState,
    gap: u16,
) -> Element<'a, Message> {
    let domain = entity.domain();
    let is_fav = app.config.is_favorite(&entity.entity_id);
    let is_pinned = app.config.is_panel_entity(&entity.entity_id);
    let is_pending = app.pending_entities.contains(&entity.entity_id);
    let unavailable = entity.is_unavailable();

    let fav_icon = if is_fav {
        "starred-symbolic"
    } else {
        "non-starred-symbolic"
    };
    let fav_btn = button::icon(icon::from_name(fav_icon).size(16))
        .on_press(Message::ToggleFavorite(entity.entity_id.clone()));

    let pin_btn: Option<Element<'a, Message>> = domain.is_controllable().then(|| {
        let pin_icon = icon::from_name("pin-symbolic").size(14);
        let btn = if is_pinned {
            button::icon(pin_icon).selected(true)
        } else {
            button::icon(pin_icon)
        };
        btn.on_press(Message::TogglePanelEntity(entity.entity_id.clone()))
            .into()
    });

    let entity_icon_name = app.resolved_entity_icon(entity);
    let icon_picker_target = IconPickerTarget::Entity {
        entity_id: entity.entity_id.clone(),
        friendly_name: entity.friendly_name().to_owned(),
    };

    let domain_icon: Element<'a, Message> = if app.config.click_row_to_trigger {
        icon::icon(icons::icon_handle(entity_icon_name, 16))
            .size(16)
            .into()
    } else {
        button::icon(icons::icon_handle(entity_icon_name, 16))
            .on_press(Message::OpenIconPicker(icon_picker_target.clone()))
            .into()
    };

    let subtitle = if unavailable {
        fl!("entity-unavailable")
    } else {
        entity.display_state()
    };

    let info_col = Column::new()
        .spacing(0)
        .width(Length::Fill)
        .push(text::body(entity.friendly_name()))
        .push(text::caption(subtitle));

    let clickable_info: Element<'a, Message> = {
        let inner = Row::new()
            .spacing(gap)
            .align_y(Alignment::Center)
            .width(Length::Fill)
            .push(domain_icon)
            .push(info_col);

        let mut area =
            mouse_area(inner).on_right_press(Message::OpenIconPicker(icon_picker_target));

        if app.config.click_row_to_trigger
            && !unavailable
            && !is_pending
            && let Some(action) = quick_action_for_entity(entity)
        {
            area = area
                .on_press(Message::TriggerAction(action))
                .interaction(mouse::Interaction::Pointer);
        }

        area.into()
    };

    let control = view_entity_control(app, entity, &domain, is_pending || unavailable, gap);

    let mut main_row = Row::new()
        .spacing(gap)
        .align_y(Alignment::Center)
        .push(fav_btn);
    if let Some(pin) = pin_btn {
        main_row = main_row.push(pin);
    }
    main_row = main_row.push(clickable_info).push(control);

    let mut row_col = Column::new().spacing(gap).push(main_row);

    if matches!(domain, EntityDomain::Light)
        && entity.is_on()
        && entity.supports_brightness()
        && !unavailable
    {
        let current_pct = app
            .brightness_drafts
            .get(&entity.entity_id)
            .copied()
            .or_else(|| entity.brightness_pct())
            .unwrap_or(100);
        let id_slide = entity.entity_id.clone();
        let id_commit = entity.entity_id.clone();

        let brightness_slider = slider(1..=100, current_pct, move |pct| Message::BrightnessSlide {
            entity_id: id_slide.clone(),
            pct,
        })
        .on_release(Message::BrightnessCommit(id_commit))
        .width(Length::Fill);

        row_col = row_col.push(
            Row::new()
                .spacing(gap)
                .align_y(Alignment::Center)
                .push(text::caption(fl!("entity-brightness")))
                .push(brightness_slider)
                .push(text::caption(format!("{current_pct}%"))),
        );
    }

    padded_control(row_col).into()
}

fn view_entity_control<'a>(
    _app: &'a HomeAssistantApplet,
    entity: &'a EntityState,
    domain: &EntityDomain,
    disabled: bool,
    gap: u16,
) -> Element<'a, Message> {
    match domain {
        EntityDomain::Light
        | EntityDomain::Switch
        | EntityDomain::InputBoolean
        | EntityDomain::Fan
        | EntityDomain::Automation => {
            let entity_id = entity.entity_id.clone();
            let toggle = if disabled {
                toggler(entity.is_on())
            } else {
                toggler(entity.is_on()).on_toggle(move |turn_on| {
                    Message::TriggerAction(EntityAction::SetPower {
                        entity_id: entity_id.clone(),
                        turn_on,
                    })
                })
            };
            toggle.into()
        }
        EntityDomain::Scene | EntityDomain::Script | EntityDomain::Button => {
            let label = match domain {
                EntityDomain::Scene => fl!("entity-trigger"),
                EntityDomain::Script => fl!("entity-run"),
                _ => fl!("entity-press"),
            };
            let mut btn = button::standard(label);
            if !disabled {
                btn = btn.on_press(Message::TriggerAction(EntityAction::Trigger(
                    entity.entity_id.clone(),
                )));
            }
            btn.into()
        }
        EntityDomain::Cover => {
            let mut open_btn = button::icon(icon::from_name("go-up-symbolic").size(16));
            let mut stop_btn =
                button::icon(icon::from_name("media-playback-stop-symbolic").size(16));
            let mut close_btn = button::icon(icon::from_name("go-down-symbolic").size(16));
            if !disabled {
                open_btn = open_btn.on_press(Message::TriggerAction(EntityAction::CoverOpen(
                    entity.entity_id.clone(),
                )));
                stop_btn = stop_btn.on_press(Message::TriggerAction(EntityAction::CoverStop(
                    entity.entity_id.clone(),
                )));
                close_btn = close_btn.on_press(Message::TriggerAction(EntityAction::CoverClose(
                    entity.entity_id.clone(),
                )));
            }
            Row::new()
                .spacing(2)
                .align_y(Alignment::Center)
                .push(open_btn)
                .push(stop_btn)
                .push(close_btn)
                .into()
        }
        EntityDomain::Lock => {
            let currently_locked = entity.state == "locked";
            let label = if currently_locked {
                fl!("entity-unlock")
            } else {
                fl!("entity-lock")
            };
            let mut btn = button::standard(label);
            if !disabled {
                btn = btn.on_press(Message::TriggerAction(EntityAction::LockToggle {
                    entity_id: entity.entity_id.clone(),
                    currently_locked,
                }));
            }
            btn.into()
        }
        EntityDomain::Climate => {
            let Some(target) = entity.target_temperature() else {
                return text::caption(entity.state.clone()).into();
            };
            let unit = entity.temperature_unit();
            let mut minus_btn = button::icon(icon::from_name("list-remove-symbolic").size(16));
            let mut plus_btn = button::icon(icon::from_name("list-add-symbolic").size(16));
            if !disabled {
                minus_btn =
                    minus_btn.on_press(Message::TriggerAction(EntityAction::ClimateStepTemp {
                        entity_id: entity.entity_id.clone(),
                        target_temp: target - 0.5,
                    }));
                plus_btn =
                    plus_btn.on_press(Message::TriggerAction(EntityAction::ClimateStepTemp {
                        entity_id: entity.entity_id.clone(),
                        target_temp: target + 0.5,
                    }));
            }
            Row::new()
                .spacing(gap)
                .align_y(Alignment::Center)
                .push(minus_btn)
                .push(text::caption(format!("{target:.1}{unit}")))
                .push(plus_btn)
                .into()
        }
        EntityDomain::MediaPlayer => {
            let icon_name = if entity.state == "playing" {
                "media-playback-pause-symbolic"
            } else {
                "media-playback-start-symbolic"
            };
            let mut btn = button::icon(icon::from_name(icon_name).size(16));
            if !disabled {
                btn = btn.on_press(Message::TriggerAction(EntityAction::MediaPlayPause(
                    entity.entity_id.clone(),
                )));
            }
            btn.into()
        }
        EntityDomain::Sensor | EntityDomain::BinarySensor | EntityDomain::Other(_) => {
            text::caption(entity.display_state()).into()
        }
    }
}
