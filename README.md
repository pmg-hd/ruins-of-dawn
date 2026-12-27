# Ruins of Dawn

A third-person action adventure with an anime look, written in Rust on SDL3 and wgpu. Climb a gorge of forgotten ruins,
face the Colossus and then find your own way through lands on the other side of the world, as Kaia, an explorer with twin aether pistols and a grapple.

Runs on Windows (Vulkan, DirectX 12) and Android 8 or newer (Vulkan, OpenGL ES 3.1), and on Linux for development. English and Spanish.

## Build
| Target | Command | Needs |
|---|---|---|
| Desktop | `cargo run --release` | Rust, CMake, a C compiler |
| Windows from Linux | `tools/build_windows.sh` | mingw-w64 |
| Android | `tools/build_android.sh` | Android SDK 36, NDK r28+, JDK 17+, cargo-ndk |

GitHub Actions tests every push to `main`, plays the APK on an emulated phone and publishes the APK and the EXE at
[releases/tag/nightly](https://github.com/pmg-hd/ruins-of-dawn/releases/tag/nightly). Pushing a tag such as `v0.1.0` publishes a release.

SDL3 is compiled from source by Cargo. Every asset is embedded, so the result is a single executable or APK.

## Controls
| Action | Keyboard and mouse |
|---|---|
| Move / look | WASD / mouse |
| Jump, climb up | Space |
| Interact, recover grip | E |
| Grapple | Q |
| Dodge | Shift |
| Aim / fire | Right / left button |
| Melee | F |
| Medkit | H |
| Pistols / blunderbuss | 1 / 2 |
| Walk / crouch / lamp | Ctrl / C / L |
| Pause | Esc |
| Full screen or window | Alt+Enter, F11 |

Gamepads and touch are supported too; prompts change to match the device in use.

## Project
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md): design, module contracts, testing without a screen.
- [assets/CREDITS.md](assets/CREDITS.md): sources and licences.
- Add a language: copy `assets/i18n/en.json`, translate the values, add the language in `src/i18n.rs`. `cargo test` checks the keys.

## Author and licence
Created by **Pablo Medina**. The code is under the [MIT licence](LICENSE). Models, animations, sounds and fonts keep their own licences,
listed in [assets/CREDITS.md](assets/CREDITS.md); all of them allow redistribution.

SDL3's Java classes in `android/app/src/main/java/org/libsdl` are under the zlib licence.
