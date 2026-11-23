# Focus Stacker

A GPU-accelerated focus stacking app in Rust for macOS on Apple Silicon. The first target camera is the Olympus E-M1 Mark III (`.ORF`).
Full plan, milestones and decisions: `PLAN.md`. Read the relevant section before starting a milestone.

## Layout

- `crates/stack-core`: the engine (RAW decoding, grouping, alignment, GPU stacking, export). It has **no GUI dependencies**.
- `crates/stack-app`: the eframe/egui GUI. There is one panel per file in `src/ui/`.
- `crates/stack-cli`: the `stack-cli` binary, for running engine steps without the GUI. One subcommand per file.
- `crates/xtask`: project tasks behind the aliases in `.cargo/config.toml` (`cargo install-app`). One task per file.
- `test-images/`: real ORF files. They are git-ignored; only `.gitkeep` is committed. Do not read them in bulk.

## Building blocks (reuse these, don't reinvent them)

- **`stack_core::LinearImage`** is the single in-memory image format: linear RGBA `f32`, sized by `ImageSize`.
  It deliberately has no `Clone`.
- **`stack_core::JobContext`** is passed to every long-running core function.
  - Call `report(Progress::new(stage, done, total))` as work advances.
  - Call `check_cancelled()?` between frames.
- **`BackgroundJob<T>`** (`stack-app/src/background_job.rs`) runs such a function on its own thread.
  - The UI calls `poll()` once per frame and drops the job when it returns `Some`.
  - A `Cancelled` error means the user stopped the job. Show it as information, not as an error.
- **Errors in the UI** go into `StackerApp::last_error`, which the toast over the viewer displays.

## Code style

Follow the `beautiful-rust:rust-best-practices` skill. The rules below are this project's specifics.
Where the two conflict, this file wins, especially on testing.

### General

- Optimize for human readability: short functions, descriptive names, no clever one-liners.
- Write Rust-shaped code. Don't use `Manager`, `Helper` or `Util` types, and don't fake inheritance.
- One responsibility per file. Aim for 200 lines or fewer per file.
- Name a leaf module after its main item (`ShotGroup` lives in `shot_group.rs`).
  A `mod.rs` file contains only `mod` declarations and re-exports.
- Put a `//!` doc comment at the top of every module.
- Put a `///` doc comment on every `pub` item in `stack-core`:
  - start with a one-line summary,
  - add `# Errors` and `# Panics` sections where they apply.
- `//` comments explain *why*, not *what*.
- Turn magic numbers into named constants, with a doc comment saying where the value comes from.
  Example: `const DRIVE_MODE_TAG: u16 = 0x0600;`

### Two crates, two styles

- **`stack-core` is library-style.**
  - Errors are `thiserror` enums, one per module (e.g. `DecodeError`, `GroupingError`).
  - Error `Display` messages are lowercase, with no trailing punctuation.
  - Wrap underlying causes with `#[source]` or `#[from]`.
  - Never use `anyhow` or `String` as an error type here.
  - Keep items private by default. Widen to `pub(crate)` before `pub`.
- **`stack-app` is application-style.**
  - Use `anyhow` with `.context("...")` for errors.
  - Use concrete types. No speculative generics or traits.

### Types

- Model the domain with types:
  - Use enums instead of booleans or magic integers.
    Example: `DriveMode::FocusBracket { shot: ShotNumber }`, not a raw `[u16; 6]`.
  - Use newtypes for values that are easy to mix up, such as a shot number versus a file index.
  - Parse raw metadata into these types once, at the boundary.
- **No `bool` parameters.** Use a two-variant enum instead, e.g. `ColorSpace::Linear` / `ColorSpace::Srgb`.
- Use `Option` for absence, never sentinel values.
  Use `PathBuf` / `&Path` for paths and `Duration` for time spans.
- **Derives:**
  - Small types derive `Debug`, `Clone` and `PartialEq`, plus `Copy`, `Eq`, `Hash` and `Default` where they fit.
  - **Image buffers** get a hand-written `Debug` that prints only the size and format, never pixel data. Never derive `Copy` on them.
- Settings structs have public fields and implement `Default`, so callers can write `..Default::default()`.

### Ownership and memory

A 20 MP frame is about 320 MB, so memory discipline matters.

- **Never clone a frame or pixel buffer.** Move it, or borrow it as `&[f32]` / `&mut [f32]`.
  Any `.clone()` on large data needs a comment explaining why.
