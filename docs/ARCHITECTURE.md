# Ruins of Dawn: architecture

Third-person action adventure. Movement, ledges, grapple and twin pistols in the spirit of mid-2000s tomb-exploration games, with an
anime look: cel shading, painted sky, dense grass. Characters, story and names are original.

- **Lead** — Kaia is an adult explorer with green eyes and a single high blonde ponytail. She wears an olive halter and cargo shorts,
  fingerless gloves and leather boots. A dark choker with a compass is an accessory of her wardrobe. She carries twin aether pistols and a grapple.
  The [character specification](../art/kaia/README.md) includes her turnaround, facial expressions and rig.
- **Premise:** the Heart of Dawn, which gives Aethra its water and its light, is fading. Kaia seeks it inside the temple.
- **Story:** a journey through the lands of the world. The first chapter, on Aethra, is a memory that teaches the moves. She then
  crosses the world with her mother's map. The oasis a year later and Marenza weeks after that are pages in her story.
  Players can explore these pages in any order once they take the Heart. See [campaign continuity](campaign/README.md).
- **Falling:** nothing floats and there is no abyss. A missed jump ends on solid ground or in shallow water a few metres below, with a way back up.
  The heights that kill (`kill_height`) are only a safety net.
- **Aethra (20 to 30 min):** 1) Gorge: jumps, ledges, climbing. 2) Temple clearing: first fight. 3) Temple: block-and-plate puzzle,
  flooded hall with a grapple swing, climbing shaft. 4) Colossus arena (boss). 5) Relic and ending. 5 secrets, plus gems.
- **The desert, one continuous level:** 1) Court buried in the sand: three suns open the great gate, beyond a floor that breaks, behind a door
  that does not stay open, and on top of the walls. 2) Hall of the roots: a fight, and the seed. 3) Dry gorge (`wadi.rs`): a high sluice over a
  broken aqueduct and a deep one in a cistern bring the water back and open the dam, in any order. 4) Hollow of the great tree: the last fight,
  and the seed is planted. 5 secrets.
- **The port, on the way from the desert to the ice (`harbour.rs`, its pieces in `town.rs`):** canals and squares, and people instead of statues.
  The [bell route](campaign/levels/02.md) goes through a mooring, the roof market, the ringers' procession, a submerged clapper and the clock bridge.
  The garden and three suns are optional. Defeating the captain and securing his weapon open the pier. Take the third page, then return for missing suns or set sail.
- **Dune Necropolis (03)** uses a separate atlas key, encounter and item manifest. [Construction](../src/world/level/necropolis/route.rs) and [puzzle state](../src/world/level/necropolis/scales.rs) share ordinary level gates. Save the jar flags individually, reconstruct the animated load on restore and record the oar separately from the departure event. The [controller route](campaign/routes/03.txt) includes a return through the upper shortcut.
  `harbour/district.rs` builds the traversal, `bells.rs` owns the moving parts and cutaways, and `details.rs` adds local landmarks.
  The `harbour` identity stays fixed. `Settings::migrate_marenza` maps layout zero to dry checkpoints in layout one and preserves the old item order.
  Flags, known checkpoints, defeated crew and the optional shed population live on the run. Reloading settles mechanisms at their saved endpoints.

## Visual target
The look of a top-tier anime open-world RPG, pushed as far as this engine can go:
- **Skin and cloth:** two-tone ramp with a warm terminator and cool shade, ramp row chosen per material; shade colour is a tinted hue, never grey.
- **Face:** shadow shape driven by the sun angle around the head (SDF-style threshold), always clean; soft fringe shadow on the forehead; blush.
- **Hair:** anisotropic highlight band that slides with the view, golden blonde with paler tips, slight translucency of brows and eyes through the fringe.
- **Metal and gems:** painted matcap highlight, emissive cores with bloom.
- **Lines:** outlines coloured per material (dark tint of the base colour), constant width on screen, thinner with distance.
- **Edges:** depth-aware rim light on the lit side. **Grade:** bright, saturated, airy; bloom on highlights only.

## Water

Build horizontal water with `Builder::water_rect(lo, hi, y, depth)`. Custom surfaces use `Shading::Water`, bed depth in metres in `uv.x` and shore foam in `extra.w`. All chapters use [one shader](../src/render/shaders/water.wgsl). Wave phase follows world position. The surface and the wetness queries have the same extent. For deep swimming also supply a matching `Level::pools` box with its top at the surface, a solid bed and reachable exits. The player and the lens query these volumes independently. A canal or fountain can remain shallow.

| Graphics → Water | Added work |
| --- | --- |
| Very low | Original surface and sky highlights. Basic underwater absorption keeps submerged play readable. |
| Low | Directional ripples, depth tint, broken foam and underwater caustics |
| Medium | Local lights, close wave detail and wakes around swimmers and moving hulls |
| High | Copy the opaque HDR scene once when water is visible. Refract against its distance channel and trace nearby reflections in screen space. Fade to the sky outside the view. |

