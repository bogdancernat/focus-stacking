#!/bin/sh
# Builds "Focus Stacker.app" in release mode and installs it into /Applications.
# Run it again after each change to update the installed app.
set -eu

APP="Focus Stacker.app"

# rustup installs here; a shell started from Finder or an IDE may not have it on PATH.
PATH="$HOME/.cargo/bin:$PATH"

cd "$(dirname "$0")/.."

if ! command -v cargo >/dev/null 2>&1; then
    echo "error: cargo not found. Install Rust from https://rustup.rs first." >&2
    exit 1
fi

if ! command -v cargo-packager >/dev/null 2>&1; then
    echo "cargo-packager not found, installing it (one time only)..."
    cargo install cargo-packager --locked
fi

cargo packager --release
ditto "target/release/$APP" "/Applications/$APP"
# Updates the bundle's date, so Finder and the Dock pick up a changed icon.
touch "/Applications/$APP"

echo "Installed /Applications/$APP"
