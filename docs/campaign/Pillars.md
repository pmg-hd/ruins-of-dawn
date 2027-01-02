# Pillars of a level

**What every expedition owes the player.** The [level-design skill](../../.claude/skills/level-design/SKILL.md) has the rules for building, the [acceptance contract](Acceptance.md) has the thresholds. This page says what a level has to contain, what each chapter takes from it and what is still to be built. Where an older sheet disagrees with this page, this page wins.

Chapter 09 is the first one rebuilt to it. Use it as the worked example. The others follow one at a time, and each is played by a person before the next one starts.

## The thirteen pillars

### 1. Different kinds of play, not a string of puzzles

A level is a sequence of *scenes*: climbing, exploring, thinking, sneaking, fighting, swimming, being chased, looking at a view. Write the sequence down before building and give each scene one kind.

- Never the same kind twice in a row, and never more than two puzzles among five neighbouring scenes.
- At least one **parkour stretch** of 60 to 90 seconds without a switch: bars, ledges, vines, rope and jumps chained so that momentum pays, with one fall that costs time and not the run.
- At least one **big fight** of three waves or eight enemies in a place made for it: room to flank, height to shoot from, something to swing on, an edge to knock somebody over.
- At least one **quiet stretch** with a view, water or animals and no threat.
- A control panel with handles in a row is the last resort. At most one per level. Spread the parts over the place so that solving it is moving through it.

### 2. A boss at the end

The prologue promises it with its guardian. Every level keeps the promise.

- It belongs to the place and was announced: a shadow, a roar, a claw mark, an empty nest.
- It has three phases, each of which asks for another skill of hers. At least one weak moment is opened with the rope, the lamp or the arena itself, never only with bullets.
- **The reward comes after the boss.** The bird, the cat or the giant holds it, or holds shut what leads to it: nobody sees the relic within reach before the fight, and nobody leaves without it. Let its end *show* the way to it. `Builder::coffer` is the chest for the last step.
- Every attack shows for at least half a second before it lands and has an answer. A checkpoint stands at the door and the fight starts again in seconds.
- Its end changes the place: the weather breaks, the way out opens, the sun comes up. Animals are set free, not slaughtered.

### 3. Alive and worth looking at

- Ground is never one texture. Worn paths, earth, moss and wet edges follow use and water.
- Plants follow the rules below. Animals react to her. Cloth, water, leaves and light move.
- One view per level that makes the player stop. Put it where the path turns, not behind her back.

### 4. Weather of its own

The sky is part of the brief. `weather::climate` holds the forecast of a chapter and `weather` in its module what a place wants instead. Fronts come and go over minutes: cloud first, then the wind, then drops, then the wet ground that dries slowly. No weather switches on. See the table below.

### 5. Water to explore

Where a level has water there is a reason to go under it: a second way, a room that only a diver finds, something shining at the bottom. Most little suns belong to this kind of place. Bed, sides and exits are built, there is air every 15 seconds at most, and the way out is seen from the turning point.

### 6. Not everything is "use"

A third of the mechanisms and half of the secrets answer to something else. `Level::marks` has three kinds:

| `How` | What it takes | How it reads |
|---|---|---|
| `Shot` | a hit from any firearm | a hanging thing held by a cord, a bell, a loose counterweight |
| `Hook` | the hook of her rope from where she stands | a ring, a handle or a beak out of reach |
| `Lamp` | her light for a second | gold leaf, glass or crystals that glint before they are lit |

No text tells the answer, near or far. What can be hit or pulled stirs with a tick and a glint when she is close, and gold leaf catches any light that brushes past it. A mark is seen from the place where it is answered, and it is never lost for lack of ammunition.

### 7. Parkour like the classics

Long lines over the architecture as in the first Tomb Raiders, Legend and Underworld. See the goal first, lose it, find it again from above. Mix the moves: bar, ledge, corner, vine, rope, jump backwards. At least one climb of 15 m or more per level. Sprint has to matter somewhere.

### 8. The wind is a character

`weather::breeze` is one wind for everything: hair, clothes, grass, leaves, rain, smoke, birds. It veers over minutes, its gusts travel over the land and walls give shelter from it. Do not animate any of these on their own.

- Wind that *pushes* her is a mechanic (`gale`) and only in places that announce it: streamers, dust, a howl before the gust. She is safe behind stone.
- A change of wind may tell something: a draught shows the way out of a cave.