For a moving hull supply `Frame::wake` with the XZ centre and the XZ vector from the centre to the bow. Leave it zero otherwise. Match the vertices of adjacent water patches, even at the horizon, because vertical displacement is sampled at each vertex.

The setting follows the preset unless overridden. High falls back to Medium without a suitable HDR target. Lower choices release the extra texture and keep a single scene pass. Keep interactable cues in geometry and test quality changes on the live renderer. See the [review command](campaign/routes/README.md) for cost comparisons.

## Contours of the world

People and enemies carry an inverted hull (`Material::outline`). The levels get their lines from the picture instead, in [`render/ink.rs`](../src/render/ink.rs). While the scene is drawn, a second target collects the direction of each surface and what kind of line it takes (`line_data` in `mesh.wgsl`): none for whatever has a hull, grass, magma, water, particles and dissolving things; a soft border for leaves; only the silhouette for lights; silhouette and inner edges for everything else. A level has nothing to do for it, and movers are covered too.

- **Early**, on desktops: `ink.wgsl` compares depth and directions sample by sample, which smooths the lines like MSAA smooths surfaces. It draws over the opaque scene, before water, glass and smoke, so water bends the lines and smoke hides them.
- **Late**, on phones at any preset and on OpenGL: `late_ink` in `post.wgsl` looks at five pixels in the last step. No pass is interrupted.

Silhouettes are about 2 px wide at a height of 1080, inner edges 1.5 px, and both grow with the picture. The colour is a dark, saturated tint of what the line belongs to. Lines fade with distance, in haze and under water. Round things stay clean as long as their normals are smooth (`lathe`, `surface`); a bend of about 30 degrees between flat faces gets a line. `chamfers` in `render/store.rs` finds the bevels of `bevel_box`, whose line runs along the middle. Where two surfaces look the same way, the height of the step counts, so soft humps in a path stay free.

Graphics → World outlines offers Off, Soft and Full. Medium and above start with Full, Very low and Low with Off: there they add roughly a tenth to the GPU time of a frame (22 to 24 ms to the last step in the software renderer), which a small phone does not have to spare. Devices that cannot blend two targets of a pass separately have no lines.

To judge them: `VIEWS_INK=off,soft,full` writes one picture per strength from `level::views`, `name:cp3` stands at a checkpoint with the camera of the game, `VIEWS_BIG=1` renders 1920x1080 and `VIEWS_MSAA=off` and `VIEWS_QUALITY` choose the other ways. In tests `SHADERS=src/render/shaders` reads the shaders from there without a new build. `INK=1` adds the lines to the table of `budget`.

## Wind, weather and her lamp

`world/weather.rs` is the only source of wind. `breeze` gives it for a place and a time of the level, so hair, clothes, grass, leaves, rain and birds agree and a replay meets the same gusts. `climate` picks the forecast of a chapter. A level can ask for another sky at a place (`weather` in `orrery.rs`) and for wind that pushes Kaia (`gale`). The simulation writes the result to `Frame::air`; the renderer makes clouds, drops, splashes, wet ground and the rainbow out of it. `Roofs` keeps the drops out of rooms.

`game/torch.rs` points her lamp, `world/marks.rs` holds what answers to light, to a shot or to the hook.

## Weather and clothes

- `world/exposure.rs` gathers what a place does to her: `Exposure` holds warmth (-1 bitter, 1 scorching), water, rain, wind and fire. Direct sun is a ray towards `sun_dir`, so any shadow counts. Braziers of `Level::fires` warm and dry, walls and roofs soften the air, pools and waterfalls soak. The prologue and the house leave her in peace.
- `player/comfort.rs` sets it against her clothes. `Kit::of` has the properties of each outfit, with the field vest as the measure. Cold, heat and the weight of wet cloth change how fast sprinting spends strength and how fast a rest brings it back. An outfit also sets her speed in the water, her breath, her pace on vines and how long she holds on to a slippery ledge. Health, jumps, running speed and reach never change, so a gate that is closed for one outfit is closed for all.
- Water cools. In the desert a dip helps, in the snow it makes the cold worse until a fire dries her.
- She remarks on each hardship once per expedition (`say.body_*`), her breath shows in the cold, and a flake, a sun or a drop appears beside the strength bar.
- `KAIA_FIT=winter` plays a route in another outfit, together with `SUNS`. `what_she_wears_matters_and_no_outfit_suits_every_place` prints the ranking for each chapter.
- A level asks for another sky at a place or after a deed in `level::sky::local`.

