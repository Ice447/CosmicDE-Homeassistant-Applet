app-title = Home Assistant
tooltip-unconfigured = Home Assistant (not configured)
tooltip-connecting = Home Assistant (connecting...)
tooltip-connected = Home Assistant
tooltip-error = Home Assistant (error)

status-unconfigured = Not configured
status-connecting = Connecting…
status-connected = Connected
status-error = Connection error

action-refresh = Refresh
action-settings = Settings
action-back = Back
action-cancel = Cancel
action-save-test = Save & Test
action-open-settings = Open Settings
action-testing = Testing…

search-placeholder = Search entities…

filter-favorites = Favorites
filter-all = All
filter-lights = Lights
filter-switches = Switches
filter-climate = Climate
filter-scenes = Scenes

empty-favorites = No favorites yet. Star an entity from another filter to pin it here.
empty-entities = No matching entities found.
empty-unconfigured = Configure your Home Assistant server URL and Long-Lived Access Token in Settings.

entity-unavailable = Unavailable
entity-brightness = Brightness
entity-trigger = Trigger
entity-run = Run
entity-press = Press
entity-lock = Lock
entity-unlock = Unlock
entity-locked = Locked
entity-unlocked = Unlocked
entity-open = Open
entity-stop = Stop
entity-close = Close
entity-play-pause = Play/Pause
entity-favorite-add = Add to favorites
entity-favorite-remove = Remove from favorites
entity-panel-pin = Pin button to panel
entity-panel-unpin = Remove button from panel
panel-buttons-collapse = Collapse panel buttons
panel-buttons-expand = Expand panel buttons

icon-picker-title = Customize Icons
icon-picker-main-target = Main Icon
icon-picker-custom-label = Custom symbolic icon name
icon-picker-custom-placeholder = e.g. user-home-symbolic
icon-picker-apply = Apply
icon-picker-reset = Reset to default
icon-picker-hint = Tip: Right-click any entity in the list to customize its icon.

settings-title = Connection Settings
settings-behavior-title = Panel & Click Behavior
settings-secondary-click-label = Right-click on main icon
settings-secondary-click-none = No action
settings-secondary-click-shortcut = Trigger entity
settings-secondary-click-collapse = Collapse buttons
settings-secondary-click-hint = Left-click on the main icon always opens the menu; right-click or middle-click runs this action.
settings-shortcut-entity-label = Shortcut entity ID
settings-shortcut-entity-placeholder = e.g. light.desk or scene.evening
settings-click-row-label = Left-click on entity triggers it
settings-click-row-hint = Clicking an entity's icon or name toggles or runs its default action.
settings-url-label = Server URL
settings-url-placeholder = http://homeassistant.local:8123
settings-token-label = Long-Lived Access Token
settings-token-placeholder = Paste token from Home Assistant profile
settings-token-hint = Stored locally with owner-only permissions (0600), or via HOMEASSISTANT_TOKEN.
settings-refresh-label = Refresh interval (seconds)
settings-refresh-placeholder = 30
settings-invalid-certs-label = Allow self-signed TLS certificates
settings-invalid-certs-hint = Only enable for trusted local HTTPS instances.
settings-test-ok = Connected.
settings-err-url = Please enter a valid http:// or https:// URL.
settings-err-token = Please enter a Long-Lived Access Token.
settings-err-refresh = Refresh interval must be a number between 5 and 3600.

error-missing-config = Server URL or access token is missing.
error-unauthorized = Authentication failed (401). Check your access token.
error-invalid-url = Invalid server URL: { $url }
error-network = Network error: { $msg }
error-http = HTTP error { $status }: { $msg }
error-parse = Failed to parse response: { $msg }
