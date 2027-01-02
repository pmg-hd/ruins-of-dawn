//! The garden: a meadow with a stream, the great ceiba that is hollow and carries the keepers' deck in its crown, and the cave below it,
//! whose water rises each time one of three clay dams gives way.
use super::*;
use super::super::{heights, shapes::Frame3};
use crate::world::SpawnKind;
mod cave;
mod ceiba;
mod meadow;
mod wood;

pub(super) const SUN: Vec3 = vec3(60., 9., 74.);
/// Her camp on the deck in the crown.
pub(super) const CROWN: Vec3 = vec3(67.5, ceiba::DECK, 74.6);
/// Middle of the old well over the cave. The seed basket falls into it.
const WELLHEAD: Vec3 = vec3(57., 16.3, 66.);

/// What moves here. Everything follows from the saved deeds and the seconds since.
#[derive(Default, Clone, Debug)]
pub(super) struct Garden {
    /// Seconds since the cradle was unhooked, the cord cut, each dam broken and the roots filled. Zero: not yet.
    cradle: f32,
    fall: f32,
    clay: [f32; 3],
    bloom: f32,
    /// Height of the water in the cave.
    level: f32,
}
/// The cubs of the meadow: where they lie, and the number of their fight.
const PACK: [(f32, f32); 5] = [(61.4, 76.4), (57.2, 86.4), (63.9, 60.2), (55.2, 58.4), (43.8, 72.3)];
const WAVE: u32 = 80;
/// Long ago.
const DONE: f32 = 1e3;
const CLAYS: [Flag; 3] = [CityClayOne, CityClayTwo, CityClayThree];

#[derive(Default)]
pub(super) struct Works {
    tree: ceiba::Works,
    cave: cave::Works,
}

pub(super) fn sees_cave(eye: Vec3) -> bool {
    cave::seen(eye)
}
/// 1 where only her lamp helps.
pub(super) fn dark(p: Vec3) -> f32 {
    cave::dark(p)
}

