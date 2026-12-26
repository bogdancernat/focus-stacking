# Tasks

Small, ordered tasks that build the MVP in `PLAN.md`. Each task is **one commit**.

## How to use this file

- Ask for one task at a time, e.g. "do 1.1". Tick its box when it is committed.
- **Size:** **S** is under about 100 changed lines. **M** is about 100–250.
- **New crates** are named on the task that first needs them.
- **✔ Check** is what you test by hand once the task is done.

---

## M1 — Open a folder, group stacks, preview

- [x] **1.0 Theme and layout** (M). New crate: `egui-phosphor`. New asset: the Geist font by Vercel (OFL license).
  - A dark neutral theme with one accent color, defined in `ui/theme.rs`.
  - Geist as the UI font, Phosphor for icons.
  - The layout from `PLAN.md` §7, all as placeholders for now:
    - library,
    - viewer with its toolbar,
    - inspector with a disabled Stack button,
    - filmstrip,
    - status bar.
  - ✔ Check: the app matches the layout sketch, in the dark theme.
- [x] **1.1 Open folder** (S). New crate: `rfd`.
  - An "Open Folder…" button and <kbd>Cmd</kbd>+<kbd>O</kbd> open the folder picker.
  - A `BackgroundJob` finds the `.ORF` files (top level only), and the left panel lists their names.
  - ✔ Check: open `test-images/`. 41 files are listed.
- [x] **1.2 TIFF/IFD reader** (M)
  - Add a `stack-core` module that reads TIFF tags from an ORF.
  - It reads only the bytes it needs, by seeking, never the whole 17 MB file.
  - Unit tests use synthetic bytes.
  - ✔ Check: none (no UI change).
- [x] **1.3 Capture metadata** (M)
  - Parse these into a `CaptureInfo` struct:
    - capture time, exposure, aperture and ISO,
    - the Olympus maker note's `DriveMode`, as an enum (`Single` / `FocusBracket { shot }` / `Other`).
  - Unit tests.
  - ✔ Check: with `RUST_LOG=debug`, each file's capture info is logged after opening the folder.
- [x] **1.4 Grouping rules** (S)
  - A pure function that turns a list of `CaptureInfo` into stacks plus single images, following the rules in `PLAN.md` §5.
  - Unit tests: two stacks, a single shot, a gap in the shot counter, the file counter wrapping around.
  - ✔ Check: none.
- [x] **1.5 Show stacks** (S). New crate: `rayon`.
  - Opening a folder reads metadata in parallel, then groups it.
  - The library panel lists:
    - stacks, each with frame count, capture time and exposure,
    - a "Single images" section,
    - files that failed to read.
  - A stack that doesn't start at shot 1 shows a warning.
  - ✔ Check: 2 stacks of 20, plus 1 single image (`E0136571`).
- [x] **1.6 Embedded preview extraction** (S). New crate: `image` (JPEG only).
  - Read the preview JPEG embedded in the ORF maker note (preview offset and length tags) and decode it.
  - ✔ Check: none.
- [x] **1.7 Filmstrip** (M)
  - Selecting a stack fills the bottom filmstrip with its frames' thumbnails, in shot order.
  - Each library entry also shows its first frame's thumbnail.
  - Thumbnails load in the background and appear as they are ready.
  - ✔ Check: the thumbnails appear quickly and match the shots.
- [x] **1.8 Quick preview** (M)
  - Clicking a filmstrip thumbnail or a single image shows its embedded JPEG in the viewer, fitted to the window.
  - <kbd>←</kbd> / <kbd>→</kbd> step through frames.
  - ✔ Check:
    - the arrow keys scrub through the focus,
    - a single image can be previewed, but the Stack button stays disabled for it.
- [x] **1.9 RAW decode** (M). New crate: `rawler`.
  - `raw::decode` turns an ORF into a `LinearImage`: demosaic, white balance, color matrix.
  - Decode time is logged.
  - ✔ Check: none yet (seen in 1.10).
- [x] **1.10 Full-quality preview** (M)
  - Add a linear → sRGB display conversion in `stack-core`, with a unit test of the sRGB curve.
  - The preview shows the embedded JPEG first, then swaps in the decoded RAW.
  - ✔ Check: the RAW preview's colors look close to the JPEG's. Decode time per file appears in the log.

## M2 — CPU reference stacker (no alignment)

- [x] **2.1 Command-line mode** (S). New crate: `clap` (derive).
  - Add a `stack-cli` binary. Its `list <folder>` command prints the stacks and single images.
  - ✔ Check: `cargo run --bin stack-cli -- list test-images` prints 2 stacks and 1 single.
- [x] **2.2 16-bit TIFF export** (S). New crate: `tiff`.
  - Write a `LinearImage` as a 16-bit sRGB TIFF with lossless Deflate compression.
  - Embed a compact sRGB ICC profile (about 500 bytes, via `include_bytes!`).
    Candidate: the saucecontrol "Compact ICC Profiles". Confirm its license (public domain / CC0) before adding it.
  - New command: `stack-cli convert <file.ORF> <out.tif>`.
  - ✔ Check:
    - the TIFF opens in Preview or Lightroom with correct colors,
    - Preview's inspector shows the sRGB profile,
    - the file is clearly smaller than 120 MB.
- [x] **2.3 Focus measure (CPU)** (M)
  - Per pixel: luminance, then the Laplacian's absolute value, then a separable Gaussian blur.
  - Uses `rayon`.
  - Unit test: a sharp edge scores higher than a flat area.
  - ✔ Check: none.
- [x] **2.4 Accumulator (CPU)** (S)
  - A streaming accumulator. Per pixel it keeps the weighted RGB sum, the total weight, and the index of the sharpest frame (for the depth map).
  - Unit test with tiny synthetic frames: the sharper frame wins.
  - ✔ Check: none.
