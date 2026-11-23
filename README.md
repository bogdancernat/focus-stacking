# Focus Stacker

A GPU-accelerated focus stacking app for macOS on Apple Silicon, written in Rust.
It stacks RAW focus brackets from the Olympus / OM System E-M1 Mark III (`.ORF`).

**Status:** early development. See `PLAN.md` for the roadmap.

## Requirements

- macOS on Apple Silicon (M1 or newer)
- Rust 1.100 or newer (install with [rustup](https://rustup.rs))

## Run

```sh
cargo dev                                    # start the app
RUST_LOG=debug cargo dev                     # with detailed logs
cargo release                                # fastest, for large stacks
```

`cargo dev` and `cargo release` are aliases from `.cargo/config.toml` for
`cargo run -p stack-app` and `cargo run --release -p stack-app`.

## Build and install the Mac app

One command builds the app and installs it into Applications. Run it again after each change:

```sh
scripts/install-app.sh
```

It installs `cargo-packager` the first time if it is missing. The manual steps it runs:

1. Install [`cargo-packager`](https://github.com/crabnebula-dev/cargo-packager), once:

   ```sh
   cargo install cargo-packager --locked
   ```

2. From the repository root, build the release app bundle:

   ```sh
   cargo packager --release                     # builds target/release/Focus Stacker.app
   ```

3. Copy it into Applications. This overwrites an older copy:

   ```sh
   ditto "target/release/Focus Stacker.app" "/Applications/Focus Stacker.app"
   ```

4. Start it from Launchpad, Spotlight or Finder like any other app. To keep it in the Dock,
   right-click its Dock icon while it runs and choose **Options › Keep in Dock**.

Repeat steps 2 and 3 after each change. The app is unsigned, so it only runs on the Mac that built it.

If Finder still shows an old icon after an update, macOS has cached it. Run
`touch "/Applications/Focus Stacker.app"`, or log out and back in.

Logs go to stderr, which macOS discards when the app starts from Finder. To see them, start the binary directly:

```sh
RUST_LOG=debug "/Applications/Focus Stacker.app/Contents/MacOS/stack-app"
```

### App icon

The icon is drawn from Phosphor's `STACK` glyph by `crates/stack-app/assets/icon/render_icon.swift`.
To change it, edit that script and follow the steps in its header comment. They regenerate
`AppIcon.icns` (used by the app bundle) and `app-icon.png` (the Dock icon while the app runs).

## Develop

```sh
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test
```

| Path | Contents |
|---|---|
| `crates/stack-core` | The engine: decoding, grouping, alignment, GPU stacking, export. No GUI code. |
| `crates/stack-app` | The desktop GUI (eframe / egui on wgpu + Metal). |
| `test-images/` | Your own ORF test files. Git-ignored. |
| `PLAN.md` | MVP plan, milestones and design decisions. |
| `CLAUDE.md` | Coding and testing rules for this project. |