## Things that break, cloth in the wind
- `world/level/wares.rs` models jars, amphorae, urns, crates, baskets, barrels, plants in pots, tiles, gourds and lanterns with their pieces.
  `b.breakable(Ware::Jar(1), foot, yaw, scale)` places one, `b.hang(Ware::Lantern(0), anchor, drop, scale)` hangs it on a cord, `b.urn_shelf(..)` fills a shelf.
  Variants wrap around, and each is built once per level. Crates, barrels and amphorae are at least 0.9 m high and serve as cover.
- `world/breakables.rs` compares whatever happened in a step (impacts, blasts, her blows, a slide, a tumble, and `Event::Swing` of a guardian whose blow missed her) with what stands nearby. Planks and amphorae resist a
  tumble. Shards are only for show. What lies inside depends on the place alone and never counts for progress. Broken things stay broken until the level
  starts again, except inside the zone of an encounter, where a fall brings the cover back.
- `world/level/cloth.rs` cuts awnings, bunting, washing, scrolls, paper strips and flags into the static geometry (`Mat::Sail`). Texture coordinates and alpha say how
  each vertex hangs (`Hold`), and `shaders/cloth.wgsl` bends it with the wind of `Frame::air`. Rooms and `b.shelter` keep the wind out. `Mat::Sail` is never solid.
- `world/level/trinkets.rs` places chimes, bead curtains and loose sheets, `world/dangle.rs` swings them as pendulums and lets Kaia push them. Only what is near moves.
- `world/level/loose.rs` and `world/loose.rs` hold what moves: buckets, stools, chairs, small boxes, balls, fruit, sacks, planks, oars, armour, bones, cogs, signs, bells and dummies of straw.
  `b.loose(ware, foot, yaw, scale)` puts one down, `b.lay(..)` on its side, `b.lean(ware, foot, normal, scale)` against a wall, `b.swing(ware, anchor, long, yaw, scale)` on a rope or chain,
  `b.dummy(anchor, long, yaw)` hangs a figure with nine joints on two ropes below a bar, and `b.dummy_at_rest(pos, yaw)` sits one against a wall. Jars, urns, baskets and barrels can be loose as well: then they roll before they break, and they are no cover.
  They have a rapier world of their own that reads the collision of the level (`Physics::around`) and that nobody reads back. So they never block, lift or trap anyone, stop no bullet, press no
  plate and do not exist for the camera, the controller, `reach` and `gaps`. Never let a route, a puzzle or a fight need one. Whoever walks pushes them (`World::crowd` lists the guardians),
  `World::stir` adds shots, blows and blasts of the step, `World::bumps` says which guardian one flew into. They sleep until something touches them; `Settings::loose` limits how many are
  awake at once. They stand in their places again after every fall, pay what was inside once and do not enter the save file.
  `LOOSE="all;run;kick;punch;shoot;blast" LOOSE_OUT=dir` with the ignored test `game::loose::film` shows their shapes and how they move; `the_levels_place_them_well` finds any that stand in a wall, in water or on nothing.
- Look at them over time with the views test: `VIEWS_FILM=0,10,30,90` takes the same view at those steps, and `VIEWS_SMASH=x,y,z` hits whatever stands there first.

## Presets for desktop and handheld

`render/tiers` splits the presets into two families over one renderer. `handheld` (Very low, Low) runs the `SIMPLE` shaders and is measured against a small phone. `desktop` (Medium, High, Ultra) may turn on `RICH`. Put a new effect behind one of these constants in `common.wgsl`, and leave the shared path alone.

## Secondary motion
The ponytail has three connected chains of ten spring bones under a fixed tie. The fringe and the two side locks use shorter chains.
Body capsules, the ground and the wall at a ledge constrain motion. Water adds to the mass of the hair (`SOAKED`), so the curl
carries less of it, and draws the locks of the tail together (`Skeleton::draw_in`).

`character/soft.rs` lets her bust and glutes give with a landing, a stop or the steps of a run. They ignore wind and settle within a
second. It works on the finished model as the last step of dressing her, so that garment files hold nothing about it: it tunes the
bust joints of the character file and hangs two more joints from the hips, which only take over weights that the hips had. `freedom`
is how firmly each outfit holds her; give a new one its line there. `Settings::body_physics` turns all of it off and leaves hair,
cloth and gear as they are. `land`, `land_side`, `land_up` and `land_back` of `character::demo` show the extremes, `KAIA_STIFF=1` the
same without.

`world/water.rs` indexes the rendered pools, sluices and canals before upload. The animated surface samples their depth and the
spray from waterfalls at 60 Hz. Wetness stays in garment coordinates as Kaia moves. The material mask controls how cotton, leather,
steel and skin respond to light. Wet clothes remain opaque. Spray can darken just the tips of the ponytail and damp their response
to wind. Away from water the engine skips the contact probes while wet clothing and hair continue to dry. The same surface query
places splashes at the feet. The lips follow the position of the subtitle cursor while Kaia speaks. Direct spray on her face
narrows the eyelids independently of that motion. The upper hem, shorts, gloves, boots and hair release drops after immersion.

