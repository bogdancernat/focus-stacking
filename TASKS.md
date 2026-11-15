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

---

## Notes

- **Order:** M5 comes before M4b on purpose. The full app becomes usable with tripod stacks first, and M4b waits for the handheld set.
- **New-crate tasks cost more tokens:** the first task using `rawler`, `wgpu` or `imageproc` includes reading that crate's current API.
- **Post-MVP features** (retouch brush, DNG export, …) stay in `PLAN.md` §10. They get tasks once the MVP is done.
