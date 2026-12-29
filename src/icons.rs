use cosmic::widget::icon;

pub const HOME_ASSISTANT_SYMBOLIC: &[u8] =
    include_bytes!("../resources/icons/io.github.ice.CosmicAppletHomeAssistant-symbolic.svg");

const BULB_SVG: &[u8] = br##"<svg width="16" height="16" viewBox="0 0 16 16" fill="none" xmlns="http://www.w3.org/2000/svg">
<path d="M8 1C5.24 1 3 3.24 3 6C3 7.72 3.87 9.24 5.2 10.14C5.53 10.36 5.75 10.72 5.75 11.12V11.5C5.75 11.78 5.97 12 6.25 12H9.75C10.03 12 10.25 11.78 10.25 11.5V11.12C10.25 10.72 10.47 10.36 10.8 10.14C12.13 9.24 13 7.72 13 6C13 3.24 10.76 1 8 1Z" fill="#232323"/>
<path d="M6 12.75C6 12.47 6.22 12.25 6.5 12.25H9.5C9.78 12.25 10 12.47 10 12.75V13.25C10 13.53 9.78 13.75 9.5 13.75H6.5C6.22 13.75 6 13.53 6 13.25V12.75Z" fill="#232323"/>
<path d="M6.8 14.25C6.8 14.66 7.34 15 8 15C8.66 15 9.2 14.66 9.2 14.25H6.8Z" fill="#232323"/>
</svg>"##;

const BULB_OFF_SVG: &[u8] = br##"<svg width="16" height="16" viewBox="0 0 16 16" fill="none" xmlns="http://www.w3.org/2000/svg">
<path fill-rule="evenodd" clip-rule="evenodd" d="M8 1C5.24 1 3 3.24 3 6C3 7.72 3.87 9.24 5.2 10.14C5.53 10.36 5.75 10.72 5.75 11.12V11.5C5.75 11.78 5.97 12 6.25 12H9.75C10.03 12 10.25 11.78 10.25 11.5V11.12C10.25 10.72 10.47 10.36 10.8 10.14C12.13 9.24 13 7.72 13 6C13 3.24 10.76 1 8 1ZM8 2.4C6.01 2.4 4.4 4.01 4.4 6C4.4 7.25 5.04 8.35 6.02 9C6.64 9.41 7.05 10.08 7.12 10.85H8.88C8.95 10.08 9.36 9.41 9.98 9C10.96 8.35 11.6 7.25 11.6 6C11.6 4.01 9.99 2.4 8 2.4Z" fill="#232323"/>
<path d="M6 12.75C6 12.47 6.22 12.25 6.5 12.25H9.5C9.78 12.25 10 12.47 10 12.75V13.25C10 13.53 9.78 13.75 9.5 13.75H6.5C6.22 13.75 6 13.53 6 13.25V12.75Z" fill="#232323"/>
<path d="M6.8 14.25C6.8 14.66 7.34 15 8 15C8.66 15 9.2 14.66 9.2 14.25H6.8Z" fill="#232323"/>
</svg>"##;

const LAMP_SVG: &[u8] = br##"<svg width="16" height="16" viewBox="0 0 16 16" fill="none" xmlns="http://www.w3.org/2000/svg">
<path d="M4.6 2C4.14 2 3.74 2.31 3.63 2.76L2.28 8.01C2.12 8.64 2.6 9.25 3.25 9.25H12.75C13.4 9.25 13.88 8.64 13.72 8.01L12.37 2.76C12.26 2.31 11.86 2 11.4 2H4.6Z" fill="#232323"/>
<rect x="7.2" y="9.25" width="1.6" height="3.75" fill="#232323"/>
<rect x="4" y="13" width="8" height="2" rx="1" fill="#232323"/>
</svg>"##;

const CEILING_LIGHT_SVG: &[u8] = br##"<svg width="16" height="16" viewBox="0 0 16 16" fill="none" xmlns="http://www.w3.org/2000/svg">
<rect x="5" y="1" width="6" height="1.5" rx="0.75" fill="#232323"/>
<rect x="7.25" y="2.2" width="1.5" height="3.3" fill="#232323"/>
<path d="M8 5C4.69 5 2 7.5 2 10.6C2 10.82 2.18 11 2.4 11H13.6C13.82 11 14 10.82 14 10.6C14 7.5 11.31 5 8 5Z" fill="#232323"/>
<path d="M6.2 11.75C6.2 12.74 7.01 13.55 8 13.55C8.99 13.55 9.8 12.74 9.8 11.75H6.2Z" fill="#232323"/>
</svg>"##;

