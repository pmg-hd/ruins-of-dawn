# The Buried Court

The Court is the desert trip in the atlas. Its chapter key is `court`. Sheet 03 is a different expedition.

Run `cargo run --release -- --playtest court --lang es-AR` for a temporary playthrough. The replay starts by climbing from the courtyard to the west roof. Returning by the east gallery brings the counterweight and both wings into view.

## Two returns above the courtyard

At the foot of the eastern stair, look for a bronze ring above head height. The stone is too high to catch from the court until the high seal lowers it. The last two drops then measure 3.1 metres each. Check the stair again after a reload.

From the high seal, look towards the porch. The cloth on the two poles catches the sun above the broken drying terrace. Climb the stone sill and cross what is left of the wooden racks. Drop between the racks to return by the lower walk. There is room to pass the stone sill on the courtyard side.

In the west vault, the detached pillar across the broken tiles holds a gem. From the far bank, look back at the suspended shelves on the opposite wall. Climb the short gilt edge beside the last guardian to reach them. A bud and an open flower mark the two shelves. Crossing above the broken tiles brings Kaia back to the entrance without waiting for the floor to rise. A miss leads to the same climb out of the sand.

## From the lever to the guard room

Both dials read the same eleven seconds. Watch the hand above the far gate while crossing the teeth. The broken floor comes after the last set, just before the door. In the guard room the blue and ochre niches distinguish the ends of the room during a dodge. Compare `clockguard` with `east`. The sand changes from amber in the upper bulb to blue below when Kaia claims the seal.

## The seed store

Look up from beneath the bright altar to trace the way back to the vines on the opposite wall. The two hanging cradles lead towards the entry arch. A grapple crosses above the watch, and one more climb leads to the poles above the archers. Turn towards the altar after the last swing and jump the gap to the seed.

Taking the sling straight from the entry arch also wakes the watch. The high walk is open during the fight. The seed comes free after the second wave. Kaia recognises it at the upper altar, even if she first walked beneath it. Drop onto the remains of the table. As the gate sinks, its counterweight rises to form a second step down to the floor. Check the views at `pendant`, `cradles`, `sling`, `spindle` and `offering`.

## Two ways across the wadi

![Height changes at the cistern and the aqueduct](../maps/court-crossings.svg)

Follow the wheel upstream. The dry canal sits below both banks. The high tower has vines at its foot, a little counting room at the top and an interrupted handhold along the sandstone. The last section of the aqueduct has a broken span, a landing on the middle pier and a ring over the canal. The high sluice opens from the far tower.

To reach the other sluice, look back through the door of the cistern from inside the hall. The seal is on the loft over the entrance. Three poles approach it from the far gallery. Go around the pool one of two ways.

* Keep above water. Use the pillars as stepping stones. The archer on the landing has a clear view of the crossing. Get a foothold beyond the last pillar and climb onto the gallery.
* Follow the paired enamel marks down below the waterline. The old service duct goes under the gallery and bends into a shaft. Surface there and take the ladder into cover. The other ladder by the entrance is a way out after a miss.

The last collectible is a detour from the stepping stones. Turn towards the low island by the south wall. Look for the shell on the quay. Its twin below the waterline marks the cache under a stone lintel. Leave the niche the same way, surface between the pillars, then follow the enamel marks through the duct.

From the loft, the stair blocks lead back to the basin. Opening the deep sluice also lifts the grille in the transom. Jump across, walk out above the entrance and follow the awnings. The broken end of the drying rack points across the wadi to the aqueduct. This connects the two systems even when the high sluice is still shut.

When both sluices feed the wheel, the canal fills and the route to the tree opens. The seed from the hall goes into the bed of the tree after the last defence.

## The last offering

Both streams meet at the seed bowl. The light follows the bark to the first boughs, then the canopy opens from the low branches to the crown. Use the interaction button again after the opening beat to skip the sequence. Reduced motion holds the wide view. The results and the five possible sun awards appear at the end, including on a skip.

Check `sap`, `roots`, `leaves` and `crown` in the direct replay. The recovery replay takes the skip. Compare the still frame of the whole tree in `steady` with the moving view in `direct`.

## What to watch

* In the east wing, compare the copper hand by the release with the one above the far gate. Both hands read the same eleven-second timer. Let it expire, retry, then take the eastern seal. The hands stay at the final stop. Check the arch and the next landing in the same frame on the run over the spike beds.
* Check the return from the west seal twice. The direct take uses fresh tiles. The five-sun take crosses the hanging shelves in the opposite direction to the first crossing. The last jump should clear the fire bowl.
* At the west tower, look into the recess above the vines. The cliff should sit behind the coins. At the service shaft, the archer belongs on the landing, clear of the opening. Look underneath both ladders and check that the top tread meets the quay.

## Controller timing

Seconds of simulation at 60 ticks per second, including the finale. Each run starts at the porch with a known solution. Section times are rounded separately. The main path goes over the pillars. The one-sun run detours to the drying terrace, then takes the deep sluice first and swims past the guard. Compare individual legs when two runs have nearly identical totals.

| Section | Direct | One sun | All five |
|---|---:|---:|---:|
| Roof and return stair | 75.7 | 92.2 | 92.2 |
| Counterweight and west vault | 78.4 | 78.4 | 82.1 |
| Clock and east guard | 56.2 | 56.9 | 67.1 |
| Roots and seed | 84.0 | 83.7 | 84.4 |
| Wadi and cistern | 109.2 | 91.8 | 137.3 |
| Last defence and tree | 51.8 | 51.2 | 51.8 |
| Total | 455.2 | 454.1 | 514.8 |

The recordings measure execution. Keep discovery, retries and the time it takes to read the architecture in the first-visit records below.

## First visits

Give the player the opening view without this route or the map. Log a visit under `court` in the [playtest sheet](../qa/Playtest.csv). Time the main path and optional detours separately. Note where the player first notices the broken stair, which end of the seed crossing they try first, and how they find a way out after missing a jump. After the run, ask which two places feed the canal and what they could see from one that helped them find the other.

## Reproduce the review

`python tools/check_level.py court --play` runs the two main takes. `python tools/check_level.py court --full` adds all intermediate sun counts, a fall and recovery, reduced motion, timed sequences, the two movement tests and the checks on geometry, gates, water and rendering. Open the resulting `target/court/<run>/index.html`. Check `sun-1` for the dive and upper exit. In `return`, compare `pearl` with `coffer` before swimming through the same duct.

| Take | First sluice | Approach | Extra check |
|---|---|---|---|
| Direct | High | Tower, wall hops and ring | Cross the pillars under fire |
| 1–3 suns | Deep | Underwater duct and awnings | Slip past both watches |
| 4 suns | High | Tower and pillars | Count the sun in the recess |
| All five | High | Pillars, submerged cache and duct | Check all five pickups in order |
| Recovery | High | Swim back to the entry bank | Regain the crossing on foot and skip the final view |

The [itinerary](court.txt) sends movement and action inputs from the porch. The [review list](court.json) selects the camera sequences. The two control routes use the same triggers, enemies and checkpoint rules as the playable level.
