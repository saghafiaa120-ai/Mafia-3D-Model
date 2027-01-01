<p align="center"><img src="assets/logo.png" alt="Signal Section crest" width="110"></p>

# Night Frequency

**Mafia 3D · Single-player first-person action · Windows x64**

A crewless tug is still broadcasting from Sable Quay. As Midnight, recover the recorder, track a counterfeit rescue signal through five industrial sites and get the ferry home before the floodgate closes.

<!-- gallery -->
![Sable Quay in the rain, with the customized Vesper carbine](documentation/assets/field.jpg)

[Play and controls](#install-and-play) · [Equipment](#equipment) · [Build](#build-from-source) · [First-person validation](documentation/hands.md)

### On the quay

![Midnight raises the sabre and strikes a guard on the dock](documentation/assets/duel.gif)

The game simulated this duel with scripted inputs. The loop shows 36 frames at 20 frames per second. The gallery uses the player camera for combat and staged equipment poses. All captures come from the same session, before the [final contact corrections](documentation/hands.md).

### First-person equipment

![The Dusk sabre in Midnight’s right hand](documentation/assets/grip-4.jpg)

Hold **V** to inspect the weapon, or use the right mouse button with the sabre equipped to bring the blade across the body. Once the last grenade or bottle leaves the hand, the fingers relax until you select another item.

<details>
<summary>Inspecting, guarding and handling throwables</summary>

![Inspecting the Dusk sabre](documentation/assets/inspect-4.jpg)
![Cross-body guard on the quay](documentation/assets/guard-4.jpg)
![Frag grenade ready to throw](documentation/assets/grip-5.jpg)
![Holding a lit Molotov by the bottle body](documentation/assets/grip-6.jpg)
![Ready stance after using the last grenade](documentation/assets/empty-5.jpg)

</details>

<details>
<summary>Midnight, the operations desk and the Armory</summary>

![Midnight at the operations desk](documentation/assets/desk.jpg)
![Paused with the Dusk sabre equipped](documentation/assets/pause-4.jpg)
![Vesper with bronze finish, tiger stripe and prism optic](documentation/assets/armory-rifle.jpg)

</details>

<details>
<summary>Reloads and combat effects</summary>

![The support hand seats the Vesper magazine](documentation/assets/feed-1.jpg)
![Meridian magazine replacement at Blackfrost](documentation/assets/reload-sniper.jpg)
![Feeding the Tidebreaker shotgun](documentation/assets/reload-shotgun.jpg)
![RPG impact and the damage vignette](documentation/assets/burst-7.jpg)

</details>

<details>
<summary>Campaign locations, Free Roam and picture settings</summary>

![Dish antennas at Meridian Array](documentation/assets/site-2.jpg)
![Snow over Blackfrost Depot](documentation/assets/site-4.jpg)
![Night patrol in Free Roam on Ultra](documentation/assets/roam-3.jpg)
![Individual settings with the High preset](documentation/assets/settings.jpg)

</details>
<!-- /gallery -->

## Take the assignment

**Campaign** starts at the docks. Follow the gold marker, hold **E** at the objective and reach extraction. At Meridian Array, defend the uplink for 14 seconds. The trail continues through Vey Floodgate, Blackfrost Depot and Vesper Relay Hill. Completed objectives set checkpoints. Difficulty, time, accuracy and kills count toward your best score.

**Free Roam** opens an endless district of containers, shelters and lamp-lit streets. Patrols reinforce gradually. Kills replenish medical supplies and part of each firearm magazine. Grenades return every kill, bottles every second kill and rockets every third.

**The Armory** opens from the desk or pause screen. Drag the model, scroll to zoom and switch weapons with Q / E. Choose a fitting with the mouse or Up / Down, then use Left / Right to change it. Pair a pattern with an accent to reveal the inlay. Satin, matte and mirror steel change the highlight response. Save three whole-kit presets locally. Fittings are cosmetic, including extended magazines.

## Install and play

Use 64-bit Windows with an OpenGL driver that supports GLSL ES 1.00 shaders, a keyboard and a mouse. The validation machine has 8 GB of installed RAM. A 4 GB system with shared graphics memory is unverified. Start with Low and 960 × 540 on slower hardware.

If you have the portable ZIP, extract it and open **NightFrequency.exe**. Maps, models, textures and audio are embedded. No game server or account is required. The source repository excludes build products.

| Input | Action |
| --- | --- |
| WASD · Shift · Space | Move, sprint, jump |
| Ctrl or C | Crouch, or slide while sprinting forward |
| Left mouse · Right mouse | Fire or cut, aim or raise the sabre |
| 1–8 or wheel · R · Hold V | Select weapon, reload, inspect |
| Hold E · H · G | Interact, use a medkit, deploy the drone |
| Hold M · Esc | Map, pause or return |
| F1 · F2 · F3 | Free Roam from desk, settings, armory from desk or pause |

### Equipment

| Slot | Weapon | Field notes |
| --- | --- | --- |
| 1 | Vesper carbine | 24 rounds. Rock the curved magazine home and charge after a dry reload. |
| 2 | Finch sidearm | 12 rounds. The slide cycles on fire and locks back on empty. |
| 3 | Meridian SR | 5 rounds. Bolt action, magnified sight and a removable box magazine. |
| 4 | Dusk sabre | Two diagonal cuts and an overhead chop. A fully raised guard reduces frontal rifle damage by 35% outside a swing. |
| 5 | Frag grenade | Two charges. Release from the hand, timed detonation and fragments. |
| 6 | Molotov | Two bottles. A moving wick and burning ground mark the impact area. |
| 7 | RPG | Two rockets. Watch the support hand bring the next round to the tube. |
| 8 | Tidebreaker 12 | Six shells. One loading cue per missing shell, then a pump stroke. |

A switch cancels a reload. The feed bar shows progress. Ammunition commits when the reload finishes. Shot count, magazine capacity, damage and reload duration are independent of the selected finish.

### Picture settings

| Preset | Defaults |
| --- | --- |
| Low | Baked surfaces, basic character detail, optional effects off |
| Medium | Surface detail and particles |
| High | Contact shadows, wet surfaces, ambient occlusion, environmental effects and soft AA |
| Ultra | Closer-detail character meshes at distance, edge filtering, grain and subtle lens effects |

F2 allows independent changes to the six effect switches, render scale, anti-aliasing, draw distance and frame limit. Adaptive scale steps down to 62.5% during sustained slow frames. Fixed scale leaves the HUD at window resolution. Downscaled scenes use bilinear filtering. Frame limits range from 30 to 144 FPS or uncapped. Menus cap at 60 and inactive windows at 15. Changing preset or pressing R in settings restores its picture defaults.

Settings, three presets, scores and progress share `%LOCALAPPDATA%\NightFrequency\field-record.txt`. Legacy NF1 and NF2 profiles are accepted. Back up this file before manually resetting it.

<details>
<summary>راهنمای کوتاه فارسی</summary>
<div dir="rtl">

برای شروع داستان، گزینهٔ Open campaign را انتخاب کنید. نشان طلایی را دنبال کنید و کنار هدف کلید E را نگه دارید. برای باز کردن نقشه M و برای بررسی سلاح V را نگه دارید. با کلیک راست و شمشیر آماده، بخشی از آسیب تیرهایی که از روبه‌رو می‌آیند کم می‌شود. با F2 تنظیمات را تغییر دهید. برای سیستم ضعیف‌تر از Low و اندازهٔ ۹۶۰×۵۴۰ شروع کنید. با F3 در منوی اصلی یا توقف بازی، ظاهر سلاح‌ها را تغییر دهید و در سه جایگاه ذخیره کنید.

</div>
</details>

## Build from source

Use stable Rust with the GNU x64 Windows toolchain and MinGW-w64 GCC and windres on PATH. The packaging and shader checks require Python 3.11 or newer. From the repository root in PowerShell run

```powershell
rustup toolchain install stable-x86_64-pc-windows-gnu --component rustfmt --component clippy
cargo +stable-gnu build --release --locked
.\target\release\night-frequency.exe
```

To check and package the game without launching it, run

```powershell
python tools/check_shaders.py
python tools/package_windows.py
```

The packager checks formatting, strict Clippy, release tests and the release build, then writes `dist/NightFrequency-Windows-x64.zip` with the executable, offline guide, emblem and notices. The shader checker links the six GLSL pairs in a hidden Windows OpenGL context.

## Inside the project

| Location | Responsibility |
| --- | --- |
| `src/main.rs`, `sim.rs`, `campaign.rs` | Macroquad owns the frame loop. Bevy App and ECS advance the single-player state from the input resource. |
| `motion.rs`, `damage.rs`, `obstacles.rs` | Swept movement against box cover, support heights, projectile contacts, destructible crates and local crater tessellation. |
| `actors.rs`, `rig.rs`, `hands.rs`, `portrait.rs` | 11 equipment and arm transforms, a 16-joint palette per hand, 13-joint guards, two-bone arm IK and a separate Midnight portrait. |
| `architecture.rs`, `geometry.rs`, `free.rs` | Immutable indexed pages, frustum bounds, streamed 26 m cells and reusable neighbourhood lighting. |
| `surfaces.rs`, `atmosphere.rs`, `post.rs` | Normal and roughness detail over baked lighting, distance haze, water, grading, AA and damage feedback. |
| `customization.rs`, `interface.rs`, `profile.rs` | Armory, inventory, menu, HUD and atomic profile replacement. |
| `assets/`, `tools/` | Embedded resources, offline mesh and surface bakers, release packaging and validation. |

Geometry stays resident while joint matrices and finish parameters change. The guard renderer selects from three detail levels using projected size. Occluded guards skip drawing. Distant feet update less often while combat continues at simulation rate. Free Roam keeps a bounded neighbourhood and prioritizes nearby missing cells. The rendering path uses Macroquad and miniquad OpenGL with CPU skinning fallbacks.

The hands share one mirrored, weighted mesh. Each finger has three moving joints. Grip poses follow the hilt, trigger, magazine, bolt, pump, rocket or injector as appropriate. The sleeve ends follow the wrist targets. Swapping gear lowers the outgoing pose in camera space before raising the new one.

### Assets and attribution

The supplied `noir.glb` is the source for Midnight. The operator baker preserves the original 132 parts and packs positions, local UV ranges and baked lighting. The credits include the Lee Perry-Smith head scan (CC BY 3.0), Amazon hand assets (MIT) and MakeHuman guard resources. Keep [the asset notices](assets/CREDITS.txt) with redistributions. The repository has no blanket license for the game or the supplied character.

- [WebXR generic hand](https://github.com/immersive-web/webxr-input-profiles/tree/main/packages/assets/profiles/generic-hand) uses the [assets package MIT license](https://github.com/immersive-web/webxr-input-profiles/blob/main/packages/assets/LICENSE.md). The original right-hand mesh and weights were packed into 34,044 bytes and fitted with leather shading. Rebuild with `python tools/bake_hand.py path/to/right.glb` and NumPy. The baker checks the exact source hash.
- [Asphalt 02](https://polyhaven.com/a/asphalt_02), [Concrete Wall 004](https://polyhaven.com/a/concrete_wall_004) and [Leather White](https://polyhaven.com/a/leather_white) are [Poly Haven CC0](https://polyhaven.com/license). The offline baker packs normal XY, relative albedo with crevice detail and roughness into RGBA. The three mip sources total 196,918 bytes.
- Quaternius [Sword](https://poly.pizza/m/ajOJ2NLz5m), [Claymore](https://poly.pizza/m/BBhN1O6TOL) and [Scope](https://poly.pizza/m/Y9DSevnvGq) are CC0. Selected geometry was fitted, recolored and quantized.
- The existing armory atlas uses ambientCG [Metal 011](https://ambientcg.com/view?id=Metal011) and [Metal 028](https://ambientcg.com/view?id=Metal028), plus Poly Haven [Green Metal Rust](https://polyhaven.com/a/green_metal_rust) and [Hessian 230](https://polyhaven.com/a/hessian_230). Audio credits are in the notices.

Normal builds use the checked-in assets. For offline baking install NumPy and Pillow. Run `python tools/bake_operator.py` for Midnight, `python tools/bake_arms.py SOURCE` with the three named GLBs, or `python tools/bake_detail.py SOURCE` with the individual 1K JPG diffuse, OpenGL normal and ARM maps. The scripts describe the expected file names.

## Troubleshooting and limits

- For missing resource tools, put the MinGW-w64 bin directory containing both `gcc.exe` and `windres.exe` on PATH before building.
- For stutter, try a fixed render scale, a sustainable frame cap and fewer reflection or environment effects. Integrated graphics shares memory with Windows.
- If a save fails, check free space and write access under LocalAppData. A damaged optional cosmetic record can revert to factory gear.
- Lighting uses baked shadows, small contact projections, local occlusion and approximate reflections. There is no full PBR pipeline, dynamic shadow map or screen-space ray tracing. Hands and enemies use procedural rigs. The full-body protagonist is primarily a portrait.
- Next steps include broader device testing, more authored grip poses, close-range contact refinement and profiling busy Free Roam crossings.

<!-- report -->
See the [hand and animation checks](documentation/hands.md) for the latest run and the [graphics report](documentation/validation.md) for the previous upgrade.
<!-- /report -->
