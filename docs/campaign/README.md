# Ruins of Dawn

**Expedition atlas · Edition 2.0 · English production brief**

Build places that players can learn by sight. At the beginning, let them glimpse something they cannot reach. By the end, they should recognize it from the opposite side and know how to get home.

This edition replaces the old compact 36 m grid, chapter times and route orders. Keep the original game, prologue, Court, canonical save IDs, story rewards and current art direction. The plans, concept paintings and solutions in this book are for development only. The player sees the world selector between trips. No expedition has a local map.

## Game integration

The proposal catalog covers eleven pins. The game retains a twelfth pin for the Court and uses [Kaia's home](Kaia-home.md) as the hub between expeditions once the prologue is cleared. Numbers are survey IDs. Keep the save names below. The starter catalogs under locales are reference text. The shipped translations live under assets/i18n, with es.json for Argentina. Only implemented destinations can start a trip.

[Controller reviews](routes/README.md) include [Marenza](routes/02.md) and the [new Necropolis survey](routes/03.md). The existing review keys in campaign.json continue to select their tests. Distances describe the shortest legal sequence of sector centres projected in plan. They exclude detours and most movement within a room. Record human results under qa separately.

## Reading the story out of order

The chapter cards locate an event in Kaia's life. The player chooses the order in which to explore the pages. The flight across the desk represents turning to another part of her atlas. Kaia still travels by ship and caravan in the story. Replaying a memory leaves the present intact.

| Saved chapter | What happened | What remains |
|---|---|---|
| `prologue` · 00 · The Heart of Dawn | One year ago the lamps in Aethra were going out. Inside the temple, Kaia reads that the Heart sustains the land's light and water. Her mother's compass stopped here. Kaia believes her mother turned back for her. | Defeating the Colossus lets Kaia reach the Heart. Taking it restores the light and completes the memory. The remaining pages open for travel. Five little suns. |
| `court` · The Buried Court | A year of travel brings Kaia to the oasis drawn on the second page. The city lies under sand. Three sun mechanisms open the gate. Restoring the sluices brings water to the tree. | Kaia plants the seed of light. The tree wakes. The seed bears a ship's seal and the name of a port. Record a drawing of the seal and leave the seed planted. Five little suns. |
| `canopy` · 01 · The Hanging Rain | Restore the rope mill and measuring jars in either order. Route both streams through a coupled fork. | Echo the drum sequence. Balance the two basins, plant the seed and ride the blossom. Two little suns. |
| `harbour` · 02 · Bells Below the Quay | Weeks later in Marenza, the seal identifies the *Aurora*. Pirates led by the Tide Captain also want the third page. Kaia can glimpse the northern ice from the bell tower. | The captain's defeat yields the blunderbuss. The third page, in her mother's hand on the chart table, sends the *Aurora* north. Three little suns. |
| `necropolis` · 03 · The Weight of Noon | The restored needle casts a shadow across four grooves. Follow that count from the balance hall through a flooded gallery to a buried barge. | Seat the obsidian oar and launch the solar barque. Two little suns. |
| `pass` · 04 · The Thawing Choir | Turn the four elbows, repair a linked loom and balance two interdependent bellows above the hot spring. | Ride the cable to the chimes. Sort four bells and call the white crane. Two little suns. |
| `lagoon` · 05 · Houses of Air | Exchange the shoals, follow a broken score, recover air at customs and route a pearl through a tilted lock. | Align the lighthouse, leap across the breakwater and call the whale with the keeper’s horn. Two little suns. |
| `mine` · 06 · The Last Ore Train | Weigh five skips, cut the key, dive through the sump and rebuild the ore train. Read the rear signals in the silver. | Use the freight car or the trestle. Bring the steam needle to three marks and board the moving engine. Two little suns. |
| `keep` · 07 · The Castle That Turns | Restore two heraldic houses in either order. Turn the oak bridge, traverse the crypt and dock the falcon. | Seat the ivory rook on two crowns and turn the coronation hall out to sea. Two little suns. |
| `basalt` · 08 · Black Glass Island | Split the brine, fit the rib and cast three bridges. Divert the sea and move the three brake discs. | Take the black glass lens across the caldera in the cable car. Two little suns. Two little suns. |
| `orrery` · 09 · The Sky in Pieces | Measure four units of water, lock the crescent and aim the two mirrors. | Read the score, seat the weights and line up the bird. Free the sky from the Simurgh and fly the astrolabe home. Four little suns. |
| `roots` · 10 · The City Under Roots | Any two of the water, wind and garden wards can power the archive. | The third hand powers the globe. Read the three names, flood the well and return the city seal to the flower for the climb to daylight. Two little suns. |

**Continuity checks**

- Preserve the existing first-person voice and the time cards when visiting Marenza before the Court. The seed is a clue from an earlier event in the story. No inventory check, simulated clear or retrospective award is needed. The ice on the horizon can echo the White Pass without making either page a prerequisite.
- Kaia recognizes her mother's handwriting, song, map, compass and marks in stone. Preserve the distinction between what she sees and what she infers. Leave her mother's fate, name, intentions beyond the existing lines and presence at other ruins open. Do not author letters or flashbacks to fill those gaps.
- The canonical line `say.secret` calls the rare pickups **Mum's little suns** in English and **solcitos de mamá** in both Spanish dialects. Keep their sound, effect and permanent credit. Aethra's seals and the Court's three sun mechanisms belong to their puzzles. They never consume a collectible. Gems, weapon loads, the blunderbuss and local relics have separate accounting.
- Use [the chapter definitions](../../src/chapter.rs), [world rules](../../src/world/level/mod.rs) and the dialogue and endings in [English](../../assets/i18n/en.json), [neutral Spanish](../../assets/i18n/es-419.json) and [Argentine Spanish](../../assets/i18n/es.json) to check these beats. Preserve all three shipped save keys across locale and content changes.

## Start here

For the next pass after the weather and rendering changes, see [Pendientes por nivel](Pendientes.md) (Spanish). It links the playable routes, timing evidence and open questions for each expedition.

1. Read the [pillars](Pillars.md), the acceptance contract and terrain notes. Preserve the prologue. The ten numbered expeditions cover 145 sectors. The [Buried Court](routes/court.md) has its own itinerary outside that survey.
2. Match the campaign JSON to the actual loader and movement values. Work in a staging copy. Place the landmarks, terrain and branch returns at scale, then walk the routes before authoring detail. Reconnect legacy puzzles according to the revised schedule. The sector dimensions are adjustable after testing. Keep the route choices and distant consequences.
3. Capture a run, reverse the branches, test every sun after clearing, and invite blind play. Record real results. A working gate graph does not prove that a level takes half an hour.
4. The source ZIP also includes a standalone Atlas.html. This directory contains individual Markdown briefs, editable SVGs, full-size visual references, campaign and locale files, tests and blank QA sheets. On desktop open the HTML offline. Use the raw files for implementation.

## Package navigation

[Pillars](Pillars.md) · [Acceptance](Acceptance.md) · [Landscape and wildlife](Ecology.md) · [Field guide](Field-guide.md) · [Concept art](Visual-development.md) · [World selector](World-map.md) · [Playtest instructions](qa/README.md)

Run `python validate.py`, `python validate_world.py` and `python validate_layout.py` in this directory. The final command audits reference distances, state and document consistency. A surveyed plan uses playable checkpoint centres or explicit interaction landmarks for distance and a separate controller replay to check pacing. For actual field results run `python qa/score.py`. The supplied empty sheet must return UNTESTED. Python 3 standard library only.

| Design | Biome | Sectors | XY projection | Z span |
|---|---|---:|---:|---:|
| [01 · The Hanging Rain](levels/01.md) | Canopy / rivers and hanging gardens | 14 | 1737 m | 42 m |
| [02 · Bells Below the Quay](levels/02.md) | Marenza / lagoon and maritime gardens | 15 | 749 m | 21.75 m |
| [03 · The Weight of Noon](levels/03.md) | Dune necropolis / wind, stone and groundwater | 18 | 1,112 m | 35 m |
| [04 · The Thawing Choir](levels/04.md) | High pass / alpine thaw | 14 | 856 m | 56 m |
| [05 · Houses of Air](levels/05.md) | Drowned harbor / tidal limestone | 14 | 973 m | 25 m |
| [06 · The Last Ore Train](levels/06.md) | Copper gorge / broken strata | 14 | 990 m | 35 m |
| [07 · The Castle That Turns](levels/07.md) | Sea cliffs / split limestone keep | 14 | 1,007 m | 40 m |
| [08 · Black Glass Island](levels/08.md) | Ash coast / basalt terraces | 14 | 1,073 m | 54 m |
| [09 · The Sky in Pieces](levels/09.md) | Cloud ridge / mirrored terraces | 14 | 785 m | 54 m |
| [10 · The City Under Roots](levels/10.md) | Buried canopy / karst megacity | 14 | 905 m | 75 m |

## Reading the plates

Plan axes are X east, Y south, Z up, in metres relative to a local datum. North is up. Use the legend on each sheet. In the checkpoint surveys, the index shows altitude, stacked circles share a projection and the elevation profile uses schematic horizontal spacing. Marenza projects distinct interaction landmarks and lists the dry save boxes separately. The earlier concept plans use a 100 m ruler. A ring marks an orientation landmark. Sector symbols are not walls. Minor bends improve drawing legibility. Read labels in the index and review the actual lane schedule. A dashed segment requires a persistent state. Rust identifies a return route or alternate connection. Vertical profiles follow one solution with horizontal distance in plan and exaggerated height. Small puzzle plates show relationships only.

Block ordinary working areas around 30 × 24 m, main courts around 56 × 44 m and shafts around 20 × 20 m. Dry approaches need generous camera clearance. Keep narrow entrances short and provide a view past their exit. A line between anchors describes a landscape interval, never a prescribed straight corridor. Where lines cross without a shared sector, separate the floors or bend behind terrain. Keep at least 5 m clear plus structure at an overpass. Split steep rises into shelves, ramps and lifts. Place a rest every 4–6 m of technical climbing.

The diagram for each lane shows its lasting state only. Many actions are physical results of traversal, such as freeing a sail, riding a bucket or catching a moving platform. Do not add a generic lever at every new sector. A triggered state can be a permanently lowered ladder. Keep intermediate crossings reversible. Let optional approaches bypass hazards while preserving all required progression.

- **CP** marks a safe entrance landing. Save on dry ground before the next risk, then update the same snapshot after each durable local change. A is always the initial spawn.
- **Grass** denotes tall stealth cover and **Fauna** marks a habitat. **W** identifies meaningful swimming or water interaction. Small runoff pools can exist elsewhere. **Hk** identifies hook work. **P** identifies the featured mechanism. **!** marks an encounter candidate. **Sun** marks the start of a secret route.
- Lanes are reversible after opening. A drop, tram or ride includes an adjacent ladder or return path even if the route description only mentions the forward motion. A locked shortcut opens from the completing side. Do not expose a lever through its closed gate. Open lanes may still require local traversal or reversible controls.
- Award a flag only when its named action succeeds. Visiting a room never grants it. A room requirement gates completion inside the room. A two-letter requirement gates both directions of the link. Plus means AND. Slash separates alternatives. Evaluate AND first. A local puzzle solved before its inputs arrive keeps its configuration and rechecks when an input changes.
- The abstract graph collapses moving platforms and local resets into room actions. A crossing line on the map is never a door. The final relic in H commits on pickup. Allow free exploration afterward and end only at the indicated exit.

## Teaching without instructions

Use three beats. First put a small working example on the path, then require an intentional change, then combine the rule with a familiar movement. Give an experiment a visible result within one second. A player who guesses wrong should be able to explain what changed. Keep the first working example reusable. Let the player operate a mechanism from the side where its consequence is visible.

At every entrance provide a stable landmark, a near affordance and a trace of the destination. Examples include a wet stripe ending above a dry pool, a worn groove beneath a cart or a taut bell rope disappearing over a roof. Repeat material language across rooms. Avoid objective arrows, painted paths, mandatory dialogue, automatic solutions and forced camera cuts. Optional assistance can replay a sound or briefly frame a previously observed moving part on request. Provide motion and shape equivalents for audio and hue clues. Respect existing accessibility settings.

On returning through a solved space, change what the player can do there. A raised platform, exposed passage or new sightline should save at least one traversal. Limit simple retracing to 45 seconds. If a puzzle takes too long, test the sightline and the readability of its response before changing its solution.

## Traversal lab

Measure the current controller at 30 and 60 fps, with touch, keyboard and pad. Let J be the shortest repeatable running jump across these tests, R the shortest reliable grapple lock distance and T the shortest full breath time. Record ten attempts per configuration on a test lane. Use the largest span passed eight times in each configuration, then take the minimum across devices. Use existing limits if tighter.

- Start ordinary gaps at 0.62 J, final jumps at 0.78 J and optional challenges at 0.86 J. Give a 4 m approach and at least a 3 × 4 m landing, enlarged on touch if necessary. Never require a blind backward jump. Offer a visible lower recovery route.
- Put the first hook within 0.70 R at takeoff. Expose it for at least 1.2 seconds on approach. Use the same forged ring and worn suspension marks throughout. Clear the rope arc and the camera. Reject targets through walls. Retain the chosen hook until release. Bias the next selection toward the receiving ledge, with manual aim still possible.
- Begin a swing test with the pivot 5 m forward and 6 m up from the takeoff edge, adjusting both to the measured range. Put the landing 4 m beyond the pivot projection, 1 m lower than takeoff. Sweep the capsule along the simulated arc before decorating. Include ±15 degrees of yaw and an early and late release. Target a 0.4 s usable release window. Add a resting platform before a second swing.
- Keep a first submerged leg under 0.35 T, later legs below 0.55 T and secret legs below 0.65 T, including interaction and turning. Time each direction from a stationary start. A return without air counts in the same leg. Before a blind branch show air, a light shaft or a trail back. Add a pocket when the measured swim exceeds budget. Never save underwater or require a fight while breath drains.
- Keep the last safe ledge within 12 seconds after a common fall. Reserve lethal drops for clearly exposed edges with a recent dry save. Keep moving mechanisms deterministic under variable frame time. Use forgiving trigger depth and timed grace on contact with the lip.
- Preserve the existing wet outfit effect. If the hair already supports wetness, drive its response from the same water state. Verify readability of the blonde silhouette against bright surfaces. Keep hair, spray and foreground leaves out of the hook reticle. On low graphics show the essential clue through mesh movement or an opaque decal even with reflections, shadows and particles disabled.

### Individual movement checks

| Map | Hook geometry and recovery | Water and visibility |
|---|---|---|
| 01 | Check the return swing and the two bamboo landings from behind the player. | Recover on the catch net. Test a one-sided fill before crossing the fig. |
| 02 | Line up D along the roof ridge. Disable hook targets on decorative laundry poles. | Keep the bridge underpass short. The nave has two legs divided by the chapel. |
| 03 | Offset the C trench swing away from the darts. Park the H ring beyond the curved bow. | The breathing statue has a dry chin ledge above both water states. |
| 04 | Align D downwind. At H start the lull with the bell, visible cloth and a swinging weight. | A single kitchen dive links two warm surfaces. No freezing or stamina penalty. |
| 05 | The rope leaves K for the west side of D. Recover below the tow line or the broken quay by climbing the striped face from the lower deck. | Verify that the shift at F changes the breathing space beneath customs. Revisit the school and both side chambers at low tide. |
| 06 | Fix the load to the moving traverser and save the resulting order. Keep the closed washery above the reach of both rescue ladders. | Compare the air pocket above the waterline before and after pumping. Walk the trestle both ways and let the engine enter the tunnel. |
| 07 | Use the banner crossbar above the cases. At H the perch projects outside the battlement. | Keep an air gap behind the tomb. Surface before turning the key. |
| 08 | Place the D hook on the frame, clear of the hammer. F starts on the last cold rib. | Separate the sea cave and hot runoff with continuous rock. No ambiguous swimmable lava. |
| 09 | Check both balcony swings at E, the roof recovery at F and the landing after the third disk at H. | Test both mirror faces on low detail. Use the shape of each receiver and the locking pins as additional cues. |
| 10 | Align D with the stopped axle. Turn the second E swing 45° after the rest. At G aim toward the inside wall. | Put the C oven mouth directly above the submerged exit. At H keep the last landing above the high-water mark. |