### 9. Places for the lamp

One stretch per level where her lamp is the tool and not a convenience: dark enough that she wants it, with something only light can find. Never pitch black: shapes stay readable on a phone in daylight. Not longer than three minutes, and the way out is brighter than the way in.

### 10. Solid ground first

**Floating platforms belong to The Sky in Pieces and to no other level.** Everywhere else she walks on land. Height comes from what the place is: a cliff, a tower, a tree, a dam. Depth comes from cellars, caves, wells and drowned streets. Being thousands of metres up is the idea of one chapter, not of the game.

### 11. A way in

She *arrives*. Each level starts with a threshold that belongs to it: a tunnel, a jetty, a gate, a crack in a wall. Behind her is the way she came from, closed or plainly leading home. In front of her, within half a minute, the place opens up and shows its landmark. The start is never in the middle of a court, and nothing of the level is solved before the threshold is crossed.

### 12. Long because it is full

**A first visit takes 20 to 25 minutes at least. Two or three chapters may take 45 to 60.** Get there with scenes, secrets and a boss. Never with longer corridors, more hit points, repeated trips or waiting. The controller replay knows all answers, aims perfectly and never looks around: a level in which it needs less than 11 minutes is too short.

### 13. Nobody tells the player what to do

Finding out is the game. A line that gives it away is the yellow paint of other games.

**The rule.** A text may come up by itself only if it teaches *a button and what it does*, once, when she can use it for the first time. That is mostly the prologue, and elsewhere the first guard, the first cover, the first dive.

| Stays | Goes |
|---|---|
| the controls, once | what to do with a place: light this, shoot that, out of reach but not out of range |
| what the player asks for with the interact button: inscriptions, notes, signs | what to do with an enemy: the lens opens, he hides in the dark, get behind a pillar |
| lines of the story that solve nothing | lines she says that name the next step |
| an objective that names the goal | an objective that names the method |

- Where a mechanic cannot be read without its text, **the world says it**: an animation, a sound, a light, a glint in the lamp, a mark that rattles near her, an enemy that flinches. The Simurgh cries and turns its head away from her lamp long before the lamp matters. Delaying or rewording a popup does not count.
- The one exception: after a while, a light tip that loose plates of a giant can be torn off.
- `nothing_tells_her_what_to_do_unless_she_asks` in `src/ui/dialogue.rs` holds the list of texts that may come up by themselves. A new one needs a good reason and a line there.

## Plants

- No clump is used as decoration on a bare floor. A plant grows out of earth, a crack, a pot or water, and the ground around it shows it.
- A meadow is a *meadow*: wide, of mixed heights, with flowers in drifts and a worn path through it. Two square metres of grass on a pavement are worse than none.
- Every chapter picks its own species. Trees have trunks that fork, roots that grip and crowns of leaves that light shines through. `terrain::flora` has the shared builders: trees, bushes, ferns, irises, herbs, climbers and curtains. Vary seed, size, lean and tint, and never show the same silhouette twice in one view.
- Edges are where plants win: curtains over rims, climbers on the shaded side, ferns at the foot of walls.
- All of it moves in the wind, gets wet in the rain and keeps clear of handles, ledges and landings.

## Enemies

Twelve expeditions share four or five kinds. Variety comes after the rest of this page, but a rebuilt level adds at least **one local enemy or a local habit** of a known one. Do not put the same pair of guards in two neighbouring scenes.

## Two families of pictures

There is one renderer and one `Frame`, with two families of presets in `src/render/tiers`.

| Family | Presets | What it may do |
|---|---|---|
| `handheld` | Very low, Low | The `SIMPLE` shaders, one sample, short grass, few lamps and drops. The reference is a ZTE Blade class phone at a **stable 30 fps**. |
| `desktop` | Medium, High, Ultra | Four samples, light shafts, contact shadows. Ultra adds the `RICH` shaders and is made for a dedicated card. |

Two separate engines were considered. Culling, skinning, rooms and water are the same work in both, so a second copy would double every fix and drift away. What is different lives apart, and a test keeps the families apart. An effect for the desktop goes behind `RICH`. A saving for phones goes into `handheld`. A new level may not cost a phone more than the level it replaces.

## Each chapter

