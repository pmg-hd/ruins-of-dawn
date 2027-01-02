ARCHITECTURE KIT, LEVEL 10 "THE CITY UNDER ROOTS": report for level builders and integrator

# 1. Where it is
- Branch `feat-kit`, HEAD `b032531cdc12187a96bbbb70d9fdc7434c23b47c`, 5 commits on top of 955f8b7. Not pushed.
- Worktree: $W/wf_bef65c50-fc7-1
- Files: `src/world/level/roots/kit.rs` and `src/world/level/roots/kit/{bond,figures,floors,houses,jungle,ornament,stairs,stones,walls,tests,town}.rs`.
- Only other file changed: `src/world/level/roots.rs`, +6 lines:
  - `pub(super) mod kit;`
  - a `#[cfg(test)]` hook at the top of `build()`, after `b.area = ...`. When the env var `ROOTS_KIT` is set, it puts `b.level.wards = Some(Wards::default())` and returns `kit::showcase(b)`.
- If the integrator rewrites roots.rs, keep these lines. The renderer needs `wards`, a checkpoint and one model; the showcase brings the last two itself.

# 2. What was checked
| Check | Result |
|---|---|
| Real crate, `cargo test --release --lib --no-run` | compiles, no warnings (built at e1b779d; afterwards only two doc comments changed) |
| 4 kit tests in the real crate (run at e8ada6f; rerun in my small lab crate at HEAD) | pass |
| `world::level` tests in the real crate (at e1b779d) | 154 passed, 0 failed, 23 ignored (the `--ignored` ones were not run) |
| `ROOTS_KIT=1 level::views` at high and lowest | renders |
| Tests outside `world::level`, clippy, other builds (wasm, mobile) | NOT run |
| Frame time | NOT measured |
| A controller replay by Kaia on the pieces | NOT done |

What the 4 tests cover:
- **Meshes**: no NaN and no zero-area triangles, a triangle limit per piece, and two builds are identical. This covers most pieces, not `moss`, `lianas`, `swag`, `hem` or `ledge_garden`.
- **Floors**: 4 plans x 6 styles, all three rims. Collision is flat within 2 mm, has no holes, and stones keep to the plan.
- **Walking**: the real `move_capsule` goes up and down a street, a stairway and every storey stair of houses, and up a winding stair and the stairs of a 3-storey tower.

# 3. Conventions
- Import with `use super::kit::*;` from a file in `roots/`, or `use kit::*;` in roots.rs.
- Heights are absolute. Yaw is in radians, 0 looks along +Z. Plans are `Vec2(x, z)`. Everything is deterministic by position and `seed`.
- Every piece brings its own collision, except those marked "no collision".
- Foundations reach `FOOTING` = 0.9 m below the given floor. Let the terrain come up to 6 cm under paving (or lower) and up to the foot of walls. Terrain higher than that pokes through the joints.
- Two floors at the same height must not overlap: give the other area to `cut`.
- Fronts: the front of a `Line` or wall is on the RIGHT of whoever walks along it. For closed lines it is outside.
- Constants:
  - Paints: `LIMEWASH TERRACOTTA TURQUOISE OCHRE INDIGO BONE`
  - Sizes: `FOOTING 0.9`, `CHEEK 0.55` (width of a stair cheek), `STOREY 3.6`, `DOORSTEP 0.15`, `PARAPET 0.45`
- `Motif { Jaguar, Spiral, Hand, Leaf }`

# 4. Public API
All are `pub(in crate::world::level)`.

## Lines in plan
- `Line::new(&[Vec2], round, closed)`: through points, corners rounded to `round` metres.
- `Line::ring(at, r)` front outside; `Line::hollow(at, r)` front to the middle; `Line::arc(at, r, a0, a1)` between bearings; `Line::rect(at, half, yaw, round)`.
- `.len()`; `.near(p) -> metres along`; `.eval(u) -> (place, outward direction)`.
```rust
let edge = Line::new(&[vec2(28.,-26.), vec2(28.,-7.), vec2(31.5,-7.), vec2(31.5,7.)], 1.6, false);
```

