# Ruins of Dawn: architecture

Third-person action adventure. Movement, ledges, grapple and twin pistols in the spirit of mid-2000s tomb-exploration games, with an
anime look: cel shading, painted sky, dense grass. Characters, story and names are original.

- **Lead:** Kaia, an adult explorer. Golden blonde, knee-length twin tails tied with turquoise and gold ribbons, blue eyes,
  blue and turquoise suit, two aether pistols and a grapple.
- **Premise:** the floating island of Aethra is fading. Kaia seeks the Heart of Dawn inside the temple.
- **Level (20 to 30 min):** 1) Cliffside: jumps, ledges, climbing. 2) Temple clearing: first fight. 3) Temple: block-and-plate puzzle,
  grapple swing over the abyss, climbing shaft. 4) Colossus arena (boss). 5) Relic and ending. 5 secrets, plus gems.

## Visual target
The look of a top-tier anime open-world RPG, pushed as far as this engine can go:
- **Skin and cloth:** two-tone ramp with a warm terminator and cool shade, ramp row chosen per material; shade colour is a tinted hue, never grey.
- **Face:** shadow shape driven by the sun angle around the head (SDF-style threshold), always clean; soft fringe shadow on the forehead; blush.
- **Hair:** anisotropic highlight band that slides with the view, golden blonde with paler tips, slight translucency of brows and eyes through the fringe.
- **Metal and gems:** painted matcap highlight, emissive cores with bloom.
- **Lines:** outlines coloured per material (dark tint of the base colour), constant width on screen, thinner with distance.
- **Edges:** depth-aware rim light on the lit side. **Grade:** bright, saturated, airy; bloom on highlights only.

## Secondary motion
One spring-bone solver at a fixed step drives hair, clothing (coat tails, cape, ribbons, sleeves) and bust. The twin tails are long chains (8 to 12 joints) and
must stay stable at any speed. Colliders on head, neck, chest,
upper arms, hips and thighs keep everything outside the body. Wind, jumps, turns, swings and landings must all read in hair and cloth.
Bust motion stays subtle and natural: high stiffness, strong damping, a few degrees at most, no motion while idle beyond breathing.

## Rules
- Contracts live in `src/types.rs`. The simulation builds a `Frame`; the renderer only reads it. Systems talk through `Vec<Event>`.
- Fixed 60 Hz simulation step. No `rand` and no wall clock inside it, so scripted tests are reproducible.
- Assets go through `assets::load("path")` and are embedded in the binary. Licences in `assets/CREDITS.md`.
- Must run on Vulkan, DX12 and GLES 3.1 (Android): `downlevel_defaults` limits, no mandatory compute, no optional features.
- Never `unwrap` anything that depends on hardware or user input.
- **Language:** all code, comments, docs, logs and commit messages are in English. Player-facing text is never written in code: use a key
  with `i18n::t` / `i18n::tf`, and add it to every file in `assets/i18n/` (`en.json`, `es.json`). `cargo test` fails if a key is missing.
  Spanish copy is neutral Rioplatense (voseo), short. `Event::Say`, `Event::Hint`, `Hud::prompt`, `Hud::objective` and boss names carry keys.
- Key prefixes per owner: `ui.*`, `say.*`, `hint.*`, `prompt.*`, `objective.*`, `enemy.*`.

## Modules
| Module | Files | Delivers |
|---|---|---|
| render | `src/render/` | `Renderer`: shadows, toon, outlines, sky, water, grass, particles, bloom, UI pass |
| character | `src/character/`, `tools/build_kaia.py`, `assets/kaia/` | `Kaia`: model, expressions, hair physics |
| animation | `src/anim.rs`, `tools/build_anims.py`, `assets/anims/` | `Animator`: `AnimInput` -> `Pose` + `Face` |
| world | `src/world/`, `assets/kit/` | `World`: geometry, collision, ledges, puzzles, checkpoints |
| player | `src/player.rs`, `src/camera.rs` | `Player`, `CameraRig` |
| combat | `src/combat.rs`, `src/enemies.rs` | `Combat`, `Enemies`: guardians and Colossus |
| interface | `src/ui/`, `src/input.rs`, `assets/ui/`, `assets/i18n/` | `Ui`, `InputState`: HUD, menus, touch, gamepad. `Game::situation` tells the touch buttons what helps right now: `ui/touch.rs` decides which ones there are, `ui/thumbs.rs` what a finger on them means |
| audio | `src/audio/` | `Audio`: mixes recorded effects, ambience, voice and the score |
| music | `src/music/`, `src/mood.rs`, `assets/music/` | `Score`, `Player`: adaptive score; `mood::Reader` tells it what happens |
| game | `src/game.rs`, `src/app.rs` | ties everything together |

## Testing without a screen
`ruins-of-dawn --shot out.png [--frames N] [--every N] [--warp CHECKPOINT] [--script "0-90:mv=0,1;40:jump"] [--trace] [--lang es]`
simulates and renders offscreen. Script times are frames; see `Script` in `src/app.rs`.