## Round things
Levels are built with few sides, and colliders, ledges, the light of the rooms and the gap tests all look at exactly those triangles (`Buf`). Only the
renderer makes them rounder: `Scene::upload` and `Scene::refit` pass every mesh through `world/level/round`, which recognises rings, strips,
voussoirs, flutes and boulders in the finished triangles and samples them again on the curve through their corners. A caller declares nothing, and may
bend or tint a shape after making it.
- **How round** is the option "Geometry detail" (`Tuning::geometry`, otherwise the preset). Low, and with it the phone presets, draws the meshes as
  they were built. The numbers are in `round::Detail::of`. A change while playing makes the meshes again half a second after the last click.
- **Picture and collider** stay together: within 3 cm of each other where she can stand, 5 cm at the worst corner (`OUT`, `RIM`), up to 12 cm inside on other walls (`BACK`).
  Something too large for that goes a part of the way or stays as it is, so give a drum she walks on enough sides: its sagitta
  `r * (1 - cos(pi / sides))` should not exceed 5 cm. Things without a collider may go further (`FREE`).
- **Twisted tubes:** `Buf::tube` starts every ring anew, so a sharp bend wrings it like a cloth, and its `mesh_hull` has the same waist. The picture is
  untwisted, except where she can stand on it.
- **What keeps its corners:** lathes with up to six sides, tubes with four, rings of eight sides wider than 6 m, gears, and the materials of leaves, cloth
  flags and water. A lathe with seven sides or more is meant to be round.
- The detail levels of `render/detail.rs` work on the finer meshes, so it costs little beyond about 35 m.
- `nothing_leaves_its_collider` measures a whole level (`CHAPTER=x`), `what_every_chapter_gains` prints triangles and time. `GEOMETRY=low|medium|high|ultra`
  sets the detail for `views` and `cost_of_every_checkpoint`; the latter also takes `HIGH=1`.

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
  with `i18n::t` / `i18n::tf`, and add it to every file in `assets/i18n/`. Tests compare keys and placeholders.
  Keep English in `en.json`, Argentine Spanish with voseo in `es.json` and neutral Spanish with tú in `es-419.json`.
  Legacy preference `es` means `es-AR`. The neutral catalog falls back to English and provides the first fallback for Argentine Spanish.
  `Event::Say`, `Event::Hint`, `Hud::prompt`, `Hud::objective` and boss names carry keys.
- Key prefixes per owner: `ui.*`, `say.*`, `hint.*`, `prompt.*`, `objective.*`, `enemy.*`.

## Movement and close combat

`InputState` turns a long push on the floating stick into the same sprint button as Shift or a left stick click.
The trigger sits at 1.38 stick radii. A return below 0.86 releases it. `Settings.sprint` persists Hold, Toggle or Off.
The latch belongs to the player. A respawn clears it. The HUD reads the same stamina value used by the controller.

- The normal run is 5.2 m/s. Sprint reaches 8.6 m/s for 7.5 seconds on a full bar. A running takeoff keeps the original
  reach of traversal jumps. Standing still or pressing into a wall costs nothing.
- A slide uses 18% stamina and the crouched capsule for up to 0.52 s. It can lead into a jump at 0.15 s, guard at
  0.23 s or a strike at 0.24 s if there is headroom. It does not grant dodge immunity.
- Cover (`player/cover.rs`) is felt out with rays and needs no marks in a level. Anything upright from 0.86 m hides her. Up to 1.27 m she
  shoots over it, and a taller wall is offered only within 1.6 m of its end. `Player::wary` comes from `Game::threatened`, so that
  nothing is offered in peace. Hits without a melee attacker ID from beyond the wall are dropped while she is tucked in, and a
  trigger pulled there fires as soon as she has leaned out.
- A frontal melee hit in the first 0.20 s of guard staggers its owner, adds 18% stamina and 25% focus and opens a
  0.82 s counter window. The first instant of the return strike still covers the front. Holding guard blocks later
  blows for 24% each. Release guard for recovery. Only direct strikes carry a melee attacker ID.
- Stamina refills over three seconds after a 0.70 s delay. Exhaustion clears at 40%.
- Slide and air kick track each opponent hit during the move. An airborne kick keeps vertical velocity and respects gravity and
  fall damage.

### Fists and feet
`combat/moves.rs` is the table: what each blow is, when it lands and what it does (`Blow`), and which one follows which (`TREE`).
`combat/blows.rs` decides when she throws it, at whom and how she gets there. The clips are drawn in `brawl()` of `tools/build_anims.py`; their
moments of contact have to match `Blow::beats`. `AnimInput::combo` is the number of the `Move`, with `MIRROR` for the other side.

