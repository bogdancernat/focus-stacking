# Focus Stacker

A GPU-accelerated focus stacking app for macOS on Apple Silicon, written in Rust.
It stacks RAW focus brackets from the Olympus / OM System E-M1 Mark III (`.ORF`).

**Status:** early development. See `PLAN.md` for the roadmap.

## Requirements

- macOS on Apple Silicon (M1 or newer)
- Rust 1.100 or newer (install with [rustup](https://rustup.rs))

## Run

```sh
cargo run -p stack-app                       # start the app
RUST_LOG=debug cargo run -p stack-app        # with detailed logs
cargo run --release -p stack-app             # fastest, for large stacks
```

## Install as a Mac app

Needs [`cargo-packager`](https://github.com/crabnebula-dev/cargo-packager): `cargo install cargo-packager --locked`.

```sh
cargo packager --release                     # builds target/release/Focus Stacker.app
ditto "target/release/Focus Stacker.app" "/Applications/Focus Stacker.app"
```

Repeat both steps after each change. The app is unsigned, so it only runs on the Mac that built it.

Logs go to stderr, which macOS discards when the app starts from Finder. To see them, start the binary directly:

```sh
RUST_LOG=debug "/Applications/Focus Stacker.app/Contents/MacOS/stack-app"
```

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