const SPOTLIGHT_SVG: &[u8] = br##"<svg width="16" height="16" viewBox="0 0 16 16" fill="none" xmlns="http://www.w3.org/2000/svg">
<rect x="3" y="1.2" width="10" height="1.6" rx="0.8" fill="#232323"/>
<rect x="7.2" y="2.6" width="1.6" height="2.6" fill="#232323"/>
<path d="M4.2 5C3.65 5 3.2 5.45 3.2 6V6.8C3.2 7.1 3.33 7.38 3.56 7.57L4.5 8.35H11.5L12.44 7.57C12.67 7.38 12.8 7.1 12.8 6.8V6C12.8 5.45 12.35 5 11.8 5H4.2Z" fill="#232323"/>
<path d="M4.1 9.6L1.7 13.7C1.52 14.01 1.75 14.4 2.11 14.4C2.29 14.4 2.45 14.3 2.54 14.15L4.94 10.05C5.12 9.74 4.89 9.35 4.53 9.35C4.35 9.35 4.19 9.45 4.1 9.6Z" fill="#232323"/>
<path d="M7.2 9.8V14C7.2 14.44 7.56 14.8 8 14.8C8.44 14.8 8.8 14.44 8.8 14V9.8C8.8 9.36 8.44 9 8 9C7.56 9 7.2 9.36 7.2 9.8Z" fill="#232323"/>
<path d="M11.9 9.6L14.3 13.7C14.48 14.01 14.25 14.4 13.89 14.4C13.71 14.4 13.55 14.3 13.46 14.15L11.06 10.05C10.88 9.74 11.11 9.35 11.47 9.35C11.65 9.35 11.81 9.45 11.9 9.6Z" fill="#232323"/>
</svg>"##;

const LED_STRIP_SVG: &[u8] = br##"<svg width="16" height="16" viewBox="0 0 16 16" fill="none" xmlns="http://www.w3.org/2000/svg">
<path fill-rule="evenodd" clip-rule="evenodd" d="M1 4.2C1 3.54 1.54 3 2.2 3H13.8C14.46 3 15 3.54 15 4.2V7.8C15 8.46 14.46 9 13.8 9H2.2C1.54 9 1 8.46 1 7.8V4.2ZM3.1 5.1C2.66 5.1 2.3 5.46 2.3 5.9V6.1C2.3 6.54 2.66 6.9 3.1 6.9H4.1C4.54 6.9 4.9 6.54 4.9 6.1V5.9C4.9 5.46 4.54 5.1 4.1 5.1H3.1ZM7.5 5.1C7.06 5.1 6.7 5.46 6.7 5.9V6.1C6.7 6.54 7.06 6.9 7.5 6.9H8.5C8.94 6.9 9.3 6.54 9.3 6.1V5.9C9.3 5.46 8.94 5.1 8.5 5.1H7.5ZM11.9 5.1C11.46 5.1 11.1 5.46 11.1 5.9V6.1C11.1 6.54 11.46 6.9 11.9 6.9H12.9C13.34 6.9 13.7 6.54 13.7 6.1V5.9C13.7 5.46 13.34 5.1 12.9 5.1H11.9Z" fill="#232323"/>
<rect x="2.9" y="10.2" width="1.4" height="2.8" rx="0.7" fill="#232323"/>
<rect x="7.3" y="10.2" width="1.4" height="3.5" rx="0.7" fill="#232323"/>
<rect x="11.7" y="10.2" width="1.4" height="2.8" rx="0.7" fill="#232323"/>
</svg>"##;

