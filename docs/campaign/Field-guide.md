
# Field guide to expedition design

These are construction and acceptance criteria for the [planned expeditions](README.md). When prototyping, start with the project's [level design rules](../../.claude/skills/level-design/SKILL.md). The game uses metres and Y up. The SVGs are surveys. Check handedness, camera facing and scale before building collision. Marenza faces +Z north with +X to the left. Its [playable route](levels/02.md#playable-layout) folds the return under the market to fit the existing town. Use the world coordinates in the route for captures.

## Engine baseline

| Existing system | Constraint for the first blockout |
|---|---|
| [Player](../../src/player.rs) | Capsule radius 0.32 m, height 1.65 m standing and 1 m crouched. Run at 5.2 m/s. Allow for 1.25 m of jump height and 2.3 m of ledge reach above the feet. Use 3–3.5 m as a comfortable running gap until measured on each control scheme. |
| [Agility](../../src/player/agility.rs) | Check routes with sprint turned off and on. A sprint, slide or slide jump must never bypass a required gate. Provide room to recover stamina before a demanding sequence. |
| [World](../../src/world/level/mod.rs) | The grapple has a 14 m range limit. Test line of sight and release with the actual controller and [camera](../../src/camera.rs). Preserve free climbing on solid edges. A common miss should land below the 5.5 m damage threshold. A 13 m fall is lethal. |
| [Water](../../src/world/water.rs) | Keep [Kaia's contact effects](../../src/character/wet.rs). Use the [shared surface](../ARCHITECTURE.md#water), then opt in to swimming with bounded pools. Hold dive to descend, release to float and check both sides of every arch. Breath lasts 32 s. A surface stop of 0.6 s refills it. Verify the exit with two thumbs. |
| [Checkpoints and rules](../../src/world/level/build.rs) | Use the existing builder and durable puzzle flags. The linear prologue and the open chapters restore differently. Validate checkpoint placement, completed actions, pickups and return routes independently. |

## Reading the drawings

Each plan is a surveyed blockout. Room centres sit on a 36 m grid. Horizontal and vertical page scales differ to keep text readable. Boxes represent sectors. Use the numeric coordinates for placement. Z points up, with zero arbitrary per expedition. Draw the physical floor and collision inside each sector. Small detail plates show relationships between components, with no implied travel distance or direction of flow. The text determines which way a mechanism moves.

Start ordinary sectors at 20 × 18 m with 7 m clear height, central courts at 26 × 26 m with 14 m clearance and tall shafts at 18 × 18 m with a landing every 4–6 m. Use a 3.2 m wide lane with 3.6 m headroom between ordinary rooms. Bend long connectors around an identifying view, hazard or optional overlook. Split height changes above 3 m into ledges, stairs, lifts or water transitions. Keep 1.5 m extra headroom above the camera line on turns. At route crossings use separate floors with at least 5 m vertical separation plus roof thickness. Preserve the unbroken line of a rope, stream, cable or beam when it is a clue.

- **CP** marks a safe entrance landing. Save on dry ground before the next risk, then update the same snapshot after each durable local change. A is always the initial spawn.
- **W** identifies meaningful swimming or water interaction. Small runoff pools can exist elsewhere. **Hk** identifies hook work. **P** identifies the featured mechanism. **!** marks an encounter candidate. **Sun** marks the start of a secret route.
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
- Preserve water contact for clothing and hair. Verify readability of the blonde silhouette against bright surfaces. Keep hair, spray and foreground leaves out of the hook reticle. On low graphics show the essential clue through mesh movement or an opaque decal even with reflections, shadows and particles disabled.

### Individual movement checks

| Map | Hook geometry and recovery | Water and visibility |
|---|---|---|
| 01 | Offset the second pivot 25° right. The first shelf must hold an idle player. | Put a dry ledge beneath the stair before enabling the spill. Keep the D shaft visible from the root fan. |
| 02 | Line up D along the roof ridge. Disable hook targets on decorative laundry poles. | Keep the bridge underpass short. The nave has two legs divided by the chapel. |
| 03 | Offset the C trench swing away from the darts. Park the H ring beyond the curved bow. | Surface in the open bay beside the statue. The chain raises the steps at a fixed waterline. Check the underside of the surface in both directions. |
| 04 | Align D downwind. At H start the lull with the bell, visible cloth and a swinging weight. | A single kitchen dive links two warm surfaces. No freezing or stamina penalty. |
| 05 | D faces across the cistern. At H let the hook face inland so a miss avoids the outflow. | Require a full refill at the market and customs roofs. Split the vertical climb at the midpoint shelf. |
| 06 | Mechanically lock the crane before it can be targeted. A bucket at H rests against a bumper. | Show the pump wheel through the clear side of the rail bed. Leave a permanent ladder at low water. |
| 07 | Use the banner crossbar above the cases. At H the perch projects outside the battlement. | Keep an air gap behind the tomb. Surface before turning the key. |
| 08 | Place the D hook on the frame, clear of the hammer. F starts on the last cold rib. | Separate the sea cave and hot runoff with continuous rock. No ambiguous swimmable lava. |
| 09 | Let E target the overhead attachment from both balconies. Keep the H gap visible as the dome opens. | Back the crescent with a physical floor mosaic for players without real-time reflections. |
| 10 | Align D with the stopped axle. Turn the second E swing 45° after the rest. At G aim toward the inside wall. | Put the C oven mouth directly above the submerged exit. At H keep the last landing above the high-water mark. |

## Incidental combat

These rules apply to incidental fauna and roaming enemies only. The Venetian pirates and required boss follow the [Marenza contract](levels/02.md). Budget one incidental pocket per map. It can be quiet. A short fight should last 10–25 seconds for a common pack or 25–45 seconds for a sentinel. Target under 5% incidental combat time. Measure the existing Venetian boss separately. Randomness selects inhabitants of a suitable space. Geometry, solutions and rare rewards stay fixed.

### Encounter director

Roll once when generating the expedition, using the game's deterministic random stream keyed by slot and expedition run. Persist the selected group, disturbed state, remaining members and defeat flags. A reload cannot reroll or farm the group. Start with 65% usual group, 20% alternate and 15% empty. Offer a debug override for each. If a pack has no legal space, leave its nest empty.

Use the level's named trigger and a marked dry pocket at least 9 × 8 m with two ways past it. Where no later trigger is named, activate at first dry entry. Enemies may be visible at rest before activation. Never materialize in frame. Hold attacks until the player has stable ground, manual control, full visibility and a clear way out. Suppress activation during interaction, a swing, a climb, a dive, a ride or an active trap crossing. Preserve the warning after suppression. Keep a 4 m exclusion radius around CPs, landing pads, mandatory controls and water exits. Keep a quiet bypass at least two capsule widths wide.

Only one attacker commits at once. Others reposition for at least 1.2 seconds. Allow a post-hit escape window using the existing damage system. Lose interest after 3 seconds out of sight or at the room leash. Return to the nest without restoring health. Corpses lose collision immediately. No enemy carries keys or suns, operates a plate, follows through a narrow traversal cut or blocks a door from opening. Avoid mandatory ammo expenditure. Tuning below assumes a normal unupgraded hit and damage as a fraction of maximum health. Round to the existing combat model.

| Archetype | Hits | Damage | Warning and attack | Evade or counter |
|---|---:|---:|---|---|
| Reed spider | 1 | 4% | Legs spread for 0.8 s, then a 1.6 m straight hop. Rest 1.5 s. | Sidestep or fire once. Keep a broad silhouette against the floor. |
| Roost bat | 1 | 3% | Drop dust, unfold wings, circle for 1.3 s, then dive along a fixed 4 m line. | Step across the line. After a miss hover at chest height for 1.8 s, then retreat after two failed passes. |
| Dock rat | 1 | 3% | Rustle a sack and stop for 0.7 s before a 2 m dash. | Vault a low object. Rats cannot climb. Scatter briefly when one falls. |
| Marsh skitter | 2 | 5% | Raise both claws for 1 s. Snap forward 1.4 m on the bank. | Circle to its open side. It cannot attack swimmers or leave its bank. |
| Dune beetle | 2 | 5% | Lift shell plates for 1.1 s, then charge 3 m. | Step aside near a wall. The shell opens for 2 s after impact. Frontal hits still count. |
| Frost prowler | 3 | 7% | Paw the ground for 1.2 s, then bound to the last visible position. | Move behind the stove or sidestep. No tracking after takeoff. Rest 2.5 s. |
| Brass sentinel | 5 | 9% | Visor opens for 1.6 s, then a short 100° sweep with a 2.3 m radius. | Move behind cover, shoot through the open visor for double damage or leave its patrol zone. |

Use one simple state machine per creature. Idle → warning → locked attack → recovery → reposition or return. Interrupt immediately on defeat. Disable off-room updates after return. On constrained hardware use authored ground paths and short bat splines. Phase the first wingbeats independently. Give each enemy a readable silhouette even at the lowest render resolution. Reuse equivalent existing fauna if present. If production scope is tight, ship spiders and bats first and use only their compatible authored nests.

## Save, QA and pacing contract

Persist level version, flags, pickup IDs, solved switches, reversible apparatus state, cart location, water stage, enemy selection, defeated members and last dry checkpoint. On restore, build geometry from flags, apply reversible state, settle moving platforms, check capsule clearance, then place Kaia with a safe facing. Never serialize her suspended on a rope. A save during a transition restores the last stable endpoint. Permanently solved objects stay solved after local reset. Keep each sun once earned. Reconcile checkpoint visibility and counters against the saved collection before returning control.

### Acceptance pass

Start with [the repeatable checks](routes/README.md). Include a graph, route and named camera turns with every playable sheet. Use `python tools/check_level.py` for the graph alone, add the sheet ID and `--play` during construction, then run `--full` for handoff. Keep a separate record of human and phone results.

1. Start clean, solve without secrets and exit. Repeat after collecting every local sun. Verify exactly one collection event per ID across death, save, reload and revisit. Use the original pickup sound and UI. Test the exit with every possible sun count, including three in Marenza. Verify the local relic cannot substitute for a sun.
2. Run the level-specific failure case. Reverse all independent branches. Deliberately reset each reversible puzzle in a wrong state. Check for through-wall interactions, rope shortcuts, jumps onto locked geometry, inaccessible switches and props that can be pushed out of reach.
3. Fall early and late on each swing. Approach every water exit from both sides. Try the submerged detour on touch controls. Confirm air refills before the next decision and no camera collision conceals the exit.
4. Force quiet, usual and alternate populations. Walk past incidental groups without firing. Complete the required Venetian boss using its normal rules. Save after one kill and return. Time the full encounter and verify a second attack cannot chain into unavoidable damage.
5. Test Windows and Android, including low settings on the ZTE Blade A56 Pro and a higher preset on the Galaxy S24 FE when available. Capture CPU and GPU frame times near glass, steam, hair and water. For a 30 fps target use 33.3 ms as the frame budget. Repeat with effects off. Keep clues, silhouettes and trigger timing identical.
6. Explore [the abstract graph](campaign.json) from A with no flags. Enumerate every reachable room and set of flags. Check coverage, a win with all flags, a return to A from every state and all three valid district pairs in 10. Assume traversable lanes, local action success and reversible routes. Test actual input, geometry, saves and timings separately.

### [Playtest sheet](Playtest.csv)

Use at least five fresh players per map before content lock, ideally including two on touch. Log level, run, input, room enter/leave, first clue seen, attempts, flag change, fall recovery, underwater seconds, encounter active time, rare ID, optional detour, pause seconds and exit. Use local test logs. Exclude menus and idle breaks. Separate first clears from replays. Ask what caused the final gate to open before explaining anything.

Aim for a first-clear median of 25–40 minutes and a lower quartile of at least 20 minutes. Investigate any unassisted first clear below 15 minutes for unintended skips. If legitimate runs are short, add an observation or route choice that changes an earlier room. Never add waiting timers or long empty corridors. If two players stall for over four minutes at the same step without a new experiment, strengthen the feedback or expose a second viewpoint. If a single missed jump costs over 20 seconds repeatedly, move the recovery ledge. Leave legitimate mastery shortcuts available once discovered.