## Floors
- `Plan::disc(at, r)`, `Plan::rect(at, half, yaw)`, `Plan::ring(at, r0, r1)`, `Plan::Sector{at,r0,r1,a0,a1}`, `Plan::Poly(Vec<Vec2>)` (may be concave). Methods: `.depth(p)` metres inside, `.borders()`, `.shrunk(d)`.
- `Style`: `Flagstone` irregular slabs; `Ashlar` dressed courses; `Radial` rings with a medallion; `Mosaic` field with a band of water spirals; `Cobble` small stones, dear (about 160 triangles per m2); `Planks`.
- `Rim`: `Ragged` thins out into earth; `Kerb` long border stones; `Cut` against walls.
- `Paving { style, ruin 0..1, rim, size, turn, sign: Motif, cut: Vec<Plan>, seed }`, made with `Paving::new(style, ruin, rim, seed)`.
- `pave(b, &Plan, y, &Paving)`: real stones, ONE flat collision surface at `y`.
- `Street { width, style, ruin, kerb, runnel: Option<f32>, cut, seed }`, made with `Street::new(width, style, ruin, seed)`. Style must be Flagstone, Ashlar, Cobble or Planks. `runnel: Some(1.0)` is a water gutter on the right, `Some(-1.0)` on the left.
- `street(b, &[Vec3], &Street)`: a smooth curve through points, no steeper than 20 degrees, level across.
```rust
let square = Plan::disc(Vec2::ZERO, 13.0);
pave(b, &square, 0.0, &Paving { sign: Motif::Jaguar, ..Paving::new(Style::Mosaic, 0.35, Rim::Kerb, 3) });
street(b, &[vec3(0.,0.,-12.7), vec3(1.5,0.,-24.), vec3(-2.,0.6,-38.)],
    &Street { runnel: Some(1.0), cut: vec![square.clone()], ..Street::new(5.0, Style::Flagstone, 0.4, 5) });
```

## Stairs
Riser about 0.17, tread about 0.36.
- `Cheek`: `Open`; `Plain` ramp 0.55 m wide, 0.3 m over the steps; `Volute`; `Jaguar` head on a pedestal at the foot.
- `Stairs { ruin, cheeks: [left, right], foot, seed }`, made with `Stairs::new(cheek, ruin, seed)`. Cheeks stand OUTSIDE `width`.
- `stair_run(rise) -> length in plan`.
- `stairway(b, from, to, width, &Stairs)`: between the middles of the first and last edge. It gets landings when the way is longer than needed.
- `winding(b, center, [r0, r1], [y0, y1], [a0, a1], &Stairs)`: solid down to `y0`.
```rust
stairway(b, vec3(31.55 - stair_run(4.2), 0., 0.), vec3(31.55, 4.2, 0.), 6.0, &Stairs::new(Cheek::Jaguar, 0.35, 2));
winding(b, vec2(28.6, 27.), [2.6, 4.6], [0., 4.2], [PI + 0.3, TAU + 1.2], &Stairs::new(Cheek::Plain, 0.4, 3));
```

## Masonry
- `Head { Flat, Soft, Arch, Corbel }`.
- `Opening { along, width, sill, head, shape }`. `Opening::door(along)` is 1.5 x 2.5; `Opening::window(along)` is 0.9 wide, from 1.1 to 2.3.
- `Top { Coping, Plain, Broken(metres) }`.
- `Paintwork { wall, base, line, dado, left }`, with `Paintwork::RED`, `BLUE`, `GOLD`. `left` is how much plaster remains.
- `Wall { thick 0.7, batter, course 0.5, top, plinth, paint, openings, rough, moss, seed }`, has `Default`.
- `wall(b, a, c, y0, y1, &Wall)`: straight. `wall_along(b, &Line, y0, y1, &Wall)`: along any line.
- `terrace_wall(b, &Line, y0, y1, seed)`: battered tiers, panels, scroll and cornice. The line is the walkable edge; your ground behind starts 0.55 m in.
- `platform(b, &Plan, y0, y1, &Paving)`: terrace wall all around plus its floor.
- `low_wall(b, a, c, y, high, seed)`: cover, 0.9 to 1.2 m.
- `arch(b, a, c, y0, y1, width, head, shape, seed)`: freestanding.
- `square_pillar(b, at, wide, high, yaw, seed)`; `round_pillar(b, at, r, high, broken, seed)`.
- `balustrade(b, a, c, seed)`: 1.0 m high, both ends at the same height.
- `stela(b, at, yaw, high, lean, motif, seed)`.
```rust
wall(b, vec2(-14.,32.), vec2(-30.,32.), 0., 3.6, &Wall { paint: Some(Paintwork::RED), top: Top::Broken(1.9),
    openings: vec![Opening::door(4.), Opening { shape: Head::Arch, head: 2.6, ..Opening::door(8.5) }], seed: 4, ..Wall::default() });
terrace_wall(b, &edge, 0.0, 4.2, 6);
platform(b, &Plan::disc(vec2(0.,40.), 4.), 0., 1.4, &Paving::new(Style::Radial, 0.3, Rim::Cut, 1));
low_wall(b, vec2(7.,8.), vec2(4.4,9.8), 0., 1.05, 3);
arch(b, vec2(-46.,4.5), vec2(-40.5,4.5), 0., 4.6, 2.6, 3.2, Head::Arch, 5);
round_pillar(b, vec3(-20.,0.,-8.), 0.45, 4.2, false, 2);
square_pillar(b, vec3(-27.,0.,-8.), 0.8, 4., 0., 4);
balustrade(b, vec3(31.8,4.2,4.4), vec3(31.8,4.2,7.), 2);
stela(b, vec3(-18.,0.,27.5), PI, 2.6, 0.08, Motif::Jaguar, 0);
```

