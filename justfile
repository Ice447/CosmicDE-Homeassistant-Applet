name := 'cosmic-applet-homeassistant'
cargo-bin := env('HOME') / '.cargo' / 'bin'

# Default recipe builds the release binary
default: build-release

# Clean build artifacts
clean:
    cargo clean

# Compile debug profile
build-debug *args:
    cargo build {{args}}

# Compile release profile (strip local $HOME paths from binary)
build-release *args:
    RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$HOME=/build" cargo build --release {{args}}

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

# Build an RPM package using cargo-generate-rpm (outputs to target/generate-rpm/)
rpm: build-release
    @PATH="{{cargo-bin}}:$PATH"; command -v cargo-generate-rpm >/dev/null 2>&1 || { echo "cargo-generate-rpm not found. Install it with: cargo install cargo-generate-rpm"; exit 1; }
    PATH="{{cargo-bin}}:$PATH" cargo generate-rpm

# Build a DEB package using cargo-deb
build-deb: build-release
    @PATH="{{cargo-bin}}:$PATH"; command -v cargo-deb >/dev/null 2>&1 || { echo "cargo-deb not found. Install it with: cargo install cargo-deb"; exit 1; }
    PATH="{{cargo-bin}}:$PATH" cargo deb

# Build and install the RPM package via dnf
install-rpm: rpm
    sudo dnf install target/generate-rpm/{{name}}-*.rpm

# Uninstall the RPM package cleanly via dnf
uninstall-rpm:
    sudo dnf remove {{name}}
