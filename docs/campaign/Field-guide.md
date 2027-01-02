
# Field guide to incidental combat

**This page is about small animals at the edge of the way.** The [pillars](Pillars.md#enemies) decide how many fights a level has and how its enemies behave, and they win where the two disagree. Small fauna never stands in for a real fight.

These rules apply to incidental fauna and roaming enemies only. The Venetian pirates and required boss follow the level 02 contract. Roll the first pocket in each map. A second authored pocket has its own bypass and can be silenced for QA. It can be quiet. A short fight should last 10–25 seconds for a common pack or 25–45 seconds for a sentinel. Keep this small fauna under 5% of the time. The big fight, the cover fight and the boss come on top. Measure the existing Venetian boss separately. Randomness selects inhabitants of a suitable space. Geometry, solutions and rare rewards stay fixed.

### Encounter director

Roll once when generating the expedition, using the game's deterministic random stream keyed by slot and expedition run. Persist the selected group, disturbed state, remaining members and defeat flags. A reload cannot reroll or farm the group. Start with 65% usual group, 20% alternate and 15% empty. Offer a debug override for each. If a pack has no legal space, leave its nest empty.

Use the level's named trigger and a marked dry pocket at least 9 × 8 m with two ways past it. Where no later trigger is named, activate at first dry entry. Enemies may be visible at rest before activation. Never materialize, in frame or out of it: the animal or its nest, web or hole is visible before it moves. A spider that drops from above hangs there in sight first. Hold attacks until the player has stable ground, manual control, full visibility and a clear way out. Suppress activation during interaction, a swing, a climb, a dive, a ride or an active trap crossing. Preserve the warning after suppression. Keep a 4 m exclusion radius around CPs, landing pads, mandatory controls and water exits. Keep a quiet bypass at least two capsule widths wide.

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

For proposed new fauna, use one simple state machine per creature. Idle → warning → locked attack → recovery → reposition or return. Interrupt immediately on defeat. Disable off-room updates after return. On constrained hardware use authored ground paths and short bat splines. Phase the first wingbeats independently. Give each enemy a readable silhouette even at the lowest render resolution. Reuse equivalent existing fauna if present. If production scope is tight, ship spiders and bats first and use only their compatible authored nests.

## Save, QA and pacing contract

Persist level version, flags, pickup IDs, solved switches, reversible apparatus state, cart location, water stage, enemy selection, defeated members and last dry checkpoint. On restore, build geometry from flags, apply reversible state, settle moving platforms, check capsule clearance, then place Kaia with a safe facing. Never serialize her suspended on a rope. A save during a transition restores the last stable endpoint. Permanently solved objects stay solved after local reset. Preserve the project's existing pickup rollback policy consistently across counters and world visibility.

### Acceptance pass

1. Start clean, solve without secrets and exit. Repeat after collecting both suns. Verify exactly one collection event per ID across death, save, reload and revisit. Use the original pickup sound and UI. Test the exit with zero, one and two suns. Verify the local relic cannot substitute for a sun.
2. Run the level-specific failure case. Reverse all independent branches. Deliberately reset each reversible puzzle in a wrong state. Check for through-wall interactions, rope shortcuts, jumps onto locked geometry, inaccessible switches and props that can be pushed out of reach.
3. Fall early and late on each swing. Approach every water exit from both sides. Try the submerged detour on touch controls. Confirm air refills before the next decision and no camera collision conceals the exit.
4. Force quiet, usual and alternate populations. Walk past incidental groups without firing. Complete the required Venetian boss using its normal rules. Save after one kill and return. Time the full encounter and verify a second attack cannot chain into unavoidable damage.
5. Test Windows and Android, including low settings on the ZTE Blade A56 Pro and a higher preset on the Galaxy S24 FE when available. Capture CPU and GPU frame times near glass, steam, hair and water. For a 30 fps target use 33.3 ms as the frame budget. Repeat with effects off. Keep clues, silhouettes and trigger timing identical.
6. Run **python validate.py** alongside **campaign.json**. It enumerates rooms and committed flags, checks room coverage, finds a win with all flags, verifies a return to A from every abstract state and tests the three valid sector pairs in 10. It assumes traversable lanes, local action success and reversible routes. Test actual input, geometry, saves and timings separately.
