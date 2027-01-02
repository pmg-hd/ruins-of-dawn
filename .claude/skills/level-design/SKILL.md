---
name: level-design
description: Design, redesign or review a Ruins of Dawn level. Covers playable routes, pacing, spatial puzzles, combat, environmental art, moving mechanisms, physical materials, finale and controller replays in Rust and wgpu.
---

# Level design

What the game wants to be: the exploration of the classic Tomb Raiders with the look of a modern anime adventure. The player looks at a place, understands it and finds the way. The level never says it.

**Read [the pillars](../../../docs/campaign/Pillars.md) before anything else.** They say what every level has to contain: kinds of play, boss, weather, water, marks for shot, hook and lamp, parkour, wind, solid ground, a way in, length, plants. They also hold the ground, weather and boss decided for each chapter. This page says how to build it. The Sky in Pieces (`orrery`) is the worked example.

## The short pass for a new sheet

For a redesign, start with the shipped level. Record the first view, the longest uneventful stretch, the waterline, the biggest decision, a failure and the departure. Identify what to keep for players with saved games. The survey anchors in `campaign.json` are design tools. For built chapters use a `survey` with the ordered checkpoint centres, coordinate axes and actual landing radius. For stacked floors record the trigger box half-height as `halfHeight`. Check horizontal and vertical overlap as boxes, then compare every centre, extent and save index in `checkpoints_stand_on_solid_ground`. If one district holds multiple saves or an off-centre trigger, list `survey.landings` in save order. Store engine-space feet and both corners of the actual box, and distinguish the projected sector route from the distance travelled. Use the measured span from the deepest interaction to the highest playable stop. The old paper survey thresholds of 80 m between anchors and 1,500 m in plan must never drive construction or pacing. Change them when the built route benefits. Keep the sheet, maps and playable route consistent.

1. Read the [field guide](../../../docs/campaign/Field-guide.md), sheet, sector and detail SVGs. List each threshold, its permanent fact, the visible response, the way back and the dry restart. Run `python tools/check_level.py` before building. Resolve the graph first.
2. Fix a world origin, handedness and floor height for each sector. Sketch the return and missed jump below every crossing. Keep the old pickup and encounter indices on a redesign. Register the original items before side rooms add supplies. Check which actual sun a saved ID restores in the house. Record old checkpoint → dry landing before moving a wall.
3. Build the smallest playable circuit through the last interaction. Pair each closed gate with a reach test from the side that is still open. Add a [route](../../../docs/campaign/routes/README.md) and `review` entry in `campaign.json`. Record actions at 60 Hz, including a wrong answer, falls, a return from the final find and the separate exit. A camera marker belongs at the decision.
4. Run `python tools/check_level.py 02 --play` with the relevant ID. Open the printed `index.html`, pair the same marker across presets and enlarge both frames. Move occluders, test wide approaches and add art in the leftover space. Put markers for awkward turns in `review.turns` and crossings in `review.water`.
5. Run `python tools/check_level.py 02 --full` and the release suite before handoff. Check the strips, gate log and worst frame against the previous run on the same machine. Record the slow place, cost, device and unresolved issues. A scripted finish measures execution. Use fresh players for discovery and pacing.

Repeat the affected shot for a lighting change. Recheck both directions, recovery and the closed side for geometry changes. For saved state changes, round-trip the old slots and reload before and after every permanent action. Keep this checklist short and put chapter-specific exceptions in its sheet.

## What earns the player's time

- Aim for 20 to 25 minutes of first-time adventure at least, and up to an hour in two or three chapters. Keep exploration, observation, experiments and traversal as the main activities. Time the route with solutions known and report it separately from the blind visits in [QA](../../../docs/campaign/qa/README.md). Never pad either run with long lanes, required waiting or repeated trips through solved spaces.
- Compare direct and all-sun runs at the points where they split and rejoin. Inspect what changes between them. A hidden return above a collapsing floor or a dive through an arch gives a reason to read the room again. A pickup a few steps from the switch rarely does. Capture the collectible while it is still visible and check the return with the normal camera.
- Walk the route with the objectives hidden. At every junction name what a player can notice, infer, try and see change. Give each return a new view, opened route or consequence. A long, straight run needs a sequence of decisions. If a district is just an identical pad with a switch, redesign its floor plan and approach.
- Teach a mechanism through a visible physical rule. Vary the rule later. Give every legal wrong action readable feedback and a way to recover. Test a plausible wrong inference, the real solution, a return and a reload. For finite mechanisms, enumerate reachable configurations and prove there is a path to a solution from each. Keep the logic, collision and animation driven by the same state.
- Give jumps a readable takeoff and landing, a real cost for missing and a tested recovery. Script a miss with normal inputs, land on the lower structure, climb out from its middle, assert the height, then finish the same run. Check the passenger, the landing and the recall after stepping off a moving car. A clear floor under the jump does not prove the mantle has room. Put local fauna or guards where the habitat or patrol makes sense. Test actual exposure with live enemies and the alternative route. Keep the inspection position safe enough to reason.
- Pay off the landmark and the puzzle in the last playable action. Show a change at world scale or carry the player through a departure unique to the place. A generic exit prompt alone is unfinished. Verify collection, free return for secrets, deliberate departure, reduced motion and exactly one atlas completion.