- Take the most general borrowed type:
  - `&Path`, not `&PathBuf`
  - `&str`, not `&String`
  - `&[T]`, not `&Vec<T>`
- Take a parameter by value (`T`) only when the function stores or consumes it.
- Reuse buffers in per-frame loops instead of allocating new ones each iteration.
- Don't clone just to satisfy the borrow checker.
  Restructure instead: use a block, `std::mem::take`, or split the struct.

### Errors and panics

- No `unwrap()` outside tests.
  Use `expect("reason")` only for genuine invariants, and include the relevant values in the message.
- Bad input is always an `Err`, never a panic. Examples: a corrupt ORF, an unsupported camera, a missing tag.
  One bad file must never crash the app; the UI shows the error instead.
- Use pattern matching (`let Some(x) = ... else { ... };`), never check-then-unwrap.

### GPU (wgpu and WGSL)

- One WGSL shader per file, in `stack-core/src/gpu/shaders/`, loaded with `include_str!`.
- Structs that are shared with WGSL must:
  - use `#[repr(C)]` and derive `bytemuck::Pod` and `bytemuck::Zeroable`,
  - be padded to WGSL alignment rules,
  - have a comment naming the matching WGSL struct.

  Keep the Rust and WGSL definitions in sync.
- No `unsafe` and no `transmute`. Use `bytemuck` for byte casts.

### Concurrency

- Long work (decoding, alignment, stacking) runs on a worker thread.
  - It talks to the UI only through channels: progress, results and cancel.
  - It never shares state with the UI through a `Mutex`.
  - Call `ctx.request_repaint()` after sending a message, so the UI updates.
- Use `rayon` for CPU data parallelism.
  `stack-core` never spawns raw threads; the app decides how threads are used.

### Misc

- **Imports:** one `use` per module path. Import types directly. Call free functions through their module (`fs::read`).
  No glob imports, except `use super::*` in tests.
- **Logging:** use `tracing` only. No `println!` or `dbg!` in committed code.
- **Iterators:** use iterator chains for short pipelines, and plain `for` loops when the body is long.
- **Dependencies:**
  - Use the crates listed in `PLAN.md`. Ask before adding any other.
  - Declare each version once, in the root `[workspace.dependencies]`. Crates then use `name.workspace = true`.
  - When `stack-core` adds `wgpu`, use the exact version eframe uses (`cargo tree -i wgpu`), so the GPU device can be shared.
- **Lint suppression:** use `#[expect(clippy::name, reason = "...")]` on the narrowest item. Never use `#[allow]`.

## Testing policy: keep it minimal

The user tests end-to-end functionality by hand and reports feedback. Spend as few tokens on testing as possible.

**After every change, run only these checks, quietly:**

```sh
cargo fmt --all
cargo clippy --all-targets -q -- -D warnings 2>&1 | grep -E "^(error|warning)" -A 6 | head -40
```

**Unit tests:** write them only for small, pure logic, where bugs are subtle and hard to spot by hand:
- maker-note and EXIF parsing,
- stack-grouping rules,
- transform and alignment math.

Use tiny synthetic inputs built in code, never the real ORF files. Run only the affected tests, e.g. `cargo test -q -p stack-core grouping`.

**Don't:**
- write tests for UI, GPU shaders, RAW decoding or whole pipelines,
- write golden-image tests, benchmarks, fuzzing or Miri runs (unless asked),
- launch the GUI or process `test-images/` to verify a change (unless asked),
- print large outputs. Filter build and test output to errors only.

**At the end of each milestone or feature**, give the user a short manual test checklist:
1. what to run,
2. what to click,
3. what they should see.

Add `tracing` logs at key steps (files found, groups detected, per-frame timings), so the user can paste relevant log lines back when reporting issues (`RUST_LOG=debug cargo run -p stack-app`).

## Before handing back code

1. Run `cargo fmt` and `cargo clippy` (commands above), then any affected unit tests.
2. Check that:
   - there is no `unwrap()` outside tests,
   - no large buffer is cloned,
   - there are no `bool` parameters,
   - every `pub` item in `stack-core` has docs,
   - every file is under about 200 lines.

## Workflow rules

- Work one task at a time from `TASKS.md`, only the task the user names. When it is committed, tick its box in the same commit.
  Don't drift into the next task. If a task turns out bigger than its size, stop and propose a split.
- Do not commit, and do not start implementing a milestone, until the user asks.
- Ask before installing any tool or system dependency.