| Chain | Ending | What it is for |
|---|---|---|
| P P P P | Uppercut | Throws one into the air |
| P P P K, K P P K | Side kick | Sends it into the others, against a wall or off a ledge |
| P P K | Sweep | Takes the feet from everybody around her |
| P K P | Both palms | Through a shield |
| P K K | Axe kick | Nails one to the floor |
| K K K | Heel spin | Wide, turns them round |
| K K P | Back fist | Wide and dazing, the quick one |
| K P K | Flash kick | Launches, and takes her out of the crowd |
| A pause, then P or K | Hammer, axe kick | Heavy; the hammer shakes all who stand near |
| Shot inside a chain | Point blank | Two shots, or the blunderbuss, and the chain goes on |
| P + K after ten hits | Tempest | Three turns through the whole crowd |

Out of a dodge come the elbow and the sweep, out of a slide the uppercut, in the air the kick and the dive, and the first blow at
somebody far away is a leap, a slide under a shield, a cartwheel to the side or a roll to whoever is behind her. Somebody on the floor
gets the hammer or the axe kick at once; those on their feet are chosen first.

- **Whom.** `choose_target` asks the stick first and the distance second. Without a push the whole circle is open as soon as a chain runs.
  The reach grows from 5.4 to 7.2 m with the hit counter. A leap follows its target until the blow lands.
- **Never over an edge.** `way_ahead` walks the way in steps of 0.22 m: floor within a step, room for her body, and none of `Combat::perils`
  (spikes and deep water, from `World::perils`). Too short a way gives an ordinary step, cut off in front of the edge. `Player::melee` stops
  the swing of any blow at an edge as well.
- **Links.** A press counts up to 0.22 s early. A blow can be dropped for a dodge, a guard, a jump or a slide from 0.12 s on. The counter ends 2 s after the last
  hit, or with a wound. It makes her up to a fifth faster (`AnimInput::pace`).
- **From any side.** `Enemies::threat` names the blow that lands next. A guard raised against it turns her there, and the answer depends on
  where it came from.
- **Weight.** `Event::HitStop` holds the picture for two to five frames, the last one of a fight falls in slow motion, and the camera steps
  back while several are around her (`Player::crowd`).
- **Clear view.** Whoever stands between the lens and Kaia is drawn see-through (`veil` in `enemies/view.rs`) and keeps its shadow. The sign of
  an attack from outside the picture stands beside her, on the side it comes from.

`Event::Struck` goes before the `Event::HitEnemy` of a fist or a foot and carries the `Strike`. `enemies/reel.rs` turns it into what the body does.
Bodies in flight knock others over (`ram`), a wall hurts them, and whoever falls deeper than 7 m is gone. Brutes, the captain and the bosses
take the damage and keep their footing. Against everybody else a fist or a foot counts 1.25 times (`FISTS` in `enemies/guardian.rs`): lead is the safe way
through a crowd and blows are the quick one. Everybody but the brutes takes a place in the ring
around her (`pack::surround`). At most two attack at once, three when six or more are after her, and no two blows land within 0.3 s
(`Tokens::beat`), so that each can be answered.

`game::ring::eight_are_beaten_with_fists_and_feet` plays a whole fight, `RING=folder RING_CAST=crowd RING_EVERY=0.1 cargo test --lib game::ring::film -- --ignored`
films it (`RING_CAST=rose` the one in chapter 09, `RING_SIDE=1` from beside her), and `KAIA_SHOTS=Jab_side2` of the portraits shows the five moments of each blow.

### Tearing off with the hook
One language for every body that wears something the hook can take: the chest plates of the Colossus (2), breastplate and shoulder guards of the
Simurgh (4), the collar of the jaguar (3 parts) and the round shields. `src/enemies/tear.rs` has what they share, `src/combat/rip.rs` what Kaia does.

- **Loose:** the plate stands off, rattles and leaks light and steam. Only after `WARNING` seconds does `Enemies::grapple_anchor` name its ring, and
  with that the prompt appears. One plate at a time; a plate that is off (`Rig::is_gone`) is never an anchor again.
- **Pull:** throw, brace, `Enemies::pulls` heaves, release (`MoveState::Haul`, the part is `AnimInput::combo`). One press is enough; holding the button or pressing
  again at each pull is faster. A blow, a dodge or a jump takes the rope out of her hands. The boss hears of it through `Enemies::tug` in every step.
- **Torn:** `Scraps::tear` takes the piece off the rig and lets it fly, bounce, slide and lie there until the next try (`Enemies::calm`). The torn place has its own
  mesh on the body, the health bar loses a shield (`Enemies::armour`).
- **Tip:** `Patience` says one short line after the chance has been open for 13 s in all, and never after the first plate.
- **Film:** `RIP=folder RIP_WHO=colossus game::ring::tear --ignored` draws the whole sequence.

### Stairs
The capsule climbs each riser in two or three steps of the simulation and is level on the tread, a sawtooth that used to shake her, her feet
and the camera. Only the picture is cured of it:

- `player/footing.rs` reads the ground 0.66 m ahead of and behind her and keeps a smooth line through it. `Player::lift` is its distance from
  the capsule, `Player::shown()` the place where she is drawn and where the camera follows her. It is zero on even ground, on ramps and on
  lifts, and fades in the air. The simulation reads neither of them.
- `Animator::update_on` gets a floor to look at. Every foot picks a tread with room for the whole boot, holds on to it, and is lifted over the
  edges on its way. On steep flights her steps become shorter and quicker, and she leans into the climb.
- `Builder::stairs` draws steps over a solid ramp. It leaves a `Flight` in the level, so that `World::floor_near` finds the treads there too.
- `Physics::walk` goes in strides of 0.17 radii. Longer ones met the riser after the next, which stopped a sprint on steep stairs.

`game/stairs.rs` holds the tests. Its ignored ones print measurements of test flights (`measure_stairs`) and of the stairs in the levels
(`measure_places`), and draw her from the side (`STAIR_SHOTS=dir PLACE=orrery`, `picture_stairs`).

### The camera in somebody's hands
`camera/handheld.rs` adds the steps, turns, landings and breath of whoever runs after her. It comes after `CameraRig::update` and its
collision, and changes only what is drawn: `CameraRig::cam` stays steady for aim, lock, torch and hook, and `CameraRig::picture()` is the
camera of the frame with its roll (`Frame::roll`). Marks of the HUD use the latter. The steps come from the phase of the animation
(`Animator::gait`), the drift from a fixed noise of the time played. Full stays within a few centimetres and 0.6 degrees, aiming leaves
a twentieth of it, and it fades in front of walls. `Settings::camera_motion` is Off, Subtle or Full; reduced motion, menus and cutaways
turn it off.

Use `--script "0-108:mv=0,1;0-60:sprint;64:slide;79-105:jump;86:kick"` at checkpoint 0 to check the movement sequence.

## Modules
| Module | Files | Delivers |
|---|---|---|
| render | `src/render/` | `Renderer`: shadows, toon, outlines, sky, water, grass, particles, bloom, UI pass |
| character | `src/character/`, `tools/build_kaia.py`, `tools/kaia_hair.py`, `tools/kaia_outfit.py`, `assets/kaia/` | Kaia's model, expressions, hair, secondary motion and wetness |
| animation | `src/anim.rs`, `tools/build_anims.py`, `assets/anims/` | `Animator`: `AnimInput` -> `Pose` + `Face` |
| world | `src/world/`, `assets/kit/` | `World`: geometry, collision, ledges, puzzles, checkpoints |
| player | `src/player.rs`, `src/player/agility.rs`, `src/player/cover.rs`, `src/player/footing.rs`, `src/camera.rs`, `src/camera/handheld.rs` | Locomotion, stamina, guard, slide, air movement and camera |
| combat | `src/combat.rs`, `src/combat/`, `src/enemies.rs` | `Combat`, `Enemies`: guardians and Colossus |
| captain | `src/enemies/captain.rs` | how he hides, loads, shoots, charges and jumps aside; the same plans in the same order, so that he can be learned |
| Simurgh | `src/enemies/simurgh.rs`, `src/enemies/models/simurgh.rs` | boss of chapter 09: three phases, what opens each of them, its model and its flight |
| Jaguar of the Well | `src/enemies/jaguar.rs`, `src/enemies/cat.rs`, `src/enemies/models/jaguar.rs`, `src/enemies/pillar.rs` | boss of chapter 10, the carriage of every cat, its model, its breakable pillars |
| company | `src/enemies/pack.rs`, `src/enemies/models/warrior.rs` | stone cubs and masked warriors, and how a group spreads around her |
| sculptor | `src/enemies/sculpt.rs` | `Clay` (round shapes that melt into each other) and `Statue` (its skin, inlays, beads, petals) for bodies with muscles |
| falls | `src/enemies/ragdoll.rs` | bodies of people who are beaten, and the weapons they drop |
| weapons | `Arsenal` in `src/types.rs` | the twin pistols never run out; the blunderbuss is won from the captain, kept in `settings.json`, and its loads in each run |
| interface | `src/ui/`, `src/input.rs`, `assets/ui/`, `assets/i18n/` | `Ui`, `InputState`: HUD, menus, options, touch, gamepad. `Game::situation` tells the touch buttons what helps right now: `ui/touch.rs` decides which ones there are, `ui/thumbs.rs` what a finger on them means |
| DualSense | `src/dualsense.rs`, `src/audio/pad.rs` | triggers and light as bytes through SDL; on a cable it is also an audio device of four channels: two for the speaker, two for the motors |
| audio | `src/audio/` | `Audio`: mixes recorded effects, ambience, voice and the score |
| music | `src/music/`, `src/mood.rs`, `assets/music/` | `Score`, `Player`: adaptive score with a theme for every level; `mood::Reader` tells it where she is and what happens |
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
- Command line: `--fullscreen`, `--windowed`, `--size 1600x900` (a window of that size), `--quality low|medium|high|ultra`, `--lang en|es-AR|es-419`. They count as the
  player's latest choice.

