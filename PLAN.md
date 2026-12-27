# Focaccia — MVP Plan

A GPU-accelerated desktop app, written in Rust, for focus stacking RAW files.
First target: **macOS on Apple Silicon (M1 Max and newer)** and the **Olympus / OM System E-M1 Mark III** (`.ORF`).

---

## 1. MVP goal

Open a folder of E-M1 III `.ORF` files (a whole card dump is fine), then:

1. **auto-detect the focus stacks** in it and pick one,
2. align its frames (works for **tripod and handheld** shots),
3. stack them on the GPU (**3 to 100+ frames**),
4. preview the result (zoom and pan),
5. export a **16-bit sRGB TIFF** (lossless Deflate compression, embedded sRGB ICC profile).

---

## 2. Libraries

All are well-known, actively maintained crates.

| Need | Crate | Why |
|---|---|---|
| GUI | `eframe` / `egui` (wgpu backend) | The simplest mature Rust GUI. It renders through Metal on macOS. |
| Icons and font | `egui-phosphor`, Geist font (embedded) | A consistent icon set and a clean, readable UI font. Geist, by Vercel, uses the free OFL license. |
| GPU compute | `wgpu` + WGSL shaders | Metal backend. Stacking opens its own device on egui's adapter: sharing egui's device lets a stack's submissions crash a window resize (`Surface::configure` needs the device idle). |
| RAW decoding | `rawler` (from the dnglab project) | Pure Rust. Supports Olympus ORF, including the E-M1 III. Handles demosaic, white balance and color matrix. |
| Images / export | `image`, `tiff` | Standard. 16-bit TIFF output. |
| Linear algebra | `nalgebra` | Transforms, homography solving and least squares for alignment. |
| Feature detection | `imageproc` | FAST corners and BRIEF descriptors for coarse handheld alignment. |
| File dialogs | `rfd` | Native macOS file picker. |
| Command line | `clap` (derive) | The standard Rust argument parser. Used by the `stack-cli` tool for testing and debugging. |
| CPU parallelism | `rayon` | Thumbnails, decoding and alignment estimation. |
| GPU data casting | `bytemuck` | Standard companion to wgpu. |
| Errors | `anyhow` (app), `thiserror` (core) | Standard. |
| Logging | `tracing`, `tracing-subscriber` | Standard. |

There are no C or C++ dependencies. `opencv` is kept in reserve as a fallback for alignment (see the Risks section).

---

## 3. Architecture

A Cargo workspace with two crates:

```
focus-stacking/
├─ crates/
│  ├─ stack-core/            # Library. No GUI. Testable and usable from a CLI.
│  │  └─ src/
│  │     ├─ job/             cancel_token.rs, progress.rs, job_context.rs   ✅ foundation
│  │     ├─ raster/          image_size.rs, linear_image.rs                 ✅ foundation
│  │     ├─ raw/             decode.rs, thumbnail.rs
│  │     ├─ grouping/        metadata.rs, olympus_makernote.rs, detect.rs
│  │     ├─ gpu/             context.rs, focus_measure.rs, blend.rs, warp.rs, shaders/*.wgsl
│  │     ├─ align/           features.rs, ransac.rs, refine.rs, transform.rs
│  │     ├─ stack/           pipeline.rs
│  │     └─ export/          tiff.rs
│  └─ stack-app/             # Binary. eframe GUI plus a small CLI mode.
│     └─ src/
│        ├─ main.rs
│        ├─ app.rs           app state
│        ├─ background_job.rs  runs work off the UI thread: progress, result, cancel   ✅ foundation
│        └─ ui/              file_list.rs, preview.rs, settings.rs, status_bar.rs
└─ PLAN.md
```

### Code style rules

- One responsibility per file. Aim for **≤ 200 lines per file**.
- Short functions with descriptive names. No clever one-liners.
- Comments explain *why*, not *what*.
- `stack-core` never depends on GUI crates.
- `cargo fmt` and `cargo clippy -- -D warnings` must pass.

---

## 4. Processing pipeline (streaming)

A 20 MP frame (5184 × 3888) is about **320 MB** as RGBA f32, so 50 frames held at once would need about 16 GB.
To avoid that, the pipeline **streams one frame at a time** and only keeps accumulators in memory.

