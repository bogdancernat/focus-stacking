# Focaccia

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
cargo install-app
```

It works from any folder in the repository, and installs `cargo-packager` the first time
if it is missing. It's an alias for the `install-app` task in `crates/xtask`, which runs these steps:

1. Install [`cargo-packager`](https://github.com/crabnebula-dev/cargo-packager), once:

   ```sh
   cargo install cargo-packager --locked
   ```

2. From the repository root, build the release app bundle:

   ```sh
   cargo packager --release                     # builds target/release/Focaccia.app
   ```

3. Copy it into Applications. This overwrites an older copy:

   ```sh
   ditto "target/release/Focaccia.app" "/Applications/Focaccia.app"
   ```

4. Start it from Launchpad, Spotlight or Finder like any other app. To keep it in the Dock,
   right-click its Dock icon while it runs and choose **Options › Keep in Dock**.

Repeat steps 2 and 3 after each change. The app is unsigned, so it only runs on the Mac that built it.

If Finder still shows an old icon after an update, macOS has cached it. Run
`touch "/Applications/Focaccia.app"`, or log out and back in.

Logs go to stderr, which macOS discards when the app starts from Finder. To see them, start the binary directly:

```sh
RUST_LOG=debug "/Applications/Focaccia.app/Contents/MacOS/stack-app"
```

### App icon

The icon, a round focaccia cut into the blades of a camera aperture, is drawn by
`crates/stack-app/assets/icon/render_icon.swift`.
To change it, edit that script and follow the steps in its header comment. They regenerate
`AppIcon.icns` (used by the app bundle) and `app-icon.png` (the Dock icon while the app runs).

## Install the command-line tool

`stack-cli` runs engine steps without the GUI. One command builds it in release mode and
installs it into `~/.cargo/bin`. Run it again after each change:

```sh
scripts/install-cli.sh
```

It runs `cargo install --path crates/stack-cli --locked`. Afterwards `stack-cli --help`
works from any folder, as long as `~/.cargo/bin` is on your `PATH` (rustup adds it).
To remove it, run `cargo uninstall stack-cli`.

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
| `crates/xtask` | Project tasks behind cargo aliases, such as `cargo install-app`. |
| `test-images/` | Your own ORF test files. Git-ignored. |
| `PLAN.md` | MVP plan, milestones and design decisions. |
| `CLAUDE.md` | Coding and testing rules for this project. |
