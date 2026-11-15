# Tasks

Small, ordered tasks that build the MVP in `PLAN.md`. Each task is **one commit**.

## How to use this file

- Ask for one task at a time, e.g. "do 1.1". Tick its box when it is committed.
- **Size:** **S** is under about 100 changed lines. **M** is about 100–250.
- **New crates** are named on the task that first needs them.
- **✔ Check** is what you test by hand once the task is done.

---

## M1 — Open a folder, group stacks, preview

- [ ] **1.1 Open folder** (S). New crate: `rfd`.
  - An "Open Folder…" button and <kbd>Cmd</kbd>+<kbd>O</kbd> open the folder picker.
  - A `BackgroundJob` finds the `.ORF` files (top level only), and the left panel lists their names.
  - ✔ Check: open `test-images/`. 41 files are listed.
- [ ] **1.2 TIFF/IFD reader** (M)
  - Add a `stack-core` module that reads TIFF tags from an ORF.
  - It reads only the bytes it needs, by seeking, never the whole 17 MB file.
  - Unit tests use synthetic bytes.
  - ✔ Check: none (no UI change).
- [ ] **1.3 Capture metadata** (M)
  - Parse these into a `CaptureInfo` struct:
    - capture time, exposure, aperture and ISO,
    - the Olympus maker note's `DriveMode`, as an enum (`Single` / `FocusBracket { shot }` / `Other`).
  - Unit tests.
  - ✔ Check: with `RUST_LOG=debug`, each file's capture info is logged after opening the folder.
- [ ] **1.4 Grouping rules** (S)
  - A pure function that turns a list of `CaptureInfo` into stacks plus single images, following the rules in `PLAN.md` §5.
  - Unit tests: two stacks, a single shot, a gap in the shot counter, the file counter wrapping around.
  - ✔ Check: none.
- [ ] **1.5 Show stacks** (S). New crate: `rayon`.
  - Opening a folder reads metadata in parallel, then groups it.
  - The left panel shows collapsible stacks, a "Single images" section, and files that failed to read.
  - A stack that doesn't start at shot 1 shows a warning.
  - ✔ Check: 2 stacks of 20, plus 1 single image (`E0136571`).
- [ ] **1.6 Embedded preview extraction** (S). New crate: `image` (JPEG only).
  - Read the preview JPEG embedded in the ORF maker note (preview offset and length tags) and decode it.
  - ✔ Check: none.
- [ ] **1.7 Thumbnail grid** (M)
  - Selecting a stack shows its frames as a grid of thumbnails.
  - Thumbnails load in the background and appear as they are ready.
  - ✔ Check: the thumbnails appear quickly and match the shots.
- [ ] **1.8 Quick preview** (S)
  - Clicking a thumbnail or a single image shows its embedded JPEG in the central panel, fitted to the window.
  - ✔ Check: the single image can be previewed but has no stacking option.
- [ ] **1.9 RAW decode** (M). New crate: `rawler`.
  - `raw::decode` turns an ORF into a `LinearImage`: demosaic, white balance, color matrix.
  - Decode time is logged.
  - ✔ Check: none yet (seen in 1.10).
- [ ] **1.10 Full-quality preview** (M)
  - Add a linear → sRGB display conversion in `stack-core`, with a unit test of the sRGB curve.
  - The preview shows the embedded JPEG first, then swaps in the decoded RAW.
  - ✔ Check: the RAW preview's colors look close to the JPEG's. Decode time per file appears in the log.

## M2 — CPU reference stacker (no alignment)

- [ ] **2.1 Command-line mode** (S). New crate: `clap` (derive).
  - Add a `stack-cli` binary. Its `list <folder>` command prints the stacks and single images.
  - ✔ Check: `cargo run --bin stack-cli -- list test-images` prints 2 stacks and 1 single.
- [ ] **2.2 16-bit TIFF export** (S). New crate: `tiff`.
  - Write a `LinearImage` as a 16-bit sRGB TIFF.
  - New command: `stack-cli convert <file.ORF> <out.tif>`.
  - ✔ Check: the TIFF opens in Preview or Lightroom with correct colors.
- [ ] **2.3 Focus measure (CPU)** (M)
  - Per pixel: luminance, then the Laplacian's absolute value, then a separable Gaussian blur.
  - Uses `rayon`.
  - Unit test: a sharp edge scores higher than a flat area.
  - ✔ Check: none.
- [ ] **2.4 Accumulator (CPU)** (S)
  - A streaming accumulator. Per pixel it keeps the weighted RGB sum, the total weight, and the index of the sharpest frame (for the depth map).
  - Unit test with tiny synthetic frames: the sharper frame wins.
  - ✔ Check: none.
- [ ] **2.5 CPU stack pipeline** (M)
  - Loop: decode → measure → accumulate, reporting progress through `JobContext` and checking for cancellation.
  - New command: `stack-cli stack <folder> --stack 1 --out result.tif`.
  - ✔ Check: stack A's result is sharp front to back. Timing appears in the log.
- [ ] **2.6 Depth map export** (S)
  - The `--depth depth.png` option saves the sharpest-frame map as grayscale, for debugging.
  - ✔ Check: the depth map shows a smooth front-to-back gradient.