```
survey, for each frame (decode of frame N+1 overlaps work on frame N):
    1. decode ORF → linear RGB f32          (CPU, rawler)
    2. estimate transform to reference      (CPU, downscaled grayscale)
    3. warp frame                           (GPU)
    4. sharpness: Laplacian, then Gaussian
       smoothing; its argmax is the depth map (GPU)
    5. focus score at 1/4 size: squared contrast against local brightness, so blurred
       highlights don't pass for detail; keep the best frame per pixel (GPU)
then the focus guide: drop outliers and unclear pixels, fill them from around (CPU)
fuse, for each frame, decoded again:
    6. warp with the transform from step 2  (GPU)
    7. pyramid fusion                        (GPU)
       build the frame's Laplacian pyramid in place, scaled by a gain that matches its
       brightness to the reference's; per detail level and pixel keep the frame with
       the strongest 3×3 contrast against local brightness (the two finest levels: a
       soft maximum, so noise averages out); average the top.
       Only frames within about 3 to 5 of the guide's compete at a pixel, so far
       defocused highlights can't leave a glow around bright objects
finish:
    collapse the pyramid → clamp to the colours the frames in focus show, since bands
    from different frames can add up to less than black → scale to the frames' average brightness → crop to valid area
    → preview texture → read back for export
```

The second decode adds about 15% to the time: aligning takes most of it.
GPU memory stays around 1.8 GB however many frames are in the stack.
wgpu's default 256 MB buffer limit is raised to the adapter's real limits, or textures are used instead.

### Large stacks (100+ frames)

The E-M1 III can shoot up to 999 frames in Focus Bracketing mode, so 100-frame stacks must be routine.

- **Memory:** the streaming design keeps RAM and GPU memory roughly constant, whether a stack has 15 frames or 100.
- **Throughput:** decode several frames in parallel with `rayon`. Each Olympus file decodes mostly on one core, so the speed-up comes from decoding many files at once on the 8 performance cores. Alignment estimation runs in parallel too.
- **Rough target:** under 1 minute for 100 frames of 20 MP on an M1 Max. This is an estimate, checked through the per-frame timing logs from M3 onward.
- **Alignment drift:** chaining 100 neighbour transforms accumulates small errors.
  Mitigation: use the chained transform only as the starting guess, then refine each frame directly against the reference.
- **Disk:** about 2 GB of ORFs per 100-frame stack. No extra disk is needed for the MVP.
  The retouch brush (M13) needs none either: it keeps each frame's transform and brightness, and decodes and
  places a frame again when it is painted from.

---

## 5. Stack auto-grouping

A folder or card dump can hold many stacks, plus unrelated single shots.
The app splits the files into groups automatically.

**MVP rule: metadata only.** Only files whose maker notes say "focus bracketing" can be stacked.
There is no guessing from image content. Timestamps only decide whether a gap in the shot numbers is one of
missing frames or the start of another stack.

| File kind | What the app shows | Can stack? |
|---|---|---|
| Bracketed frames (valid `DriveMode`) | Grouped into a **stack** | Yes (2+ frames) |
| Single shot, or any file without bracketing metadata | Listed under **Single images** | No, **preview only** |
| File that fails to decode | Listed with an error | No |

**Olympus maker-note tags.** Confirmed on real E-M1 III files (`test-images/`):

- Maker note → `CameraSettings` IFD (`0x2020`) → `DriveMode` (`0x0600`), six `u16` values.
- Single shot: `[0, 0, 0, 0, 0, 1]`. The first value 0 means "single".
- Focus bracketing: `[5, N, 64, 0, 4, 35]`. **N is the shot number (1, 2, 3, ...).**
- A frame counts as focus-bracketed only when value 0 is `5` **and** bit 6 (`64`) of value 2 is set.
  Value 5 most likely means "bracketing" in general, so the `64` flag is what separates focus bracketing from exposure bracketing.
  **To verify** with an exposure-bracketing sample.
- Rule: files are first sorted by capture time, then file name. A new group starts when N doesn't rise,
  or when it skips numbers and more time passed than the missing shots take (2 s each, plus their exposure).
- `StackedImage` (`0x0804`) is `[0, 0]` when in-camera stacking is off.
- The stack size is not stored in the tags. It is known once the next group starts or the files run out.
- `SubSecTimeOriginal` is empty, so timestamps only have 1-second resolution.

**Edge cases:**

- **Missing frame** (e.g. one deleted on the camera): the shot counter jumps, but the stack stays whole.
  Two stacks could only join if the second lost its first frames, goes on counting above the first's last shot and
  was taken seconds after it. The UI shows a warning when a stack doesn't start at shot 1.