const LED_DIODE_SVG: &[u8] = br##"<svg width="16" height="16" viewBox="0 0 16 16" fill="none" xmlns="http://www.w3.org/2000/svg">
<rect x="7.3" y="0.9" width="1.4" height="2.2" rx="0.7" fill="#232323"/>
<path d="M3.2 2.4C2.93 2.13 2.49 2.13 2.21 2.4C1.94 2.67 1.94 3.11 2.21 3.39L3.35 4.53C3.62 4.8 4.06 4.8 4.34 4.53C4.61 4.26 4.61 3.82 4.34 3.54L3.2 2.4Z" fill="#232323"/>
<path d="M12.8 2.4L11.66 3.54C11.39 3.82 11.39 4.26 11.66 4.53C11.94 4.8 12.38 4.8 12.65 4.53L13.79 3.39C14.06 3.11 14.06 2.67 13.79 2.4C13.51 2.13 13.07 2.13 12.8 2.4Z" fill="#232323"/>
<path d="M8 4.2C5.79 4.2 4 5.99 4 8.2V10.4H3.4C3.07 10.4 2.8 10.67 2.8 11V11.4C2.8 11.73 3.07 12 3.4 12H12.6C12.93 12 13.2 11.73 13.2 11.4V11C13.2 10.67 12.93 10.4 12.6 10.4H12V8.2C12 5.99 10.21 4.2 8 4.2Z" fill="#232323"/>
<rect x="5.3" y="12" width="1.4" height="3.2" rx="0.7" fill="#232323"/>
<rect x="9.3" y="12" width="1.4" height="2.4" rx="0.7" fill="#232323"/>
</svg>"##;

const PLUG_SVG: &[u8] = br##"<svg width="16" height="16" viewBox="0 0 16 16" fill="none" xmlns="http://www.w3.org/2000/svg">
<rect x="4.6" y="1.5" width="1.6" height="4" rx="0.8" fill="#232323"/>
<rect x="9.8" y="1.5" width="1.6" height="4" rx="0.8" fill="#232323"/>
<path d="M3 5.2C3 4.87 3.27 4.6 3.6 4.6H12.4C12.73 4.6 13 4.87 13 5.2V7.2C13 9.75 11.1 11.86 8.65 12.16V14.2C8.65 14.64 8.29 15 7.85 15H8.15C7.71 15 7.35 14.64 7.35 14.2V12.16C4.9 11.86 3 9.75 3 7.2V5.2Z" fill="#232323"/>
</svg>"##;

const FAN_SVG: &[u8] = br##"<svg width="16" height="16" viewBox="0 0 16 16" fill="none" xmlns="http://www.w3.org/2000/svg">
<circle cx="8" cy="8" r="1.6" fill="#232323"/>
<path d="M8 1.2C6.4 1.2 5.4 2.3 5.7 3.8C5.9 4.7 6.5 5.6 7.1 6.2C7.4 6.1 7.7 6 8 6C8.8 6 9.5 6.4 9.8 7.1C10.1 6.1 10.6 4.6 10.6 3.4C10.6 2.1 9.5 1.2 8 1.2Z" fill="#232323"/>
<path d="M13.9 11.4C14.7 10 14.2 8.6 12.8 8.1C11.9 7.8 10.8 7.9 10 8.1C10 8.7 9.7 9.3 9.2 9.7C9.9 10.4 11 11.6 12 12.2C13.1 12.9 13.4 12.3 13.9 11.4Z" fill="#232323"/>
<path d="M2.1 11.4C2.9 12.8 4.4 13.1 5.5 12.2C6.2 11.6 6.8 10.6 7.1 9.8C6.5 9.6 6.1 9 6 8.4C5.1 8.5 3.6 8.8 2.6 9.4C1.5 10.1 1.6 10.6 2.1 11.4Z" fill="#232323"/>
</svg>"##;

const THERMOSTAT_SVG: &[u8] = br##"<svg width="16" height="16" viewBox="0 0 16 16" fill="none" xmlns="http://www.w3.org/2000/svg">
<path fill-rule="evenodd" clip-rule="evenodd" d="M8 1C6.62 1 5.5 2.12 5.5 3.5V8.62C4.58 9.35 4 10.48 4 11.75C4 13.96 5.79 15.75 8 15.75C10.21 15.75 12 13.96 12 11.75C12 10.48 11.42 9.35 10.5 8.62V3.5C10.5 2.12 9.38 1 8 1ZM8 2.4C8.61 2.4 9.1 2.89 9.1 3.5V9.3L9.65 9.73C10.24 10.19 10.6 10.92 10.6 11.75C10.6 13.19 9.44 14.35 8 14.35C6.56 14.35 5.4 13.19 5.4 11.75C5.4 10.92 5.76 10.19 6.35 9.73L6.9 9.3V3.5C6.9 2.89 7.39 2.4 8 2.4Z" fill="#232323"/>
<circle cx="8" cy="11.75" r="1.9" fill="#232323"/>
<rect x="7.3" y="5.5" width="1.4" height="5.5" rx="0.7" fill="#232323"/>
</svg>"##;