## The Jaguar of the Well and its company
- A level needs four things: `level.boss` (centre and radius of a flat round floor, 16 to 18 m), `level.pillars` (feet of up to six pillars, at
  least 3 m from the edge), a spawn of `SpawnKind::Jaguar` and an encounter with its zone. The level builds nothing for the pillars:
  `enemies/pillar.rs` draws them, the world makes them solid and `World::set_rubble` opens the shafts as they fall; the low foot stays. Their
  pieces only look solid, so they crumble after a few seconds. A new attempt finds them whole.
- `SpawnKind::Cub` and `SpawnKind::Warrior` are ordinary spawns for groups of three to six. `pack::surround` gives each of them another side of
  her; the attack tokens still let two strike at once. The mask of a warrior changes with the number of its spawn.
- What opens what: two parries on the same paw, or the gem on its chest, bring the jaguar to its knees; a pillar in the way of the charge stuns it;
  the hook pulls it down by its collar while it braces itself; her lamp in its eyes makes it rear up and bare its heart.
- `cat.rs` poses idol, cubs and the living one alike from a `Carriage`; the paws stay where they are planted.
- `game/ring.rs` is its arena for tests and `game/hunter.rs` a bot that wins with the buttons of a player.
  `STUDIO=folder cargo test --lib enemies::studio -- --ignored` writes portraits and every act, `RING=folder cargo test --lib ring::film -- --ignored` a fight.

## The music of a level
`music::Theme` names a level, `mood.rs` maps the chapters to it, and `Mood` carries it to the audio thread. Title, ending and bridges, and the boss
of most levels, are shared (`score.json`, `cells.bin`). Everything else belongs to the level: `assets/music/<theme>.json` and `.bin`.

- **Loading:** the `keeper` thread copies the recordings of the level into memory and hands them to the callback through a queue. It keeps a
  reference to all of them, so the callback never frees anything. At most three levels are in memory, and only for the seconds in which the old music
  fades. Travel asks for the next level as the loading screen starts (`mood::on_the_way`).
- **Another level:** the old music fades over two seconds from its next bar line, then the new one begins. If its recordings are late there is silence.
  A level without its own Boss plays the shared one; a level without files has only the shared music.
- **Rest:** after two rounds and four minutes of an undisturbed calm piece, only the layers marked `rest()` go on, softly, for 20 to 40 seconds. Then it
  comes back at another section (`Piece::returns`). The layers of the mood go on underneath and answer at once; the rest of the music returns on the
  next bar line after danger, wonder, a drop or a wound.

### How to write it
One file per level, `src/music/compose/themes/<theme>.rs`, whose `suite()` returns its Explore, Temple and Combat, and a Boss if it has its own.
`harbour.rs` is the example. `score.rs` explains the notation.

- `Piece::new(music, bpm, metre, "F#m")`: the metre counts beats, so 7/8 is 7 with a tempo in eighths. Calm cues are transposed to the key of each
  piece. Two keys in a level cost less than three (about 150 KB each).
- Add the layers, then the sections, then write on the layers. Mark the tunes of every piece with `.melody()`; the checks go by that, and
  `no_level_sounds_like_another` compares the Explore, Temple and Combat of a level with those of all the others.
  Mark one or two quiet layers of Explore and Temple with `.rest()`: cells of at most four bars, no `pass` and no `Motion`.
- `parts.rs` has the layers that answer to the mood: `edge` and `heart` (height), `hunted`, `drone`, `chase` (danger), `glow`, `voices` (wonder), `ache`
  (wounds), and `calm` for everything that steps aside. They bring thresholds and mix, the level brings notes, drums and instruments.
- A cell is recorded once, however often it repeats. Every entry, return and loop has to begin on a whole cell of every layer: sections of a
  multiple of four bars are always right.
- `Scale::new("D4", "dorian").sing("1:1.5 2:.5 3:2")` writes a melody in degrees.

```
export MUSIC_THEME=canopy MUSIC_CACHE=/some/folder MUSIC_OUT=/another/folder
cargo test --release music::                                                  # all checks of this level
cargo test --release write_rolls -- --ignored                                 # notes, without recording anything
MUSIC_OUT= cargo test --release bake_score -- --ignored --nocapture           # records it into assets/music
cargo test --release render_pieces -- --ignored --nocapture                   # every piece in its main moods, melody and company apart
cargo test --release render_demo -- --ignored                                 # a minute and a half of everything
python3 tools/score_look.py $MUSIC_OUT                                        # piano rolls, spectrograms, balance, clarity of the melody
```