impl Part for Garden {
    type Works = Works;
    const GROUND: Quarter = Quarter {
        pads: &[
            // The meadow lies over the cave, and the tree on a mound of its own roots.
            disc(58., 70., 15., 16., 13., Grass),
            disc(72., 72., 13., 17., 7., Grass),
            disc(WELLHEAD.x, WELLHEAD.z, 5.2, 16.3, 3., Floor),
            // The stream: from the spring in the south through the meadow, down the bank in the north and into the reeds.
            disc(47.4, 92.3, 1.3, 20.25, 1.4, Earth),
            disc(47.6, 90.8, 0.8, 18.7, 1.4, Earth),
            disc(47.9, 89.4, 0.9, 17.2, 1.5, Earth),
            plot(48.8, 87.2, 1.2, 1.7, -0.3, 16.15, 1.6, Earth),
            disc(50.2, 84.6, 1.1, 15.72, 1.5, Earth),
            plot(51.6, 77.8, 1.5, 5.4, -0.08, 15.38, 1.5, Earth),
            plot(49.8, 65., 1.2, 6.3, 0.02, 14.82, 1.3, Earth),
            disc(50.2, 57.6, 1.1, 14.75, 1.5, Earth),
            disc(51.1, 55.6, 1., 14.2, 1.5, Earth),
            disc(51.5, 53.7, 1., 13.4, 1.5, Earth),
            disc(52.1, 51.9, 1., 12.6, 1.5, Earth),
            disc(53.2, 50.1, 1., 11.7, 1.5, Earth),
            disc(55., 48.7, 1., 10.7, 1.5, Earth),
            disc(57.2, 47.9, 1., 9.7, 1.5, Earth),
            disc(59.6, 47.6, 1., 8.7, 1.5, Earth),
            disc(62., 47.5, 1., 7.6, 1.5, Earth),
            disc(64.4, 47.4, 1., 6.5, 1.5, Earth),
            disc(67., 47., 2.2, 5.1, 2., Earth),
            // The pool under the cliff, and the gutter in which the fall runs to it.
            disc(90., 56., 9.8, 8.7, 6., Grass),
            plot(98., 57., 4., 1.6, 0., 7.9, 2., Earth),
            disc(90., 56., 4.4, 5.2, 4.6, Earth),
            // The seed house, and the glasshouse.
            plot(38.5, 51.5, 5.4, 5., 0., 15., 4., Earth),
            plot(40.2, 79.4, 3.4, 5.1, 0.18, 16.6, 3., Earth),
        ],
        roads: &[
            Road { pts: &[vec3(46., 16., 64.), vec3(49., 15.9, 65.), vec3(53., 16., 65.4)], half: 1.2, soft: 1.6, cover: Earth },
            Road { pts: &[vec3(62., 16.2, 66.5), vec3(66., 16.7, 62.), vec3(74., 16.2, 57.5), vec3(79., 13.3, 52.5), vec3(83.5, 10.4, 49.6), vec3(87., 8.7, 48.6)], half: 1.3, soft: 3., cover: Earth },
            Road { pts: &[vec3(44., 16., 60.), vec3(41., 15.2, 56.)], half: 1.2, soft: 2.5, cover: Earth },
            Road { pts: &[vec3(42.5, 15.95, 64.), vec3(40.4, 16.1, 69.), vec3(40.6, 16.5, 74.)], half: 1., soft: 2., cover: Earth },
        ],
        cuts: &[],
        holes: &[Shape2::Disc(vec2(WELLHEAD.x, WELLHEAD.z), 2.7)],
        mouths: &[],
        clear: &[
            Shape2::Disc(vec2(72., 72.), 13.),
            Shape2::Disc(vec2(58., 70.), 15.),
            Shape2::Disc(vec2(47., 68.), 15.),
            Shape2::Disc(vec2(90., 56.), 11.),
            Shape2::Disc(vec2(56., 84.), 8.),
            Shape2::Disc(vec2(58., 50.), 9.),
            Shape2::Disc(vec2(41., 79.), 8.),
            Shape2::Disc(vec2(39., 53.), 8.),
        ],
    };
    const KEYS: &'static [Flag] = &[Vine, Basket, GardenRoot];