So far the engine knows a clear sky and passing showers that can grow into a storm. Steady rain, snow and ash are added with the first chapter that needs them.

The ground and the weather are decided. Bosses and proposals are the starting point for its turn and may change when it is built.

| | Ground | Weather | Way in | Boss (proposed unless built) |
|---|---|---|---|---|
| Court | Sand over a buried palace, one district below it | Clear and hot, dust in the gusts | Down the throat of the dig | A sand serpent that swims under the floor of the last court |
| 01 Hanging Rain | Forest floor, roots and one great fig | **Steady rain**, loud on the leaves, lighter under the crown | Out of a fern gully behind a fall | A giant mantis in the crown, seen moving from the first clearing |
| 02 Marenza | Quays, streets, cellars | **Overcast with drizzle** that comes and goes, fog on the canal | Off a boat at the jetty | The captain, rebuilt in three phases over his ship |
| 03 Necropolis | Dunes, tombs, a cistern | **Clear**, low sun, one sandstorm | Through a cleft in the ridge | Twin jackals that only one light at a time can hold |
| 04 Thawing Choir | Alpine village, ice caves | **Snow**, a blizzard on the ridge, sun at the end | By sledge road through the red gate | An ice ram that charges and has to be led into the bells |
| 05 Houses of Air | Limestone islands, drowned streets | **Clear morning and sea wind**, a squall when the tide turns | In under the hull of a wreck | A great crab that fights on both sides of the waterline |
| 06 Last Ore Train | Canyon floor and galleries | **Cloudy and dry**, dust devils; dripping water below | Out of the last station tunnel | The armadillo engine, fought on the moving train |
| 07 Turning Castle | **A real castle** on its headland | **Heavy cloud and gales**, thunder after dark | Over the causeway and under the gatehouse | A knight in antlers in the great hall |
| 08 Black Glass | Volcanic island, lava tubes | **Ash haze**, warm showers that turn to steam | Up from a beached boat | A salamander that has to be cooled before it can be hurt |
| 09 Sky in Pieces | Courts on a mountain ridge, one peak, a valley below | **Fair with passing drizzle**, a gale on the peak, a storm for the boss | Pilgrims' tunnel and a walled garden | **Built:** the Simurgh, blinded by the storm and bound |
| 10 Under Roots | Sinkhole city, all underground but the last climb | **Still and humid**, rain through the opening, a clear sky at the end | Down the broken stair from the forest | A jaguar idol woken by the flood |

### What each one needs

**Court.** Its rebuild already has the cistern, the service duct and the two crossings, see [its guide](routes/court.md). What is left is the boss, work for her lamp in the duct and the archive, and a design sheet like the others.

**01.** One long climb through the fig with vines and rope while the water rises under her. More animals. Two spots of its route fail the reach tests today and have to be fixed in the same turn.

**02.** A chase over the roofs. Cellars that flood with the tide.

**03.** Shadows that move as the only safe ground, and a chase before the barque leaves.

**04.** A slide down the ice. Gusts that force her to run from shelter to shelter.

**05.** A line over the roofs with the rope. The tide decides which streets are walked and which are swum.

**06.** Order the wagons by climbing and pushing them at full size. A ride with obstacles and enemies.

**07.** Rebuild it as a castle somebody could have lived in, and take every floating part out: curtain walls with walks, gatehouse, two baileys, chapel, great hall, kitchen, keep, cellars and cistern, all on the rock. Climb the outside of the keep in the wind. The turning part stays, as a tower on its ring of rollers that the eye can follow down to the ground.

**08.** Shorter transfers and castings. Cross the plates before they cool down, and run.

**09.** Done, see [its sheet](levels/09.md). Left for a second pass: the ring of the iris tower walked from the inside.

**10.** All three districts count, or the last well becomes an escape upwards while it fills.

## Before handing a level over

- The scenes are listed in its sheet with their kind, and no two neighbours share one.
- It has a threshold, a parkour stretch, a big fight, a place for the lamp, a mark for each `How` that fits, something under water if there is water, and a boss.
- The replay finishes without suns, with all of them, and after every scripted miss. The direct run takes 11 minutes or more.
- Every checkpoint was measured on the lowest preset against the level before the change.
- Screenshots were looked at from where the player stands: the way in, each scene, the boss, the way out.
- Somebody played it.
