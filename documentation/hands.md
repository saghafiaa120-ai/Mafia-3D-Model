# First-person hands and equipment

[Return to the gallery](../README.md#first-person-equipment) · [Previous graphics report](validation.md)

## What changed

The previous glove consisted of separate solids for the palm and fingers. Both hands now share a continuous mesh of 1,180 vertices and 2,314 triangles. A 16-transform palette moves the palm and three segments of each digit. Up to four influences per vertex blend the joints. The left hand mirrors the entire skin. Both draws share the same buffers and leather tile. If either shader is unavailable, both the equipment and hands use CPU skinning so their depth conventions agree.

The renderer calculates equipment motion in camera space, then places the hands, solves the elbows and places the sleeve ends at the wrists. Changing weapons lowers the last visible pose for 80 ms and raises the selected equipment over the remaining 180 ms. Damage, ammunition, switch cooldown and hit timing are unchanged.

| Equipment | Hand behavior |
| --- | --- |
| Vesper | Trigger squeeze, fore-end or angled foregrip support and a separate magazine grip |
| Finch | Two-hand hold, independent slide handling and straight magazine seating |
| Meridian | Long fore-end support, lateral magazine change and right-hand bolt reach |
| Dusk | Right-handed hilt wrap, counterbalancing left hand, cross-body guard, two cuts and an overhead strike |
| Frag | Wide wrap around the body, wind-up, release and follow-through |
| Molotov | Lower support on the bottle body with a more open grip and distinct carry angle |
| RPG | Forward vertical grip and support beneath the incoming rocket |
| Tidebreaker | Support wrist follows the pump and changes to a shell cradle at the loading gate |
| Medical injector | The support hand leaves the weapon and closes around the injector |
| Empty hands | After the last frag or bottle the hand relaxes, with movement and breathing layered over it. There is no separate unarmed equipment slot. |

## Source and asset checks

The selected [WebXR right hand](https://github.com/immersive-web/webxr-input-profiles/tree/main/packages/assets/profiles/generic-hand) carries the [Amazon MIT license](https://github.com/immersive-web/webxr-input-profiles/blob/main/packages/assets/LICENSE.md). The [notices](../assets/CREDITS.txt) record the original blob. The [offline baker](../tools/bake_hand.py) checks its SHA-256, combines redundant influences, welds compatible vertices and quantizes the mesh and weights to 34,044 bytes. No new Rust dependency or external animation clip is required.

The [Sketchfab arm rig](https://sketchfab.com/3d-models/fps-arm-rig-ee663889c8a9476e825dc63349f2e00c) and [Quaternius library](https://quaternius.com/packs/universalanimationlibrary.html) were considered. The WebXR mesh already had individual finger weights and could be fitted directly to the existing weapons. [ozz-animation](https://github.com/guillaumeblanc/ozz-animation) would add a separate C++ animation runtime. Mixamo and OpenGameArt did not yield a verifiable individual first-person asset in this review. No files from those candidates were integrated.

## One validation session

The Windows release at [ca660de](https://github.com/saghafiaa120-ai/Mafia-3D-Model/commit/ca660de) exited successfully with empty stderr. The session produced 131 real captures, including scripted inputs and staged game poses. Review covered the eight grips, draw and inspection poses, firearm feeds, pump, bolt, sights, scope, guard, recovery, throws, empty hands, rocket and healing. The [scripted encounter](measurements/hands/duel.txt) recorded one hit and one elimination. The README contains 18 JPEGs and a GIF made from 36 consecutive simulation frames.

Both runs used High, fixed scale, a 1279 × 720 framebuffer and the same five-site route. The previous measurements were already on disk. The new session included more capture work outside the timing windows.

| Route | Mean FPS | 1% low FPS | Median ms | p95 ms | p99 ms | Frames below 30 FPS |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| [Previous settled](measurements/release/frames.txt) | 46.8 | 18.8 | 19.73 | 32.53 | 45.61 | 9 |
| [New settled](measurements/hands/frames.txt) | 65.6 | 23.3 | 14.04 | 25.71 | 36.96 | 4 |
| [Previous combat](measurements/release/combat.txt) | 51.9 | 26.7 | 18.89 | 24.99 | 29.22 | 4 |
| [New combat](measurements/hands/combat.txt) | 74.4 | 22.8 | 12.93 | 20.22 | 28.47 | 4 |

Combat mean FPS rose, while the slowest nine of 900 frames produced a lower 1% low. A single run cannot attribute these changes to the rig. The [process counters](measurements/hands/process.json) cover the entire session, including PNG encoding. Compared with the [previous session](measurements/release/process.json), peak working set fell from 447.6 to 381.3 MiB, process CPU rose from 17.86% to 19.04% and mean busiest GPU engine fell from 55.12% to 35.76%. System CPU averaged 85.81% across [15 samples](measurements/hands/samples.csv). Shared graphics memory counters remain unreliable on this driver.

**After capture** [8dc7717](https://github.com/saghafiaa120-ai/Mafia-3D-Model/commit/8dc7717) closed the Finch frame gap, adjusted its support grip, tucked the glove openings into the sleeves, cleared the fingers on release and raised the rocket loading path. The captured build passed 89 tests. The packaged build passed all 90, including the new projected finger-clearance test. Formatting, strict release Clippy, six shader link checks and the locked release build passed. No second game launch was made. These final corrections, continuous manual input and every cosmetic combination still need visual review. Grip tests sample vertices and poses and cannot rule out every intersection.
