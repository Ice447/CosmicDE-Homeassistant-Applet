use cosmic::Element;
use cosmic::applet::padded_control;
use cosmic::iced::{Alignment, Length};
use cosmic::theme;
use cosmic::widget::{
    Column, Row, button, container, divider, flex_row, icon, scrollable, text, text_input,
};

use crate::app::{HomeAssistantApplet, IconPickerTarget, Message};
use crate::{fl, icons};

pub const PRESET_ICONS: &[&str] = &[
    "display-brightness-high-symbolic",
    "display-brightness-off-symbolic",
    "night-light-symbolic",
    "system-shutdown-symbolic",
    "plugged-into-power-symbolic",
    "preferences-power-and-battery-symbolic",
    "weather-clear-symbolic",
    "weather-few-clouds-symbolic",
    "weather-windy-symbolic",
    "weather-showers-symbolic",
    "audio-volume-high-symbolic",
    "audio-headphones-symbolic",
    "audio-speakers-symbolic",
    "video-display-symbolic",
    "media-playback-start-symbolic",
    "media-playback-pause-symbolic",
    "changes-prevent-symbolic",
    "changes-allow-symbolic",
    "go-up-symbolic",
    "go-down-symbolic",
    "user-home-symbolic",
    "starred-symbolic",
    "applications-graphics-symbolic",
    "system-run-symbolic",
    "alarm-symbolic",
    "preferences-system-time-symbolic",
    "network-wireless-symbolic",
    "computer-symbolic",
    "phone-symbolic",
    "camera-video-symbolic",
    "utilities-system-monitor-symbolic",
    "security-high-symbolic",
];

pub fn view_icon_picker<'a>(
    app: &'a HomeAssistantApplet,
    target: &'a IconPickerTarget,
) -> Element<'a, Message> {
    let spacing = theme::active().cosmic().spacing;

    let mut targets: Vec<Element<'a, Message>> = Vec::new();
    let main_active = matches!(target, IconPickerTarget::MainApplet);
    targets.push(
        if main_active {
            button::suggested(fl!("icon-picker-main-target"))
        } else {
            button::standard(fl!("icon-picker-main-target"))
        }
        .on_press(Message::OpenIconPicker(IconPickerTarget::MainApplet))
        .into(),
    );

    let mut seen_ids: Vec<String> = Vec::new();
    for entity_id in &app.config.panel_entities {
        seen_ids.push(entity_id.clone());
        let name = app
            .entities
            .iter()
            .find(|e| e.entity_id == *entity_id)
            .map(|e| e.friendly_name().to_owned())
            .unwrap_or_else(|| entity_id.clone());
        let is_active =
            matches!(target, IconPickerTarget::Entity { entity_id: id, .. } if id == entity_id);
        let btn = if is_active {
            button::suggested(name.clone())
        } else {
            button::standard(name.clone())
        };
        targets.push(
            btn.on_press(Message::OpenIconPicker(IconPickerTarget::Entity {
                entity_id: entity_id.clone(),
                friendly_name: name,
            }))
            .into(),
        );
    }

    if let IconPickerTarget::Entity {
        entity_id,
        friendly_name,
    } = target
        && !seen_ids.contains(entity_id)
    {
        targets.push(
            button::suggested(friendly_name.clone())
                .on_press(Message::OpenIconPicker(target.clone()))
                .into(),
        );
    }

    let (preview_handle, target_label, current_custom): (icon::Handle, String, Option<&str>) =
        match target {
            IconPickerTarget::MainApplet => (
                app.main_icon_handle(),
                fl!("icon-picker-main-target"),
                (!app.config.custom_main_icon.is_empty())
                    .then_some(app.config.custom_main_icon.as_str()),
            ),
            IconPickerTarget::Entity {
                entity_id,
                friendly_name,
            } => {
                let custom = app.config.entity_icon(entity_id);
                let resolved = custom.unwrap_or_else(|| {
                    app.entities
                        .iter()
                        .find(|e| e.entity_id == *entity_id)
                        .map(|e| e.domain().icon_name(&e.state))
                        .unwrap_or("emblem-system-symbolic")
                });
                (
                    icons::icon_handle(resolved, 24),
                    friendly_name.clone(),
                    custom,
                )
            }
        };

    let mut preview_row = Row::new()
        .spacing(spacing.space_xs)
        .align_y(Alignment::Center)
        .push(icon::icon(preview_handle).size(24))
        .push(text::body(target_label).width(Length::Fill));

    if current_custom.is_some() {
        preview_row = preview_row
            .push(button::standard(fl!("icon-picker-reset")).on_press(Message::ResetIcon));
    }

    let preset_buttons: Vec<Element<'a, Message>> = icons::SMART_HOME_PRESETS
        .iter()
        .chain(PRESET_ICONS.iter())
        .map(|&name| {
            let is_selected = current_custom == Some(name);
            let mut btn = button::icon(icons::icon_handle(name, 20)).padding(spacing.space_xxs);
            if is_selected {
                btn = btn.selected(true);
            }
            btn.on_press(Message::SelectIcon(name.to_owned())).into()
        })
        .collect();

    let custom_input_row = Row::new()
        .spacing(spacing.space_xxs)
        .align_y(Alignment::Center)
        .push(
            text_input(fl!("icon-picker-custom-placeholder"), &app.draft_icon_input)
                .on_input(Message::DraftIconInputChanged)
                .on_submit(|_| Message::ApplyCustomIcon)
                .width(Length::Fill),
        )
        .push(button::suggested(fl!("icon-picker-apply")).on_press(Message::ApplyCustomIcon));

    let content = Column::new()
        .spacing(spacing.space_s)
        .width(Length::Fill)
        .push(text::heading(fl!("icon-picker-title")))
        .push(
            flex_row(targets)
                .column_spacing(spacing.space_xxs)
                .row_spacing(spacing.space_xxs),
        )
        .push(divider::horizontal::light())
        .push(preview_row)
        .push(
            flex_row(preset_buttons)
                .column_spacing(spacing.space_xxs)
                .row_spacing(spacing.space_xxs),
        )
        .push(divider::horizontal::light())
        .push(
            Column::new()
                .spacing(spacing.space_xxxs)
                .push(text::caption_heading(fl!("icon-picker-custom-label")))
                .push(custom_input_row),
        )
        .push(text::caption(fl!("icon-picker-hint")))
        .push(button::standard(fl!("action-back")).on_press(Message::CloseIconPicker));

    container(scrollable(padded_control(content)).height(Length::Shrink))
        .max_height(500.0)
        .width(Length::Fill)
        .into()
}