## Space as a puzzle

- Block out a route with the controls and objective text removed. The player should still have to read the space. Sketch the long section, two viable approaches with different costs, the view that reveals the connection, a short way home and where a miss lands. Give the returning player a different sightline, a changed floor or a shortcut.
- Link actions across rooms. Trace a moving rope, an axle, a watercourse or a shaft of light from the cause to the visible effect. Make counterweights and movable cargo change which ledges can be reached. Give each tool a reason in the fiction and a consequence for missing. A chain of independent panels with a grapple between them calls for another floor plan.
- Alternate exposed and enclosed places. Let the same space support observation from above, a fight with room to flank and a quiet path through cover. Place the watch by something worth guarding and keep switches safe long enough to think. In the replay, run the encounter both ways. Bracket the bypass with `quiet <zone>` and `quiet end` to prove an active watch stayed unaware the entire time.
- Let objectives name the larger purpose. Outside the prologue, put a useful inference on an optional, repeatable inscription out of the traffic line. Verify the reading position with `prompt prompt.translate` and complete a separate run without it. A player who cannot hear, distinguish colours or use bloom still needs to see the mechanism change.

## 1. No hand-holding

- Kaia climbs **any** edge within her reach, marked or not. Never build something that looks climbable and is not.
- Holds belong to the architecture: courses of stone, shelves on corbels, broken walls, roots, crates. No bright bars, arrows or paint. `Builder::ledge` already draws a worn course of the wall's own stone.
- What is slippery looks damp and mossy. A difference that matters is always visible.
- Tell with the place itself: light at the end, a gap in a wall, water that has stopped flowing, a mural. Objectives say *what*, never *where to climb*.
- Only the prologue teaches. It is forgiving: short jumps, low bars, wide floors.
- **No popups with answers.** A text comes up by itself only to name a button the first time she can use it. Never what to do with a place, a riddle or an enemy, and neither does a line she says. Inscriptions are fine because the player asks for them. Objectives name the goal, never the method.
- If a mechanic cannot be read without words, change the mechanic's picture: let it rattle, glint, flinch, creak or light up. `Mark`s already stir when she is near, and hidden pictures sparkle in passing light. The texts that are allowed are listed in a test in `src/ui/dialogue.rs`.

## 2. Shortcuts are a matter of design

Free climbing opens ways nobody planned. That is fine as long as they do not skip a puzzle, a fight or a gate.

- Close a shortcut with **height, distance or a gate that makes sense**: a higher wall, a wider gap, a roof, a cliff. Never with an edge that "just cannot be grabbed", an invisible wall or a sudden death.
- Think of props as steps: a broken column on top of a wall is a ladder to the roof.
- Leave the small shortcuts in. They reward whoever looks around.
- Bare hillsides (`Level::slopes`) have no edges and cannot be held. Their foot has to be steeper than 50 degrees everywhere, without flat facets, and rise at least 5 m.
- Start the closed-gate search in `reach.rs` on both the approach and any high landing reached by special moves. A search from the entrance can miss a roof that requires a swing to reach. Try standing on projecting medallions, flagpoles and the tops of carved doors before signing off.

## 3. Falls

- Nothing floats. Every floor stands on something that reaches the ground, and the ground is there to be seen.
- No precipices and no void under ordinary jumps. A missed jump costs a few metres and some seconds: she lands on a lower floor, in water or on sand, and there is a way back up from there.
- Put the surveyed takeoff and landing on the collision surfaces, clear of any inset on the visible lip. Prove the entire jump from a run-up with the controller. Keep the recovery on the departure side when there is a lock beyond the gap.
- Drop at both ends of the arc and to either side. A deep bed still needs a real floor. When the water breaks a fall, prove that Kaia enters swim, gets out with her health intact and can retry. Extending a ladder across a submerged opening can close the route from behind.
- Deadly places are rare, announced (spikes, a deep shaft in a tomb) and close to a checkpoint.
- Solid ground up to the horizon. Whoever climbs over a wall must not fall through the world.

### Water and moving floors