After every change of the notes the level has to be baked again; `everything_is_recorded` compares fingerprints. It also holds the limits: 2.6 MB per
level, 33 MB in all (so about 2 MB for most of them), and the loudness of Marenza, for which the bake prints the right `db`. New instruments go to the
end of `Inst`: recordings depend on the numbers of the old ones.

## Animals, grass and guards on watch
- `world/fauna/` moves birds, butterflies and small animals: only for the eye, nothing in the game depends on them.
- `world/terrain/flora.rs` grows trees, bushes, ferns, flowers, climbers and curtains for all chapters.
- `world/terrain.rs` grows the tall grass and `world/level/cover.rs` tells how well it hides Kaia. `World::watches` lists the guardians that patrol,
  `enemies/senses.rs` what they see and hear. A step in the grass sends `Sfx::Rustle`, which also parts the blades. A trigger with
  `Action::Wake(zone)` starts the ambush of that zone.

## Rooms and their light
- `world/level/gaps.rs` walks, jumps and looks around in every room of the temple and fails when she could leave it, when the camera sees through
  a wall or when two faces share a plane (they would flicker: keep them `PROUD` apart). After changing a room, run it with `cargo test gaps`.
- `render/light.rs` works out the ambient light and occlusion of the scenery from the real geometry while the level loads. The rooms it covers are
  listed in `world/level/scene.rs`. `render/movers.rs` adds the contact shadows of whatever moves, and `shaders/occlusion.wgsl` fine
  shadows in screen space on the high preset.
- `Frame::lamps` holds every lamp and fire of the place, `Frame::lights` what comes and goes: shots, glowing hearts. Push to the right one.
  `pick_lights` in `render/view.rs` keeps the nearest lamps, 40 on High, 20 on Medium, 8 and 5 on phones, and fades one out over five metres
  before it loses its place. Never cut the list anywhere else: whatever is missing at once shows as a wall that goes dark beside a lamp that
  still glows. Flashes have places of their own, so that a shot never puts out a lamp.
- The patterns of `mesh.wgsl` (joints, veins, tiles, strata) are laid out in `in.extra.yzw`, the place on the model itself. What stands still is
  built where it stands, so they run on from one wall to the next, and what moves takes them along. In `in.world` they would slide over a block
  that she pushes; a test in `render/pipelines.rs` keeps it out of `surface`. `Mat::Carved` is the stone of the place without any joints.

## Chapters
- [Campaign sheets and maps](campaign/README.md), [construction and playtesting](campaign/Field-guide.md) and [atlas rules](campaign/World-map.md).
- `world/level/reach.rs` explores everything Kaia can get to with the real controls. She climbs any solid edge, so this is what proves that no
  gate can be passed by.
- Every chapter keeps its own saved run. `Settings::run` is the current one and `Settings::shelf` holds the others.
  `passport` stores completion, timing, origin and map state for that save. New Game moves the old slot to `other_slots`.
  The first migration keeps a copy in `settings.pre-atlas.json`. A later chapter in an old save grants atlas access.
  Reaching the last prologue checkpoint alone leaves it locked.
- `ui/atlas` maps stable destination keys to optional playable chapters. All twelve pins have travel targets. Completed trips open a one-shot results panel that leads to Kaia's house or repeats the expedition. Every flight starts in Aethra.
- `Ui::open_map` is the only way in, and it takes one step: the table at home, `Action::Map` (M while playing or paused, View while paused) or the row in the pause menu. `Atlas::from` remembers where it was opened and closes there. Over an expedition `Ui::in_game` stays true, so suspension saves the run as in the pause menu. A departure from there asks first and becomes `UiAction::Leave`: the same safe copy as a return home, then the flight.
  Keep availability separate from completion and never infer a discovery percentage from a checkpoint.
  `cargo test --lib atlas_screenshots -- --ignored` writes GPU previews to `target/levels/`.
- `chapter.rs` lists them. `world/level/mod.rs` builds the level of one, and its `Rules` say which flags open what and where the relic is.
- In an open chapter (`Chapter::open`) the checkpoints have no order: a run keeps its deeds, the flags that outlive a fall. In the others the
  number of the checkpoint tells everything.
- `Request::Travel` replaces the loaded chapter. `Game::trip` says why, and `Game::arrive` goes on from there.
- `CHAPTER=court cargo test gaps` looks for holes in the second one, and `cargo test bot_ -- --ignored` plays all of them.

## Testing without a screen
`ruins-of-dawn --shot out.png [--frames N] [--every N] [--chapter court] [--warp CHECKPOINT] [--blunderbuss] [--script "0-90:mv=0,1;40:jump"] [--size 1920x1080] [--quality low] [--trace] [--lang es]`
simulates and renders offscreen. Script times are frames; see `Script` in `src/app.rs`.