- **In-camera stacked JPEG** (from the Focus Stacking mode): it is not an ORF, so it isn't grouped. Using it as a before/after comparison is post-MVP.
- Sorting by capture time before file name handles the camera's file counter wrapping around (e.g. `9999` → `0001`).

**Implementation:** `rawler` reads image data but probably not every Olympus maker-note tag.
If so, a small dedicated maker-note parser (`olympus_makernote.rs`, about 150 lines) reads only the tags we need.

---

## 6. Alignment (tripod and handheld)

Handheld stacks have larger shifts, rotation and slight perspective change.
Focus breathing also changes scale from frame to frame.

The plan:

1. **Reference frame:** the middle of the stack, which minimizes the maximum misalignment.
2. **Chain to neighbours:** align each frame to its *neighbour*, not directly to the reference, and compose the transforms.
   Neighbouring frames look similar because their focus is close, so matching is more reliable.
3. **Coarse estimate:** match FAST corners and BRIEF descriptors on a 1/4-scale grayscale image, then fit a **homography** with RANSAC.
4. **Fine refinement:** use ECC-style gradient descent on an image pyramid. This gives sub-pixel accuracy.
5. **Tripod shortcut:** if the coarse estimate is nearly identity plus scale, use a similarity transform. This is faster and more stable.
6. **Crop** the result to the area that every frame covers.

Known limit: handheld **parallax** (near and far objects shifting differently) cannot be fixed by one global transform.
Local or mesh warping is a post-MVP item.

---

## 7. UI direction

### Layout: a single workspace

Everything is on one screen, like Helicon Focus. The image fills the whole window as a
canvas; the panels float over it as rounded glass, clear of the window's edges, and a
zoomed image can be panned under them, blurred through the glass:

```
╭ Library ─────╮ ╭──── Viewer toolbar ────╮ ╭ Inspector ───╮
│ ▾ Stack A 20 │ │[Fit][100%] Frame│Result│ │ Align   [✓]  │
│ ▸ Stack B 20 │ ╰────────────────────────╯ │ Blur    [3]  │
│ ─ Singles  1 │                            │              │
│              │           image            │ Output       │
│              │                            │ 16-bit TIFF  │
│              │ ╭────────────────────────╮ │              │
│              │ │ ▢▢▢▣▢▢▢▢▢  filmstrip   │ │ [  Stack  ]  │
╰──────────────╯ ╰────────────────────────╯ ╰──────────────╯
╭─────────────────────────────────────────────────────────╮
│ GPU: M1 Max · Stacking 12/20 ███████░░░ · errors        │
╰─────────────────────────────────────────────────────────╯
```

egui cannot blur what is already drawn, but only the image lies under a panel, so each
panel draws a small, pre-blurred copy of the image lined up with it, under a translucent tint.

| Area | Contents |
|---|---|
| **Library** (left) | An Add Folder button. **Folders**: each with what it held when last shown ("12 stacks · 8 stacked · 3 exported"). Once one is shown, they fold into its row; clicking it unfolds them over the stacks to switch. **Stacks**, the panel's only scroll area: the result's thumbnail once stacked, else the first frame, with a badge for stacked, exported or out of date, the frame count, and a warning badge when one applies. **Single images**: preview only. **Unreadable files**. |
| **Viewer** (centre) | A toolbar with a grid switch, Fit and 100%. Zoom and pan. Shows the picked frame, the result or the depth map; <kbd>Space</kbd> and <kbd>D</kbd> switch between them. The **live result** while stacking. <kbd>G</kbd> or the grid switch shows the **grid** instead: the shown folder's stacks as big tiles (result or first frame, title, frame count, badge), following the library's filter, while the filmstrip hides; a toolbar slider sets the tile size. Clicks select as in the library; a double-click or <kbd>Return</kbd> opens the stack. Several selected stacks or single images show as a **pile** of prints, with buttons to stack or delete them. |
| **Inspector** (right) | Details of the selection (frame count, capture time, exposure, result size; a summary when several stacks are selected), stack settings, output settings, and at the bottom one **action row** for the selected stacks: a wide accent button for the next step (Stack, Export…, or Restack when the result is out of date) and a square icon button for the other. Stacking never saves files; Export does, for one stack or many. While stacking, progress and Cancel take its place. |
| **Filmstrip** (bottom) | Thumbnails of the selected stack's frames in shot order, then an accent arrow and the **Result** and **Depth** tiles once the stack has them. Click one to view it; the shown one is highlighted. <kbd>Cmd</kbd>- and <kbd>Shift</kbd>-clicks select several frames, and <kbd>X</kbd> or a right-click excludes or includes them all. The same menu moves them to the Trash. |
| **Status bar** | The GPU in use, job progress and the latest error. |