- Use `Builder::water_rect` for a flat surface. Only add a matching `Level::pools` volume when the bed and all exits are safe to swim. Change [water.wgsl](../../../src/render/shaders/water.wgsl) once for the whole game. A rope or opening must read on Very low.
- Test both directions with the capsule moving, down the centre and near each side wall. Start the return at the dry checkpoint. A wider dock can keep her walking along its edge even when the tunnel is clear. Check the step into water, air, exhaustion, turning room, use prompts and the climb out.
- Drive a moving mesh and its hull from the same pose. Check both endpoints on reload, the approach while it moves and the return after it has gone. A decorative part can obstruct its own use ray.

## 4. Measures

| What | Metres |
| --- | --- |
| Step she walks up | 0.35 |
| Jump, height | 1.25 |
| Highest edge from standing | 3.5 (3.8 is safely out of reach) |
| Next edge while hanging | up to 1.9 higher |
| Comfortable running jump | 3 to 3.5; more only as a challenge |
| Bar to swing from | **2.6 above the floor she jumps from**, the next ones 0.15 to 0.3 higher; reachable from well before the edge |
| Ring for the rope | 7 to 8 above the floor, 5.5 of rope |
| Fall that hurts / kills | 5.5 / 13 |
| Slope she can walk | 50 degrees |
| Wall that keeps her in | 4 without anything to step on; better 5 or more |

Jumps that need the last pixel of an edge are bugs. So are levers and items that only work from one exact spot.

Treat any load-bearing ornament within reach as a potential route. Try the outer ends of beams, the tails and wings of statues, rope fixings, pipe collars and the top rail of each ladder. Close the cut ends and support exposed corners. Follow every sloping brace toward the underside of its deck. If the gap narrows below standing height, change the brace or make it a deliberate crouch passage with a way out.

## 5. Structure of the journey

- Every land has its own biome, colours, music and kind of ruin, and is one continuous stretch of 3 or 4 levels, not a list of maps. Never the same biome twice in a row.
- Inside of a stretch the goal changes with the place. Around every 3 or 4 levels the main goal changes too.
- **Levels in between**: short ones that show how she gets from one land to the next (a road, a port, a town, a ship), with another rhythm and other people. They plant the next place with a map, a mural or a line of hers, so that she travels instead of appearing.
- A level is worth staying in: a hub with several goals in any order, something seen early and reached late, 2 or 3 secrets for the curious.
- Alternate: open air and closed rooms, climbing and thinking, silence and fights. Never the same kind of scene three times in a row.
- Fights have room to move and cover. Animals and people behave like what they are.
- The fanfare is for the great guardians and the end of a level only.

## 6. Looks

- Ground the level. Floating land and sky platforms belong to The Sky in Pieces alone. Before detailing, connect every playable district to continuous land, a seabed, cliff, trunk or built foundation. Follow loads from the walking surface through abutments, struts, cables or masonry into that terrain. Check the lowest recoverable camera, the return angle and the longest view. A field of identical posts vanishing in mist still needs a landform.
- Start with land, shelter and a silhouette. Draw a section through each district. Break up sightlines with real slopes, rooms, roofs, cliff cuts, canals and overlooks. Repeated columns or ramps across empty space are a blockout. Check the skyline from below, all visible undersides, supports, abutments and where the paths meet.
- Choose a construction technique, era of damage and water source for the site. Express them through recessed openings, projecting sills, bevelled masonry, overlapping tiles, individually supported machinery and localized wear. Check that the depth still reads in silhouette and in shadow. A colour change on a box cannot carry a focal object.
- Check the chapter branches in `src/world/kit.rs` before choosing surfaces. A named material can have an unbound texture. Inspect close, grazing and backlit views for grout depth, specular response, contact shadows, overly even tiling and texture stretch. Separate stone, glazed tile, bronze, wood and fabric by their response to light. Use real geometry for silhouettes and moving parts. Keep highlights legible without bloom.
- Tie moisture to the actual volume. Follow dark absorbent edges, tarnish, reflections, runoff and vegetation from the source to the drain. Check the wet and dry states, including dry areas of equal elevation elsewhere. A crossing should offer depth, a readable submerged landmark and a way out after the water changes. For a working mirror, check parallax of the player and scenery at two angles and at the lowest preset.
- Test deep water from the swimming camera. Cut the outer sea around each pool, share vertices at displaced water edges and look for a second surface through the swimmer. Inspect a rotating mechanism through a whole turn. The grain and grout must stay attached to the object while shadows and wet edges respond to world light and water height.
- Compare the same **player camera** markers before and after. Include an approach, the first sight of a puzzle, hands at the mechanism, a failure, combat, a wet surface and the departure. Free cameras help diagnose scale. A green test suite alone says nothing about composition. Rebuild any stretch that still reads as engine test geometry.

