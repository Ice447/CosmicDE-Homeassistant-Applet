use cosmic::Element;
use cosmic::applet::padded_control;
use cosmic::iced::{Alignment, Length};
use cosmic::theme;
use cosmic::widget::{
    Column, Row, button, container, divider, flex_row, scrollable, text, text_input, toggler,
};

use crate::app::{HomeAssistantApplet, Message};
use crate::config::SecondaryClickAction;
use crate::fl;

pub fn view_settings(app: &HomeAssistantApplet) -> Element<'_, Message> {
    let spacing = theme::active().cosmic().spacing;

    let url_field = Column::new()
        .spacing(spacing.space_xxxs)
        .push(text::caption_heading(fl!("settings-url-label")))
        .push(
            text_input(fl!("settings-url-placeholder"), &app.draft_url)
                .on_input(Message::DraftUrlChanged)
                .width(Length::Fill),
        );

    let token_field = Column::new()
        .spacing(spacing.space_xxxs)
        .push(text::caption_heading(fl!("settings-token-label")))
        .push(
            text_input::secure_input(
                fl!("settings-token-placeholder"),
                &app.draft_token,
                Some(Message::ToggleTokenVisibility),
                app.draft_token_hidden,
            )
            .on_input(Message::DraftTokenChanged)
            .width(Length::Fill),
        )
        .push(text::caption(fl!("settings-token-hint")));

    let refresh_field = Column::new()
        .spacing(spacing.space_xxxs)
        .push(text::caption_heading(fl!("settings-refresh-label")))
        .push(
            text_input(fl!("settings-refresh-placeholder"), &app.draft_refresh_secs)
                .on_input(Message::DraftRefreshChanged)
                .width(Length::Fill),
        );

    let certs_row = Row::new()
        .spacing(spacing.space_xs)
        .align_y(Alignment::Center)
        .push(
            Column::new()
                .spacing(0)
                .width(Length::Fill)
                .push(text::body(fl!("settings-invalid-certs-label")))
                .push(text::caption(fl!("settings-invalid-certs-hint"))),
        )
        .push(toggler(app.draft_accept_invalid_certs).on_toggle(Message::DraftAcceptInvalidCerts));

    let secondary_click_buttons: Vec<Element<'_, Message>> = SecondaryClickAction::ALL
        .into_iter()
        .map(|action| {
            let label = match action {
                SecondaryClickAction::None => fl!("settings-secondary-click-none"),
                SecondaryClickAction::ShortcutEntity => fl!("settings-secondary-click-shortcut"),
                SecondaryClickAction::TogglePanelButtons => {
                    fl!("settings-secondary-click-collapse")
                }
            };
            let btn = if app.draft_secondary_click_action == action {
                button::suggested(label)
            } else {
                button::standard(label)
            };
            btn.on_press(Message::DraftSecondaryClickAction(action))
                .into()
        })
        .collect();

    let mut behavior_col = Column::new()
        .spacing(spacing.space_xs)
        .width(Length::Fill)
        .push(text::heading(fl!("settings-behavior-title")))
        .push(text::caption_heading(fl!("settings-secondary-click-label")))
        .push(
            flex_row(secondary_click_buttons)
                .column_spacing(spacing.space_xxs)
                .row_spacing(spacing.space_xxs),
        )
        .push(text::caption(fl!("settings-secondary-click-hint")));

    if app.draft_secondary_click_action == SecondaryClickAction::ShortcutEntity {
        let mut shortcut_col = Column::new()
            .spacing(spacing.space_xxxs)
            .push(text::caption_heading(fl!("settings-shortcut-entity-label")))
            .push(
                text_input(
                    fl!("settings-shortcut-entity-placeholder"),
                    &app.draft_shortcut_entity,
                )
                .on_input(Message::DraftShortcutEntity)
                .width(Length::Fill),
            );

        let mut seen = Vec::new();
        let quick_picks: Vec<Element<'_, Message>> = app
            .config
            .favorites
            .iter()
            .chain(app.config.panel_entities.iter())
            .filter(|id| {
                if seen.contains(id) {
                    false
                } else {
                    seen.push(*id);
                    true
                }
            })
            .take(6)
            .map(|id| {
                let name = app
                    .entities
                    .iter()
                    .find(|e| e.entity_id == *id)
                    .map(|e| e.friendly_name().to_owned())
                    .unwrap_or_else(|| id.clone());
                button::standard(name)
                    .on_press(Message::DraftShortcutEntity(id.clone()))
                    .into()
            })
            .collect();

        if !quick_picks.is_empty() {
            shortcut_col = shortcut_col.push(
                flex_row(quick_picks)
                    .column_spacing(spacing.space_xxs)
                    .row_spacing(spacing.space_xxs),
            );
        }

        behavior_col = behavior_col.push(shortcut_col);
    }

    let click_row_toggle = Row::new()
        .spacing(spacing.space_xs)
        .align_y(Alignment::Center)
        .push(
            Column::new()
                .spacing(0)
                .width(Length::Fill)
                .push(text::body(fl!("settings-click-row-label")))
                .push(text::caption(fl!("settings-click-row-hint"))),
        )
        .push(toggler(app.draft_click_row_to_trigger).on_toggle(Message::DraftClickRowToTrigger));
    behavior_col = behavior_col.push(click_row_toggle);

    let mut form = Column::new()
        .spacing(spacing.space_s)
        .width(Length::Fill)
        .push(text::heading(fl!("settings-title")))
        .push(url_field)
        .push(token_field)
        .push(refresh_field)
        .push(certs_row)
        .push(divider::horizontal::light())
        .push(behavior_col);

    if let Some(feedback) = &app.settings_feedback {
        let msg = match feedback {
            Ok(ok) => ok.clone(),
            Err(err) => err.clone(),
        };
        form = form.push(divider::horizontal::light());
        form = form.push(text::caption(msg));
    }

    let save_label = if app.is_testing {
        fl!("action-testing")
    } else {
        fl!("action-save-test")
    };

    let mut save_btn = button::suggested(save_label);
    if !app.is_testing {
        save_btn = save_btn.on_press(Message::SaveAndTestSettings);
    }

    let buttons = Row::new()
        .spacing(spacing.space_xs)
        .align_y(Alignment::Center)
        .push(button::standard(fl!("action-cancel")).on_press(Message::ToggleSettings))
        .push(save_btn);

    form = form.push(buttons);

    container(scrollable(padded_control(form)).height(Length::Shrink))
        .max_height(520.0)
        .width(Length::Fill)
        .into()
}
