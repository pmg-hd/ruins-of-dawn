# Reviewing a playable route

A route is a reproducible test through the real movement, combat and interaction systems. Keep it next to the level sheet. Name shots after places or actions so that they still work when the approach takes a few extra seconds. [Marenza](02.txt) is the first example. The [runner](../../../src/game/voyage.rs) is compiled for tests only.

## Edition 2 controller runs

On desktop, run `cargo test --locked --lib bot_canopy_voyage -- --ignored --nocapture` with the test names below. The default run skips the suns. Set `SUNS` to the value in the last column to collect every sun before leaving. Each test checks the total, the clear stamp and the return to the atlas.

| Sheet | Test | Route coverage | All suns |
|---|---|---|---|
| [01](01.txt) | `bot_canopy_voyage` | The mill opens first. SUNS=1 reverses the feeders and tests the one-sided distributor. SUNS=2 jumps to the mill sun and rides the crown basket down and back. MISS=1 recovers from the swing and the bamboo net. | 2 |
| [02](02.txt) | `bot_marenza_voyage` | Heron gates, cargo lock, sail, swift, chimes, pipes, cable basket, casting bell, tide dial, captain, page and departure. | 3 |
| [03](03.txt) | `bot_noon_voyage` | Crane, jackal court, needle, balance, reservoirs and eclipse. Return from the barque for the shelf and niche. | 2 |
| [04](04.txt) | `bot_pass_voyage` | The hot spring comes first on the sheltered route. SUNS=1 starts at the loom. SUNS=2 returns on the cable with the chime and makes a round trip to the ice shelf. MISS=1 recovers after the broken span and a missed swing. | 2 |
| [05](05.txt) | `bot_lagoon_voyage` | Trade fish, shift two caissons, play the missing note, lower customs and answer the whale. SUNS=1 reverses mistakes on the sign, the shells, the valves and the pearl. SUNS=2 takes the broken roof and the drain, doubles back to the mill and opens the beacon return. MISS=1 recovers at the tow line and the breakwater. | 2 |
| [06](06.txt) | `bot_mine_voyage` | Weigh the skips, build the key and the rake, read the reflected signal and ride the locomotive into the tunnel. | 2 |
| [07](07.txt) | `bot_keep_voyage` | Solve the two houses in either order. Bring the oak bridge to the north stop, release the trolley and seat the rook on two crowns. MISS=1 tests the lower landing. | 2 |
| [08](08.txt) | `bot_basalt_voyage` | Balance brine and hammer, cast the crossings, restore the shutters and ride out with the lens. SUNS=1 goes to the hammer first. SUNS=2 explores the shelf behind the spray and the cold cleft beside the comb. MISS=1 drops to the dyke. | 2 |
| [09](09.txt) | `bot_orrery_voyage` | Direct crosses the loom unseen, swings on the clock shafts and traverses the high dial. SUNS=1 takes the guard aisles, west intake and gallery climbs. SUNS=2 escapes the dial via the lower chamber. Both reverse the transfer sequence. SUNS=3 adds the grotto behind the cistern and SUNS=4 the cage on the storm path. Every run goes through the tunnel, the peak, its three waves and the Simurgh. MISS=1 drops from the lens bracket, the roof, the moving car and the first disk. Recover on foot and call the car back. | 4 |
| [10](10.txt) | `bot_roots_voyage` | Two services release the brake. SUNS=1 visits the well niche. SUNS=2 rides back after the flood for the orchard and the globe. MISS=1 recovers on the broken stair. | 2 |

The new gardens and pass use the plan's sector anchors and gated links. The bridges, intakes and hoists use shared moving spans and controls. The necropolis links its chambers with the aqueduct, the lotus garden and the cistern below the pyramid. The design sheets remain the reference for bespoke machinery, wildlife and final art. These scripted runs exercise known solutions. Record timing, route discovery and landmark recall from first-time players separately under [QA](../qa/README.md).

In the mine, `SUNS=0` rides the freight car through to its buffer. `SUNS=1` takes the signal branch first, tries both forks at the halt, recalls both failed tubs, brakes by hand and tests the pair of inspection lifts in both directions (742.8 s with one sun). It returns via the high service stair. `SUNS=2` tries a wrong signal, ducks under the low beam on the walking trestle and jumps to the crystal shrine. Both detours visit the hopper, surface under the drained hood and test a bad weighing. The recovery run drops into the skip pit and climbs out before the crossing. All three routes try the loose cable, trip the jaw, align the gauge and leave on the steam engine.

### Desktop replay results

The Windows controller runs below finished with zero deaths. Times are simulation seconds from the game clock. The two test routes can take different branches. Neither run measures blind exploration or establishes a shortest path. Row 09 was measured on Linux after its rebuild. The other rows are older than some of the routes.

