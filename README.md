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

## Bauen, Prüfen & Installieren

```bash
# Formatierung, Clippy und Unit-Tests prüfen
just check

# Release-Binary bauen
just build-release

# Direkt starten (Debug-Logs)
just run

# Lokal nach ~/.local installieren
just install
```

Nach `just install` das Applet in **COSMIC Einstellungen → Desktop → Panel → Applets** hinzufügen (*Home Assistant*).

### Deinstallieren

```bash
just uninstall
```

## RPM-Paket bauen & installieren (Fedora)

Für die dauerhafte, von `dnf` verwaltete System-Installation liegt eine Fedora-RPM-Spec-Datei unter `packaging/cosmic-applet-homeassistant.spec`. `just rpm` erstellt Source- und Vendor-Tarballs (für Offline-Builds) aus dem aktuellen Git-Commit und baut sowohl `.rpm` als auch `.src.rpm`:

```bash
# Einmalig rpm-build installieren
sudo dnf install rpm-build

# RPM und SRPM bauen (Ausgabe unter target/rpm/)
just rpm

# Paket installieren
sudo dnf install target/rpm/RPMS/$(uname -m)/cosmic-applet-homeassistant-*.rpm

# Paket wieder entfernen
sudo dnf remove cosmic-applet-homeassistant
```

## Konfiguration & Dateien

- `cosmic-config` (URL, Favoriten, aktiver Filter, Intervall, TLS-Option):
  `~/.config/cosmic/io.github.ice.CosmicAppletHomeAssistant/v1/`
- Access Token (`0600`):
  `~/.config/cosmic/io.github.ice.CosmicAppletHomeAssistant/token`
- Umgebungsvariable (hat Vorrang vor der Token-Datei):
  `HOMEASSISTANT_TOKEN`

## Lizenz

GPL-3.0-only
