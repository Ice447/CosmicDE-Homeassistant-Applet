# Home Assistant COSMIC Applet

Ein natives Panel-Applet für den **COSMIC Desktop** (Rust + `libcosmic`), mit dem sich Home-Assistant-Entitäten direkt über das Panel anzeigen, filtern, favorisieren und steuern lassen.

## Funktionen

- **Native COSMIC-Integration**: Verwendet `cosmic::applet::run`, `popup_container`, `applet_tooltip`, `cosmic-config`, System-Theme/Farben und Fluent-Lokalisierung (`de` / `en`).
- **Unterstützte Domains**:
  - `light`: Ein/Aus-Toggler sowie Helligkeitsregler (Senden erst beim Loslassen des Sliders)
  - `switch`, `input_boolean`, `fan`, `automation`: Ein/Aus-Toggler
  - `scene`, `script`, `button`: Auslösen / Starten / Drücken
  - `cover`: Öffnen / Stopp / Schließen
  - `lock`: Sperren / Entsperren
  - `climate`: Solltemperatur in 0,5°-Schritten erhöhen/senken
  - `media_player`: Wiedergabe / Pause
  - `sensor`, `binary_sensor`: Kompakte Statusanzeige
- **Favoriten, Suche & Filter**: Favoriten mit Stern anheften, Suche nach Name oder `entity_id`, Filter für Favoriten, Alle, Lichter, Schalter, Klima und Szenen.
- **Dynamische Panel-Buttons & Icon-Anpassung**: Steuerbare Entitäten per Pin als eigene Icon-Buttons ins Panel heften, per Rechtsklick auf das Haupt-Icon einklappen und über den integrierten Icon-Picker (Haupt-Icon & jede Entität) eigene symbolische Icons wählen.
- **Sichere Token-Speicherung**: Der Long-Lived Access Token wird getrennt von der `cosmic-config` (RON) in `~/.config/cosmic/io.github.ice.CosmicAppletHomeAssistant/token` mit Dateirechten `0600` gespeichert (oder aus der Umgebungsvariable `HOMEASSISTANT_TOKEN` gelesen).
- **Automatisches Polling**: Konfigurierbares Aktualisierungsintervall (5–3600 Sekunden).

## Voraussetzungen

- Rust (Edition 2024, z. B. `rustc >= 1.93`) und `cargo`
- `just`
- Entwicklungsbibliotheken für Wayland, `xkbcommon`, `fontconfig`, `freetype2`, `dbus-1`

## Long-Lived Access Token in Home Assistant erstellen

1. In Home Assistant unten links auf das eigene **Profil** klicken.
2. Zum Abschnitt **Langlebige Zugriffstoken** (*Long-Lived Access Tokens*) scrollen.
3. **Token erstellen** wählen, einen Namen vergeben (z. B. `COSMIC Applet`) und den angezeigten Token kopieren.
4. Im Applet unter **Einstellungen** Server-URL (z. B. `http://homeassistant.local:8123`) und Token eintragen und **Speichern & Testen** klicken.

## Bauen, Prüfen & als RPM installieren (Fedora)

Die Installation erfolgt sauber über ein per `cargo-generate-rpm` erzeugtes RPM (`[package.metadata.generate-rpm]` in `Cargo.toml`), damit alle Dateien und Abhängigkeiten von `dnf` verwaltet und rückstandslos deinstalliert werden können:

```bash
# Formatierung, Clippy und Unit-Tests prüfen
just check

# Einmalig cargo-generate-rpm installieren (falls noch nicht vorhanden)
cargo install cargo-generate-rpm

# Release-Binary und RPM bauen (Ausgabe unter target/generate-rpm/)
just rpm

# Paket per dnf installieren
just install-rpm
# bzw. direkt: sudo dnf install target/generate-rpm/cosmic-applet-homeassistant-*.rpm

# Paket wieder sauber entfernen
just uninstall-rpm
# bzw. direkt: sudo dnf remove cosmic-applet-homeassistant

# Direkt starten (Debug-Logs, ohne Installation)
just run
```

Nach der Installation das Applet in **COSMIC Einstellungen → Desktop → Panel → Applets** hinzufügen (*Home Assistant*).

## Konfiguration & Dateien

- `cosmic-config` (URL, Favoriten, aktiver Filter, Intervall, TLS-Option):
  `~/.config/cosmic/io.github.ice.CosmicAppletHomeAssistant/v1/`
- Access Token (`0600`):
  `~/.config/cosmic/io.github.ice.CosmicAppletHomeAssistant/token`
- Umgebungsvariable (hat Vorrang vor der Token-Datei):
  `HOMEASSISTANT_TOKEN`

## Lizenz

GPL-3.0-only