- [x] **2.5 CPU stack pipeline** (M)
  - Loop: decode → measure → accumulate, reporting progress through `JobContext` and checking for cancellation.
  - New command: `stack-cli stack <folder> --stack 1 --out result.tif`.
  - ✔ Check: stack A's result is sharp front to back. Timing appears in the log.
- [x] **2.6 Depth map export** (S)
  - The `--depth depth.png` option saves the sharpest-frame map as grayscale, for debugging.
  - ✔ Check: the depth map shows a smooth front-to-back gradient.

## M3 — GPU stacking

- [x] **3.1 GPU context** (S). New crates: `wgpu` (same version as eframe), `pollster`.
  - `GpuContext` can be created headless (for the CLI) or from the app's existing device.
  - ✔ Check: the CLI logs the GPU name.
- [x] **3.2 Upload and read back** (S). New crate: `bytemuck`.
  - Upload a `LinearImage` to the GPU and read it back.
  - Hidden debug command: `stack-cli gpu-roundtrip <file.ORF> <out.tif>`.
  - ✔ Check: the output is identical to `convert`.
- [x] **3.3 Focus measure shader** (M)
  - WGSL shader for luminance + Laplacian, plus its Rust wrapper.
  - ✔ Check: none.
- [x] **3.4 Blur shader** (S)
  - Separable Gaussian blur in WGSL.
  - ✔ Check: none.
- [x] **3.5 Accumulate and finish shaders** (M)
  - Weighted sum + sharpest-frame index, then normalize.
  - ✔ Check: none.
- [x] **3.6 GPU pipeline** (M)
  - `stack` uses the GPU by default. `--cpu` keeps the reference path.
  - Per-frame timings are logged.
  - ✔ Check: the GPU and CPU TIFFs look the same, and the GPU is much faster.
- [x] **3.7 Overlapped decoding** (S)
  - Decode the next frames in parallel while the GPU processes the current one, with at most 2 frames waiting.
  - ✔ Check: total time drops. Compare the log timings.

## M4a — Tripod alignment (similarity: scale, shift, rotation)

- [x] **4.1 Transform math** (S). New crate: `nalgebra`.
  - `Similarity` and `Homography` types with compose, invert and apply.
  - Unit tests.
  - ✔ Check: none.
- [x] **4.2 Grayscale pyramid** (S)
  - Downscaled grayscale levels for coarse-to-fine alignment.
  - Unit tests.
  - ✔ Check: none.
- [x] **4.3 Similarity estimation** (M)
  - ECC-style gradient descent across the pyramid.
  - Unit test: recovers a known shift and scale from a synthetic image.
  - ✔ Check: none.
- [x] **4.4 Warp shader** (M)
  - Bilinear warp on the GPU, plus a mask of the valid area.
  - ✔ Check: none.
- [x] **4.5 Alignment in the pipeline** (M)
  - Reference frame = the middle frame.
  - Neighbour-chained transforms give the starting guess, then each frame is refined against the reference.
  - The result is cropped to the area every frame covers.
  - The `--no-align` flag skips alignment.
  - ✔ Check: compared with `--no-align`, the stack has no halos or doubled edges from focus breathing.

## M5 — Stacking in the GUI

- [x] **5.1 Inspector settings** (S)
  - A `StackSettings` struct (alignment on/off, blur radius), with controls in the inspector.
  - ✔ Check: the controls show and change.
- [x] **5.2 Stack button** (M)
  - Runs the pipeline as a `BackgroundJob`.
  - Shows progress (stage + n/total) in the inspector and the status bar.
  - Cancel button. Shortcuts: <kbd>Cmd</kbd>+<kbd>Enter</kbd> to stack, <kbd>Esc</kbd> to cancel.
  - ✔ Check: stacking A shows progress, Cancel stops it, and the UI stays responsive.
- [x] **5.3 Live result** (M)
  - Every few frames (at most about twice per second), the pipeline sends a downscaled, normalized copy of the running result.
  - The viewer shows it while stacking.
  - ✔ Check: sharpness visibly spreads through the image during stacking.
- [x] **5.4 Result view** (S)
  - The final result appears in the viewer.
  - The Frame / Result toggle in the viewer toolbar, also on <kbd>Space</kbd>.
  - ✔ Check: <kbd>Space</kbd> flips between a source frame and the result.
- [x] **5.5 Zoom and pan** (M)
  - Scroll to zoom, drag to pan.
  - Fit / 100% buttons, also on <kbd>F</kbd> / <kbd>1</kbd>.
  - ✔ Check: you can inspect detail at 100%.
- [x] **5.6 Depth map view** (S)
  - A Depth view mode, also on <kbd>D</kbd>.
  - ✔ Check: the depth map shows a front-to-back gradient.
- [x] **5.7 Export** (S)
  - A save dialog, also on <kbd>Cmd</kbd>+<kbd>E</kbd>, writes the 16-bit TIFF.
  - The default file name comes from the stack's first and last file.
  - ✔ Check: the exported file opens correctly in an editor.
- [x] **5.8 Polish** (S)
  - Drag and drop a folder onto the window to open it.
  - Remember the last folder and the window size.
  - Clear error messages.
  - ✔ Check: dropping a folder opens it, and a restart reopens the last folder.
- [x] **5.9 Floating glass panels** (M)
  - The image fills the window as a canvas; panels float over it as rounded glass, clear of the edges.
  - A zoomed image pans under the panels, showing blurred through them.
  - Side panels resize from a small grip in the gap beside them.
  - ✔ Check: panning under a panel shows the image blurred and lined up; the grips resize the side panels.

## M4b — Handheld alignment (needs the handheld test set)

- [x] **4.6 Feature matching** (M). New crate: `imageproc`.
  - FAST corners and BRIEF descriptors on 1/4-scale images, then matching between neighbouring frames.
  - ✔ Check: none.