| Sheet | No suns | All suns | Longest dive across both runs |
|---|---:|---:|---:|
| 01 | 413.2 | 472.6 | 6.9 |
| 02 | 642.1 | 853.3 | 4.9 |
| 03 | 577.7 | 697.9 | 7.3 |
| 04 | 436.1 | 569.4 | 7.6 |
| 05 | 500.0 | 699.5 | 9.2 |
| 06 | 492.8 | 659.5 | 11.2 |
| 07 | 539.7 | 603.4 | 8.7 |
| 08 | 687.9 | 796.4 | 7.9 |
| 09 | 708.8 | 842.6 | 8.3 |
| 10 | 608.5 | 1036.3 | 12.9 |

## Steps of a route

Besides walking, jumping and using things, a route can fight, aim and wait for the right moment. The newer steps:

| Step | What it does |
|---|---|
| `mark n Flag` | looks at the mark that sets the flag and answers it with a shot, the hook or the lamp, in at most n ticks |
| `wait n lull` | waits until a gust has just passed |
| `wait n lamp` | switches her lamp and waits |
| `fight n Flag` | fights until the flag is set, `boss` and `horde` choose the tactics |

`WARP="18:Astrolabe,GaleVane"` with `ROUTE=file` starts a trial of a part at a checkpoint with those flags. `WARP="18:all"` gives every flag. Use it while building and always finish with the whole route.

## Quick checks

For a hands-on desktop run, use `cargo run --release -- --playtest harbour`. The game starts with a fresh expedition. Progress, rewards and settings stay in memory until exit, including travel and graphics device recovery. The pause heading identifies the temporary session. Use the normal atlas to keep progress.

Run `python tools/check_level.py` for the abstract room and flag checks. Use `python tools/check_level.py 02 --play` for both a direct departure and a return for all three suns. Use `--full` instead for the intermediate totals, optional populations, missed bridge, camera sequences, walks, jumps, gates, water quality changes and frame costs. The runner compiles the locked release tests once. It writes logs and images to a new folder under `target/marenza`.

For [The Sky in Pieces](09.txt), use `--playtest orrery` or `python tools/check_level.py 09 --full`. Compare Kaia and the far bank inside the moving mirror at `reflection`, the two gauges at `pour`, and the five inlaid symbols at `score`. The return trip also tests the rail car in both directions. At `ledge_net`, `winch_net` and `dial_net`, check for a clear climb back from below. `MISS=1` lets go of the roof to climb out of the repair cradle. Follow the last four jumps, the swing to the berth, and the flight with and without reduced motion. The run times below measure execution with all answers known.

For the [Necropolis](03.txt), use `--playtest necropolis` or `python tools/check_level.py 03 --full`. Open the latest `target/necropolis/<timestamp>/index.html`. Check the blocked transfer at `tooheavy`, compare the dark tip with the last groove at `shadow`, and follow the coupled discs from `gear` to `eclipse`. Watch the deck and both wings through `voyage`. The two-sun branch returns from the bow through G and E before collecting the niche in C.

Open `index.html` in the printed review folder. The [offline viewer](../../../tools/level_review.py) pairs shots by marker across routes and presets. Use the arrow keys, click a picture to enlarge it and look at the contact sheet for the whole turn. A missing side indicates that the selected branch never visits that marker. Click the camera details for a reusable `VIEWS` entry. The seven-sample medians measure static rendering on the test machine. Check frame pacing and touch input on a phone separately.

To compare two revisions, run `python tools/level_review.py "$run" --before "$older" --sheet 02` with the two review folders. Keep both folders in place. This rebuilds only the newer index. Match the same route and preset before assessing a change.

The camera lists for [Marenza](02.csv) and [the Necropolis](03.csv) record each all-suns trip. Each new run produces its own `cameras.csv` in world metres at 60 ticks per second with the vertical field of view in radians. Each `views.txt` can also be passed to the free camera. Set `$run` below to the printed review folder. Use the controller route for character motion, puzzle state and the moving ship.

```powershell
$env:CHAPTER = 'harbour'
$env:VIEWS = Get-Content -Raw "$run/return/views.txt"
$env:VIEWS_OUT = 'target/marenza/scout'
New-Item -ItemType Directory -Force $env:VIEWS_OUT
cargo test --release --locked level::views::views -- --ignored --nocapture
```

To add a playable sheet, copy the `review` fields of 02 in [campaign.json](../campaign.json). Set `chapter`, the controller test, the gate test, ignored `mechanics` tests, ordinary `contracts` tests, any supported populations and shot names for the direct water and return sequences. Keep the ID in the route filename and the test filter specific. The runner fails on zero tests, missing shots, missed sequence starts and nonzero exits.

