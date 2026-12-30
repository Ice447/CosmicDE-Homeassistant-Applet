# cosmic-applet-homeassistant

[![Release](https://img.shields.io/github/v/release/Ice447/cosmic-applet-homeassistant?include_prereleases&label=Release&color=007ec6)](https://github.com/Ice447/cosmic-applet-homeassistant/releases)
![COSMIC](https://img.shields.io/badge/COSMIC-Desktop-3ddc84?logo=linux&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-2024-ce422b?logo=rust&logoColor=white)
[![License](https://img.shields.io/badge/License-GPL--3.0-7f52ff)](LICENSE)

A native panel applet for the **COSMIC desktop** (Rust + `libcosmic`) to browse, pin, and control Home Assistant entities directly from the panel.

> [!NOTE]
> **AI Disclaimer:** This project (code, packaging, and documentation) was created with the assistance of AI. It was tested on Fedora Linux (COSMIC) with Home Assistant and is provided **as-is** without warranty under the GPL-3.0-only license. Please review any configuration changes before applying them.

---

## Features

- Native COSMIC integration (`cosmic::applet::run`, `popup_container`, `applet_tooltip`, `cosmic-config`, system theme & accent colors)
- Dynamic pinned entity buttons in the panel that expand to the left of the main icon and collapse cleanly with zero leftover space
- Clear ON/OFF panel state contrast (ON bright, OFF/unavailable dimmed) with explicit `turn_on`/`turn_off` calls, optimistic updates, and stale-poll protection
- Left-click on the main icon opens the menu; right-click or middle-click collapses/expands pinned buttons or triggers a configurable shortcut entity
- Optional row left-click triggering inside the popup
- Built-in visual Icon Picker for the main applet icon and every entity, including bundled COSMIC-style smart-home SVGs (lightbulb on/off, lamp, ceiling light, spotlight, LED strip, LED diode, plug, fan, thermostat, blinds, TV) plus curated system symbolic icons and custom icon names
- Favorites, instant search by friendly name or `entity_id`, and category filters (Favorites, All, Lights, Switches, Climate, Scenes)
- Localized UI via Fluent (`en` / `de`)
- Secure token storage separated from `cosmic-config` (`0600` file or `HOMEASSISTANT_TOKEN` env var)

---

## Supported Domains

| Domain | Popup Controls | Panel / Quick Click |
| :--- | :--- | :--- |
| **`light`** | Toggle, brightness slider *(sent on release)* | Turn on / off |
| **`switch`**, **`input_boolean`**, **`fan`**, **`automation`** | Toggle | Turn on / off |
| **`scene`**, **`script`**, **`button`** | Trigger / Run / Press button | Trigger / Run / Press |
| **`cover`** | Open / Stop / Close buttons + position % | Open / Close |
| **`lock`** | Lock / Unlock button | Lock / Unlock |
| **`climate`** | Current & target temp, ±0.5° step buttons | Turn on / off |
| **`media_player`** | Play / Pause + track title | Play / Pause |
| **`sensor`**, **`binary_sensor`** | State + unit display *(read-only)* | N/A |

---

## Home Assistant Setup

Create a Long-Lived Access Token in Home Assistant before connecting:

1. Click your **profile** at the bottom left in Home Assistant.
2. Scroll to **Long-Lived Access Tokens**.
3. Click **Create Token**, enter a name (e.g., `COSMIC Applet`), and copy the generated token.
4. Open the applet's **Settings**, enter your server URL (e.g., `http://homeassistant.local:8123`) and token, then click **Save & Test**.

---

## Installation

### Fedora (RPM)

```bash
sudo dnf install rust cargo gcc just pkgconf-pkg-config \
  dbus-devel expat-devel fontconfig-devel freetype-devel \
  wayland-devel libxkbcommon-devel
cargo install cargo-generate-rpm

cargo build --release
cargo generate-rpm
sudo dnf install ./target/generate-rpm/cosmic-applet-homeassistant-*.rpm
```

Uninstall:

```bash
sudo dnf remove cosmic-applet-homeassistant
```

### Debian / Ubuntu / Pop!_OS (DEB)

```bash
sudo apt install git gcc curl pkgconf \
  libdbus-1-dev libexpat1-dev libfontconfig-dev libfreetype-dev \
  libwayland-dev libxkbcommon-dev
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"

cargo install cargo-deb
cargo deb
sudo apt install ./target/debian/cosmic-applet-homeassistant_*.deb
```

Uninstall:

```bash
sudo apt remove cosmic-applet-homeassistant
```

### Manual (Other Distros / From Source)

Requires `gcc`, development headers for `dbus-1`, `expat`, `fontconfig`, `freetype2`, `wayland-client`, and `xkbcommon`, plus a recent Rust toolchain (edition 2024, recommended via [rustup.rs](https://rustup.rs/)).

```bash
cargo build --release

install -Dm0755 target/release/cosmic-applet-homeassistant ~/.local/bin/cosmic-applet-homeassistant
install -Dm0644 resources/io.github.ice.CosmicAppletHomeAssistant.desktop ~/.local/share/applications/io.github.ice.CosmicAppletHomeAssistant.desktop
install -Dm0644 resources/io.github.ice.CosmicAppletHomeAssistant.metainfo.xml ~/.local/share/metainfo/io.github.ice.CosmicAppletHomeAssistant.metainfo.xml
install -Dm0644 resources/icons/io.github.ice.CosmicAppletHomeAssistant.svg ~/.local/share/icons/hicolor/scalable/apps/io.github.ice.CosmicAppletHomeAssistant.svg
install -Dm0644 resources/icons/io.github.ice.CosmicAppletHomeAssistant-symbolic.svg ~/.local/share/icons/hicolor/symbolic/apps/io.github.ice.CosmicAppletHomeAssistant-symbolic.svg
```

Uninstall:

```bash
rm -f ~/.local/bin/cosmic-applet-homeassistant \
      ~/.local/share/applications/io.github.ice.CosmicAppletHomeAssistant.desktop \
      ~/.local/share/metainfo/io.github.ice.CosmicAppletHomeAssistant.metainfo.xml \
      ~/.local/share/icons/hicolor/scalable/apps/io.github.ice.CosmicAppletHomeAssistant.svg \
      ~/.local/share/icons/hicolor/symbolic/apps/io.github.ice.CosmicAppletHomeAssistant-symbolic.svg
```

After installing, add **Home Assistant** in **COSMIC Settings → Desktop → Panel → Applets** (restart COSMIC Settings if it was already open).

---

## Notes

- **Configuration (`cosmic-config`):** Stored under `~/.config/cosmic/io.github.ice.CosmicAppletHomeAssistant/v1/` (URL, favorites, pinned panel buttons, click actions, custom icons, filter, refresh interval, TLS setting).
- **Access token:** Stored separately at `~/.config/cosmic/io.github.ice.CosmicAppletHomeAssistant/token` with owner-only permissions (`0600`). Setting the `HOMEASSISTANT_TOKEN` environment variable overrides the file.
- **Self-signed HTTPS:** Can be enabled in Settings for trusted local instances only.
- **Custom icons:** Open the Icon Picker via the graphics icon in the popup header, or right-click any entity row to change its icon directly.
- **Package removal:** Uninstalling the RPM/DEB removes all system files cleanly (including empty doc/license directories), while leaving your personal configuration under `~/.config/cosmic/` intact.
- **Development checks:** Run `just check` (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`) or `just run` for debug logs.

---

## License

Licensed under **GPL-3.0-only**. See [LICENSE](LICENSE) for details.
