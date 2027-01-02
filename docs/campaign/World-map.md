# World map and return trips

**Binding campaign rule** · New Game enters the existing prologue directly. Hide the map and block all shortcuts to it until the prologue's canonical ending has been committed. Finishing it opens [Kaia's house](Kaia-home.md), where the map lies on the table. Every finished expedition ends there. From then on all twelve destinations, including the Buried Court and the prologue, are selectable in any order. No relic thresholds, adjacent-route requirements, difficulty locks or sun quotas. Never auto-launch the next numbered chapter.

The numbers are internal reference keys. 00 is a proposed alias for the existing prologue. 01 is a separate jungle expedition. Bind 02 to the current Venetian slot once its new layout passes migration tests. Preserve any other shipped destinations by stable ID and give them the same post-prologue access. Do not create duplicates or silently drop existing maps. Treat the waterfall title, map regions and pins as creative proposals. Existing narrative, pickup counts and saved inventory remain authoritative.

**One step to the map** · Whatever means "where to?" opens the illustrated map itself, with the last region in focus. No list, card or menu comes before it. Its card holds what there is to know and do about a place: resume, travel, start over, relic, suns, best time and the date of the stamp.

**Selector boundary** · This is a destination picker only. Returning here ends or suspends a run at a safe point. Never use a map button to open a local plan or display Kaia inside a sector. Keep all existing destinations, including La Corte Enterrada, in addition to new designs. Match by canonical slot. Marenza retains three suns, the third page, its boss, the trabuco grant and the Aurora. Local map assets stay in the design package.

## Destination names

The atlas lists recommended display strings in English, neutral Latin American Spanish and Argentine Spanish. Reuse a title across dialects wherever it reads naturally. Localize the instructions and Kaia’s voice independently.

| ID | English | Español (neutro) | Español (Argentina) |
|---|---|---|---|
| 00 | The Heart of Dawn | El Corazón del Alba | El Corazón del Alba |
| 01 | The Hanging Rain | La lluvia suspendida | La lluvia suspendida |
| 02 | Bells Below the Quay | Campanas bajo el muelle | Campanas bajo el muelle |
| 03 | The Weight of Noon | El peso del mediodía | El peso del mediodía |
| 04 | The Thawing Choir | El coro del deshielo | El coro del deshielo |
| 05 | Houses of Air | Casas de aire | Casas de aire |
| 06 | The Last Ore Train | El último tren de la mina | El último tren de la mina |
| 07 | The Castle That Turns | El castillo giratorio | El castillo giratorio |
| 08 | Black Glass Island | La isla de cristal negro | La isla de cristal negro |
| 09 | The Sky in Pieces | El cielo en fragmentos | El cielo en pedazos |
| 10 | The City Under Roots | La ciudad bajo las raíces | La ciudad bajo las raíces |

### Regions on the map

| ID | English | Español (neutro) | Español (Argentina) |
|---|---|---|---|
| 00 | Mist Valley | Valle de la Niebla | Valle de la Niebla |
| 01 | Canopy Gardens | Jardines de las Alturas | Jardines de las Alturas |
| 02 | Marenza | Marenza | Marenza |
| 03 | Dune Necropolis | Necrópolis de las Dunas | Necrópolis de las Dunas |
| 04 | White Pass | Paso Blanco | Paso Blanco |
| 05 | Sunken Harbor | Puerto Sumergido | Puerto Sumergido |
| 06 | Copper Gorge | Desfiladero del Cobre | Quebrada del Cobre |
| 07 | Falcon Cliffs | Acantilados del Halcón | Acantilados del Halcón |
| 08 | Ash Coast | Costa de Ceniza | Costa de Ceniza |
| 09 | Starwatch Peak | Pico del Observatorio | Cerro del Observatorio |
| 10 | Hollow Basin | Cuenca Hueca | Cuenca Hueca |

## From the first launch to the return flight

