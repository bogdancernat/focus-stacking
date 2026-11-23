#!/bin/sh
# Builds the `stack-cli` command-line tool in release mode and installs it into ~/.cargo/bin,
# so it runs from any folder. Run it again after each change to update the installed binary.
set -eu

# rustup installs here; a shell started from Finder or an IDE may not have it on PATH.
PATH="$HOME/.cargo/bin:$PATH"

cd "$(dirname "$0")/.."

if ! command -v cargo >/dev/null 2>&1; then
    echo "error: cargo not found. Install Rust from https://rustup.rs first." >&2
    exit 1
fi

# --locked builds with the exact dependency versions in Cargo.lock.
# A --path install always rebuilds, and reuses the workspace's target/ cache.
cargo install --path crates/stack-cli --locked

echo "Installed stack-cli. Try: stack-cli --help"