- [x] **4.7 RANSAC homography** (M)
  - Robust homography fit using `nalgebra`.
  - Unit test: a synthetic point set with outliers.
  - ✔ Check: none.
- [x] **4.8 Homography refinement** (M)
  - ECC refinement for homographies.
  - Choose automatically between similarity (tripod) and homography (handheld).
  - ✔ Check: none.
- [x] **4.9 Handheld in the pipeline** (S)
  - Use feature matching as the starting guess when frames have moved a lot.
  - ✔ Check: the handheld set stacks without ghosting.

## M6 — Pyramid fusion (halo-free blending)

The weighted average lets blurred frames bleed into the background around in-focus edges as a soft halo.
Pyramid fusion splits each frame into detail bands and keeps the strongest detail per band and pixel.

- [x] **6.1 Pyramid fusion on the GPU** (L)
  - Laplacian pyramid on the GPU: REDUCE and EXPAND shaders, levels down to about 8–16 px.
  - Per detail level and pixel, keep the frame with the strongest 3 × 3 detail; average the top level.
  - The depth map moves out of the accumulator, so both methods share it.
  - A `BlendMethod` in `StackSettings` (pyramid by default) and `--method pyramid|weighted` in `stack-cli`.
  - The live result collapses the fused pyramid to a quarter-size level.
  - Unit test: the pyramid's level sizes.
  - ✔ Check: stack 5 has no blurred outline around the in-focus subject; `--method weighted` still gives the old result.
- [x] **6.2 Blend method in the inspector** (S)
  - Pyramid / Weighted choice. The Blur slider only shows for Weighted, which is the only method it changes.
  - ✔ Check: switching the method and restacking changes the result as expected.
- [x] **6.3 Noise in flat areas** (M)
  - Picking the strongest detail also picks the noisiest frame where every frame is flat.
  - The two finest levels blend as a soft maximum: each frame weighted by its detail strength to the 8th power.
    A clearly sharp frame still wins; frames holding only noise average out.
  - ✔ Check: smooth backgrounds are no noisier than a single frame, and in-focus edges stay as crisp.

## M7 — Workflow: card dump to Lightroom-ready TIFFs

Today each result stays in RAM (about 320 MB per stack) until the folder closes, and a restart loses it.
Each stack takes several clicks, the TIFF carries no metadata, and every frame is always used.
M7 makes a whole card dump stack in one click, with flat memory and Lightroom-ready output.

- [x] **7.1 Result cache on disk** (M). New crate: `half` (already in the build through wgpu).
  - A finished result is written to `~/Library/Caches/Focus Stacker/` as linear RGB `f16`, plus its depth map.
  - The cache is keyed by the stack's frames: file name, size and modification time.
    The settings used are stored next to it.
  - Only the selected stack's result stays in RAM. Selecting another stacked stack loads its result from the cache.
  - Export reads from the cache, so it no longer needs the result in RAM.
  - ✔ Check: stack A, then stack B. Activity Monitor's memory doesn't grow by a full result per stack.
    Switching between A and B shows each one's result, and export still works.
- [x] **7.2 Results survive a restart** (S)
  - Opening a folder looks up each stack in the cache. A cached stack gets its check badge, and its result shows when selected.
  - The cache has a size limit (a named constant, about 10 GB). The least recently used results are deleted first.
  - The inspector's Details section shows the settings a result was made with.
  - ✔ Check: stack A, quit and reopen the app. A still has its badge, and its result shows without restacking.
- [x] **7.3 Stack all** (M)
  - Several stacks can be selected in the library: <kbd>Cmd</kbd>-click adds or removes one,
    <kbd>Shift</kbd>-click selects the range from the shown stack.
  - A button in the library header, also on <kbd>Cmd</kbd>+<kbd>Shift</kbd>+<kbd>Enter</kbd>:
    "Stack Selected (N)" when several stacks are selected, otherwise "Stack All (N)".
  - It asks for an output folder once (default: `<folder>/Stacked/`).
    Then it stacks those stacks, one after another, with the current settings and each stack's included frames,
    and exports each one as a TIFF.
  - Existing files are never overwritten. A clash gets a ` (2)` suffix.
  - Progress shows the queue and the stage, e.g. "Stack 3 of 7 · Aligning 12/20". Each badge appears as its stack finishes.
  - <kbd>Esc</kbd> cancels the rest of the queue, and the files already written stay.
    A stack that fails is logged and skipped. The status bar ends with a summary, e.g. "6 stacked, 1 failed".
  - ✔ Check: Stack All on `test-images/` writes 2 TIFFs to `Stacked/`. Memory stays flat. Cancelling midway keeps the first TIFF.
