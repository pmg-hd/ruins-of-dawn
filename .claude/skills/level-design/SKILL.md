---
name: level-design
description: Rules for building or changing a level of Ruins of Dawn (layout, climbing, shortcuts, falls, bars, holds, pacing, fights, looks) and the checks it has to pass. Read it before touching anything in src/world/level.
---

# Level design

What the game wants to be: the exploration of the classic Tomb Raiders with the look of a modern anime adventure. The player looks at a place, understands it and finds the way. The level never says it.

## 1. No hand-holding

- Kaia climbs **any** edge within her reach, marked or not. Never build something that looks climbable and is not.
- Holds belong to the architecture: courses of stone, shelves on corbels, broken walls, roots, crates. No bright bars, arrows or paint. `Builder::ledge` already draws a worn course of the wall's own stone.
- What is slippery looks damp and mossy. A difference that matters is always visible.
- Tell with the place itself: light at the end, a gap in a wall, water that has stopped flowing, a mural. Objectives say *what*, never *where to climb*.
- Only the prologue teaches. It is forgiving: short jumps, low bars, wide floors.

## 2. Shortcuts are a matter of design

Free climbing opens ways nobody planned. That is fine as long as they do not skip a puzzle, a fight or a gate.

- Close a shortcut with **height, distance or a gate that makes sense**: a higher wall, a wider gap, a roof, a cliff. Never with an edge that "just cannot be grabbed", an invisible wall or a sudden death.
- Think of props as steps: a broken column on top of a wall is a ladder to the roof.
- Leave the small shortcuts in. They reward whoever looks around.
- Bare hillsides (`Level::slopes`) have no edges and cannot be held. Their foot has to be steeper than 50 degrees everywhere, without flat facets, and rise at least 5 m.
- `reach.rs` has the last word: with a gate shut, nobody gets beyond it.

## 3. Falls

- Nothing floats. Every floor stands on something that reaches the ground, and the ground is there to be seen.
- No precipices and no void under ordinary jumps. A missed jump costs a few metres and some seconds: she lands on a lower floor, in water or on sand, and there is a way back up from there.
- Deadly places are rare, announced (spikes, a deep shaft in a tomb) and close to a checkpoint.
- Solid ground up to the horizon. Whoever climbs over a wall must not fall through the world.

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

## 5. Structure of the journey

- Every land has its own biome, colours, music and kind of ruin, and is one continuous stretch of 3 or 4 levels, not a list of maps. Never the same biome twice in a row.
- Inside of a stretch the goal changes with the place. Around every 3 or 4 levels the main goal changes too.
- **Levels in between**: short ones that show how she gets from one land to the next (a road, a port, a town, a ship), with another rhythm and other people. They plant the next place with a map, a mural or a line of hers, so that she travels instead of appearing.
- A level is worth staying in: a hub with several goals in any order, something seen early and reached late, 2 or 3 secrets for the curious.
- Alternate: open air and closed rooms, climbing and thinking, silence and fights. Never the same kind of scene three times in a row.
- Fights have room to move and cover. Animals and people behave like what they are.
- The fanfare is for the great guardians and the end of a level only.

## 6. Looks

- One idea per place that can be told in a sentence, and one landmark visible from far away.
- Everything has a reason: water comes from somewhere, roofs rest on walls, plants grow where there is earth.
- Faces never share a plane (`PROUD` apart), otherwise they flicker.
- 30 stable frames per second on a weak phone: big shapes, few materials, decoration near the way.

## 7. Before it is done

All of them, for the level that changed and for its neighbours. `CHAPTER=court` picks the chapter where a tool looks at one only.

| Check | What it tells |
| --- | --- |
| `cargo test --release reach_stops -- --ignored` | nobody passes a shut gate or falls out of the world. **A new gate needs its line in `reach.rs`** |
| `REACH="chapter\|flags\|x,y,z\|box" cargo test --release reach_tool -- --ignored --nocapture` | the way she took to get into a box |
| `cargo test --release bot_ -- --include-ignored` | the level can be finished and every secret found |
| `CHAPTER=... cargo test --release gaps` | no holes, no sky behind walls, no faces in the same plane, the camera stays inside |
| `cargo test --release world::` | checkpoints, rings, vines, grass and animals make sense |
| `CHAPTER=... cargo test --release budget -- --ignored --nocapture` | what a frame costs |
| `VIEWS="name:eye>target;..." VIEWS_OUT=dir cargo test --release views -- --ignored` | pictures: look at them, from where the player stands |

A shortcut that `reach.rs` finds is closed as section 2 says, not by taking the check away.