## Buildings
- `Side { Front, Right, Back, Left }`; `Roof { Flat, Comb, Collapsed, Thatch }`.
- `Climb`:
  - `None`.
  - `Inside`: needs a house at least 8 m wide, serves up to the SECOND storey.
  - `Outside(side)`: ground to first floor or roof only. It takes 2.4 m beside the house and starts 9 m before its back corner.
- `House { at, yaw, size(width, depth), floors, ruin, roof, doors: Vec<(Side, place)>, windows: Vec<(Side, place, storey)>, stairs, paint, furnished, seed }`.
  - `House::new(at, yaw, size, floors, seed)` gives a front door and scattered windows. Change the fields, then call `house`.
  - `.level(storey)` is the height of a floor or of the roof.
- `house(b, &House) -> Built { doors: Vec<(Vec3, yaw)>, floors: Vec<Vec3> (the last one is the roof), stairs: Vec<[foot, head]> }`.
- `round_tower(b, at, r, floors, door_bearing, roof, ruin, paint, seed) -> Built`: r from 3.2 m, winding stair inside, a lantern in every room.
- `colonnade(b, a, c, deep, high, both, round, seed)`: pillars on the right of the way, the roof reaches `deep` to the left. `both` adds a second row; `round` or square pillars. It does NOT lay a floor.
- `gate_house(b, at, yaw, seed) -> Portal { at, yaw, width 3.4, head 5.0, deep 5.0 }`: put your gate at the portal. 13 m wide, 5 m deep, about 11 m high.
```rust
let built = house(b, &House { stairs: Climb::Inside, roof: Roof::Comb, doors: vec![(Side::Front, 0.), (Side::Right, 1.)],
    ..House::new(vec3(-10.,0.,-20.), FRAC_PI_2, vec2(9.5, 8.), 2, 4) });
b.item(Pickup::Medkit, built.floors[1] + Vec3::Y * 0.556);
round_tower(b, vec3(-16.,0.,14.), 4., 2, 2.3, Roof::Flat, 0.4, Paintwork::BLUE, 5);
colonnade(b, vec3(38.,4.2,8.), vec3(54.,4.2,8.), 4., 4.4, true, true, 3);
let p = gate_house(b, vec3(0.,0.,19.), PI, 4);
```