- One idea per place that can be told in a sentence, and one landmark visible from far away.
- Everything has a reason: water comes from somewhere, roofs rest on walls, plants grow where there is earth.
- Faces never share a plane (`PROUD` apart), otherwise they flicker.
- 30 stable frames per second on a weak phone: big shapes, few materials, decoration near the way.

### Wind, weather, light and plants

- Everything that moves in the air reads `weather::breeze`. Give a place its own sky with a `weather` function in the module of the level and wind that pushes with `gale`. Both take the flags, so that solving something can calm them. A new kind of forecast is a variant of `Climate`.
- A gust that pushes shows itself half a second before, has a lull long enough to run in, and dies behind a wall. Test the crossing with `wait n lull` in the replay.
- Dark rooms: check that the shapes read at the lowest preset without the lamp, and that the lamp is wanted. Close what cannot be seen from a sealed room with an `enclosure`: the phone pays for what is behind the wall too.
- Marks (`Level::marks`): look at each from where it is answered, in the rain and in the dark. A `Shot` mark needs no weapon she may not have.
- Plants come from `terrain::flora` and the lawns. Look at a rim, a meadow and a tree from two metres and from thirty. If a shape is recognised twice, vary it. `orrery/verge.rs` shows how to dress a whole level without blocking a route, an item or a handle.

### A boss

- Its code is an enemy with phases like `enemies/simurgh.rs`. Build the arena around its attacks: cover for each, room to see them coming, a rail or a wall where a push would be unfair.
- Write its replay with `fight n Flag`. The run with perfect aim should take between one and two minutes.
- The boss first, then the relic. Its end opens the way to it, and both are seen: a gate that lights up, the freed bird landing over it. `Builder::coffer` makes the chest she opens, with its moment, its camera and the flag that lets her leave.
- Put the checkpoint at the door, test dying in each phase and coming back, and keep the exit shut by the same flag that ends the fight.

### Check the camera in motion

- Before leaving the last room, go back for every optional item. Use the shortcut both ways, including a deliberate descent from its upper lip. Save a wrong intermediate answer, reload and undo one action.
- Mark the instant before an interaction, a turn back or the first aimed shot. Watch the next three seconds from the follow camera. A still can miss the sign behind the rope, the post beside a water exit or the edge of the arch behind the shoulder.
- Repeat after a miss and from the return direction. Check the highest return swing, side aim through narrow doorways and the base of each column. Give the camera clearance under cloth and around moving flags. Match the shape of the plinth in collision.
- Keep a [controller route with named shots](../../../docs/campaign/routes/README.md) beside the sheet. Use `SHOTS` and `STRIPS` to compare those same turns after an edit. For a hands-on pass, use `--playtest <chapter>` (Marenza uses `harbour`, the Necropolis uses `necropolis`). The regular profile stays untouched.

## 7. Before it is done

All of them, for the level that changed and for its neighbours. `CHAPTER=court` picks the chapter where a tool looks at one only.

| Check | What it tells |
| --- | --- |
| `cargo test --release reach_stops -- --ignored` | nobody passes a shut gate or falls out of the world. **A new gate needs its line in `reach.rs`** |
| `REACH="chapter\|flags\|x,y,z\|box" cargo test --release reach_tool -- --ignored --nocapture` | the way she took to get into a box |
| `cargo test --release gallery_tracks_every_actual_sun_id` | the relief in the house and each map still agree on the saved pickup indices |
| `cargo test --release nobody_is_stranded_below_the_route` | Missed jumps reach solid ground with a way back, or a tested swim to dry land. |
| `cargo test --release back_up_from_the_salvage_decks` | Both sides of a fall reach the ladder and dismount on the departure bank. |
| `cargo test --release bot_ -- --include-ignored` | the level can be finished and every secret found |
| `CHAPTER=... cargo test --release gaps` | no holes, no sky behind walls, no faces in the same plane, the camera stays inside |
| `CHAPTER=... cargo test --release nobody_jumps_out_of_a_room -- --ignored --nocapture` | Checks landings reached by unscripted jumps, including places outside the controller route. Inspect each reported contact with the camera and the collision mesh. |
| `cargo test --release world::` | checkpoints, rings, vines, grass and animals make sense |
| `CHAPTER=... cargo test --release budget -- --ignored --nocapture` | what a frame costs |
| `VIEWS="name:eye>target;..." VIEWS_OUT=dir cargo test --release views -- --ignored` | pictures: look at them, from where the player stands |

Close shortcuts as in section 2 and preserve the reach check. Keep local builds and temporary captures in `dist/` and `target/`. Before pushing, use `python tools/check_git_size.py origin/main..HEAD` to check every outgoing file against the project's 50 MB limit.
