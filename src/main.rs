mod app;
mod config;
mod ha;
mod i18n;
mod icons;
mod ui;

use tracing_subscriber::EnvFilter;

fn main() -> cosmic::iced::Result {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("cosmic_applet_homeassistant=info,warn")),
        )
        .init();

    i18n::init();

    cosmic::applet::run::<app::HomeAssistantApplet>(())
}
