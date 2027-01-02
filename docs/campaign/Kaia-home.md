# Kaia's house · Casa de Kaia

The old watermill in Aethra is where every journey starts and ends. It opens when the prologue is cleared. Kaia arrives here after each expedition, whether she finished it or left it early, and chooses the next one at the map table. The house belongs to the selected save. **Continue** leads here between expeditions and to the last checkpoint during an expedition. Once the prologue is complete, **Return to Kaia’s house** in the pause menu also works on revisits to Aethra. The house has no pin, completion screen or time limit. The [atlas](README.md) still has twelve destinations.

## An afternoon by the stream

The map table sits between two open arches. Through one lies the pool. Through the other, the practice range and the orchard. Look for painted swallows by the west door and running water beneath the books. The garden path goes all the way around the house.

## The plan

The mill is the public half: the drying hall with the table in the middle, the gallery to its west and the library to its east, all on the ground. The miller's house is where she lives. It stands against the library on the north side, 11 m wide and 9 m deep, and has two storeys under one tiled roof.

- **Lobby.** A lean-to between the north-east corner of the hall and the house: coats, boots, umbrellas.
- **Parlour and kitchen.** One floor with two ends. Sofa, armchair, records and guitar face the fireplace in the west. Stove, sink, dresser and the laid table fill the east. The beam in the middle and the post by the stair divide them. Doors lead to the pool, to the garden and into the library.
- **Stair and landing.** One straight flight of 24 steps along the south wall, with a cupboard below it.
- **Bedroom.** Wardrobe, chest of drawers, dressing table, a seat in the east window and a balcony over the garden. The bed stands with its head to the bathroom wall, free on both long sides.
- **Bathroom.** Below the western gable, with the tub under the window towards the pool.

Dimensions live in `home/annexe.rs` as constants: storeys, the line of the stair, and every opening as a `Hole` in a `Wall` (`home/masonry.rs`). Whoever moves a door moves its casing, panelling, shutters and light with it. `home/furniture.rs` holds the pieces that rooms share. Each room has its own file and its own `Area::Room`, which is drawn only where it can be seen: `CHAMBERS` in `home.rs` says from where.

| Place | What to try |
|---|---|
| Table | One press opens the [map](World-map.md). Its card resumes an open expedition or departs for another, and its journal keeps the dated stamps and suns. Closing it leaves Kaia beside the table. |
| Parlour | Light the fire or smother it, switch the lamp by the sofa, play the record on the gramophone. |
| Kitchen and bathroom | Three taps run: over the kitchen sink, the tub and the basin. |
| Wardrobe | Upstairs in the bedroom: through the door in the north-east corner of the hall, and up the stair. Try on an outfit, drag Kaia to turn her and check it running or on guard. The choice applies to all expeditions and matters in their weather. A line from travellers hints at what to expect at the marked destination. |
| Gallery | Examine a stand, change shelves and turn a collected object in eighths of a turn. Empty cases can still hold suns. The Heart, the seed seal and the chart are represented by drawings and copies. |
| Library | Read four illustrated entries, switch languages and return to the same page. Feed the fish. A draft gives away what lies behind the books. |
| Cistern | Behind the library’s sliding bookcase a stair goes down under the lawn to a vaulted cistern far older than the mill. Two flights lead from the balcony to the quays, or jump into the water. One of the six objects waits on the boatbuilder’s bench. The bookcase is the only way in and out: the old garden gate of the shed is walled up. |
| Courtyard | Strike the bag with a combo or a flying kick. At the range, knock down five bullseyes before the first one springs back. A hit on the wood does not score. |
| Drying racks | Ring the bell to time a lap. A swallow leads the way: it flies the line to take a few metres ahead, further the faster Kaia runs, looks back over its shoulder and calls. It never waits to be reached. Whoever passes a landing on a wider line still counts as past it. So does whoever leaves some out, up to three at once and four in a lap: after that she goes back for the next one, and the swallow is ahead again at once. It waits over a landing only when Kaia falls behind, now sitting, now circling so that she can spot it, and comes back to fetch her when she is lost. Fourteen landings link a low slide, a mantle, a bar, the grapple, the wisteria, a beam, a climb up the dovecote, two more bars at the top, a long swing and three drops to the ground. Whoever falls lands on the grass and climbs back up by the vines. Free practice also works without the clock. |
| Painters' yard | Ring the bell beyond the racks. Eighteen dummies pop up in four waves, throw paint, duck and come back. Bales and crates give low cover, the painted screens give a corner to lean out of. Every splash adds three seconds to the time. |
| Loungers | Two under the big umbrella, one across the stream and a red one by the pool. Kaia lies down, plays with her feet, watches the clouds and thinks aloud about what she has seen and found so far. Move, jump or interact to get up. |
| Bed | Kaia lies down on her back. **Interact** turns her over and back again. On her back she draws on the ceiling, stretches, hugs her plush fox, swings a foot over her knee or winds her hair round a finger. On her front she kicks her heels, reads the book she never finishes or dozes with her cheek on her arms. **Crouch** sends her to sleep: it gets dark, she wakes by herself with full health, and outside the sun has moved on. Move or jump to get up. |
| Pool | Dive from the board, tap the beach ball, swim under the flower beds or climb out at either end. Kaia has unlimited air here and can practise falls without injury. |
| Stream | Cross by either bridge or the stepping stones. Swim from the cascade under the arches to the sluice. Explore both banks and the picnic blanket. |
| Windowsill | Inspect the six stands beside the pool entrance. A missing object offers one clue. An object found outdoors appears here immediately. |

Use **Interact** (E, gamepad X or the context button) for the table, wardrobe, lamps, taps, fire, records, exhibits, book, fish, secret panel, bells, loungers, bed and ball. Move left or right on a selected row, or tap either side of its value. Use the regular [movement and combat controls](../../README.md#controls) to train. Pause to see the current save's records, open the map from anywhere in the grounds or return to the bell during a lap. At other times the return command takes Kaia to the map table. Quit to title to end the visit.

## Saves

Each slot keeps its own six objects, bookmark, best flight behind the swallow and best paint fight in simulation ticks, best simultaneous target count and total contacts with the bag. The house reads earned pieces and sun IDs from the same expedition records as the atlas. A legacy count fills only the missing sockets. A suspended visit reopened within an hour starts at the dry table. Current activity, ball, clock and moving doors start afresh. The first visit explains the table and the wardrobe, and each new piece in the gallery is announced once. A full sleep in her bed is kept with the slot: the next expedition starts with one more medkit, up to the usual five. Sleeping again before it leaves adds nothing. No visit spends supplies, changes campaign time, awards suns or replaces a checkpoint.

## Reproducing a visit

- `cargo run --release -- --playtest home` opens an isolated visit. To see the pieces from a specific save, select it on the title screen and choose **Continue**. If Kaia is away, pause and return home.
- `python tools/check_level.py home --play` follows the [controller itinerary](routes/home.txt) with an empty gallery and a completed collection. It writes camera positions and stills under `target/home`.
- `python tools/check_level.py home --full` adds a mixed profile, every display, a pool game, the stepping-stone return, a paint fight, a rest on a lounger, a nap in her bed, camera strips, geometry checks, record isolation, language changes, touch menus and a frame cost report.

The itinerary uses normal input to take each turn. The record tests also suspend a swimmer and compare the saved trip, inventory, captain outcome, timers and sun IDs across visits and slot switches.