## M3 — GPU stacking

- [ ] **3.1 GPU context** (S). New crates: `wgpu` (same version as eframe), `pollster`.
  - `GpuContext` can be created headless (for the CLI) or from the app's existing device.
  - ✔ Check: the CLI logs the GPU name.
- [ ] **3.2 Upload and read back** (S). New crate: `bytemuck`.
  - Upload a `LinearImage` to the GPU and read it back.
  - Hidden debug command: `stack-cli gpu-roundtrip <file.ORF> <out.tif>`.
  - ✔ Check: the output is identical to `convert`.
- [ ] **3.3 Focus measure shader** (M)
  - WGSL shader for luminance + Laplacian, plus its Rust wrapper.
  - ✔ Check: none.
- [ ] **3.4 Blur shader** (S)
  - Separable Gaussian blur in WGSL.
  - ✔ Check: none.
- [ ] **3.5 Accumulate and finish shaders** (M)
  - Weighted sum + sharpest-frame index, then normalize.
  - ✔ Check: none.
- [ ] **3.6 GPU pipeline** (M)
  - `stack` uses the GPU by default. `--cpu` keeps the reference path.
  - Per-frame timings are logged.
  - ✔ Check: the GPU and CPU TIFFs look the same, and the GPU is much faster.
- [ ] **3.7 Overlapped decoding** (S)
  - Decode the next frames in parallel while the GPU processes the current one, with at most 2 frames waiting.
  - ✔ Check: total time drops. Compare the log timings.

## M4a — Tripod alignment (similarity: scale, shift, rotation)

- [ ] **4.1 Transform math** (S). New crate: `nalgebra`.
  - `Similarity` and `Homography` types with compose, invert and apply.
  - Unit tests.
  - ✔ Check: none.
- [ ] **4.2 Grayscale pyramid** (S)
  - Downscaled grayscale levels for coarse-to-fine alignment.
  - Unit tests.
  - ✔ Check: none.
- [ ] **4.3 Similarity estimation** (M)
  - ECC-style gradient descent across the pyramid.
  - Unit test: recovers a known shift and scale from a synthetic image.
  - ✔ Check: none.
- [ ] **4.4 Warp shader** (M)
  - Bilinear warp on the GPU, plus a mask of the valid area.
  - ✔ Check: none.
- [ ] **4.5 Alignment in the pipeline** (M)
  - Reference frame = the middle frame.
  - Neighbour-chained transforms give the starting guess, then each frame is refined against the reference.
  - The result is cropped to the area every frame covers.
  - The `--no-align` flag skips alignment.
  - ✔ Check: compared with `--no-align`, the stack has no halos or doubled edges from focus breathing.

## M5 — Stacking in the GUI

- [ ] **5.1 Settings panel** (S)
  - A `StackSettings` struct (alignment on/off, blur radius) with controls in the right panel.
  - ✔ Check: the controls show and change.
- [ ] **5.2 Stack button** (M)
  - Runs the pipeline as a `BackgroundJob`, with a progress bar (stage + n/total) and a Cancel button.
  - ✔ Check: stacking A shows progress, Cancel stops it, and the UI stays responsive.
- [ ] **5.3 Result view** (S)
  - The result appears in the preview, with a toggle between result and source frame.
  - ✔ Check: the result appears when stacking finishes.
- [ ] **5.4 Zoom and pan** (M)
  - Scroll to zoom, drag to pan. "Fit" and "100%" buttons.
  - ✔ Check: you can inspect detail at 100%.
- [ ] **5.5 Depth map view** (S)
  - A toggle shows the depth map instead of the result.
  - ✔ Check: the toggle works.
- [ ] **5.6 Export** (S)
  - A save dialog writes a 16-bit TIFF. The default name comes from the stack's first and last file.
  - ✔ Check: the exported file opens correctly in an editor.
- [ ] **5.7 Polish** (S)
  - Remember the last folder and the window size. Keyboard shortcuts. Clear error messages.
  - ✔ Check: a restart reopens the last folder.

## M4b — Handheld alignment (needs the handheld test set)

- [ ] **4.6 Feature matching** (M). New crate: `imageproc`.
  - FAST corners and BRIEF descriptors on 1/4-scale images, then matching between neighbouring frames.
  - ✔ Check: none.
- [ ] **4.7 RANSAC homography** (M)
  - Robust homography fit using `nalgebra`.
  - Unit test: a synthetic point set with outliers.
  - ✔ Check: none.
- [ ] **4.8 Homography refinement** (M)
  - ECC refinement for homographies.
  - Choose automatically between similarity (tripod) and homography (handheld).
  - ✔ Check: none.
- [ ] **4.9 Handheld in the pipeline** (S)
  - Use feature matching as the starting guess when frames have moved a lot.
  - ✔ Check: the handheld set stacks without ghosting.

---

## Notes

- **Order:** M5 comes before M4b on purpose. The full app becomes usable with tripod stacks first, and M4b waits for the handheld set.
- **New-crate tasks cost more tokens:** the first task using `rawler`, `wgpu` or `imageproc` includes reading that crate's current API.
- **Post-MVP features** (retouch brush, pyramid fusion, DNG export, …) stay in `PLAN.md` §9. They get tasks once the MVP is done.