## Ornament
- `jaguar_head(b, at, yaw, size) -> mouth`: bracket or spout on a wall face; `size` is half its height.
- `open_hand(b, at, yaw, high)`.
- `panel(b, at, yaw, half, sign, ground)`: relief, stands 0.16 m out. `at` is its middle on the wall.
- `mural(b, at, yaw, half, sign, [ground, figure, line], left)`: 2 cm thick, no collision.
- `frieze(b, a, c, high, ground, seed)`: on a face that looks to the right of a->c.
- `brazier(b, at, high)`: fire through `b.level.fires`. `lantern(b, at, yaw)`: steady warm light, radius 6.5 m, through `b.level.lamps`.
- `fountain(b, at, r, lobes, seed) -> Vec<mouths>`: lobes 0 is round, 4 to 8 a flower. Rim 0.62 m, water 0.34 m deep. Jets of water are yours to add at the mouths.
- `rubble(b, at, r, seed)`; `fallen_pillar(b, at, yaw, r, drums, seed)`; `tilted_slab(b, at, yaw, half: Vec3, tilt: Vec2, seed)`.
```rust
let mouth = jaguar_head(b, vec3(-20.,2.,32.), PI, 0.55);
open_hand(b, vec3(-34.,0.,12.), 2.4, 3.2);
panel(b, vec3(-38.,1.8,31.95), PI, vec2(0.9,0.9), Motif::Jaguar, TERRACOTTA);
mural(b, vec3(0.,1.8,5.), PI, vec2(2.4,1.), Motif::Hand, [INDIGO, BONE, TERRACOTTA], 0.8);
frieze(b, vec3(-44.,0.9,31.95), vec3(-39.5,0.9,31.95), 0.7, TURQUOISE, 3);
brazier(b, vec3(8.7,0.,8.7), 1.3);
lantern(b, vec3(-3.4,0.,-14.2), 0.3);
let mouths = fountain(b, vec3(-26.,0.,12.), 3., 6, 2);
rubble(b, vec3(-30.,-0.06,-13.), 2., 6);
fallen_pillar(b, vec3(-22.,-0.06,-12.5), -FRAC_PI_2, 0.45, 5, 5);
tilted_slab(b, vec3(-33.,0.3,-15.5), 0.6, vec3(1.3,0.16,0.9), vec2(0.35,0.1), 7);
```

## Jungle on stone
- `roots(b, &[Vec3], thick, seed)`: solid. Points are the middle of the root, so keep them half a radius out of the stone.
- `strangler(b, crest, yaw, drop, wide, batter, tree, seed)`: fig on a wall, solid. `crest` is on the upper edge, `batter` is the lean of the wall face, `tree` the height of the tree on top (0 for none). Stands up to 0.35 m out.
- `root_arch(b, a, c, high, thick, seed)`: solid; `high` is the clearance in the middle.
- No collision: `lianas(b, a, c, len, seed)`, `swag(b, a, c, sag, r, seed)`, `moss(b, at, r, seed)`, `hem(b, a, c, out, lush, seed)` (plants at the foot of a wall), `ledge_garden(b, a, c, out, len, flowers, seed)`.
- `ceiba(b, at, r, high, crown, seed)`: r 3 to 6 m, buttresses to about 2.2 r, creeping roots that can be walked on. Keep the ground FLAT at `at.y` within 4 r.
```rust
roots(b, &[vec3(-36.,0.1,-18.), vec3(-33.5,0.7,-18.4), vec3(-31.,0.5,-17.2), vec3(-28.,0.15,-18.)], 0.3, 8);
strangler(b, vec3(28.,4.2,-14.), -FRAC_PI_2, 4.2, 5., 0.03, 5., 2);
root_arch(b, vec3(-39.,0.,-9.), vec3(-33.5,0.,-9.), 3., 0.26, 4);
lianas(b, vec3(0.,5.,0.), vec3(3.,5.,0.), 2.5, 1);
swag(b, vec3(6.2,3.6,-19.), vec3(-5.9,5.5,-19.5), 1.5, 0.05, 3);
moss(b, vec3(2.,0.,2.), 0.6, 1);
hem(b, vec3(27.3,-0.06,-7.5), vec3(27.3,-0.06,-25.), -Vec3::X, 0.8, 8);
ledge_garden(b, vec3(6.,4.1,-18.5), vec3(6.,4.1,-23.), -Vec3::X, 1.3, true, 4);
ceiba(b, vec3(-44.,-0.06,22.), 4., 15., true, 3);
```