### Look

- **Dark neutral gray theme**, standard for photo editors. Gray has no color cast, so it doesn't distort how you judge color and brightness.
- **One accent color**, used for selection, the primary button and progress.
- **Font:** Geist by Vercel (OFL license), embedded in the app as one variable font.
- **Icons:** Phosphor, via `egui-phosphor`.
- All colors and spacing are named constants in a single file, `ui/theme.rs`.

### Interaction

- **Live result:** while stacking, the viewer refreshes the running result every few frames (at most about twice per second).
  You see sharpness spread through the image and can cancel early if something looks wrong.
- **Drag and drop** a folder onto the window to open it.
- **Keyboard shortcuts:**

| Key | Action |
|---|---|
| <kbd>Cmd</kbd>+<kbd>O</kbd> | Open folder |
| <kbd>←</kbd> / <kbd>→</kbd> | Previous / next frame (scrub through focus) |
| <kbd>Space</kbd> | Switch between Result and Frame |
| <kbd>D</kbd> | Show the depth map |
| <kbd>G</kbd> | Switch between the image and the grid of stacks |
| Arrows / <kbd>Return</kbd> | In the grid: move through the stacks in reading order / open the shown one |
| <kbd>F</kbd> / <kbd>1</kbd> | Fit to window / 100% |
| <kbd>Cmd</kbd>+<kbd>Enter</kbd> | Stack |
| <kbd>Delete</kbd> | Move the selected single images, or several selected stacks or frames, to the Trash, once confirmed |
| <kbd>Cmd</kbd>+<kbd>A</kbd> | Select every stack shown, or every single image while one is shown |
| <kbd>Esc</kbd> | Cancel |
| <kbd>Cmd</kbd>+<kbd>E</kbd> | Export |

**Not in the MVP:** a native macOS menu bar (`muda`), a before/after slider and a light theme.

---

## 8. Milestones

| # | Deliverable | Done when |
|---|---|---|
| **M0** ✅ | Workspace, fmt and clippy set up, empty eframe window | The window opens. |
| **M1** | Open a folder, **auto-group it into stacks from metadata**, show stacks and single images with thumbnails (from embedded JPEG previews), decode any ORF to the preview | `test-images/` shows 2 stacks of 20 plus 1 single image (preview only), with correct colors. |
| **M2** | **CPU reference stacker** via the CLI, no alignment | The tripod set stacks correctly. This becomes the correctness baseline. |
| **M3** | Port the focus measure and blend to wgpu compute | The GPU export looks the same as the CPU export (the user compares them by eye) and is much faster. |
| **M4a** | Similarity alignment (scale, translation, rotation) | The tripod set shows no halos from focus breathing. |
| **M4b** | Feature-based homography, RANSAC and ECC refinement, neighbour chaining | The handheld set stacks without ghosting. |
| **M5** | GUI wiring: run, progress bar, cancel, zoom and pan the result, depth-map view, 16-bit TIFF export | Works end to end in the app. |
| **M6** | Pyramid fusion (PMax-style) on the GPU, as the default blend. The weighted average was removed later; only the CPU reference keeps it | In-focus edges have no blurred outline, matching Affinity's focus merge. |
| **M7** | Workflow: results cached on disk, Stack All, EXIF in the exported TIFF, frame exclusion, card-dump subfolders | A card dump stacks in one click into Lightroom-ready TIFFs, and memory stays flat. |

### Test data

Test files live in `test-images/`. The folder is committed (via `.gitkeep`), but its contents are git-ignored.

Current contents (41 ORFs, E-M1 III, tripod, focus step 1, f/2.8, ISO 200):

| Files | Contents |
|---|---|
| `E0136571` | Single shot, taken before bracketing was enabled. It must be **ignored** by grouping. |
| `E0136572`–`E0136591` | Stack A: 20 frames, 1/5 s |
| `E0136592`–`E0136611` | Stack B: 20 frames, 1/8 s |

