# Building a part of level 10: working brief

You build ONE part (one file, or a folder of files for it) of level 10, "The City Under Roots". Six builders work at the same time, one per part. Read, in this order:

1. `$S/design10.md`: the master plan (borders, order, locks, flags, parts, look).
2. `$S/kit_report.md`: the architecture kit (complete API with examples and triangle counts).
3. `src/world/level/roots.rs`, `roots/land.rs`, `roots/city.rs` and your stub: constants, camps, shared pads and roads, the trait `Part`.
4. `.claude/skills/level-design/SKILL.md` sections on traversal numbers, puzzles, combat and controller replays. `docs/campaign/Pillars.md`.
5. Good examples in the repo: `src/world/level/orrery/*` (fights, shot and hook targets, boss room, wind), `craft/*`, `marks.rs`, `heights.rs`, and for life `wares.rs`, `cloth.rs`, `trinkets.rs` (used in `harbour/life.rs` and `orrery/life.rs`; their author is still polishing them, so call them and do not change them). The jaguar, cubs and warriors: `src/game/ring.rs` shows a complete arena.
6. Cost of everything: one look at `src/world/level/scene.rs`: pieces are split by area, cell and material, so few materials in one place are cheap.

## What the player asked for (translated, this is what you are judged by)

- No floating platforms. Solid ground, houses, terraces, trees, caves. Drops are fine where they make sense.
- It must be clear where she enters, where to go, and why.
- Clever shortcuts are good, but no lock may be skipped by jumping, grappling or walking round the back to something that is openly reachable.
- Fights in the plural: several enemies, of several kinds, in places with cover, height and room for melee; things to throw, kick, break and hide behind.
- Real geometry: tiled floors, earth paths, grass, masonry, mouldings; nothing may look like a box. Round things are round.
- Life: things that break, vegetation that moves, pennants, papers, awnings, chimes, laundry, birds, butterflies, water.
- Height: climb, hang, swing, drop, dive. Not only walking from one puzzle to the next. Puzzles are spread out with other play between them.
- Puzzles and secrets solved with the hook, with shots, with the lamp, not only with "use".
- Long enough because there is a lot to do and see, never by emptiness, waiting or repetition.

## Rules of the house

- English in code, comments and commits. Player texts only through i18n keys in all three languages (es = Rioplatense voseo, es-419 = neutral tú); objectives of your part exist already, write a prompt or hint only where play does not explain itself. Key names start with `roots.` or reuse existing ones. Never mention any AI, assistant or model anywhere.
- Deterministic: `terrain::hash`, no clock, no random.
- Own file(s) only: `src/world/level/roots/<part>.rs` (and a folder `roots/<part>/` if it grows). If you need a change in shared code (`roots.rs`, `land.rs`, `city.rs`, `kit`, engine), keep it minimal, additive and generic, and list it in your report. Do not rename or reorder anything shared. Camps may move a little inside your area (also their heading), not change number or meaning.
- Level the ground of your part with the `Quarter` of your stub (pads, roads, cuts, holes, mouths, clear): the terrain must really meet your floors and walls. Keep the lanes of `CORE` open. Use `land::ground(x, z)` for everything that stands on the terrain.
- A mechanism that moves is a `Piece` in `Works`, posed in `pose` for drawing and collision alike. State is derived from flags after `reset` (saves, falls, starting over).
- Every `Device` has a visible reason; what it does is seen, if needed with `Look::show`. Everything reads from the place itself before any text does.
- Enemies: `spawn`, `sentry`, `Encounter{zone, waves, seals, won}`. Warriors, cubs, guardians, archers: see `SpawnKind` and how the orrery uses them. Patrol points on real floor. Camera needs room: no fights in rooms under 8 m wide.
- Breakables hold gems, sometimes a medkit. One medkit before or after each real fight.
- Secrets: the suns stay `garden::SUN` and `water::SUN`. Other hidden places may hold gems and medkits.
- Collision must match what is seen wherever she can reach. No coplanar overlaps. No thin ledge that looks like a foothold and is none. Nothing she can fall behind and be stuck: every low place has a way out, water has a bank to climb.
- Jumps and ledges: use the numbers of the skill, leave margin, and always a way to try again without a long walk.
- Budget, measured with `CHAPTER=roots ... cost_of_every` at Lowest: your camps stay under 300 scene draws and 330k scene triangles; what is behind walls or far should not be expensive. Houses of the kit cost 31k to 63k triangles: use them where she looks at them, 5 to 8 in your area at most, and simple silhouettes from `wall`/`terrace_wall` behind.

## How to work

- Compile ONLY with `$S/cc.sh PART check|build` (PART is your part's name). It keeps to two compilers on this machine and waits for memory, so a call may take several minutes: run it with a timeout of 600000, or in the background. `build` links the test binary as `$S/t_PART/bin`; run it from the root of your worktree, `nice`. Four cores are shared by all builders: write a lot between compiles. Do not run the full suite.
- Your own scratch files go to `$S/b10/PART/`. Everything else there belongs to others.
- Foreground commands are limited to 10 minutes.
- LOOK at your part: `CHAPTER=roots VIEWS="name:ex,ey,ez>tx,ty,tz;..." VIEWS_OUT=dir VIEWS_QUALITY=high|lowest <bin> level::views --ignored`, then `python3 $S/grid.py OUT.jpg COLS WIDTH files...` (Read tool on the contact sheets), from the eye height of the follow camera (2.2 m above the floor, 4 m behind her) along the whole way, and from afar; at high and at lowest. Be critical: is it beautiful, clear, alive? Improve at least three rounds.
- Tests that must pass for your area: `roots::`, `gaps` tests for Roots (start `nobody_jumps_out_of_a_room` early), `reach` for Roots with one closed crossing per lock of your part (add them to `reach_stops_at_the_city`), `bot` checks. Findings in areas of other builders are not yours: note them and go on.
- Controller replay: write your stretch of the route as `docs/campaign/routes/parts/10-<part>.txt`, starting at the camp of your part with the flags that are needed, and play it with the voyage test (`ROUTE=... WARP=...`, see `src/game/voyage.rs` and `docs/campaign/routes/README.md`) until it runs through. Include fights and the way back to the forum. Time it: it tells how long the part is for somebody who knows it; a first visitor takes two to three times as long.

## Your final text is data for the integrator

Branch and commit; what she does in the part step by step with positions; locks and how each was proven; enemies per fight; breakables and cloth used; secrets; shared code you changed; i18n keys; test results as they are (also failures, also what you did not run); time of the replay; cost at your camps; picture paths; anything unfinished or doubtful.

Known: the view from camp 0 (rim forest) costs 452 draws and 381k triangles at Lowest before anything is built. The arrival builder brings it under the budget (`land::grow`, `Area`, far trees, what the path shows), without making the forest look thin.

Three tests of the whole level fail on the base and are expected to: `checkpoints_stand_on_solid_ground` (the survey of the old city, replaced by the integrator), `main_route_is_within_her_reach` (each part adds its stretch with `b.start_route`, `b.go`, `b.leg`) and `tall_grass_keeps_out_of_the_way` (`Level::thickets`, tall grass to hide in, belongs to garden and arrival).
