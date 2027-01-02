# 10 · The City Under Roots: master plan

Answers the nine points of the play test. One continuous ground, a clear way in, no skipped puzzles, real fights with cover, floors that are
paved, trodden or overgrown, objects that break, cloth that moves, real circles and a lot of height. 25–40 minutes for a first visit.

x = west(−)/east(+), z = north(−)/south(+), y up, metres. She walks south (+z) through the level. `land::ground(x, z)` is the one truth
about the ground. `Pad` and `Road` level it, `Cut` digs, `holes`/`mouths` open it, `clear` keeps the automatic planting away.

## Borders of the parts (nobody builds or levels outside of their own)

| Part (file) | Area |
|---|---|
| arrival | Rim north of z −133. Wall and its ledges x −80..30, z −138..−112. Gate plaza z −120..−86, x −22..22 |
| street | x −30..30, z −86..30 (Processional Way, forum). Stair to the archive x −12..12, z 24..62 |
| water | x 30..118, z −100..46 |
| wind | x −118..−30, z −80..100 (terraces, tower, ball court) |
| garden | x 30..112, z 46..112 |
| archive | x −30..30, z 62..200, including the well and the southern rim |

Lanes in `CORE` (roots.rs) cross the borders: they stay open, 6 m wide, and nobody narrows or blocks them.

## Order and locks

Rim → gate → street fight → forum. Then water, wind and garden in any order; each wakes one palm of the statue in the forum. All three are
needed (`ArchivePower`). Nobody may reach a later stage by a jump, a grapple or a walk round the back: every lock stands between walls that
she cannot climb, and the test `closed_crossings` in `reach.rs` gets one entry per lock.
A return shortcut opens from the far side only, after the work is done.

| Stage | Flag | How |
|---|---|---|
| Gate of the city | CityGate (new) | Two hanging counterweights: cut both cords with shots (CordWest, CordEast, new). The leaves sink |
| Street fight | StreetSealed, StreetWon (new) | Encounter |
| Water | CanalPaddle | Pull the float of the market sluice with the grapple: the canal falls, the bakery door is free |
| | FlourGate | Dive through the drowned bakery, air in the domes of its ovens, turn the gate wheel at the far end |
| | Mill | Shoot the two wedges out of the great wheel: it turns |
| | WheelPath | At the head of the aqueduct turn three troughs by looking where the water falls. The palm fills |
| Wind | Duct | Hook the cords of two furled sails on the terraces: the wind is led to the tower |
| | Fan | Climb the tower between gusts, release the brake of the fan |
| | WindPath | Match the three shutters of the horn to the three banners that really move. The palm sounds |
| | CourtSealed, CourtWon (new) | Slide down to the ball court and fight there. Opens its gate towards the forum |
| Garden | Basket | Shoot the cord of the seed basket in the ceiba: it falls and breaks the root lid of the cave |
| | Vine | Climb the ceiba to its crown, unhook the cradle |
| | GardenRoot | In the cave, by lamp light: break the three clay dams, the cenote fills the roots. The palm blossoms |
| Archive | ArchivePower | All three palms (join) |
| | Brake | Lever at the door of the archive |
| | Wave, LeafStone, NamesLift | Three names on the way up the galleries: one wants light, one a shot, one a hook, told by their reliefs |
| | WellCap | Bar of the door to the well, on the top gallery |
| | JaguarSealed, JaguarFallen (new) | Boss |
| | CitySeal | Take the seal from the altar: the water comes up the shaft and lifts her to the rim |
| | none (ends the level) | Lay the seal into the flower on the southern rim |

`Globe`, `Sleeve`, `Inlet`, `Outlet`, `Service` and the number flags of the old city stay in the enum for old saves and are free to be used.

## Parts

**Arrival.** Forest path, closed behind her by a fallen giant whose trunk she has just come under. Prayer strips and a first offering of
pots. The overlook: the whole city below, its three streams dry, birds over it. The stair down the wall has broken off in three places:
a ledge to shimmy, a rope over the gap of the waterfall, a wall to drop from. Then the painted tunnel: dark, her lamp shows the story of the
city (water, wind, seed, and a jaguar in front of a well). Stone cubs sit in niches like carvings; two of them open their eyes. She comes out
behind a waterfall and climbs down roots to the plaza in front of the gate. cp 14.

**Street.** Real houses on both sides with rooms to enter, a second way over balconies, awnings and roof edges, washing between the houses.
Low walls, carts and planters are cover. The fight in the widening at z −62: masked warriors from the doors, archers on two roofs (the upper way leads
there), cubs in the second wave, 9 to 11 enemies in three waves. Forum: round, real paving in rings, the statue with three open palms in the
middle, market stalls, a dry fountain that fills with the first stream. When two palms are awake a second, unlocked skirmish waits there.

**Water.** The lower town stands in its lake: roofs, awnings and boats as stepping stones, things to see below the surface. Bakery dive,
cellar with a sun. Mill yard with a fight among grain sacks. Then up: along the wheel, its frame and the tower to y 30, and back to the
forum on top of the aqueduct, wading in the new water.

**Wind.** Up 45 metres. Terraced houses, poles, ledges, wall runs, gusts that push her unless she waits behind a wall. Sails, banners, chimes and paper.
The tower of the winds has holds on all four sides, and the wind chooses the side. From its head a rope slides down to the ball court: sloping walls, stone rings, a
melee fight in waves, no cover but room to dodge, kick and throw. The court is closed towards the forum until it is won.

**Garden.** Quiet. Open meadow with tall grass, butterflies, a stream. The ceiba with buttress roots like walls, a climb round its trunk, its crown 25 m up.
Below it the cave: dark, roots, glow worms, a cenote with a shaft of light, a dive to the other sun. Cubs hide in the grass, bats in the cave.

**Archive.** Forecourt with two guards who know cover. Facade 26 m high. Inside one tall hall: shelves, ladders, galleries, hanging scrolls and lamps on
three floors, climbed with ledges, ropes and a counterweight lift. Then the well: a round shaft open to the sky, water channels in its
floor, four pillars that the jaguar breaks. Boss. The water lifts her to the forest, where the flower waits. Evening light.

## Look

Cream limestone, turquoise glaze, red and ochre cloth, deep green. Floors: patterned slabs on squares, worn steps, cobbles and packed earth in lanes, lawn and
moss where nobody has walked for centuries. Nothing floats and nothing is a bare box: walls have courses, plinths, cornices and
openings; circles use the detail option. Sunshafts through the opening, mist over the lake, short warm showers.