Still needed: a **handheld** set for M4b.
These files are used by the user for manual end-to-end testing (see the testing policy in `CLAUDE.md`).

---

## 9. Risks

| Risk | Mitigation |
|---|---|
| Handheld alignment isn't robust enough | Neighbour chaining plus ECC refinement. Fallback: the `opencv` crate (heavy C++ dependency, installed with Homebrew). |
| Alignment drift over 100+ frames | Chained transforms are only a starting guess; each frame is refined against the reference. |
| Other cameras or firmware write different bracketing tags | The MVP targets the E-M1 III only. Other cameras get their own tag readers, or the post-MVP manual grouping. |
| Weighted-average blending gives soft edges or halos | Pyramid fusion (M6) is the default blend. |
| rawler's color differs from Olympus or Lightroom rendering | Accept it for the MVP. Later, add DNG export so the user's own RAW editor does the color work. |
| Large stacks exceed memory | The streaming design keeps memory roughly constant. |

---

## 10. Nice-to-haves (post-MVP)

### Stacking quality
- **Edge-aware depth-map smoothing** (guided filter): removes speckle and halos around high-contrast edges.
- **Retouch brush**: done in M13. Strokes copy pixels from one frame, placed on the result again when it is picked.
  The retouched 128 px tiles are kept beside the cached result, which itself never changes.
  While retouching, the brush previews the source frame, an overlay made from the depth map shows where that frame is
  in focus, and Erase outlines what differs from the result. The brush is sized in screen points, so zooming in
  paints finer.
- **Last green traces on shiny edges**: clamping to the frames' colours removes most of the tint fusion adds beside
  highlights. A faint green line can remain along bright metal rims, such as the pendant's in stack 18.
- **Motion and ghost handling**: detect pixels that move between frames (leaves, insects) and take each one from a single frame.
- **Brightness and flicker normalization**: correct per-frame exposure differences from flash or changing light.
- **Local or mesh warping**: fixes handheld parallax.

### Workflow
- **Manual stacks**: let the user build a stack by hand from any files: select, split, merge, exclude frames. This covers files without bracketing metadata (other cameras, manual focus bracketing).
- **Heuristic grouping**: suggest stacks for files without metadata, using time gaps, matching exposure settings and thumbnail similarity.
- **In-camera stack comparison**: detect the camera's own stacked JPEG and offer it as a before/after view.
- **Focus-gap warning**: detect depth zones where no frame is sharp (blurry bands in the result) and suggest a smaller focus step for next time.
- **Auto-trim useless frames**: drop frames that contribute no sharp pixels, e.g. extra shots focused past the subject. This speeds up long stacks.
- **Batch processing**: queue many stacks and run them overnight.
- **Watch folder / live stacking**: stack while you shoot, either tethered or with the card in a reader.
- **Fast proxy preview**: stack at 1/4 resolution in seconds, then render full resolution.
- **Frame inspector**: per-frame focus heatmap. Exclude bad frames (blur, flash misfire) with one click.
- **Project files**: save and reopen a session (`serde` + RON), including frame selection, settings and retouch strokes.
- **Before/after slider** and a **1:1 loupe**.

### Output and integration
- **Linear DNG export**: keeps full RAW editing latitude in Lightroom or Capture One.
- **Wide-gamut output**: 16-bit TIFF in Display P3 or ProPhoto RGB, with the ICC profile embedded.
  sRGB clips very saturated colors (flowers, insects).
- **EXIF/XMP copy** from the reference frame to the output.
- **Lightroom Classic "Edit In" integration**: the app accepts files from Lightroom and returns the TIFF next to the originals.
- **Depth-map export** (16-bit PNG) for 3D or relighting experiments.
- **3D depth view**: an interactive relief from the depth map. Nice for macro subjects.
- **Lens corrections**: distortion and vignetting from the embedded Olympus data or lensfun.

### Platform and engineering
- **Unified-memory zero-copy**: Apple Silicon shares CPU and GPU memory, so decoded frames can upload without staging copies.
- **More cameras**: rawler already supports many bodies. Add a test matrix (OM-1, E-M5 III, Sony, Canon, Nikon).
- **Signed and notarized `.app` bundle** via `cargo-packager`, for easy installation on other Macs.
- **Benchmarks** (`criterion`) and **golden-image tests** to catch quality regressions.
- **Windows and Linux**: wgpu and egui are already cross-platform, so this is mostly packaging work.