For a repeatable run, open PowerShell at the project root. Choose a new output directory for each comparison so old pictures cannot pass for a successful run.

```powershell
$env:SUNS = '3'
$env:PLAY_LANG = 'es-AR'
$env:WATER = 'high'
$env:SHOTS = 'target/marenza/manual-high'
$env:STRIPS = 'peal,clapper,attic,arsenal,sail'
cargo test --locked --release bot_marenza_voyage -- --ignored --nocapture
```

Inspect the full-size stills and each `*-sequence.png` in reading order. A sheet starts at its named shot, then samples the follow camera every six simulation ticks for up to 3.6 seconds. The last cells can be empty if the expedition ends early. Overlapping sequences share the same frame. Misspelled or skipped markers fail the check. Clear `STRIPS` for stills only and clear both `STRIPS` and `SHOTS` to repeat just the controller run.

### Motion review

For an optional silent H.264 recording, install FFmpeg with libx264 on PATH and point `SHOTS` at a fresh directory. List the starting markers and the number of whole seconds to record after each one in `VOYAGE_CLIPS`. For example, from a clean PowerShell session:

```powershell
$env:SHOTS = 'target/orrery/review-take-01'
$env:PLAY_LANG = 'es-419'
$env:SUNS = '2'
$env:VOYAGE_CLIPS = 'reflection:12,upper:5,dawn:21'
cargo test --release --locked --lib bot_orrery_voyage -- --ignored --nocapture
Remove-Item Env:VOYAGE_CLIPS,Env:SHOTS,Env:PLAY_LANG,Env:SUNS
```

Open `09-playtest.mp4` next to the stills. The game renders the actual camera and HUD on alternate simulation ticks, yielding 30 frames per second at normal speed. The encoder joins the selected intervals in route order, merges overlaps and stops at the end of play. Missing markers fail the run. The ordinary test suite and level checker do not require FFmpeg.

| Switch | Check |
| --- | --- |
| `SUNS=0` through `3` | Sail directly or return from the chart table for one, two or three suns. In the Necropolis use 0–2. Choose markers on the selected branch. |
| `SHED=quiet`, `rats`, `bats` | With `VISIT_SHED=1`, visit the optional dry corner. Use `beetles` or `spider` in the Necropolis. Leave `SHED` unset for normal selection. |
| `WATER=lowest`, `low`, `medium`, `high` | Compare the same clues at different water settings. Set `LOW=1` for the whole lowest preset. |
| `PLAY_LANG=en`, `es-AR`, `es-419` | Check card, instructions, dialogue and return. |
| `PAD=pad`, `touch`, `full` | Review gamepad prompts or the compact and full touch layouts. The route supplies actions directly. Test actual bindings and ergonomics separately. |
| `MISS=1` | Repeat the loose board, descend from the belfry on foot and step off the bridge to find the lower stair. In 03, miss the crossings and skirt the ambush. |
| `METER=1` | Record the median of seven warm renders at each still, waiting for GPU completion. Excludes gameplay, readback and image compression. |
| `ROUTE=target/…/trial.txt` | Try alternative timing or approaches in a copy without changing the reference run. |

## Authoring a route

Use world X and Z in metres. One second has 60 ticks. Keep the beginning and end playable through the same departure and return functions as the atlas.

- Use `go x z`, `jump x z`, `swing x z` or `dive x z` to reach a target. The swing must actually attach. Use `face ticks x z` to turn and `hold ticks x z` to steer for a fixed time. Add `sprint`, `jump` or `dive` to hold that control. Append `@46=swing` to capture tick 46 of a continuous action without interrupting it.
- Use `wait 96 lower` once while facing a lip, release, then steer or tap `lower` again to drop. Use `use ticks` for a single interaction followed by enough time to see the result. Pair it with `check FlagName` after the change or `absent FlagName` on a failed attempt. Place `shot name` **before** a tricky turn, release, landing or change of objective.
- `bars x z n` jumps towards a target and launches after each catch. The test must land after exactly n shafts. Add `lower` to a movement to press the slide control and `crouch` to hold a low stance.
- Wrap a bypass in `quiet 192` and `quiet end`, substituting the relevant zone number. A guardian must be awake and unaware during the visit. Detection on any tick in the interval fails the run. Check `prompt prompt.translate` from the face of a stele before pressing use.
- `fight ticks` aims at the nearest visible opponent and fires. `fight ticks clear` has a time limit and waits for a grounded opening of half a second without a visible threat within 6 m. It allows a climb without requiring every optional enemy to be dead. Use `fight ticks boss` for the captain. A named victory such as `fight 2400 WadiWon` waits only until the last wave falls, failing if the time limit expires. Check the reward separately. Test at least one different arrival time.
- `miss` selects a recovery with `MISS=1`. Use `regular` to test the normal path on the other runs, then rejoin with `branch` and every valid sun count.
- `wait ticks` lets time pass. Use a visible phase when possible. Marenza's `bridge` waits for a complete departure and return of the walkway at its landing. Adapt that observation to the new mechanism.
- `branch 23` selects runs collecting two or three suns until the next branch. `branch 0123` rejoins the main route. Assert totals with `suns n`. Use `miss` or `pocket` in place of a branch for an optional recovery or nest visit and rejoin with `branch 0123`. Include a return after the required discovery and an explicit departure.

