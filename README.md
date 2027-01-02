# Ruins of Dawn

A third-person action adventure with an anime look, written in Rust on SDL3 and wgpu. Climb a gorge of forgotten ruins,
face the Colossus and then find your own way through lands on the other side of the world, as Kaia, an explorer with twin aether pistols and a grapple.

Runs on Windows (Vulkan, DirectX 12) and Android 8 or newer (Vulkan, OpenGL ES 3.1), and on Linux for development.
Choose English, Español (Argentina) or Español (neutro) under Options → Language.

## Build
| Target | Command | Needs |
|---|---|---|
| Desktop | `cargo run --release` | Rust, CMake, a C compiler |
| Windows from Linux | `tools/build_windows.sh` | mingw-w64 |
| Android | `tools/build_android.sh` | Android SDK 36, NDK r28+, JDK 17+, cargo-ndk |

GitHub Actions tests every push to `main`, plays the APK on an emulated phone and publishes the APK and the EXE at
[releases/tag/nightly](https://github.com/pmg-hd/ruins-of-dawn/releases/tag/nightly). Pushing a tag such as `v0.1.0` publishes a release.

SDL3 is compiled from source by Cargo. Every asset is embedded, so the result is a single executable or APK.
Keep each tracked file below 50 MB (50,000,000 bytes). Store builds and video captures in `dist/`.
Run `python tools/check_git_size.py` after staging, or pass `origin/main..HEAD` to check the outgoing commits too.

To playtest Marenza directly on desktop, run `cargo run --release -- --playtest harbour` or
`ruins-of-dawn.exe --playtest harbour`. This opens a fresh expedition with the atlas unlocked.
Options and checkpoints last until you quit. Your regular saves stay untouched. Use `keep`, `lagoon`, `orrery`, `basalt`, `mine`, `roots`, `pass` (The Thawing Choir), `canopy` (The Hanging Rain), `necropolis` (The Weight of Noon), `court` or
`prologue` to test those chapters. Combine with `--shot view.png --frames 300` for a repeatable capture.

## Controls
| Action | Keyboard and mouse | Gamepad (Xbox labels) |
|---|---|---|
| Move / look | WASD / mouse | Left / right stick |
| Jump, climb up | Space | A |
| Sprint | Shift | Click left stick |
| Slide tackle, lower over an edge, let go, dive | C | Click right stick |
| Dodge | Ctrl | B |
| Interact, push, recover grip, take or leave cover | E | X |
| Grapple | R or middle mouse | RB |
| Aim / fire | Right / left mouse | LT / RT |
| Punch | F or mouse X1 | X, when somebody is at hand |
| Kick | G | Y |
| Guard, parry | Q or mouse X2 | LB |
| Medkit | H | D-pad up |
| Pistols / blunderbuss | 1 / 2 | D-pad left / right |
| Walk | Z | Tilt the left stick gently |
| Crouch | Hold X | Tap D-pad down |
| Lamp | L | View |
| Pause | Esc | Menu |
| Expedition map, after the prologue | M | View while paused |
| Full screen or window | Alt+Enter, F11 | — |

**Descent.** Face a drop or the top of a ladder. Tap C when offered to turn and hang.
Release the direction, then climb or tap C again to let go without launching.
Space still jumps. X and Ctrl still release a hold. On touch use the labelled buttons.

**Swimming.** In deep water hold C to dive, release to float and use Space to climb out.
On a gamepad tap D-pad down to dive and tap again to float. Use A to surface and climb.
On touch hold the down arrows underwater. Follow the bright ripples overhead. The arrow by the air gauge
shows how many metres Kaia still needs to rise to breathe.

**Water quality.** Options → Graphics → Water follows the graphics preset until you change it.
Very low keeps the original surface. Low adds ripples and underwater light, Medium adds wakes and
lamp reflections, and High uses the scene for reflections and refraction on supported devices.

**Close combat.** Punches and kicks link into chains, and the last link decides how they end: four punches throw somebody into the air,
three and a kick send him into the others, punch-kick-punch goes through a shield, and there are more to find. Push towards somebody
and strike: Kaia crosses several metres by herself. Wait a moment inside a chain for a heavy blow, or fire in the middle of it for two shots at point blank.
In a fight the hook brings one of the lighter enemies over, also in the middle of a chain. Punch or kick while he flies to meet him.
It takes a few seconds to recharge, less if you vary your blows. Brutes and shields stand firm.
In the air kick to fly forwards or punch to dive. Slide on the ground, then jump or strike to follow through.
Press guard just before impact to parry, from whatever side it comes, and strike back. Hold it to block a frontal weapon strike.
The counter grows with every hit and goes with a wound or a pause. Once the fist and the boot beside it light up, press both.
Dodge gunfire, hazards and shockwaves.

**Cover.** With enemies near, a wall, a crate or a corner offers cover. Press E there, or slide into it. Under fire it is enough to
walk against it. Move along it, aim or fire to lean out, and push away from it or walk on past its end to leave. Shots from the other side do not reach Kaia while she is down. Blows do. On touch the
offer appears as a button and only where it is of use.

**DualSense.** On a computer its triggers push back according to the weapon and its light shows Kaia's health. On a USB cable its
speaker and its fine vibration join in. Turn it off under Options → Controls → DualSense effects.

**Stamina.** Choose Hold (default), Toggle or Off under Options → Controls → Sprint. Sprinting, sliding and
blocking share the gold bar. Lower your guard and ease off the sprint to recover. After exhaustion, wait for the
diamond at 40%. Toggle switches off at exhaustion. A well-timed parry restores stamina.

**Touch.** Push the left thumb farther for sprint. Pull back to jog. The compact layout offers Slide while
moving and Guard in a fight. Tap Attack at close range or in midair to punch, or hold to aim and fire. Kick has its own button beside it in a fight.
The full layout has separate attack buttons. The sprint setting applies to both layouts.

## Between expeditions

Finish the prologue to open Kaia's house. She returns here after every expedition. Choose the next destination at the map table
and her clothes at the wardrobe, explore the watermill, display your collection and practise in the courtyard.
The pool, stream and garden are open from the start. The house has its own mementos and records in each save.
For a temporary visit use `--playtest home`. See the [house guide](docs/campaign/Kaia-home.md) for controls and routes.

Open the wardrobe in her bedroom upstairs to try on an outfit.
To switch wetsuits, move right on the **Outfit** row from **Dive (one-piece)** to **Reef (two-piece)**.
Drag Kaia with the mouse or a finger, or use the right stick, to turn her. Try running or taking a guard stance. The winter coat has a separate beanie switch.
Kaia starts in the field vest. Saved choices stay as they were. Clothing is cosmetic and follows your choice between levels.
The [wardrobe guide](docs/Kaia-wardrobe.md) covers the controls, fitting process and checks.

## Kaia's atlas
The atlas lies on the map table at home. Use the table, press M or choose **Expedition map** in the pause menu to open it directly,
also in the middle of an expedition: the game waits behind it. Travelling to another place from there asks first and keeps
the checkpoint and the items. You can revisit Aethra, explore the Buried Court
or choose any of the ten expeditions. All twelve destinations are playable.
Finishing a trip shows elapsed play time, personal best when available, secrets, gems, falls, guardians defeated,
shots and accuracy. From there Kaia goes home or repeats the expedition.
Once Kaia has reached home for the first time, pause and choose **Return to Kaia’s house** to leave an expedition early.
Confirm to keep the checkpoint and collected items, or cancel to stay in the level. This works on later visits to the prologue too.
**Continue** follows the selected save to the active expedition or, between trips, to the house.
New Game starts a separate save. Use Switch save on the title screen to go back to an earlier one.

Use the arrows or D-pad to move, Enter or A to open a card and confirm a trip, and Esc or B to go back.
Tab, Page Down or RB cycles through the map, list and tools. Page Up or LB goes the other way.
Click or tap a pin to inspect it, drag the paper to move it, and use the wheel or pinch to zoom.

## Project
- [Campaign and lore](docs/campaign/README.md), [world map](docs/campaign/World-map.md) and [Kaia's house](docs/campaign/Kaia-home.md)
- [Kaia's model sheet, turnaround and rig](art/kaia/README.md)
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md): design, module contracts, testing without a screen.
- [assets/CREDITS.md](assets/CREDITS.md): sources and licences.
- Add a language: copy `assets/i18n/en.json`, translate the values, add the language in `src/i18n.rs`. `cargo test` checks the keys.

## Author and licence
Created by **Pablo Medina**. The code is under the [MIT licence](LICENSE). Models, animations, sounds and fonts keep their own licences,
listed in [assets/CREDITS.md](assets/CREDITS.md). [Kaia's source notes](assets/kaia/CREDITS.txt) identify the project's Meshy model and the public-domain inputs.

SDL3's Java classes in `android/app/src/main/java/org/libsdl` are under the zlib licence.