| State | Event | Result |
|---|---|---|
| Title | Continue | Follow the selected save. Only offer access to its house through the save, with no separate house shortcut. |
| New slot | Start | Load the prologue directly, no departure screen. |
| Prologue unfinished | Continue | Restore its checkpoint. Pause can save and quit to title. No destination picker. |
| First prologue clear | Original ending succeeds | Save completion, rewards and map unlock atomically. Show the results, then arrive at Kaia's house. Focus the prologue pin. |
| On map | Select a pin or list item | Open its expedition card. Moving focus costs nothing. Confirm the primary action to load. |
| At home | Use the map table, press M, or choose Expedition map while paused | Open the map at once. |
| In an expedition | Press M, or choose Expedition map while paused (M, View or a tap) | Open the map over the expedition, which stands still behind it. Its own card resumes. Looking changes nothing. |
| In an expedition, on map | Travel elsewhere | Confirm, with Back as the first answer. Persist the latest safe checkpoint and all earned items as for a return home, then depart. |
| On map | Close | Return to where it was opened: the table, the pause menu or the expedition. |
| Between expeditions | Quit and continue | Return to the house. The map keeps its last focused pin, zoom and filters. |
| In an expedition | Continue from title | Resume that expedition directly. No repeated flight or progress reset. |
| In an expedition | Return home | Confirm, persist the latest safe checkpoint and all earned items, then arrive at the house. A canceled prompt changes nothing. |
| At a normal exit | Finish | Save clear and best eligible time. Stamp the journal and show the results. Go home or repeat the expedition. The map focuses that region. |
| Already cleared | Revisit | Enter from the start or resume an unfinished revisit. Retain all earned items. Return home at any time. |
| Begun or cleared | Start the level over | Offered on the card, on the results and in the pause menu. Ask first on the map and in the pause menu, with Back as the first answer. Forget mechanisms, enemies, the boss, waystones and supplies of this place only, so that it plays like the first time. Keep its suns, inventory, stamp and best time. Nothing changes until she confirms. |
| All destinations cleared | Continue | Keep the map open permanently for remaining secrets and free exploration. |

### Player-facing screen

See the [painted archipelago and its coordinates](Atlas-art.md) for the in-game artwork.

Lay out a worn paper world atlas over a travel desk, with thin coastlines, hand-drawn regional silhouettes, a compass rose, ink stamps and a red dashed flight trail. Use a landscape viewport with a collapsible destination list on the left, the interactive map at center and a journal card on the right. On compact screens use the full map with a bottom sheet, expanding only on selection. Preserve the game's art direction. Use Kaia’s existing portrait and a shot of each actual environment. No puzzle solution, collectible coordinates or unvisited secret names in the card art.

Place fictional regions according to biome and existing art direction. Anchor the Venetian pin in the lagoon. Give close pins separate hit areas using clustering and zoom. Provide a list with the same content and actions for every pin. Hide internal numbers and avoid drawing a prescribed sequence. Distinguish blank pin, folded corner for in progress, passport stamp for cleared, and a small sun for all rare pickups. Show text equivalents. The prologue gets the same pin after its first clear.

**Card order** · Localized title, region, one-sentence teaser, illustration, relic status, independent sun count, explored percentage, best full-clear time, primary action. Use a silhouette for a hidden relic. Derive exploration from unique authored discovery volumes divided by the total in that destination. Count once per stable volume ID, round down, hide the field if no data exists. Missing suns must never erase a clear stamp. Show a dash for missing times. A full timed attempt starts at entry and ends on confirmed completion, excluding menus and loading. Reject partial collection trips as records. Keep the existing timing policy if already established.

**Input** · Mouse click or tap opens the card. Wheel or pinch zooms around focus. Drag pans without triggering travel on release. Arrow keys or D-pad navigate nearby pins with deterministic list fallback. Confirm opens the card, confirm again departs. Beside the map the card is always open, so a click on its button departs without opening it first. Cancel closes the card first. The key or button of the map closes all of it. Support remapping and visible focus. Keep touch targets at least 48 logical units wide, clear of safe-area insets. Validate the longest Spanish labels at the smallest supported resolution.

### Flight while loading

1. On confirmation, snapshot the departing slot and start target loading immediately. Every flight leaves from the house in Aethra, also when she departs straight from another expedition. A revisit to Aethra gets a brief passport stamp and fade in place. Never fly an artificial loop.
2. Over roughly 0.3 seconds zoom out to frame the route. Animate a small propeller plane tangent to a curved path for about 1.8 seconds. Reveal red dashes only behind it. Follow gently, wrap the map across the shortest longitude and keep localized names upright.
3. Near the destination, bank once and straighten. If loading takes longer, hold over the destination with the propeller turning and a localized status. Show real progress only if measured. Never restart the whole flight. On fast loads allow immediate skip. Respect reduced motion with a static itinerary and fade.
4. Enter only after the destination, collision, checkpoint, camera and player inventory are ready. Stamp arrival and fade in over 0.25 seconds. Skipping suppresses animation only. Consume the input so Kaia cannot jump or fire on arrival. Do not advance timers, AI, oxygen or physics during travel.
5. On failure or Android process loss, restore the committed map state with the previous origin and intact progress. Offer Retry and Back. Commit the new origin only on successful handoff. Ignore duplicate confirms and stale loading callbacks. Stream through a light map scene so two full levels need never coexist in memory.

### Revisit and save contract

