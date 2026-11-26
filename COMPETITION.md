# Competition notes

Research notes on who Focaccia competes with, what they offer that it doesn't, and where it is stronger.
Taken 2026-11-26. Prices come from older listings, so check the vendors' stores before relying on them.

---

## 1. Competitors

### Dedicated stackers (the real rivals)

| App | Platform | Price | Notes |
|---|---|---|---|
| **Helicon Focus** | Mac, Win | Lite / Pro / Premium: about $30 / $55 / $65 a year, or $115 / $200 / $240 lifetime | Closest rival. Native, fast. 8.3.11 (Feb 2026), 9 in beta. 30-day trial. |
| **Zerene Stacker** | Mac, Win, Linux (Java) | Personal → Prosumer → Professional, sources range from $39 to $289 | Quality reference for macro and microscopy. Slower, dated UI. |

### Editors with stacking built in

- **Photoshop** (Auto-Blend Layers): bundled with the Lightroom plan, so many buyers already have it.
- **Affinity** (Focus Merge): free since Canva's relaunch on 2025-10-30. Needs a free Canva account. Sets a $0 floor for casual users.
- **ON1 Photo RAW**, **Luminar Neo** (extension), **Zoner Studio** (added summer 2026).
- **Lightroom** and **Capture One**: no native focus stacking. Their users are a market for an "Edit In" round trip.
  - Lightroom Classic 16.0 (Nov 2026) lists "Auto Stacking". Probably grouping, not merging. **To check**: it may overlap our grouping.

### Free or built in

- **The camera itself**: the E-M1 III Focus Stacking mode. JPEG only, at most 15 frames, cropped result, selected lenses only.
  Our exact target user already has it.
- **enfuse** (Hugin), **Picolay**, **CombineZP**: free, clunky, mostly Windows.

---

## 2. What they have that Focaccia doesn't

Ranked by how much a buyer would miss it:

1. **Any camera.** Helicon and Zerene take any RAW, TIFF or JPEG. Focaccia reads E-M1 III ORFs only. The biggest blocker to selling.
2. **Retouch brush.** Paint from a source frame or another method over halos. Both have it; macro pros treat it as essential.
3. **Several methods.** Helicon A / B / C, Zerene PMax / DMap, with retouching between them.
   Focaccia's GUI has pyramid only. Depth-map methods give smoother tones, less noise and cleaner overlapping hairs.
4. **Lightroom / Capture One plugins.** Select frames in the catalog, get the stacked TIFF back in it.
5. **DNG output** (Helicon). Keeps RAW editing latitude.
6. **Capture control.** Helicon Remote (tethered or phone), Zerene with StackShot / WeMacro rails. Studio and microscopy.
7. **Huge stacks.** Zerene "slabbing": stack sub-stacks, then stack the results, for 500–1000+ frames.
8. **Extras.** 3D models, stereo and rocking animations, dust and scratch cleanup, aligned frames exported as layers.
9. **Business basics.** Windows, trial, signed installer, docs, forums, 15+ years of alignment edge cases.

---

## 3. Where Focaccia is stronger

1. **Card dump → stacks, automatically.** Grouping reads the camera's `DriveMode` tag and shot counter, so a group is never guessed.
   Rivals: drag each stack's files in by hand, or batch by folder or time gap. No known rival reads the bracketing tags.
2. **A library with state.** Not stacked / stacked / exported / out of date, filters, grid, cached results, Show in Finder.
   Rivals open, render, save and forget. Focaccia is closer to "Lightroom for focus brackets".
3. **Hands-off batches.** Select All → Stack → Export Selected. Streaming keeps memory flat at 100+ frames.
4. **Speed on Apple Silicon.** Metal compute plus overlapped decoding. Likely well ahead of Zerene. Unknown against Helicon: **benchmark first**.
5. **Modern Mac-native UI.** Helicon and Zerene look like 2010 software.
6. **Camera-look preview, neutral export.** The viewer matches the camera JPEG; the TIFF stays neutral.
7. **Frame contribution hint** and "Exclude Unused Frames". Not seen in rivals.
8. **Beats the in-camera mode** for OM System users: RAW, 100+ frames, any lens, no crop, 16-bit.

---

## 4. Positioning

- A feature war with Helicon isn't winnable soon.
- Winnable niche: **a workflow tool for people who shoot many brackets**.
  Card → every stack → TIFFs in Lightroom, on a Mac, fast. Neither Helicon nor Zerene owns this.

### Before charging money

1. **More cameras.**
   - First, other OM System / Olympus bodies (OM-1, OM-1 II, OM-5, E-M1 II, E-M1X). They likely share the maker-note tags.
   - Then Nikon Z, Canon R, Sony, Fuji: each has its own bracketing tags.
   - Fallback for files without tags: time-gap grouping and manual stacks.
2. **Retouch brush.**
3. **Lightroom "Edit In" round trip.**
4. **Notarized build and a trial.**
5. **Speed benchmark against Helicon** on the same 100-frame set. If Focaccia wins, make it the headline.

### Price anchors

- Affinity: $0. Helicon Lite: about $30 a year. Zerene Personal: low.
- Room for about **$40–80 one-time** (Mac App Store or direct).
- Pricing above Helicon Pro needs the retouch brush and any-camera support.

---

## Sources

- [Helicon Focus licensing](https://www.heliconsoft.com/helicon-focus-versions-licensing/)
- [Helicon Focus (Wikipedia)](https://en.wikipedia.org/wiki/Helicon_Focus)
- [Helicon Focus 9 beta](https://www.heliconsoft.com/?p=10261)
- [Zerene Stacker FAQ](https://www.zerenesystems.com/cms/stacker/docs/faqlist)
- [Zerene Stacker: how to use it](https://zerenesystems.com/cms/stacker/docs/howtouseit)
- [iTechGuides: Zerene Stacker](https://www.itechguides.com/products/zerene-stacker/)
- [Aiarty: focus stacking software 2026](https://www.aiarty.com/edit-photo/focus-stacking-software.htm)
- [SLR Lounge: Zoner Studio 2026 update](https://www.slrlounge.com/zoner-studios-2026-summer-update-brings-focus-stacking-panorama-stitching-and-smarter-raw-library-workflows/)
- [Adobe: what's new in Lightroom Classic](https://helpx.adobe.com/lightroom/help/whats-new.html)
- [Capture One community: focus stacking without third-party software](https://support.captureone.com/hc/fr/community/posts/14539131783837-Focus-stacking-in-C1-without-third-party-software)
- [PetaPixel: Affinity free](https://petapixel.com/2025/10/30/all-new-all-in-one-affinity-app-for-creative-pros-is-available-now-for-free)
- [MacRumors: Canva relaunches Affinity](https://www.macrumors.com/2025/10/31/canva-relaunches-affinity-free-app/)
