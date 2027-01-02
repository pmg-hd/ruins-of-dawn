# Pillars of a level

**What every expedition owes the player.** The [level-design skill](../../.claude/skills/level-design/SKILL.md) has the rules for building, the [acceptance contract](Acceptance.md) has the thresholds. This page says what a level has to contain, what each chapter takes from it and what is still to be built. Where an older sheet disagrees with this page, this page wins.

Chapter 09 is the first one rebuilt to it. Use it as the worked example for scenes, weather and boss. Its relic now comes after the Simurgh, as pillar 2 asks. The others follow one at a time, and each is played by a person before the next one starts.

## What a real first visit showed

On 2 January 2027 Pablo finished The Hanging Rain in **12:08**, without having played it or knowing what to do: one fall, one of the two suns, 6 guardians, 61 shots. The ideas and riddles are good and worth keeping. What went wrong is the list this page is measured against:

1. The puzzles stand next to each other.
2. Many are too easy or come with a clue that gives the answer away.
3. One enemy now and then, gone in seconds.
4. Creatures that appear out of nowhere.
5. Floating islands again, in a level that has nothing to do with the sky.
6. Kaia walks from one spot to the next and uses the hook now and then. Most of what she can do is never needed.
7. Half the length it should have.

Before handing over any level, go through these seven and say for each what in the level answers it.

## The thirteen pillars

### 1. Different kinds of play, not a string of puzzles

A level is a sequence of *scenes*: climbing, exploring, thinking, sneaking, fighting, swimming, being chased, looking at a view. Write the sequence down before building and give each scene one kind.

- Never the same kind twice in a row. **Between two puzzles stand at least two scenes of another kind**, one of them physical: a climb, a parkour line, a fight, a dive, a chase. Walking to the next handle is not a scene.
- Count a puzzle by what it asks, not by its flag: a panel, a block on rails and a valve with an order are three puzzles. Four or five in a level are enough. When an old level has more, keep the best ones, turn the others into something she does with her body, and move the rest apart.
- At least one **parkour stretch** of 60 to 90 seconds without a switch: bars, ledges, vines, rope and jumps chained so that momentum pays, with one fall that costs time and not the run.
- At least one **big fight** of three waves or eight enemies in a place made for it: room to flank, height to shoot from, something to swing on, an edge to knock somebody over.
- At least one **cover fight** in the manner of Uncharted: waist-high and full-height cover on both sides, enemies who hold it, flush her out and change position, cover that breaks, and a way around or above for whoever looks for it.
- At least one **quiet stretch** with a view, water or animals and no threat.
- A control panel with handles in a row is the last resort. At most one per level. Spread the parts over the place so that solving it is moving through it.

### 2. A boss at the end

The prologue promises it with its guardian. Every level keeps the promise.

- **The relic comes after the boss, never before.** What she came for is taken from, behind or because of the beaten guardian. Lifting it is the quiet moment that ends the level, and the departure follows.
- It belongs to the place and was announced: a shadow, a roar, a claw mark, an empty nest.
- It has three phases, each of which asks for another skill of hers. At least one weak moment is opened with the rope, the lamp or the arena itself, never only with bullets.
- **The reward comes after the boss.** The bird, the cat or the giant holds it, or holds shut what leads to it: nobody sees the relic within reach before the fight, and nobody leaves without it. Let its end *show* the way to it. In the observatory the chains lower the relic into the nest once the bird is free.
- Every attack shows for at least half a second before it lands and has an answer. A checkpoint stands at the door and the fight starts again in seconds.
- Its end changes the place: the weather breaks, the way out opens, the sun comes up. Animals are set free, not slaughtered.

### 3. Alive and worth looking at