## Character review

For the Marenza crew, set `$env:PORTRAITS` to a new directory and run `cargo test --release --locked marenza_crew -- --ignored`. Repeat with `$env:LOW = '1'` and a different directory. Compare front, rear, windup, strike and recovery in evening light. These are staged poses. The `captain`, `wharf` and `customs` markers capture actual play. Check the view at the shoulder and the muzzle against bright stucco, the hound's chest before the leap and the feet as they touch ground again.

The roof test sweeps release ticks 18 through 125 at −15°, 0° and +15°. It requires at least 24 consecutive ticks of safe high landings at each heading, with a live recovery on every miss. When moving the ring, start with `cargo test --release --locked roof_market_swing_window -- --ignored --nocapture`, then check the swing and the attic route together.

Run `python tools/check_level.py 04 --full` for [The Thawing Choir](../levels/04.md). At `cloister` both branches should be recognisable. Check the four pipe ends at `kindle`, then read the same cloth marks from above and behind the shuttles. In the water, compare the two return dives and verify that each staggered lintel leaves a breath of air in the middle chamber. The empty cable car must return when called from the high side. At `call`, stop touching the controls until the crane banks. Repeat with reduced motion and check the silhouette against the glacier.

In [the keep](07.txt), try the first blind corner at `jammed`. Trace the two lit crowns on the final board and watch the room turn after the last move. Compare the route under the pivot to the faster return through the crypt. The one-sun branch takes 622.0 seconds.

On [Black Glass Island](08.txt), compare the first flame to the lowered screen, watch the feed change sides and check each new bridge from the previous bed. Try a return from below the cable. The inspection landing beneath the high approach must catch a fall without giving access to the mill side before the crossing opens. The hammer-first run dives for up to 8.5 seconds.

In [the city](10.txt), the service letters refer to the delivery points E (orchard), M (mill) and N (organ). The controller reuses named portions of the route. Run `python tools/check_level.py 10 --full` for every itinerary. Check the hands against the deliveries, watch the three counterweights drop in sequence, and compare the dry route and the dive under the jaguar after the three surges. Returning to the archive must leave the water high and every solved mechanism intact.

| SUNS | TOUR | Service order | What to check |
|---:|---|---|---|
| 0 | default | EN | The dry loop, stair recovery and reduced motion |
| 0 | EM, NE or MN | as named | Return with the first cage and use the second district to reach the brake |
| 1 | default | ME | The bakery dive and a return through the flooded niche |
| 2 | default | NM then E | After the seal, recall the long car for the last delivery |
| 2 | market | EN then M | Enter the bakery after the well rises |
| 2 | tower | EM then N | Enter the wind tower after the well rises |
| 2 | before | MEN | Deliver all three before releasing the brake |

## What to look for

Turn back after every interaction. Keep the camera's orbit clear of signs, pillars and the back of a door. Check a missed landing in both directions. Watch the aiming shoulder as enemies enter view. In water, test the whole opening at different angles and make sure the object being used cannot block its own interaction ray.

Check puzzle views at walking speed and again after stopping. Approach a treadle from the side, pause without moving the stick and check whether the last step cancelled the view. Compare two wrong answers from the same camera. When a frame fails, repeat that named window after the change. Preserve the gate checks, collision tests and secret count. A successful controller run demonstrates that the route works. First-clear time and discovery still need fresh players.

Run `python tools/check_level.py 05 --full` for [Houses of Air](../levels/05.md). Compare the first sun below the hull with the dry return to the mill. At `shoal` check the raised fish and their destinations, then count the two fish at `primer`. Read the broken medallion at `echo`. Compare the high and low water lines at `draining` and `pocket`. The handrail of the lock should leave the second side passage clear. Watch the pearl fall through a correct path and spill down a wrong one. At the breakwater walk off the front, climb back up and finish the jumps. The whale and calf must be visible from both the moving and still cameras.
