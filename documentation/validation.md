# Earlier graphics upgrade and validation report

This report covers the graphics pass before the new hand rig. The [first-person report](hands.md) covers the current version.

**Average FPS fell on this machine.** The slowest combat frames improved substantially, but a typical frame took longer. Peak process memory and the observed CPU and GPU percentages were higher. The results do not establish a general performance or resource saving.

## Measurements

One Windows release session, game revision [70d3063](https://github.com/saghafiaa120-ai/Mafia-3D-Model/commit/70d3063). The machine ran Windows 10 Pro 19045 on an Intel Core i5-4300U with four logical processors, Intel HD Graphics Family and 8 GB RAM. Both sets of reports identify High, 1279 × 720, five campaign locations and the same frame counts.

| Five-site route | Mean FPS ↑ | 1% low FPS ↑ | Median ms ↓ | p95 ms ↓ | p99 ms ↓ | Frames below 30 FPS ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| [Saved settled](measurements/baseline/frames.txt) · 200 | 52.4 | 10.1 | 16.16 | 34.93 | 70.67 | 13 |
| [New settled](measurements/release/frames.txt) · 200 | 46.8 | 18.8 | 19.73 | 32.53 | 45.61 | 9 |
| [Saved combat](measurements/baseline/combat.txt) · 900 | 63.9 | 13.0 | 13.63 | 22.38 | 56.01 | 16 |
| [New combat](measurements/release/combat.txt) · 900 | 51.9 | 26.7 | 18.89 | 24.99 | 29.22 | 4 |

Combat mean FPS dropped 18.8%. The p95 also worsened by 2.61 ms. The p99 fell by 26.79 ms and there were 12 fewer frames over 33.33 ms. The 1% low uses the reciprocal of the mean duration of the slowest 1% of frames, just two frames in the settled sample and nine in combat. Neither sample measures loading time.

The diagnostic command was `./tools/profile.ps1 -Folder shots/review -Gear -Gallery`. It starts the game. The run used `--fixed` for a 1/60 s simulation step, full scale and no pacing cap. FPS uses observed frame intervals. The settings capture displays the default Adaptive choice, which the diagnostic override disables during timing. Combat scripts movement, sprint, aim and fire for 200 frames per site and excludes the first 20. The separate sabre sequence and Free Roam images follow both timed sections.

The original executable was never launched for this comparison. The [previous report](https://github.com/saghafiaa120-ai/Mafia-3D-Model/blob/9dca7d3/README.md#validation) documented a weapon shader failure and CPU fallback at capture time. Its recorded command omits `--fixed`. Internal resolution, background traffic, driver state and simulation timing may differ. High now also enables additional shading. The measurements cannot isolate a single cause or establish equivalent internal workloads.

### Whole process, including screenshots

| Metric | [Saved run](measurements/baseline/process.json) | [Validation run](measurements/release/process.json) |
| --- | ---: | ---: |
| Elapsed time | 55 s | 42.02 s |
| CPU time | 35.98 s | 30.02 s |
| Process CPU across all cores | 16.4% | 17.86% |
| Peak working set | 358.2 MB as recorded | 447.6 MiB |
| Mean GPU engine counter | 16.02% | 55.12% |
| Samples | 20 | 19 |
| Executable size | 20,284,928 bytes | 19,674,624 bytes |

The executable shrank by 610,304 bytes (3.0%). The session includes image readbacks and PNG encoding. The newer run captures more images. Elapsed time is not a startup benchmark. The [counter samples](measurements/release/samples.csv) show mean system CPU of 65.14%. The GPU figure is the mean busiest process engine, equal to the sum here. Sampling methodology changed and this figure cannot establish total device load. Windows reported 10,685,935,616 bytes shared and 4,096 bytes dedicated on integrated graphics. These values cannot support a reliable VRAM estimate.

## Scope and design

The starting project already had eight weapons, four graphics presets, a three-cut combo, baked maps, an interactive Armory, three loadouts and procedural character rigs. This pass keeps Midnight, the five missions, Free Roam, single-player progression, Rust, Macroquad, miniquad and Bevy ECS. No additional weapon or Rust dependency was necessary.

### Surfaces and characters

- Layered mipmapped road aggregate and concrete detail over the existing baked surfaces. The shaders use normal slopes, roughness, local crevice shading, distance fade, fog and directional highlights. Wet surfaces respond to viewing angle. Vegetation gained shaded leaves and thinner stems. Weather includes site-dependent rain and snow.
- Repacked Midnight’s original 132 parts with local UV bounds and dense indices, and adjusted portrait lighting. The mesh shrank from 3,662,427 to 2,794,759 bytes. Character and hand shading uses highlights and rim lighting. Glove detail comes from a separate leather texture.
- Refined the desk, inventory presentation, damage edges, ammunition and reload feedback, field controls and Armory lighting. The [README](../README.md) includes installation, controls, a Persian quick guide, graphics options, troubleshooting, real screenshots and a short GIF.

### Motion, weapons and sound

The first-person rig blends weapon motion, aim, sway, recoil, equip and inspection. Held V yields to combat. Changes to the gripping hand, trigger and support wrist follow the moving weapon parts. Weapon switches clear stale recoil, muzzle flash, inspection and reload state. The viewmodel uses compressed depth to reduce intersections with the world.

| Slot | Weapon | Changes and retained behavior |
| --- | --- | --- |
| 1 | Vesper carbine | Curved magazine rocks into the receiver. Wrist and magazine follow the same arc. The optic aperture is clear and the sights account for fitted optics. |
| 2 | Finch sidearm | Straight magazine change, cycling slide, empty lock and return. |
| 3 | Meridian SR | Lateral box magazine motion, visible cartridge detail, bolt and scope presentation. |
| 4 | Dusk sabre | Revised hilt and finger contact, cross-body guard, impact yield, glints and hit particles. Two diagonal cuts lead into the overhead strike. |
| 5 | Frag grenade | Lever pivot, collar and hand placement. Retains the thrown fuse and fragment simulation. |
| 6 | Molotov | Bottle and neck detail, wrapped grip and lit wick with the existing throw and burning ground. |
| 7 | RPG | Tube bands, grip and support-hand presentation with the existing rocket and blast behavior. |
| 8 | Tidebreaker 12 | A separate shell follows the support hand into the loading gate. One feed per missing shell replaces a fixed cue count, followed by the pump. |

Magazine extraction and replacement pass under the frame. Empty reloads add an action cue. Partial reloads omit it. Ammunition still commits on completion, so a switch cancels the reload without granting ammunition. Existing audio clips supply load, pump, bolt, steel and impact cues. No new recordings were added.

**Balance choice.** Bracing the sabre with right mouse outside a swing reduces incoming frontal guard gun damage by 35%. The direction test requires a dot product above 0.86. Flanking shots and explosions bypass the guard. This is a new defensive benefit. Cosmetic fittings leave firearm capacity, damage and reload duration unchanged.

Guard poses include turning, stride and head movement, recoil, a brief weapon check every five shots, flinch and death reactions. The check is a pose within the normal cadence. Guard meshes use three levels of detail, visibility culling and less frequent distant stride work. Simulation continues independently of rendering.

### Armory and settings

The live preview and field model share geometry and GPU finish parameters. Changes to paint, accent, pattern and satin, matte or mirror polish update uniforms. Changes to fittings rebuild the relevant model. Drag and zoom are smoothed. Scopes, muzzle devices, rail kits, magazines, blades, grips and guards depend on the selected weapon. The preview draws only in the Armory. Saved polish fits in the existing cosmetic record.

F2 exposes texture detail, contact shadows, wet reflections, ambient occlusion, particles and environment switches alongside render scale, anti-aliasing, distance and frame cap. Scale can be adaptive or fixed at 100%, 87.5%, 75% or 62.5%. The four presets and individual choices share the profile with progress and three loadouts. Malformed optional video settings fall back to preset defaults.

### Rendering and CPU work

- Static level pages and streamed cells use resident indexed GPU buffers. Draw bounds reject off-camera pages. Guard and first-person rigs upload packed 28-byte vertices once per geometry revision and submit pose uniforms. Dropping a rig releases its vertex and index buffers. CPU skinning remains available.
- Free Roam reuses bounded neighbourhoods, nearby collision data and lighting. Weapon construction is deferred. Simulation scratch storage is reused. Visibility tests reject blocks outside the segment bounds before detailed ray tests. A regression test covers false obstructions on long clear rays.
- The current design avoids a backend change or additional worker pool. GPU residency can trade higher memory use for fewer uploads. This run did not isolate upload cost, GPU pass duration, allocations, draw counts or memory growth over time.

### Asset and technology review

The three new [Poly Haven CC0](https://polyhaven.com/license) sources were [Asphalt 02](https://polyhaven.com/a/asphalt_02), [Concrete Wall 004](https://polyhaven.com/a/concrete_wall_004) and [Leather White](https://polyhaven.com/a/leather_white). Nine individual maps were baked to two 256² tiles and one 128² tile, 196,918 bytes combined. Only packed tiles ship. [Notices](../assets/CREDITS.txt) also identify the existing Quaternius [Sword](https://poly.pizza/m/ajOJ2NLz5m), [Claymore](https://poly.pizza/m/BBhN1O6TOL) and [Scope](https://poly.pizza/m/Y9DSevnvGq). Rebuilding those meshes requires the original GLBs separately. Rights to the supplied character remain with its owner.

The existing armory atlas already includes ambientCG surfaces. Kenney's style and the retargeting work for the [Quaternius animation library](https://quaternius.com/packs/universalanimationlibrary.html) made them less suitable for these rigs. The requested Sketchfab collection, OpenGameArt candidate and Mixamo content could not be individually verified for this import. No files from those candidates were included.

[glTF](https://github.com/KhronosGroup/glTF) and [meshoptimizer](https://github.com/zeux/meshoptimizer) informed offline packing and remapping. The project keeps its own baker. [wgpu](https://github.com/gfx-rs/wgpu), [Basis Universal](https://github.com/BinomialLLC/basis_universal) and [ozz-animation](https://github.com/guillaumeblanc/ozz-animation) would add backend, transcoding or clip integration work. The present [Bevy](https://github.com/bevyengine/bevy) simulation and [glam](https://github.com/bitshifter/glam-rs) math path accommodated the changes. No measured benefit justified adding [Rayon](https://github.com/rayon-rs/rayon) or [Rapier](https://github.com/dimforge/rapier).

## Verification and remaining work

- Formatting, release Clippy with warnings denied, 85 release tests and the locked Windows GNU release build passed. Tests cover material decoding, packed geometry, magazine seating, cue timing, guard direction, switch state, obstruction bounds and profile persistence. The Windows shader checker compiled and linked architecture, guard, post, road and weapon programs.
- The only game process exited successfully, with no stderr and 98 PNG captures. The [scripted duel](measurements/release/duel.txt) recorded one hit and one elimination. The GIF uses six 1/120 s simulation steps per frame. The other captures include staged poses and magazine positions, all five sites and a brief look at Free Roam on each preset.
- Capture review found overlapping Armory instructions and long site labels. [582f6e2](https://github.com/saghafiaa120-ai/Mafia-3D-Model/commit/582f6e2) shortened and repositioned text after the session. Twenty font width checks at five window widths passed. The package passed build and test checks again. The corrected labels have no second runtime capture.
- The visuals remain stylized. Modular buildings, existing interiors, procedural hands, guard rigs and weapon geometry remain recognizable. There is no full physically based renderer, dynamic shadow mapping, motion capture or wholesale model replacement. Some finger contact, clipping and transitions still need interactive review.
- Manual input latency, extended play, leak testing, audible synchronization, every fitting combination, 4 GB hardware and other GPU drivers remain unverified. Next priorities are controlled fixed-scale comparisons, profiling the surface and rig passes, and long Free Roam crossings. The short preset captures are not low-end performance tests.

## Build and run

Install Rust with rustup and put MinGW-w64 GCC and windres on PATH. In PowerShell from the repository root run

```powershell
rustup toolchain install stable-x86_64-pc-windows-gnu --component rustfmt --component clippy
cargo +stable-gnu build --release --locked
.\target\release\night-frequency.exe
```

The last line starts the game. To package without launching, use Python 3.11+ and run `python tools/package_windows.py`. The ZIP contains NightFrequency.exe, Guide.md, logo.png and Notices.txt.