- **She never walks on a flat rectangle.** No walking surface outdoors is a box with a straight rim: ground rises, dips, leans and ends in an irregular edge of earth, rock, roots or broken paving. The same goes for a square slab set on another as a step. Indoors a floor may be level, but it is worn, cracked, sunk or interrupted, and its outline follows the room.
- Test it from Kaia's camera, not from the plan: in every named shot of the route look for a straight slab edge against the background, a paving that fills the lower half of the picture, or a platform with its underside in view. Each one is a place to rebuild.
- Something lives in every view: an animal with a habit, water on its way somewhere, cloth, leaves, smoke, a machine at work. A place with nothing moving is not finished.
- Ground is never one texture. Worn paths, earth, moss and wet edges follow use and water.
- Plants follow the rules below. Animals react to her. Cloth, water, leaves and light move.
- One view per level that makes the player stop. Put it where the path turns, not behind her back.

### 4. Weather of its own

The sky is part of the brief. `weather::climate` holds the forecast of a chapter and `weather` in its module what a place wants instead. Fronts come and go over minutes: cloud first, then the wind, then drops, then the wet ground that dries slowly. No weather switches on. See the table below.

**The weather is a reason to choose what she wears.** She dresses at home before she leaves, so the trip shows the forecast of the place: rain, heat, cold, wind, deep water. The right outfit makes some of it easier and the wrong one costs a little.

| Weather or ground | What fits | What it may change |
|---|---|---|
| Long dives, flooded streets | Dive, Reef | Air, speed under water, how long she stays wet |
| Snow, blizzard, ice water | Winter | How fast the cold wears her down in the open |
| Steady rain, storm, spray | Storm | Grip on wet stone, weight of soaked clothes |
| Heat, sun, ash | Trail, Training, Field | Stamina on long runs and climbs |

