name := 'cosmic-applet-homeassistant'
appid := 'io.github.ice.CosmicAppletHomeAssistant'
prefix := env('PREFIX', env('HOME') / '.local')
rootdir := env('DESTDIR', '')

base-dir := absolute_path(clean(rootdir / prefix))
cargo-target-dir := env('CARGO_TARGET_DIR', 'target')
bin-dst := base-dir / 'bin' / name
desktop-dst := base-dir / 'share' / 'applications' / appid + '.desktop'
metainfo-dst := base-dir / 'share' / 'metainfo' / appid + '.metainfo.xml'
icon-scalable-dst := base-dir / 'share' / 'icons' / 'hicolor' / 'scalable' / 'apps' / appid + '.svg'
icon-symbolic-dst := base-dir / 'share' / 'icons' / 'hicolor' / 'symbolic' / 'apps' / appid + '-symbolic.svg'

# Default recipe builds the release binary
default: build-release

# Clean build artifacts
clean:
    cargo clean

# Compile debug profile
build-debug *args:
    cargo build {{args}}

# Compile release profile
build-release *args:
    cargo build --release {{args}}

# Run formatting, clippy (warnings as errors), and unit tests
check:
    cargo fmt --check
    cargo clippy --all-targets -- -D warnings
    cargo test

# Run tests only
test *args:
    cargo test {{args}}

# Run the applet directly with debug logging
run *args:
    env RUST_LOG=cosmic_applet_homeassistant=debug,warn RUST_BACKTRACE=1 cargo run {{args}}

# Copy pre-built release binary, desktop entry, metainfo, and icons (for packaging/DESTDIR)
install-files:
    install -Dm0755 {{ cargo-target-dir / 'release' / name }} {{bin-dst}}
    install -Dm0644 resources/{{appid}}.desktop {{desktop-dst}}
    install -Dm0644 resources/{{appid}}.metainfo.xml {{metainfo-dst}}
    install -Dm0644 resources/icons/{{appid}}.svg {{icon-scalable-dst}}
    install -Dm0644 resources/icons/{{appid}}-symbolic.svg {{icon-symbolic-dst}}

# Install binary, desktop entry, metainfo, and icons into PREFIX (default ~/.local)
install: build-release install-files
    -gtk-update-icon-cache -f -t {{base-dir / 'share' / 'icons' / 'hicolor'}} 2>/dev/null || true
    -update-desktop-database {{base-dir / 'share' / 'applications'}} 2>/dev/null || true

# Uninstall installed files
uninstall:
    rm -f {{bin-dst}} {{desktop-dst}} {{metainfo-dst}} {{icon-scalable-dst}} {{icon-symbolic-dst}}

# Build an RPM package using cargo-generate-rpm (outputs to target/generate-rpm/)
rpm: build-release
    @PATH="{{env('HOME') / '.cargo' / 'bin'}}:$PATH"; command -v cargo-generate-rpm >/dev/null 2>&1 || { echo "cargo-generate-rpm not found. Install it with: cargo install cargo-generate-rpm"; exit 1; }
    PATH="{{env('HOME') / '.cargo' / 'bin'}}:$PATH" cargo generate-rpm
