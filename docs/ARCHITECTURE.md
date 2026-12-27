# Ruins of Dawn: architecture

Third-person action adventure. Movement, ledges, grapple and twin pistols in the spirit of mid-2000s tomb-exploration games, with an
anime look: cel shading, painted sky, dense grass. Characters, story and names are original.

- **Lead:** Kaia, an adult explorer. Golden blonde, knee-length twin tails tied with turquoise and gold ribbons, blue eyes,
  blue and turquoise suit, two aether pistols and a grapple.
- **Premise:** the Heart of Dawn, which gives Aethra its water and its light, is fading. Kaia seeks it inside the temple.
- **Story:** a journey through the lands of the world. The first chapter, on Aethra, is a memory that teaches the moves. She then
  crosses the world with her mother's map, and a year later the next page ends in a desert: every land has its own look and is one continuous stretch of 3 or 4 levels. From there on nobody tells the player what to do:
  no objectives and no guiding hints, and the parts can be solved in any order.
- **Falling:** nothing floats and there is no abyss. A missed jump ends on solid ground or in shallow water a few metres below, with a way back up.
  The heights that kill (`kill_height`) are only a safety net.
- **Aethra (20 to 30 min):** 1) Gorge: jumps, ledges, climbing. 2) Temple clearing: first fight. 3) Temple: block-and-plate puzzle,
  flooded hall with a grapple swing, climbing shaft. 4) Colossus arena (boss). 5) Relic and ending. 5 secrets, plus gems.
- **The desert, one continuous level:** 1) Court buried in the sand: three suns open the great gate, beyond a floor that breaks, behind a door
  that does not stay open, and on top of the walls. 2) Hall of the roots: a fight, and the seed. 3) Dry gorge (`wadi.rs`): a high sluice over a
  broken aqueduct and a deep one in a cistern bring the water back and open the dam, in any order. 4) Hollow of the great tree: the last fight,
  and the seed is planted. 5 secrets.
- **The port, on the way from the desert to the ice (`harbour.rs`, its pieces in `town.rs`):** canals and squares, and people instead of statues.
  1) Quays along a canal. 2) Square with three winches in any order: a flooded warehouse, the bell tower, a walled garden with blocks and plates.
  Together they lift the gate of the arsenal. 3) Wharf: raiders, their captain and a hound, then the ship with the next page of the map. 3 secrets.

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
- The picture has its own beat: `Game` shows each frame between the last two steps (`Motion` in `src/game.rs`), so whatever a step moves stays
  even at 144 fps and in slow motion. The camera and the interface run once per frame. Nothing else has to care, as long as `draw` lists things
  in the same order every time.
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
| captain | `src/enemies/captain.rs` | how he hides, loads, shoots, charges and jumps aside; the same plans in the same order, so that he can be learned |
| falls | `src/enemies/ragdoll.rs` | bodies of people who are beaten, and the weapons they drop |
| weapons | `Arsenal` in `src/types.rs` | the twin pistols never run out; the blunderbuss is won from the captain, kept in `settings.json`, and its loads in each run |
| interface | `src/ui/`, `src/input.rs`, `assets/ui/`, `assets/i18n/` | `Ui`, `InputState`: HUD, menus, options, touch, gamepad. `Game::situation` tells the touch buttons what helps right now: `ui/touch.rs` decides which ones there are, `ui/thumbs.rs` what a finger on them means |
| audio | `src/audio/` | `Audio`: mixes recorded effects, ambience, voice and the score |
| music | `src/music/`, `src/mood.rs`, `assets/music/` | `Score`, `Player`: adaptive score; `mood::Reader` tells it what happens |
| game | `src/game.rs`, `src/app.rs` | ties everything together |

## Options and the window
- `ui/settings.rs` is what the player chose and its file. Every value is read on its own: a missing or damaged one keeps its default, so files of
  any version load. `ui/options.rs` knows the steps, limits and texts of the values, `ui/menu.rs` the tabs (`Section`). A phone shows fewer: it
  has no window and always waits for its screen.
- `Video` holds a preset plus the single choices that differ from it (`render::Tuning`); with any of those the preset reads "custom". A change goes
  `UiAction::Video` -> `Request::Video` -> `app::run`, which applies it in the same frame.
- `app::Window` starts in borderless full screen on the monitor of the remembered place. Alt+Enter and F11 are taken out of the events there, so
  neither menu nor game sees that Enter. After changes of the monitors or by the window manager it looks at the result a second later (`settle`).
- `app::Pace` keeps the frame limit and sleeps before the input is read. When the monitor already sets nearly the same beat, the limit steps back.
  Phones start at 60: many refresh at 90 or 120 Hz, which costs heat and battery. It gets faster only if the
  player wants it.
- Command line: `--fullscreen`, `--windowed`, `--size 1600x900` (a window of that size), `--quality low|medium|high`, `--lang es`. They count as the
  player's latest choice.

## Animals, grass and guards on watch
- `world/fauna/` moves birds, butterflies and small animals: only for the eye, nothing in the game depends on them.
- `world/terrain.rs` grows the tall grass and `world/level/cover.rs` tells how well it hides Kaia. `World::watches` lists the guardians that patrol,
  `enemies/senses.rs` what they see and hear. A step in the grass sends `Sfx::Rustle`, which also parts the blades. A trigger with
  `Action::Wake(zone)` starts the ambush of that zone.

## Rooms and their light
- `world/level/gaps.rs` walks, jumps and looks around in every room of the temple and fails when she could leave it, when the camera sees through
  a wall or when two faces share a plane (they would flicker: keep them `PROUD` apart). After changing a room, run it with `cargo test gaps`.
- `render/light.rs` works out the ambient light and occlusion of the scenery from the real geometry while the level loads. The rooms it covers are
  listed in `world/level/scene.rs`. `render/movers.rs` adds the contact shadows of whatever moves, and `shaders/occlusion.wgsl` fine
  shadows in screen space on the high preset.

## Chapters
- **How levels are designed, with all the measures and the checks they have to pass: `.claude/skills/level-design/SKILL.md`.**
- `world/level/reach.rs` explores everything Kaia can get to with the real controls. She climbs any solid edge, so this is what proves that no
  gate can be passed by.
- Every chapter keeps its own saved run (`Settings::run` is the current one, `Settings::shelf` has the others); the title lists them.
- `chapter.rs` lists them. `world/level/mod.rs` builds the level of one, and its `Rules` say which flags open what and where the relic is.
- In an open chapter (`Chapter::open`) the checkpoints have no order: a run keeps its deeds, the flags that outlive a fall. In the others the
  number of the checkpoint tells everything.
- `Request::Travel` replaces the loaded chapter. `Game::trip` says why, and `Game::arrive` goes on from there.
- `CHAPTER=court cargo test gaps` looks for holes in the second one, and `cargo test bot_ -- --ignored` plays all of them.

## Testing without a screen
`ruins-of-dawn --shot out.png [--frames N] [--every N] [--chapter court] [--warp CHECKPOINT] [--blunderbuss] [--script "0-90:mv=0,1;40:jump"] [--size 1920x1080] [--quality low] [--trace] [--lang es]`
simulates and renders offscreen. Script times are frames; see `Script` in `src/app.rs`.