- It is an advantage, never a key. Every level can be finished, with all its suns, in every outfit, and the replay proves it with the worst one.
- The effect is small enough to ignore and clear enough to feel. It shows on her and in the place, not only in a number.
- Each level has at least two stretches where the choice is felt and one place to recover from the weather: a fire, shade, a roof.
- Built in `player/comfort.rs`: see [how it works](../ARCHITECTURE.md#weather-and-clothes). A level adds roofs, shade, pools and braziers (`b.level.fires`) and the rest follows. A sheet names the stretches they are meant for.

### 5. Water to explore

Water is one of the beauties of a level and one of its roads. It comes from somewhere, falls, pools and leaves; its bed has depth, plants, fish and light; its banks are wet and green. A rectangular basin with a tiled rim is a tank, not a pool.

Where a level has water there is a reason to go under it: a second way, a room that only a diver finds, something shining at the bottom. Most little suns belong to this kind of place. Bed, sides and exits are built, there is air every 15 seconds at most, and the way out is seen from the turning point.

### 6. Not everything is "use"

A third of the mechanisms and half of the secrets answer to something else. `Level::marks` has three kinds:

| `How` | What it takes | How it reads |
|---|---|---|
| `Shot` | a hit from any firearm | a hanging thing held by a cord, a bell, a loose counterweight |
| `Hook` | the hook of her rope from where she stands | a ring, a handle or a beak out of reach |
| `Lamp` | her light for a second | gold leaf, glass or crystals that glint before they are lit |

**Do not lead the player by the hand.**

- The objective names what she wants, never the part, the place or the move. "Bring rain back to the garden" is right. "Lower the empty basket", "Free the still kites" or "Follow the rhythm of the drops" give the riddle away.
- Three or four inscriptions in a whole level, each off the path and optional. They suggest what the place was for or how somebody thought about it. They never hold an order, a count, a colour to match or the rule of the mechanism. If a player can solve it by reading alone, rewrite it.
- No panel shows its own solution next to its handles. The clue is somewhere else, in another form, and was passed before or is found by looking back.
- Kaia does not comment on a solution, and no hint appears because time has passed. Outside the prologue a control is explained once, the first time the game ever needs it.
- A puzzle asks for one real inference. If trying the handles at random solves it within a minute, it is not a puzzle yet.

No text tells the answer, near or far. What can be hit or pulled stirs with a tick and a glint when she is close, and gold leaf catches any light that brushes past it. A mark is seen from the place where it is answered, and it is never lost for lack of ammunition.

### 7. Parkour like the classics

Long lines over the architecture as in the first Tomb Raiders, Legend and Underworld. See the goal first, lose it, find it again from above. Mix the moves: bar, ledge, corner, vine, rope, jump backwards. **Every ability she has is needed at least once in a level**, and the rope more than once and in different ways: to swing, to pull, to climb, to cross in a fight. At least one climb of 15 m or more per level. Sprint has to matter somewhere.

### 8. The wind is a character

`weather::breeze` is one wind for everything: hair, clothes, grass, leaves, rain, smoke, birds. It veers over minutes, its gusts travel over the land and walls give shelter from it. Do not animate any of these on their own.

- Wind that *pushes* her is a mechanic (`gale`) and only in places that announce it: streamers, dust, a howl before the gust. She is safe behind stone.
- A change of wind may tell something: a draught shows the way out of a cave.

### 9. Places for the lamp

One stretch per level where her lamp is the tool and not a convenience: dark enough that she wants it, with something only light can find. Never pitch black: shapes stay readable on a phone in daylight. Not longer than three minutes, and the way out is brighter than the way in.

### 10. Solid ground first

**Floating platforms belong to The Sky in Pieces and to no other level.** Everywhere else she walks on land. That includes what only *looks* like an island: courts on posts over mist, blocks of rock with a visible underside, terraces joined by nothing but bridges. Districts touch each other through ground she can see and mostly walk on, and looking down shows a slope, a street, a river or a floor, not a drop into fog. Height comes from what the place is: a cliff, a tower, a tree, a dam. Depth comes from cellars, caves, wells and drowned streets. Being thousands of metres up is the idea of one chapter, not of the game.

### 11. A way in

She *arrives*. Each level starts with a threshold that belongs to it: a tunnel, a jetty, a gate, a crack in a wall. Behind her is the way she came from, closed or plainly leading home. In front of her, within half a minute, the place opens up and shows its landmark. The first frame already tells how she got here: the boat, the path, the door she pushes. She is moving or has just stopped. The start is never in the middle of a court or on an emblem in the paving, and nothing of the level is solved before the threshold is crossed.

### 12. Long because it is full

**A first visit takes at least 25 minutes, even for somebody who reads the clues fairly quickly. Two or three chapters may take 45 to 60.** Get there with scenes, secrets and a boss. Never with longer corridors, more hit points, repeated trips or waiting.

The controller replay knows all answers, aims perfectly and never looks around. **Its direct run has to take 18 minutes or more.** The old limit of 11 was too low. The one blind visit on record took 12:08 where the replay needs 7:48 without suns and 8:52 with both: a person took between 1.37 and 1.56 times as long. At that rate 11 minutes promise 15 to 17, and 25 minutes need a replay of 16 to 18. Take the upper end, and correct the factor with every new blind visit. It rests on one person and one level.

The replay can only reject a level. That a level is long enough is shown by people.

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

Today eight of the ten numbered chapters (01, 03 to 08 and 10) are guarded by the same two kinds, sentinel and archer, in different masks. The direct replay of those eight meets four to eight of them. They used to fall quickly, do the same everywhere and wait to be shot. What they can do now, two more kinds and the builders for big fights are in [Encounters](Encounters.md). Placing them is up to each rebuilt level.

- **Nobody appears out of nothing.** An enemy is seen or heard before it can hurt: on its round, asleep, at work, behind a door that opens, climbing out of a hole that was there before. Reinforcements come through an entrance the player can see and could have noticed. Spiders hang, crawl or wait in a web in sight; they do not drop out of an empty ceiling.
- **They think.** They look where a noise was, tell the others, search the last place they saw her, take cover, flank, press her when she reloads and fall back when they are losing. Two of them together behave differently from one. Nobody walks in a straight line into her pistols.
- **They last.** A common enemy survives a few seconds of good aim because it dodges, blocks, hides or staggers and returns. More health alone is the wrong answer: it makes the fight longer, not better.
- **They are alive.** They have something to do when nobody is there, they turn their heads, call, limp, hesitate, and animals behave like their kind. A hit shows where it landed.
- **They differ.** A rebuilt level brings at least one local kind and one local habit of a known one, and three different roles in its big fight, such as one who holds, one who flushes her out and one who shoots from above. Do not put the same pair of guards in two neighbouring scenes.
- A stretch of three minutes without any threat is a decision, like the quiet stretch of pillar 1. A single guard every few rooms is neither.

### Crowds for her fists

Punches, kicks and leaps only pay when several are around her. A big fight is made for them as well as for the pistols.

- Six to ten on their feet at once, mostly sentinels or thugs, in an open round of 14 m or more without low ceilings. One or two archers or a brute ask for another plan, not more.
- Something to use: an edge without a rail on part of the rim, a wall to send somebody against, a step to come down from. Never an edge behind every landing.
- At most two attack at once, and the warning over the head comes first. Do not add attackers to make it harder: mix in a shield.
- Nobody is told the chains. A place may ask for one: a row of shields for the palms, a bridge for the side kick.

The rose of chapter 09 is the first. To be filled when their turn comes: the clock court and the root hall of the Court, the tree of the wadi, the wharf of Marenza, the guard room of the temple, the great court of the castle and the terraces of chapter 10.

## Two families of pictures

There is one renderer and one `Frame`, with two families of presets in `src/render/tiers`.

| Family | Presets | What it may do |
|---|---|---|
| `handheld` | Very low, Low | The `SIMPLE` shaders, one sample, short grass, few lamps and drops. The reference is a ZTE Blade class phone at a **stable 30 fps**. |
| `desktop` | Medium, High, Ultra | Four samples, light shafts, contact shadows. Ultra adds the `RICH` shaders and is made for a dedicated card. |

Two separate engines were considered. Culling, skinning, rooms and water are the same work in both, so a second copy would double every fix and drift away. What is different lives apart, and a test keeps the families apart. An effect for the desktop goes behind `RICH`. A saving for phones goes into `handheld`. A new level may not cost a phone more than the level it replaces.

## Each chapter

`weather::climate` has a sky for every chapter: showers, steady rain, drizzle, snow, squalls, overcast, gales and clear days with sand or ash in the wind (`haze`). `weather::warmth` says how hot or cold it is there and how much of that is the sun.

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

**01.** One long climb through the fig with vines and rope while the water rises under her. More animals. The two spots that once failed the reach tests now pass on Windows and Linux. Keep that test green while rebuilding.

**02.** A chase over the roofs. Cellars that flood with the tide.

**03.** Shadows that move as the only safe ground, and a chase before the barque leaves.

**04.** A slide down the ice. Gusts that force her to run from shelter to shelter.

**05.** A line over the roofs with the rope. The tide decides which streets are walked and which are swum.

**06.** Order the wagons by climbing and pushing them at full size. A ride with obstacles and enemies.

**07.** Rebuild it as a castle somebody could have lived in, and take every floating part out: curtain walls with walks, gatehouse, two baileys, chapel, great hall, kitchen, keep, cellars and cistern, all on the rock. Climb the outside of the keep in the wind. The turning part stays, as a tower on its ring of rollers that the eye can follow down to the ground.

**08.** Shorter transfers and castings. Cross the plates before they cool down, and run.

**09.** Done and liked, see [its sheet](levels/09.md). The astrolabe is taken from the nest after the fight. Its replay takes 11:50, so time a blind visit before deciding whether it needs another scene. Left for a second pass: the ring of the iris tower walked from the inside.

**10.** All three districts count, or the last well becomes an escape upwards while it fills.

## Before handing a level over

- The scenes are listed in its sheet with their kind, and no two neighbours share one.
- It has a threshold, a parkour stretch, a big fight, a place for the lamp, a mark for each `How` that fits, something under water if there is water, and a boss.
- The replay finishes without suns, with all of them, and after every scripted miss. The direct run takes 18 minutes or more.
- Every checkpoint was measured on the lowest preset against the level before the change.
- Screenshots were looked at from where the player stands: the way in, each scene, the boss, the way out.
- Somebody played it.