const BLINDS_SVG: &[u8] = br##"<svg width="16" height="16" viewBox="0 0 16 16" fill="none" xmlns="http://www.w3.org/2000/svg">
<rect x="1.5" y="1.5" width="13" height="2" rx="0.8" fill="#232323"/>
<rect x="2.2" y="4.5" width="11.6" height="1.6" rx="0.6" fill="#232323"/>
<rect x="2.2" y="7.1" width="11.6" height="1.6" rx="0.6" fill="#232323"/>
<rect x="2.2" y="9.7" width="11.6" height="1.6" rx="0.6" fill="#232323"/>
<rect x="7.3" y="11" width="1.4" height="2.6" fill="#232323"/>
<circle cx="8" cy="14" r="1.2" fill="#232323"/>
</svg>"##;

const TV_SVG: &[u8] = br##"<svg width="16" height="16" viewBox="0 0 16 16" fill="none" xmlns="http://www.w3.org/2000/svg">
<path fill-rule="evenodd" clip-rule="evenodd" d="M1.2 3.5C1.2 2.67 1.87 2 2.7 2H13.3C14.13 2 14.8 2.67 14.8 3.5V10.5C14.8 11.33 14.13 12 13.3 12H2.7C1.87 12 1.2 11.33 1.2 10.5V3.5ZM2.7 3.5V10.5H13.3V3.5H2.7Z" fill="#232323"/>
<rect x="5" y="13" width="6" height="1.5" rx="0.75" fill="#232323"/>
</svg>"##;

pub const BUILTIN_ICONS: &[(&str, &[u8])] = &[
    ("builtin:bulb", BULB_SVG),
    ("builtin:bulb-off", BULB_OFF_SVG),
    ("builtin:lamp", LAMP_SVG),
    ("builtin:ceiling-light", CEILING_LIGHT_SVG),
    ("builtin:spotlight", SPOTLIGHT_SVG),
    ("builtin:led-strip", LED_STRIP_SVG),
    ("builtin:led-diode", LED_DIODE_SVG),
    ("builtin:plug", PLUG_SVG),
    ("builtin:fan", FAN_SVG),
    ("builtin:thermostat", THERMOSTAT_SVG),
    ("builtin:blinds", BLINDS_SVG),
    ("builtin:tv", TV_SVG),
];

pub const SMART_HOME_PRESETS: &[&str] = &[
    "builtin:bulb",
    "builtin:lamp",
    "builtin:ceiling-light",
    "builtin:spotlight",
    "builtin:led-strip",
    "builtin:led-diode",
    "builtin:plug",
    "builtin:fan",
    "builtin:thermostat",
    "builtin:blinds",
    "builtin:tv",
];

pub fn lookup_builtin(spec: &str) -> Option<&'static [u8]> {
    BUILTIN_ICONS
        .iter()
        .find_map(|&(name, bytes)| (name == spec).then_some(bytes))
}

pub fn icon_handle(spec: &str, size: u16) -> icon::Handle {
    if let Some(bytes) = lookup_builtin(spec) {
        icon::from_svg_bytes(bytes).symbolic(true)
    } else {
        icon::from_name(spec.to_owned())
            .symbolic(true)
            .size(size)
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_builtin_icons_and_presets_resolve_to_valid_svg() {
        for &spec in SMART_HOME_PRESETS {
            assert!(
                lookup_builtin(spec).is_some(),
                "preset {spec} missing from BUILTIN_ICONS"
            );
        }

        for &(name, bytes) in BUILTIN_ICONS {
            let text = std::str::from_utf8(bytes).expect("SVG must be valid UTF-8");
            assert!(
                text.trim_start().starts_with("<svg"),
                "{name} must start with <svg"
            );
            assert!(
                text.trim_end().ends_with("</svg>"),
                "{name} must end with </svg>"
            );
        }
    }
}
