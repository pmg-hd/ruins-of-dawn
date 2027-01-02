# Encounters

What the enemies can do, and how a level makes use of it. The rules that every level has to meet are in [Pillars](Pillars.md#enemies). The code is in `src/enemies`, and the builders in `src/world/level/skirmish.rs`.

## Who there is

Seconds are continuous fire with the pistols and every shot on target, measured by `enemies::tests::wits`. Nobody plays like that, so a fight takes longer.

| `SpawnKind` | Health | Seconds | Role | Habit of its own |
|---|---:|---:|---|---|
| `Sentinel` | 240 | 3.8 | Presses | Jumps aside under fire, falls back once when it is badly hurt, throws a pot of embers |
| `Archer` | 170 | 2.7 | Shoots from afar | Hides while it draws, comes out somewhere else, does not shoot through a friend |
| `Brute` | 620 and a shield of 220 | | Holds a passage | Slow. Its shield breaks under blows |
| `Warrior` | 200 and a shield of 100 | | Presses in a group | Spreads around her with the others |
| `Stalker` | 160 | 2.9 | Flushes her out | Fast, weaves on its way, goes for her side and dodges early |
| `Spider` | 120 | 1.7 | Ambush from above | Hangs by its thread in sight, trembles, comes down. On a floor without a roof it waits on the ground |
| `Thug` | 270 | 4.2 | Presses (people) | Like the sentinel |
| `Gunner` | 190 | 3.0 | Shoots from afar (people) | Like the archer |
| `Hound`, `Cub` | 110, 50 | | Chases | Circles and bites |
| `Captain` | 2200 | 67 | Boss | One of a kind |

Small fauna (rats, bats, beetles and the little spiders of `nest.rs`) is always visible in its place, warns 0.8 s before it moves and takes several hits.

## What they all know

- **Cover.** Nothing has to be marked. They find solid cover by themselves, run to it when they are hurt and give it up when Kaia comes around.
- **Dug in.** Whoever stays behind a wall or out of reach for 2.6 s gets a pot of embers. The ground shows where it lands. It needs 5 to 21 m and an open arc, so a low roof protects from it.
- **The way round.** Without a view of her they look for a way over the floor, up to about 20 m. They do not climb or jump: a place that only Kaia can reach is safe from blades, not from arrows or pots.
- **Turns.** Two attack at a time, three when six or more are after her. The others move around her. After a hit, nobody starts a new attack for 1.3 s.
- **The hook.** In a fight it pulls the lighter ones over to Kaia: everybody but brutes, captains, bosses and whoever still has his shield. Archers and gunners are its best prey. It needs a free way with a floor all along, and at most 3 m from above or 1.5 m from below. A gap, a parapet or a brute in between keeps a shooter safe from it, and so does a low wall he stands behind or a comrade squarely in front of him. Each of them falls for it once in 12 s.
- **Company.** Whoever belongs to a zone joins the fight when another of the same zone is in it, up to 26 m away. Put enemies who should ignore each other into different zones.

## Nobody out of nothing

- A guard stands in its place, in one piece, from the moment the level loads. Give it something to look at with `Builder::sentry` and a `Watch`.
- People called by a later wave run in from a place that she cannot see, if there is one. **Build that place**: a side street, a doorway, the back of a wall 8 to 20 m from their spawn. Without it they start running where they stand.
- Stone without a post lies there as a heap and gets up. Leave the heap in view on the way in.
- A `Spider` attacks whoever comes near, called or not. In a big fight its wave only says when it comes down by itself.
- A `Spider` needs a roof above it to hang from. Check from the entrance that the thread can be seen.

## A fight against many

```rust
b.horde(place, &[
    (21, &[(Sentinel, p0), (Sentinel, p1), (Archer, p2), (Stalker, p3)]),
    (22, &[(Warrior, p4), (Warrior, p5), (Stalker, p6), (Archer, p7)]),
], Some(Flag::YardShut), Flag::YardWon);
```

- Each wave needs a zone number that nothing else in the level uses. `seals` shuts a gate while it lasts, and `won` is set at the end. Both are flags of the level. The seal only works if a gate has it as its `shut_when`.
- From four enemies on, the next wave comes when one is left.
- New spawns go **after** the existing ones, and the order of the old ones stays: saved games remember the fallen by their place in the list. That list holds **64** per level.
- Mix three roles. Sentinels only are a queue, archers only are a shooting range.
- Leave room: about 25 m across for three waves, two medkits in sight and no dead end without a second way out.

## A fight with cover

`ruined_cover(mat, at, yaw, long, tall, seed)` is what is left of a wall, and `rock_cover(at, yaw, long, tall, seed)` an outcrop for open country. Low cover (1.06 m) hides Kaia when she crouches and lets her shoot over it. Tall cover (2.3 m) only serves near its ends.

- Cover on both sides, 6 to 12 m apart, turned a little so that there is a flank to take.
- Archers and gunners at the back with cover of their own, a stalker or a spider to get her out, and a way around or above for whoever looks for it.
- Cover that breaks does not exist yet.

## Try it

- `cargo test --release enemies::` covers the habits one by one.
- `cargo test --release three_waves_between_walls` plays a yard with cover against 13 enemies in three waves. `yard()` in `src/game/ring.rs` is the example to copy.
- `RING=dist/yard RING_CAST=yard cargo test --release game::ring::film -- --ignored` films it.
- In a [route](routes/README.md), `fight <frames> rout` fights until nobody is after her any more. Fights are longer than they used to be: give them time rather than a fixed count.