- [x] **7.4 More capture metadata** (S)
  - Add to `CaptureInfo`:
    - camera make and model (IFD0),
    - focal length (EXIF),
    - lens model (EXIF `LensModel`, or else the Olympus maker note's Equipment IFD).
  - Unit tests with synthetic bytes.
  - The inspector's Details section shows the camera, lens and focal length.
  - ✔ Check: the Details section shows "E-M1MarkIII" and the right lens and focal length for a stack.
- [x] **7.5 EXIF in the exported TIFF** (M)
  - Copy these from the stack's reference frame into the TIFF:
    - capture time, make, model and lens,
    - focal length, f-number, exposure time and ISO,
    - software: Focus Stacker and its version.
  - Applies to Export and Stack All.
  - If `tiff` can't write an EXIF sub-IFD, write the IFD0 tags only (DateTime, Make, Model, Software) and say so in the task's commit.
  - ✔ Check: in Preview's inspector or Lightroom, the exported TIFF shows the capture date, camera, lens and exposure.
    Lightroom sorts it next to its source frames.
- [x] **7.6 Exclude frames** (M)
  - Right-click a filmstrip frame for "Exclude from Stack" / "Include in Stack". <kbd>X</kbd> toggles the frame being viewed.
  - Excluded frames are dimmed and get a crossed-out icon. The inspector shows e.g. "18 of 20 frames".
  - Stacking uses only the included frames. The reference frame is the middle included frame.
    At least 2 frames must stay included, or the Stack button is disabled, with a tooltip explaining why.
  - Exclusions last while the folder is open. A cached result also records the frames it was made from,
    so reopening the folder restores that result's exclusions.
  - ✔ Check: exclude the first 5 frames of A and restack. The near part of the subject goes soft, and the log says 15 frames.
- [x] **7.7 Frame contribution hint** (M)
  - After stacking, count the share of the depth map each frame wins.
  - A thin bar under each filmstrip thumbnail shows that share.
    Frames under a threshold (a named constant, about 0.5 %) are marked "unused".
  - An inspector button, "Exclude Unused Frames (N)", excludes them all (7.6).
    It's a hint only: in pyramid fusion, an "unused" frame can still add some coarse detail.
  - Unit test: share counting and the threshold, on a tiny synthetic depth map.
  - ✔ Check: on a stack with extra frames past the subject, those frames show as unused.
    Excluding them and restacking gives a matching result, faster.
- [ ] **7.8 Card-dump subfolders** (S)
  - The folder scan goes into subfolders (e.g. `DCIM/100OLYMP`, `101OLYMP`), up to a depth limit (a named constant, about 4).
  - It skips hidden folders, `.app` bundles and `Stacked` folders, which hold exports.
  - Grouping already sorts by capture time, so a stack split across two camera folders stays one stack.
  - `stack-cli list` gets this too, through the shared scan.
  - The number of subfolders scanned is logged.
  - ✔ Check: copy `test-images/` into `card/DCIM/100OLYMP` and `101OLYMP`, splitting stack A across both.
    Opening `card/` shows the same 2 stacks of 20 plus 1 single.
- [x] **7.9 Remove a result** (S)
  - A stack's right-click menu offers "Remove Result" once it has one.
  - It deletes the result from memory and from the cache, so it doesn't come back when the folder reopens. The frames stay.
  - No confirmation, since restacking brings the result back.
  - ✔ Check: remove A's result. Its badge goes, the viewer's Result mode says it isn't stacked, and it stays gone after a restart.

## M8 — Light theme

Today the app has one dark look, built from color constants in `ui/theme.rs`.
M8 adds a white/silver light theme with a graph-paper canvas behind the image, and a System / Light / Dark switch.

- [x] **8.1 Palette per theme** (L)
  - The color constants in `ui/theme.rs` become fields of a `Palette` struct, with one `DARK` instance holding today's values.
  - Panels look up the palette for egui's current theme (`ctx.theme()`), e.g. `theme::palette(ui)`.
  - Sizes, margins and fonts stay constants: only colors change between themes.
  - Mechanical: about 150 call sites in about 30 files. No visual change.
  - ✔ Check: the app looks exactly as before.
- [x] **8.2 Light palette and graph-paper canvas** (M)
  - A `LIGHT` palette:
    - white/silver glass panels: a light translucent tint, a darker hairline edge, a softer but wider shadow,
    - dark gray text, the same indigo accent (deepened if white text on it reads poorly),
    - error, warning and selection colors that keep their contrast on white.
  - egui's own light `Visuals` get the same treatment, via `ctx.set_style_of(Theme::Light, …)`.
  - The canvas behind the image is graph paper: an off-white sheet with fine grid lines and a stronger line every 5th.
    The spacing and colors are named constants. The grid is fixed to the window; it doesn't pan or zoom with the image.
    The dark theme keeps its plain canvas.
  - Overlays drawn on top of images (thumbnail tags, the excluded-frame dim, the drop overlay) stay dark in both themes, since they sit on the photo.
  - ✔ Check: with macOS in Light mode, every panel, row highlight, button, tooltip and the toast read clearly.
    The graph paper shows around a fitted image and under the glass when no image is shown.
- [x] **8.3 Theme switch** (S)
  - A System / Light / Dark choice, using egui's `ThemePreference`. System follows the macOS appearance live.
  - Placed next to the bug icon in the viewer toolbar: an icon button that opens a small menu with the three choices.
  - The choice is remembered across runs, like the library.
  - ✔ Check: each choice switches the look at once. With System, changing the macOS appearance switches the app.
    A restart keeps the choice.

## M9 — Camera look in the viewer

The decoded RAW and the stacked result look flat and darker than the thumbnails, because the thumbnails are
the camera's JPEG with its own tone curve and saturation. M9 matches the viewer to that JPEG, **for display only**:
the exported TIFF stays neutral, exactly as today. A toolbar toggle shows the image as it will be exported.

How the match works: per-channel histogram matching. Take the quantiles of each channel in the camera's
embedded JPEG (the *target*), and map the same quantiles of the linear image onto them.
No pixel alignment is needed, so the JPEG's different size, crop, orientation and lens correction don't matter.
A stack's result is matched against its reference frame's JPEG, the same frame whose Exif the export uses.
When there is no readable JPEG, the viewer shows the neutral image and the toggle says why.

Memory: the shown frame and the shown result each keep two textures, neutral and camera, so flipping is instant.

- [x] **9.1 Tone-match math** (S)
  - A `stack-core` module, pure math and no I/O:
    - `ToneTarget`: each channel's quantiles in an 8-bit sRGB image, decoded to linear, on a pixel subsample.
    - `ToneCurves`: one monotonic curve per channel that maps a `LinearImage`'s quantiles onto a target's.
      `apply` maps one linear RGB pixel.
  - The quantile count and the subsample stride are named constants.
  - Unit tests on tiny synthetic images: matching an image to itself is the identity;
    a half-bright copy maps back up; curves never go down.
  - ✔ Check: none (no UI change).
- [x] **9.2 Look parameter for display conversion** (S)
  - `PreviewImage::from_linear` takes a `DisplayLook`: `Neutral` (today's conversion) or `Camera(&ToneCurves)`.
  - All three callers pass `Neutral` for now. `write_tiff` is not touched.
  - ✔ Check: the app looks exactly as before.
- [x] **9.3 Camera look for the shown frame** (S)
  - The RAW preview load also reads the file's embedded JPEG, fits `ToneCurves` and builds both previews.
  - `ViewerTexture` holds a neutral layer and an optional camera layer (image and backdrop each).
    The viewer shows the camera layer when there is one.
  - A missing or unreadable JPEG logs a warning and leaves only the neutral layer.
  - The fit time is logged.
  - ✔ Check: when the JPEG is replaced by the decoded RAW, colors and brightness barely change.
- [x] **9.4 Look toggle** (S)
  - A toolbar button next to the RAW status: "Camera Colors", accent-colored while on. When off, it reads "As Exported".
  - <kbd>\\</kbd> flips it, except while a stack is being renamed.
  - It is on by default, and remembered across runs like the theme.
  - Its tooltip says the TIFF is exported neutral. When the shown image has no camera layer, the tooltip says why.
  - The Export button's tooltip also says the TIFF is saved neutral.
  - ✔ Check: <kbd>\\</kbd> flips a decoded frame instantly. "As exported" matches an exported TIFF opened in Preview.
- [x] **9.5 Camera look for the final result** (S)
  - The result load reads the reference frame's embedded JPEG, fits the result against it, and builds both layers.
    The depth map stays as it is.
  - ✔ Check: switching Frame ↔ Result with <kbd>Space</kbd> keeps the same brightness and colors.
    The toggle flips the result too.
- [x] **9.6 Camera look for the live result** (S)
  - `on_live_result` hands the app a `&LinearImage` instead of a finished preview, so `stack-core` knows nothing
    about looks.
  - The stack run reads the reference frame's target once at the start, and fits each live update against it.
    Live updates are small, so both layers are built.
  - ✔ Check: the live result while stacking has the camera look, and the toggle flips it.

## M10 — One place for Stack and Export

Today there are two Stack buttons on opposite sides: the inspector's stacks the shown stack and saves nothing,
while the library's Stack All stacks many and saves a TIFF for each. Export sits in the scrolling inspector
and is disabled most of the time. M10 puts every action in one row in the inspector's footer, acting on the
stacks selected in the library:

- **Stack computes, Export saves.** Stacking never writes files. Export writes them, for one stack or many.
- **The accent button is always the next likely step.** A square gray icon button beside it holds the other
  action, and is hidden when that action doesn't apply.
- **The row is always one button high**, so the footer never jumps while browsing stacks.
- **Restack is offered prominently only when the result is out of date**: the settings changed, or frames were
  excluded or included, since it was stacked. Otherwise it is just the small icon.
- **Stack All becomes Select All, then Stack**, with a "Select All" link on the library's Stacks heading and
  <kbd>Cmd</kbd>+<kbd>A</kbd>.

```
No result               [≡ Stack              ⌘↩]
Result up to date       [⇪ Export…        ⌘E] [↻]
Result out of date      [↻ Restack        ⌘↩] [⇪]
3 selected, 2 unstacked [≡ Stack Selected (2) ⌘↩] [⇪]
3 selected, all done    [⇪ Export Selected (3)…] [↻]
```

The order avoids a gap: saving many results works (10.5) before Stack All stops saving them (10.6).

- [x] **10.1 Action row in the inspector's footer** (S)
  - One row: a wide accent button for the next step, and a square gray icon button for the other action.
    - No result: Stack alone, full width.
    - A result: Export… (<kbd>Cmd</kbd>+<kbd>E</kbd>), with a Restack icon button (<kbd>Cmd</kbd>+<kbd>Enter</kbd>,
      named in its tooltip).
  - The Output section keeps its format, color and compression lines, but loses its Export button.
  - While a stack runs, progress and Cancel take the footer, as today.
  - ✔ Check: an unstacked stack shows only Stack. A stacked one shows Export… with the Restack icon beside it,
    the footer staying the same height. Both shortcuts work, and Export still saves the TIFF.
- [x] **10.2 Out-of-date results** (S)
  - A result is out of date when the inspector's settings or the stack's included frames differ from those it
    was stacked with.
  - Then the row flips: Restack is the accent button, and Export becomes the icon button.
  - The selection details say "Out of date: settings changed" or "…frames changed".
  - Unit test: the out-of-date rule, on small synthetic settings and frame lists.
  - ✔ Check: change the smoothing of a stacked stack: Restack turns accent. Change it back: Export does.
- [x] **10.3 Select all stacks** (S)
  - A "Select All" link on the library's Stacks heading, next to its count, and <kbd>Cmd</kbd>+<kbd>A</kbd>,
    select every stack, except while a stack is being renamed. The link hides once every stack is selected.
  - ✔ Check: both highlight every stack, and the library's Stack All button reads "Stack Selected (N)".
- [x] **10.4 Selection summary** (S)
  - With two or more stacks selected, the inspector's details show a summary instead of the shown stack's:
    "3 stacks · 60 frames · 1 stacked".
  - ✔ Check: Cmd-click a second stack: the summary appears. A plain click brings back one stack's details.
- [x] **10.5 Export several results** (S)
  - With two or more stacks selected and at least one stacked, the row offers "Export Selected (N)…": the accent
    button when every selected stack is up to date, else the icon button.
  - It asks for a folder once (default `<folder>/Stacked/`, as Stack All does), then writes each result from
    the cache, one after another, named as today, never replacing a file. Stacks without a result are
    skipped, and the starting notice counts them.
  - Progress reads "Saving 2 of 5".
  - ✔ Check: stack both test stacks, select both, Export Selected (2)… writes 2 TIFFs to `Stacked/`.
- [x] **10.6 Stack follows the selection** (S)
  - With two or more stacks selected, the row's Stack reads "Stack Selected (N)", or "Stack Remaining (N)" when
    some are already up to date and skipped, as its tooltip says; "Restack Selected (N)" when all are. They run through
    the existing queue, which no longer asks for a folder or saves files.
  - The library's footer, its Stack All button and <kbd>Cmd</kbd>+<kbd>Shift</kbd>+<kbd>Enter</kbd> go away.
  - `PLAN.md`'s layout table follows.
  - ✔ Check: Cmd+A, then Stack Selected (2) stacks both, with "Stack 1 of 2" in the progress line, and writes no
    files. Export Selected (2)… then saves them.

## M11 — Where results go, and a library that shows them

Today a stacked result lives only in the app's cache (`~/Library/Caches`), which drops the oldest results past
10 GB, yet its library badge looks done. Export asks every time: one stack's dialog starts next to the RAW files,
several stacks' in `Stacked/`. Once a file is saved, the app forgets it. The library shows each stack's first frame,
focused nearest and mostly blurry, and the folder list and the stacks share one panel with two scroll areas.

M11 gives results one home, and makes the library show where each stack stands:

- **One default place:** `<folder>/Stacked/`, for one stack or many.
- **The inspector names where exports go**, and Export's dialog starts there.
- **The app remembers each export**, so the library and the inspector can tell stacked from saved,
  and Show in Finder works.
- **The library shows results**, not first frames, and can filter and grid them for a whole card dump.

```
Library badge         ↻  out of date: settings or frames changed (warning color)
(highest first)       ✓  exported, and the file matches the result (filled)
                      ✓  stacked, only in the app's cache (hollow)

Inspector › Output    Save to  [Stacked folder | Custom]
                      Folder   ~/Photos/Stacks   [Choose…]
                      Format   16-bit TIFF · sRGB · Lossless
```

11.1–11.6 make saving clear. 11.9–11.15 rework the library on top of what they record.

- [x] **11.1 One default place for exports** (S)
  - Exporting one stack opens the save dialog in `<folder>/Stacked/`, as exporting several does.
    The folder is made for the dialog and removed again if left empty, through the same code (`output_folder.rs`).
  - ✔ Check: Export… on one stack opens the dialog in `Stacked/`. Cancel it: no empty `Stacked/` is left behind.
- [x] **11.2 Remember exports** (S)
  - An `ExportedFiles` record, by stack key like `StackNames`: the file each stack was last exported to, and whether
    its result changed since (restacked or removed). Kept in the app's storage between runs.
  - Export adds to it. Storing a new result for a stack marks its export stale.
  - A file deleted in Finder counts as not exported. The record is checked when shown, never polled.
  - Logged: each export recorded, and the count restored at start.
  - Unit test: text round trip, bad lines skipped, a restack marks the export stale.
  - No visible change.
  - ✔ Check: export a stack, quit, relaunch. The log says 1 export was restored.
- [x] **11.3 Show in Finder** (S)
  - The Saved notice gets a "Show in Finder" button: the file for one export, the folder for several.
    It runs `open -R`, so no new crate. The notice stays while hovered, so the button can be reached.
  - A stack's right-click menu offers "Show in Finder" while its exported file exists.
  - ✔ Check: export, then click Show in Finder on the notice: Finder opens with the TIFF selected.
    After a restart, the stack's context menu does the same.
- [x] **11.4 Result badges** (S)
  - The library's result badge has three states, highest first:
    - out of date (settings or frames changed): a refresh icon in the warning color,
    - exported, and the file matches the result: today's filled check,
    - stacked, but only in the cache: a hollow check.
  - Hovering the badge says what it means. The hollow one adds: "Only in the app's cache, which drops the
    oldest results when full. Export to keep it."
  - ✔ Check: stack a stack: hollow. Export it: filled. Change the smoothing: the warning icon.
    Change it back and restack: hollow again, as the TIFF on disk is older.
- [x] **11.5 Export status in the inspector** (S)
  - The selected stack's details get a "Saved" row: the exported file's name with a Show in Finder link,
    "Not exported" in the warning color while the result is only in the cache, or "Older than the result"
    once restacked since.
  - With several stacks selected, the summary counts exports too: "3 stacks · 60 frames · 3 stacked · 1 exported".
  - The "Inspector" title row goes, so the details start at the top.
  - ✔ Check: the row follows each step of 11.4's check. Cmd+A shows the exported count.
- [x] **11.6 Destination in the Output section** (S)
  - Output gets "Save to" as a segmented control: Stacked folder (default) · Custom · Ask.
    Custom shows its path and a Choose… button. The choice is kept between runs.
  - Format, color and compression shrink to one line: "16-bit TIFF · sRGB · Lossless".
  - Export still opens its dialog, now starting in the chosen place.
  - ✔ Check: pick Custom, choose a folder, restart: it is still chosen, and Export…'s dialog opens there.
  - Ask was removed once 11.7 was dropped: without it, Ask did what Stacked folder does.
- ~~**11.7 Export without a dialog** (S)~~ Dropped: Export always asks, starting in the place Save to names.
- ~~**11.8 Save after stacking** (S)~~ Dropped with 11.7: saving is always an explicit Export.
- [x] **11.9 Result thumbnails in the cache** (M)
  - When a result is stored, a 256-px thumbnail is stored beside it as a small PNG, in the camera look like the
    filmstrip's Result tile. It is made on the stack's worker thread.
  - `ResultCache` gets `store_thumbnail` and `thumbnail`. Eviction and Remove Result delete the thumbnail with its result.
  - Results from before this have none until shown once. Showing a result makes its previews anyway,
    so its thumbnail is stored then.
  - No visible change.
  - ✔ Check: stack a stack: a `.png` appears next to its result in `~/Library/Caches/Focus Stacker/results`.
    Remove Result: both go.
- [x] **11.10 Results in the library** (S)
  - A stacked stack's library entry shows its result's thumbnail instead of its first frame, loaded in the
    background like the frames' thumbnails. Without one, it shows the first frame, as today.
  - ✔ Check: stacked stacks show their sharp result, unstacked ones their first frame.
    Remove Result: back to the first frame.
- [x] **11.11 Folder summaries** (S)
  - A folder entry's subtitle reads "12 stacks · 8 stacked · 3 exported" instead of its parent path, which stays
    in the tooltip. Counted when the folder was last shown, and kept between runs.
  - A folder never shown keeps its path. A missing one keeps "Not found…".
  - ✔ Check: show both folders once and restart: both show counts without being opened.
    Stack one more stack: its folder's count goes up.
- [x] **11.12 Folder switcher** (M)
  - Once a folder is shown, the folder list folds into one row: the folder's name and summary, with a chevron.
    Clicking it unfolds the list over the stacks. Picking a folder, or clicking outside, folds it again.
  - The stacks then scroll in the whole panel, its only scroll area.
  - With no folder shown, the list is unfolded, as today.
  - `PLAN.md`'s layout table follows.
  - ✔ Check: with 3 folders, the stacks start right under one folder row. Unfold, pick another folder:
    it shows, and the list folds.
- [x] **11.13 Filters** (S)
  - Chips under the Stacks heading: All · Not stacked · Out of date · Not exported, each with its count.
    Empty ones are dimmed. Picking one hides the other stacks, and Select All and <kbd>Cmd</kbd>+<kbd>A</kbd>
    select only the stacks shown.
  - The filter lasts for the session, and goes back to All when the folder changes.
  - Unit test: which stacks each filter keeps, on a few synthetic stack states.
  - ✔ Check: with 1 of 2 stacks stacked, Not stacked shows 1. Cmd+A, Stack: its count drops to 0.
- [x] **11.14 Grid view** (M)
  - <kbd>G</kbd> and a toolbar button switch the viewer to a grid of the shown folder's stacks: big thumbnails
    (result or first frame), title, frame count and badge, following the filter. The filmstrip hides.
  - Clicks select as in the library, with Cmd and Shift too, and the library list follows.
    Double-click opens that stack in the viewer. <kbd>G</kbd> again goes back.
  - `PLAN.md`'s layout and shortcut tables follow.
  - ✔ Check: G on a folder with stacks shows the grid. Cmd-click two, Stack Selected (2) from the inspector works.
    Double-click one: it opens in the viewer.
- [x] **11.15 Grid keys and tile size** (S)
  - Arrow keys move the shown stack through the grid in reading order, and <kbd>Return</kbd> opens it.
  - A slider in the toolbar sets the tile size, kept between runs.
  - ✔ Check: the arrows walk the grid and wrap at row ends. The tile size survives a restart.

## M12 — Focaccia

"Focus Stacker" says what the app does, and nothing more. M12 renames it **Focaccia**: a bread of layers baked
into one, with "focus" hidden in its name. The rebrand stays light:

- **Name and bundle:** `Focaccia.app`, bundle id `com.rewindbytes.focaccia`. Crate and binary names stay
  (`stack-core`, `stack-app`, `stack-cli`).
- **Icon:** Phosphor's `BREAD` glyph, drawn like today's icon: the lower layers blurred, the top one sharp.
- **Accent:** crust gold instead of indigo.
- **Flavor text only:** puns go in secondary text (empty states, progress, About). Buttons, menus, settings and
  notices stay plain: Stack, Export, Align, Saved.

```
Library, empty      Nothing in the oven yet
                    Add a folder of ORF files to start.     [Add Folder…]
Progress line       Stack 3 of 7 · Baking 12/20
About               Focaccia v0.1 · baked in Rust
```

12.1 ships the rename and the move of saved settings together, so no launch starts from scratch.

- [x] **12.1 Rename to Focaccia** (S)
  - `APP_NAME`, the packager's `product-name` and `identifier`, xtask's `APP_BUNDLE`, the titles of `README.md`,
    `CLAUDE.md` and `PLAN.md`, and doc comments that name the app.
  - On start, before eframe opens its storage, the old folders move to the new names once, when the new one
    doesn't exist yet:
    - eframe's storage (`eframe::storage_dir`, today `~/Library/Application Support/Focus-Stacker`):
      library folders, stack names, exports, look and appearance,
    - the result cache, `~/Library/Caches/Focus Stacker`.

    A failed move is logged and the app starts fresh. It never blocks the start.
  - Logged: each folder moved.
  - ✔ Check: `cargo install-app`, then open Focaccia from Spotlight. The window title and About say Focaccia,
    the library shows the same folders, and stacked stacks keep their results. The log says both folders moved.
    Then trash `/Applications/Focus Stacker.app`.
- [x] **12.2 Bread icon** (S)
  - `render_icon.swift` draws a round focaccia seen from above, cut into the six blades of a camera aperture
    around a dark lens with an amber glint. Dimples, loose rosemary and salt on the blades, a rim browned to
    the gold accent, on a warm dark body. Drawn with CoreGraphics alone, so it no longer needs Phosphor's font.
  - Tried before it: three toast slices from Phosphor's `BREAD` glyph, then a dimpled slab and a macro shot of
    a rosemary sprig. The aperture won: bread and camera in one shape, and the clearest one at 32 px.
  - Regenerate `AppIcon.icns` and `app-icon.png` with the steps in the script's header.
  - ✔ Check: `cargo install-app`. Finder, the Dock and the About box show the bread.
    At 16 px (Finder's list view) it still reads as a loaf.
- [x] **12.3 Golden accent** (S)
  - The accent goes from indigo to crust gold in both themes: a deeper, browner gold in light, as the indigo is
    deepened today. `text_on_accent` turns dark where white text on gold is too faint.
  - The warning color (out-of-date badge, "Not exported") is amber today. It moves toward orange-red, so the two
    stay apart at a glance.
  - Contrast, checked by hand in both themes: text on the accent at least 4.5:1, the accent on panels at least 3:1.
  - ✔ Check: in both themes the Stack button, selected rows, progress bar and sliders are gold, and their text
    reads easily. An out-of-date badge next to a selected row is clearly a different color.
- [x] **12.4 Flavor text** (S)
  - Empty library: "Nothing in the oven yet" under Phosphor's oven icon, with the line under it naming ORF folders.
  - Progress line: Aligning shows as "Proofing", Stacking as "Baking". Other stages, the logs and `stack-cli`
    keep the plain names.
  - About: "Focaccia v0.1 · baked in Rust".
  - ✔ Check: remove every library folder: the empty state reads as above. Stack a stack: the progress line says
    Proofing, then Baking. About shows the new line.

---

## M13 — Retouch brush

Fusion can still miss a spot, such as a dark speck on a shiny chain link. M13 adds a **Retouch** mode to the viewer:
paint pixels from one source frame onto the result, or erase back to it.

- **No aligned copies on disk.** Stacking already knows how each frame lines up with the result and how bright it is.
  Keeping those few numbers lets one frame be decoded and placed again when it is needed.
- **The stacked result never changes.** Strokes are kept beside it, and blended in for the viewer and the export.
- **Panning:** in Retouch mode, dragging paints, and holding <kbd>Space</kbd> while dragging pans.
- **Older results** have no placements, so Retouch asks to restack them first. They are not thrown away.
- **Restacking** a retouched stack warns first, then drops the strokes: they were made for the old result.

The brush only copies from frames. Where no single frame is clean, it can't help.

- [x] **13.1 Frame placements** (S)
  - Stacking returns each frame's transform and brightness, and the result's crop, as `FramePlacements`.
  - The result cache keeps them in a small file beside the result, which goes when the result goes.
  - Unit tests: the file reads back as written, and damaged ones are rejected.
  - ✔ Check: restack a stack. The log says "Kept how its 30 frames line up with it".
- [x] **13.2 Place one frame** (S)
  - A core function decodes one frame and places it on the result: same size, same crop, same brightness.
  - `stack-cli` can save it as a TIFF, next to the stacked one.
  - ✔ Check: flip between the two TIFFs. Sharp areas of the frame lie exactly on the result.
- [x] **13.3 Strokes** (S)
  - A stroke is a path in result pixels with a radius, a softness, and a brush: paint from a frame, or erase.
  - Blends strokes into a full-size image in linear light, only where they touch.
  - Unit tests: a soft edge's falloff, erasing after painting, strokes past the image's edge.
  - ✔ Check: none (no UI change).
- [x] **13.4 Retouch mode and source frame** (M)
  - A Retouch button on the result, or <kbd>R</kbd>. Starts from the frame sharpest in the middle of the view.
    <kbd>Option</kbd>-click picks the frame sharpest at a point, from the depth map. The arrow keys and the filmstrip
    pick others.
  - Holding <kbd>S</kbd> shows the source frame in place of the result, at the same zoom and position.
  - ✔ Check: flip between result and source at 100%. Nothing shifts, and tones match.
- [x] **13.5 Paint and erase** (M)
  - Dragging paints with a round cursor showing size and softness. <kbd>[</kbd> and <kbd>]</kbd> change the size,
    <kbd>B</kbd> paints and <kbd>E</kbd> erases.
  - Only the touched part of the texture is updated, so painting stays smooth on 20 MP.
  - ✔ Check: paint away a speck on a chain link, then erase half of it again.
- [x] **13.6 Undo and redo** (S)
  - <kbd>Cmd</kbd>+<kbd>Z</kbd> and <kbd>Shift</kbd>+<kbd>Cmd</kbd>+<kbd>Z</kbd>, one stroke at a time.
  - ✔ Check: paint three strokes, undo all, redo two.
- [x] **13.7 Keep and export retouches** (M)
  - After each stroke, the retouched pixels are saved beside the result, not the strokes' paths: showing and
    exporting them then needs neither the GPU nor the RAW files. Undo covers the strokes since Retouch was opened;
    older ones can be erased.
  - Export and thumbnails include the retouches.
  - Restacking a retouched stack, or removing its result, asks first. The cache never evicts a retouched result.
  - ✔ Check: retouch, restart the app, export, and open the TIFF: the retouches are there.
- [x] **13.8 See where to paint** (M)
  - The brush shows the source frame's pixels before painting.
  - Focus areas (<kbd>A</kbd>) highlights where the picked frame is in focus, from the depth map: used by the
    result, about as sharp, or blurrier.
  - Erase outlines what is retouched.
  - Reset all takes back everything retouched, once confirmed.
  - ✔ Check: turn on Focus areas, step through frames with the arrow keys and watch the teal move. Paint a spot,
    switch to Erase, and erase a little past the outline until it is gone. Paint again, then Reset all.

## M14 — Follow the folder

- [x] **14.1 Follow changes in the open folder** (M)
  - RAW files added, changed or deleted in the shown folder regroup it by themselves, a few seconds after the last
    change. The folder is listed every 2 s, so this works on cards and network drives too.
  - Selection, left-out frames, results, retouching and running stacks stay with their stacks. A stack whose own
    files changed loses its result, and stops if it is being stacked.
  - An ejected card's folder stays as it was last seen.
  - ✔ Check: with a folder open, copy a stack into it in Finder: it appears. Delete it again: it goes.

---

## Notes

- **Order:** M5 comes before M4b on purpose. The full app becomes usable with tripod stacks first, and M4b waits for the handheld set.
- **New-crate tasks cost more tokens:** the first task using `rawler`, `wgpu` or `imageproc` includes reading that crate's current API.
- **Post-MVP features** (DNG export, …) stay in `PLAN.md` §10. They get tasks once the MVP is done.
