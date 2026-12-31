# Ruins of Dawn · Kaia's atlas

**Scope** · Four chapters are playable, including the bell route in Marenza and the Dune Necropolis. The eight grey expeditions and [Kaia's house](Kaia-home.md) are design work for a later phase. The atlas opens when Kaia completes the memory of Aethra. From there she can retrace a journey or open any available page.

This specification adapts the expedition design book v1.2 to [the existing game](../ARCHITECTURE.md). The [world map](World-map.md) covers access, travel, localization and saves. The [field guide](Field-guide.md) covers construction, movement, encounters and playtesting. The linked level sheets contain solutions and secret routes. Keep those and the diagrams out of player-facing screens.

## Reading the story out of order

The chapter cards locate an event in Kaia's life. The player chooses the order in which to explore the pages. The flight across the desk represents turning to another part of her atlas. Kaia still travels by ship and caravan in the story. Replaying a memory leaves the present intact.

| Saved chapter | What happened | What remains |
|---|---|---|
| `prologue` · 00 · The Heart of Dawn | One year ago the lamps in Aethra were going out. Inside the temple, Kaia reads that the Heart sustains the land's light and water. Her mother's compass stopped here. Kaia believes her mother turned back for her. | Defeating the Colossus lets Kaia reach the Heart. Taking it restores the light and completes the memory. The remaining pages open for travel. Five little suns. |
| `court` · The Buried Court | A year of travel brings Kaia to the oasis drawn on the second page. The city lies under sand. Three sun mechanisms open the gate. Restoring the sluices brings water to the tree. | Kaia plants the seed of light. The tree wakes. The seed bears a ship's seal and the name of a port. Record a drawing of the seal and leave the seed planted. Five little suns. |
| `harbour` · 02 · Bells Below the Quay | Weeks later in Marenza, the seal identifies the *Aurora*. Pirates led by the Tide Captain also want the third page. Kaia can glimpse the northern ice from the bell tower. | The captain's defeat yields the blunderbuss. The third page, in her mother's hand on the chart table, sends the *Aurora* north. Three little suns. |
| `necropolis` · 03 · The Weight of Noon | The restored needle casts a shadow across four grooves. Follow that count from the balance hall through a flooded gallery to a buried barge. | Rest the obsidian oar at the bow and confirm departure at the sail. Two little suns. |

**Continuity checks**

- Preserve the existing first-person voice and the time cards when visiting Marenza before the Court. The seed is a clue from an earlier event in the story. No inventory check, simulated clear or retrospective award is needed. The ice on the horizon can echo the White Pass without making either page a prerequisite.
- Kaia recognizes her mother's handwriting, song, map, compass and marks in stone. Preserve the distinction between what she sees and what she infers. Leave her mother's fate, name, intentions beyond the existing lines and presence at other ruins open. Do not author letters or flashbacks to fill those gaps.
- The canonical line `say.secret` calls the rare pickups **Mum's little suns** in English and **solcitos de mamá** in both Spanish dialects. Keep their sound, effect and permanent credit. Aethra's seals and the Court's three sun mechanisms belong to their puzzles. They never consume a collectible. Gems, weapon loads, the blunderbuss and local relics have separate accounting.
- Use [the chapter definitions](../../src/chapter.rs), [world rules](../../src/world/level/mod.rs) and the dialogue and endings in [English](../../assets/i18n/en.json), [neutral Spanish](../../assets/i18n/es-419.json) and [Argentine Spanish](../../assets/i18n/es.json) to check these beats. Preserve all three shipped save keys across locale and content changes.

## Ten design briefs

Numbers identify design sheets only. **00** refers to the existing prologue. **01** is a separate jungle. **02** revises the existing port in place. **03** is a necropolis distinct from the Court. There are twelve atlas destinations in total, including the Court. The house sits outside this count.

| Sheet | What changes in the space | Local object and its first clue | Minutes |
|---|---|---|---:|
| [01 · The Hanging Rain](levels/01.md) | Two feeders bring a folded stair up through a canopy garden. | The bronze seed repeats a split leaf on the cups. Keep it distinct from the seed planted in the Court. | 30 |
| [02 · Bells Below the Quay](levels/02.md) | Follow bell ropes above and below the existing canals of Marenza. | The tide bell repeats the procession mural. The third page aboard the *Aurora* remains the required find. | 36 |
| [03 · The Weight of Noon](levels/03.md) | Move a monument's shadow across the burial ground to balance a gate. | Four studs identify the obsidian oar in the boat relief. | 33 |
| [04 · The Thawing Choir](levels/04.md) | Route steam through a cloister and use shelter between gusts. | The chime's two channels echo the choir pipes. | 30 |
| [05 · Houses of Air](levels/05.md) | Trap air under the roofs of a drowned port. | A whale mosaic identifies the keeper's mother-of-pearl compass. Kaia keeps wearing her own. | 34 |
| [06 · The Last Ore Train](levels/06.md) | Restore a route on foot and ride it through the mine. | The assay stamp left impressions on the test tubs. | 33 |
| [07 · The Castle That Turns](levels/07.md) | Read the same gallery from opposite sides as it turns. | The ivory rook carries all three gate crests. | 34 |
| [08 · Black Glass Island](levels/08.md) | Cast and cool a crossing above a crater. | Ridges on the plates left a scar on the glass lens. | 34 |
| [09 · The Sky in Pieces](levels/09.md) | Change the light and the viewpoint to recover a constellation. | The astrolabe recreates the projected bird. | 34 |
| [10 · The City Under Roots](levels/10.md) | Restart any two of three districts. The third remains open for exploration. | The city seal marks all three services. Any player may choose this page first after Aethra. | 35 |

The **333 minutes** budget covers these ten proposed main routes only. It excludes Aethra, the Court, flights, secrets, room G in 04 and the third district in 10. Count Marenza once. Allow roughly 4–9 additional minutes for the two optional detours in a new expedition. Measure Marenza's three detours separately. Record actual first clears in the [playtest sheet](Playtest.csv).

## From a sheet to a playable level

1. Start each future prototype with an observable change to a familiar landmark. Run the route with only the equipment available after Aethra. The [graph](campaign.json) records room centres, time budgets, legal links, required flags, encounter choices, pickup routes by room and failure tests. The illustrated sheets describe the actions. Neither file spawns content.
2. Check both feeder orders in 01, air and safe returns in 05, all six ordered district pairs in 10 and a walkable fallback for the mine cart in 06. Measure proposed water and movement mechanics against the actual controller before relying on them.
3. For each release, verify an uninterrupted clear, returns from each safe checkpoint and all secrets after completion. Include old saves, out-of-order trips and all three languages. Only expose a playable action once the chapter loader, collision, camera, persistence and control tests pass. Use the [Marenza migration](levels/02.md#save-migration) and [controller routes](routes/README.md) as a worked example.