# 5. Triangles (drawn / collision)
| Piece | Drawn | Collision |
|---|---|---|
| Plaza r=24: Flagstone / Ashlar / Radial / Mosaic | 33.7k / 30.7k / 29.1k / 35.0k | 0.7k |
| Street 60 m x 5 m | 9.7k | 1.1k |
| Stairway rise 4.2, 6 m wide | 8.4k | 0.5k |
| Stairway with two jaguar heads | 20.7k | 1.5k |
| Winding stair | 5.8k | 0.3k |
| Wall 10 m | 3.8k | 0.6k |
| Terrace wall 20 m | 6.0k | 0.7k |
| Platform r=4 | 7.1k | 1.2k |
| Low wall 3 m / balustrade 6 m / arch | 0.6k / 2.8k / 1.3k | 0.06k / 0.13k / 0.3k |
| Round / square pillar | 2.0k / 5.0k | 0.6k / 0.9k |
| Stela | 4.1k | 0.1k |
| House 9 x 8.5, one storey | 31.1k | 3.8k |
| the same with an outside stair | 40.6k | 4.4k |
| House, two storeys, inside stair, comb | 62.9k | 6.7k |
| House, two storeys, outside stair | 63.6k | 6.9k |
| House collapsed / thatch 7 x 6 | 22.0k / 23.2k | 3.2k / 2.9k |
| Round tower r=4, two storeys | 58.0k | 12.0k |
| Colonnade 16 m | 16.4k | 4.0k |
| Gate house | 50.1k | 5.2k |
| Fountain round / lobed | 31.6k / 38.7k | 4.5k / 6.1k |
| Jaguar head / open hand | 9.4k / 2.3k | 0.6k / 1.7k |
| Panel / mural / frieze 6 m | 1.3k / 0.6k / 1.3k | 0.05k / 0 / 0.1k |
| Brazier / lantern | 1.9k / 0.8k | 0.5k / 0.6k |
| Rubble / fallen pillar / slab | 1.1k / 1.2k / 0.05k | 0.5k / 1.0k / 0.02k |
| Roots 6 m | 3.4k | 2.3k |
| Strangler, drop 4, with tree | 23.8k | 12.4k |
| Root arch | 12.4k | 7.1k |
| Ceiba r=4 bare / with crown | 26.8k / 36.7k | 16.9k |
| Lianas 3 m / swag / hem 8 m / ledge garden 4 m | 0.5k / 0.7k / 2.4k / 2.2k | 0 |

# 6. Pictures
S = $S (temporary folder).
- Final code, real crate: `S/final/high/{town,plaza,street,house,stairj,gate,ceiba,fountain}.png`, the same names in `S/final/lowest/`, contact sheet `S/g16.jpg`. The cameras named `gate`, `ceiba` and `fountain` are badly aimed: `ceiba` shows only grass, `gate` shows the stelae, `fountain` shows the mosaic.
- Near views: `S/g13.jpg`, `S/g15.jpg`; rounded jaguar `S/p14/jag.png`.
- Slightly older code, still representative: `S/p7/{gate,comb,ceiba}.png`, `S/p8/{street,room,fount,stair,yard,towerin}.png`, `S/p12high/{thatch,coll,stela,wind,mosaic,roof,hand,cob}.png`.
- Ultra, older joint colours: `S/p9ultra/*.png`. The final code was not rendered at ultra.
- Make more, in the release test build: `CHAPTER=roots ROOTS_KIT=1 VIEWS="name:ex,ey,ez>tx,ty,tz;..." VIEWS_OUT=dir VIEWS_QUALITY=high <test binary> level::views --ignored`. Positions of all pieces are in `kit/town.rs`.

# 7. Limits and unfinished
**Collision**
- Floors, stairs, walls, terraces, platforms, pillars, colonnade, tower and fountains: my audit found no visible surface more than 6 cm from collision (its threshold; the 2 to 3 cm asked for was not proven).
- Looser ornaments:
  - jaguar heads up to about 11 cm
  - balustrade bellies 8 cm
  - gate house mask and surround up to 20 cm, all above 5.9 m
  - thatch up to 22 cm at the ridge and 13 cm at the eaves
  - house hearth and niche reliefs up to 18 cm
  - ceiba crown and thorns
- Do not put routes or grabs on those.
- Edges are found from geometry as everywhere else. I did not test grabbing them with Kaia.

**Look**
- Some tiny near-coplanar overlaps remain in masonry corners: 0 to 27 per piece, 48 on a two-storey house with an outside stair. The largest found is 0.08 m2, mostly at or below ground beside doorsteps. I saw no flicker in still pictures; motion was not checked.
- A few sliver triangles face the wrong way in house corners (up to about 50 of 63k).
- At the lowest quality, the renderer's own simplification makes far masonry ragged and drops stones. Painted bands on the tower smear at 35 m.
- Comparison pictures with the orrery and the harbour were not made.

**Cost**
- Heavy collision: ceiba, strangler, round tower. Use few of each in one place.
- `Cobble` only for a few square metres.

**Use**
- A third or higher storey of a house has no stair.
- `street` must stay under 20 degrees.
- Breakables, cloth, gates and water jets are not part of the kit.
- `kit.rs` has `#![allow(dead_code)]` because nothing in the game uses it yet. Remove it once the level does.