Use a separate profile per save slot. Persist the completed prologue flag, current scene, last visited ID, focused ID, canonical inventory and a table keyed by destination ID. Each entry has first-clear status, stable pickup and discovery sets, relic ownership, best time and a resumable local run. Keep temporary puzzle positions and temporary enemies in that run. Derive map access from the prologue flag. Never derive it from the current locale, array index or selected destination.

Commit a rare pickup immediately with an idempotent ID. Merge collection sets on checkpoint restore. A fall, early departure, suspend or replay cannot erase or duplicate a pickup. A revisit retains cleared status, shortcuts and persistent boss outcomes. If a collectible is behind a transient set piece, provide a reversible service path or locally replayable mechanism. Verify every remaining sun can still be collected after completion. Returning after finding the last missing sun must work without replaying the ending.

The prologue must retain its real collectible roster and existing final object. Re-entry skips forced onboarding and one-time grants. Never invent a count for it. Each new expedition proposes two suns unless its canonical manifest differs. Count unique IDs from content, never a hardcoded global total. Final relics, boss weapons and suns remain separate. Any expedition can be the first after the prologue, even the underground city. Test every main route with only the prologue kit. Make core movement, including sprint and slide if required, available before opening the map. Keep the trabuco exclusive to the original Venetian boss reward. No unrelated destination may require it. Restore the Venetian boss and reward state from the save without farming duplicate weapons.

For older profiles honor the original prologue completion flag or an unambiguous later progression milestone. Map shipped IDs explicitly before replacing geometry. Preserve previously unlocked access, current checkpoint where viable, all existing pickups and Argentine Spanish settings. Keep a reversible backup during migration. If legacy data is ambiguous, retain the save for recovery and log the unresolved mapping. Never silently start a fresh slot.

### Journal and relic room

Open the journal from the selector. Place a dated stamp on each completed destination and allow a close-up of its actual artifact in the relic room. Empty plinths do not reveal undiscovered locations. Display one artifact per canonical ID. Keep these views optional and independent of travel. When a destination's last sun is found, its journal page gains a small sun seal. Use a personal note only if approved maternal lore exists. Do not invent memories or make them necessary for progression.

## Localization requirement

Ship **English**, **Español (neutro)** and **Español (Argentina)** as three visible, persistent choices in both the title and pause settings. Add neutral Latin American Spanish across the entire game, including existing chapters, dialogue, subtitles, controls, HUD, pause menus, settings, prompts, errors, achievements, item names, journal, end screens and platform-specific text. Preserve existing English and Argentine content. This is a text requirement. New voice recording is outside this brief.

Use en, es-419 and es-AR as logical keys, adapting to actual engine identifiers. Preserve manual choices. For new profiles auto-select es-AR for Argentine Spanish, es-419 for other Spanish device locales and English otherwise. Preserve a legacy generic Spanish preference as es-AR when it represented the existing Argentine translation. Runtime fallback is selected Spanish variant → neutral Spanish → English, or English alone for English. Report missing strings in development. Fallback never counts as translation coverage.

Neutral Spanish uses tú, broadly understood vocabulary and no voseo. Argentine Spanish uses natural voseo without forced slang. Keep **solcitos de mamá** in both. Prefer an existing canonical English name over the proposed translation. Store strings by key, preserve placeholders, controller glyphs, plural rules, accents and inverted punctuation. Switch languages without restarting a run, losing a checkpoint or changing a destination ID. Refresh the visible card, HUD and dialogue on the next safe UI update. Check line wraps in all three languages. Keep all chapter titles, regional names and teasers out of save files.

The three JSON files under locales/ are starter catalogs covering these destinations and sample interface text. Inventory all existing English and Argentine keys from the project, resolve aliases, translate the remaining keys and require full parity across all three shipping catalogs. The supplied files cannot replace the game's full dictionaries.

## Release checks

- Test a fresh save, interrupted prologue, first clear, immediate revisit, incomplete run switch, second profile and postgame. Finish 10 first and 02 last. Verify no hidden map locks.
- Pick up the final missing prologue sun on a revisit and quit immediately. Reload, revisit again and verify one credited ID, a filled sun seal and no forced introduction.
- Test each destination with no weapon beyond the opening kit. On a Venetian revisit verify that the boss's trabuco and relic cannot be duplicated. Keep preexisting unlocks on migrated saves.
- Simulate instant load, slow load, skip, reduced motion, double confirm, failure, retry, Android suspension and a same-pin revisit. Confirm the old origin survives failure and control resumes only on safe ground.
- Switch languages on the title screen, map, pause menu and during a resumed trip. Check all titles, accents, pluralization and dynamic inputs on desktop and Android. Verify long text never hides the travel action.
