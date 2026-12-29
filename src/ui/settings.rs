use cosmic::Element;
use cosmic::applet::padded_control;
use cosmic::iced::{Alignment, Length};
use cosmic::theme;
use cosmic::widget::{Column, Row, button, divider, text, text_input, toggler};

use crate::app::{HomeAssistantApplet, Message};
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

    let mut form = Column::new()
        .spacing(spacing.space_s)
        .width(Length::Fill)
        .push(text::heading(fl!("settings-title")))
        .push(url_field)
        .push(token_field)
        .push(refresh_field)
        .push(certs_row);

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

    padded_control(form).into()
}
