# Focus Stacker

A GPU-accelerated focus stacking app in Rust for macOS on Apple Silicon. The first target camera is the Olympus E-M1 Mark III (`.ORF`).
Full plan, milestones and decisions: `PLAN.md`. Read the relevant section before starting a milestone.

## Layout

- `crates/stack-core`: the engine (RAW decoding, grouping, alignment, GPU stacking, export). It has **no GUI dependencies**.
- `crates/stack-app`: the eframe/egui GUI. There is one panel per file in `src/ui/`.
- `test-images/`: real ORF files. They are git-ignored; only `.gitkeep` is committed. Do not read them in bulk.

## Code style

- Optimize for human readability: short functions, descriptive names, no clever one-liners.
- One responsibility per file. Aim for 200 lines or fewer per file.
- Comments explain *why*, not *what*.
- Use `thiserror` in `stack-core` and `anyhow` in `stack-app`.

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
- write golden-image tests or benchmarks (unless asked),
- launch the GUI or process `test-images/` to verify a change (unless asked),
- print large outputs. Filter build and test output to errors only.

**At the end of each milestone or feature**, give the user a short manual test checklist:
1. what to run,
2. what to click,
3. what they should see.

Add `tracing` logs at key steps (files found, groups detected, per-frame timings), so the user can paste relevant log lines back when reporting issues (`RUST_LOG=debug cargo run -p stack-app`).

## Workflow rules

- Do not commit, and do not start implementing a milestone, until the user asks.
- Ask before installing any tool or system dependency.