    fn build(b: &mut Builder) -> Works {
        b.level.rules.joins.push((CLAYS.to_vec(), GardenRoot));
        let cave = cave::build(b);
        let tree = ceiba::build(b);
        meadow::build(b);
        way(b);
        // Stone cubs lie in the grass like all the other statues, until the water is back.
        for (x, z) in PACK {
            let p = land::on_ground(x, z);
            b.spawn(SpawnKind::Cub, p, dir_yaw(WELLHEAD - p), WAVE);
        }
        b.trigger_after(Aabb::new(vec3(42., 13.5, 53.), vec3(70., 22., 92.)), Action::Wake(WAVE), Some(GardenRoot));
        Works { tree, cave }
    }
    fn reset(&mut self, f: &Keys) {
        let since = |k: Flag| if f.contains(&k) { DONE } else { 0. };
        *self = Self { cradle: since(Vine), fall: since(Basket), clay: CLAYS.map(since), bloom: since(GardenRoot), level: cave::goal(f) };
    }
    fn operate(&mut self, a: &mut Act) -> bool {
        if a.key == Vine {
            let w = WELLHEAD;
            a.look.show(vec3(56.6, ceiba::DECK + 4., 80.5), vec3(w.x + 5.5, ceiba::DECK - 1.5, w.z + 2.), 4.6);
        }
        a.done()
    }
    fn tick(&mut self, now: &mut Now) {
        let dt = now.dt;
        let run = |t: &mut f32, key: Flag, f: &Keys| -> bool {
            let fresh = *t == 0. && f.contains(&key);
            if f.contains(&key) { *t += dt }
            fresh
        };
        let was = self.cradle;
        run(&mut self.cradle, Vine, now.flags);
        if was < ceiba::SLIDE && self.cradle >= ceiba::SLIDE {
            now.ev.push(Event::Sfx(Sfx::Lever, ceiba::cradle(self.cradle).0));
        }
        let was = self.fall;
        if run(&mut self.fall, Basket, now.flags) {
            now.ev.push(Event::Sfx(Sfx::Slip, ceiba::cradle(DONE).0));
            now.look.show(WELLHEAD + vec3(-8.6, 5.4, -7.4), WELLHEAD + Y * 1.2, 3.8);
        }
        if was < ceiba::DROP && self.fall >= ceiba::DROP {
            now.ev.extend([Event::Sfx(Sfx::Splinter, WELLHEAD), Event::Sfx(Sfx::HardLand, WELLHEAD), Event::Shake(0.5), Event::Rumble(0.5, 0.4)]);
            for k in 0..5 {
                let d = yaw_dir(k as f32 * 1.3) * 1.5;
                now.ev.push(Event::Burst(Burst::Dust, WELLHEAD + d, d * 0.6 + Y));
            }
        }
        for (k, key) in CLAYS.into_iter().enumerate() {
            if run(&mut self.clay[k], key, now.flags) {
                let (at, out) = cave::dam(k);
                now.ev.extend([Event::Sfx(Sfx::Shatter, at), Event::Sfx(Sfx::HardLand, at), Event::Shake(0.35), Event::Rumble(0.5, 0.5)]);
                for i in 0..4 {
                    now.ev.push(Event::Burst(Burst::Dust, at + Y * (0.5 + 0.5 * i as f32), out * 1.6 + Y * 0.4));
                }
            }
        }
        let goal = cave::goal(now.flags);
        // It starts when the first of it has come through the gallery.
        if self.clay.iter().all(|t| *t == 0. || *t > 1.2) {
            self.level += (goal - self.level).clamp(0., 0.5 * dt);
        }
        if self.bloom == 0. && now.flags.contains(&GardenRoot) && self.level >= goal {
            now.look.show(vec3(44., 22., 60.), vec3(72., 40., 72.), 5.2);
            now.ev.push(Event::Sfx(Sfx::Relic, now.player));
            self.bloom = dt;
        } else if self.bloom > 0. {
            self.bloom += dt;
        }
    }
    fn pose(&self, w: &Works, time: f32, _f: &Keys, put: &mut dyn FnMut(Piece, Vec3, Quat)) {
        ceiba::pose(&w.tree, self, time, put);
        cave::pose(&w.cave, self, time, put);
    }
    fn swell(&self, w: &Works, pool: usize) -> f32 {
        if w.cave.pools.contains(&pool) { self.level - cave::FULL } else { 0. }
    }
    fn lights(&self, all: &mut Vec<PointLight>, _f: &Keys) {
        cave::lights(self, all);
    }
    fn air(&self, frame: &mut Frame, _f: &Keys) {
        cave::air(self, frame);
        ceiba::air(self, frame);
    }
    fn falls(&self, w: &Works, _time: f32, _f: &Keys, emit: &mut dyn FnMut(usize, Mat4, terrain::Waterfall)) {
        cave::falls(&w.cave, self, emit);
    }
    fn objective(f: &Keys) -> Option<&'static str> {
        [(Basket, "objective.roots_ceiba"),
            (GardenRoot, "objective.roots_dams")]
            .into_iter()
            .find(|(key, _)| !f.contains(key))
            .map(|(_, text)| text)
    }
}

/// The way through this part, for the tests that measure every move of it.
fn way(b: &mut Builder) {
    use {crate::world::level::build::Move::*, ceiba::deg};
    let on = |x: f32, z: f32| land::on_ground(x, z);
    b.start_route(on(44., 62.));
    b.go(Walk, on(47.2, 64.));
    for (x, y, z) in [(48.55, 15.62, 64.6), (49.7, 15.62, 65.05), (50.8, 15.66, 64.85), (51.85, 15.97, 65.1)] {
        b.go(Jump, vec3(x, y, z));
    }
    b.start_route(on(53.6, 72.));
    for (x, z) in [(54.3, 72.6), (57.1, 76.4), (60.5, 81.2), (62.6, 83.)] {
        b.go(Walk, on(x, z));
    }
    // Up the root and from shelf to shelf.
    b.start_route(ceiba::on(deg(-58.), 5.8, 21.25));
    b.go(Jump, ceiba::on(deg(-86.), 5.6, 22.4));
    b.go(Walk, ceiba::on(deg(-94.), 5.4, 22.4));
    b.go(Grab, ceiba::on(deg(-112.), 5.8, ceiba::CELLAR));
    b.go(Mantle, ceiba::on(deg(-119.), 5.4, ceiba::CELLAR));
    b.go(Grab, ceiba::on(deg(-130.), 5., 27.2));
    b.go(Shimmy, ceiba::on(deg(-187.), 5., 27.2));
    b.go(Drop, ceiba::on(deg(-194.), 5.6, ceiba::CELLAR));
    b.go(Walk, ceiba::on(deg(-210.), 4., ceiba::CELLAR));
    b.go(Walk, ceiba::on(deg(-20.), 0.6, ceiba::CELLAR));
    // In the hollow.
    b.go(Grab, ceiba::on(deg(-20.), 1.9, 27.3));
    b.go(Mantle, ceiba::on(deg(-20.), 2.4, 27.3));
    b.go(Grab, ceiba::on(deg(-96.), 1.9, 29.8));
    b.go(Mantle, ceiba::on(deg(-104.), 2.5, 29.8));
    b.go(Vines, ceiba::on(deg(-112.), 2.9, ceiba::SILL));
    b.go(Walk, ceiba::on(deg(-112.), 5.6, ceiba::SILL));
    b.leg(Swing, ceiba::on(deg(-112.), 11.6, 37.5), ceiba::RING);
    b.start_route(ceiba::on(deg(-151.5), 9.9, 37.78));
    b.go(Walk, ceiba::on(deg(-152.), 7.8, 38.25));
    b.go(Grab, ceiba::on(deg(-152.), 6.7, ceiba::DECK));
    b.go(Mantle, ceiba::on(deg(-152.), 5.9, ceiba::DECK));
    // Down in the cave, gallery after gallery on the risen water, and out by the taproot.
    b.start_route(vec3(43.4, 3.8, 71.));
    b.go(Walk, vec3(40.4, 3.8, 67.6));
    b.leg(Grab, vec3(68.2, 6.2, 72.6), vec3(69., 8.13, 72.6));
    b.leg(Mantle, vec3(69., 8.13, 72.6), vec3(69.9, 8.1, 72.6));
    b.leg(Grab, vec3(57., 9.2, 81.6), vec3(57., 10.93, 82.35));
    b.leg(Mantle, vec3(57., 10.93, 82.35), vec3(57., 10.9, 83.2));
    b.leg(Vines, vec3(55., 11.7, 66.), vec3(54.9, WELLHEAD.y, 66.));
}

/// What this part is made of, in triangles: for looking up where the cost is.
#[test]
#[ignore = "prints a table"]
fn weigh() {
    let level = crate::world::level::build(crate::chapter::Chapter::Roots);
    let mut all: std::collections::BTreeMap<String, (usize, usize)> = Default::default();
    for c in &level.chunks {
        for (m, g) in &c.model {
            if g.verts.is_empty() { continue }
            let mid = g.verts.iter().map(|v| Vec3::from(v.pos)).sum::<Vec3>() / g.verts.len() as f32;
            let here = (30. ..112.).contains(&mid.x) && (46. ..112.).contains(&mid.z);
            let e = all.entry(format!("{} {m:?}", if here { "garden" } else { "elsewhere" })).or_default();
            e.0 += 1;
            e.1 += g.idx.len() / 3;
        }
    }
    for (_, t) in &level.thickets { println!("thicket {} {}", t.center, t.reeds.len()); }
    for (k, (n, t)) in all { println!("{k:28} {n:5} {t:8}"); }
}
