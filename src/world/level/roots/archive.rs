//! The archive behind the southern wall, and the well that it guards: the court with its front, the hall with the three names, the gallery
//! that winds down around the well, the ring of the jaguar, and the rim of the forest where the water carries her.
use super::*;
use kit::*;
use std::f32::consts::PI;
use crate::world::level::shapes::Frame3;

mod court;
mod hall;
mod rim;
mod stone;
#[cfg(test)]
mod tests;
mod well;

/// Floors of the archive, and its roof.
const G: f32 = 24.;
const F1: f32 = 30.4;
const F2: f32 = 38.;
const F3: f32 = 46.;
const ROOF: f32 = 50.;
/// Its front, and the hall inside: half its width, its northern and its southern wall.
const FRONT: f32 = 104.;
const WIDE: f32 = 13.;
const NORTH: f32 = 109.;
const SOUTH: f32 = 136.;
/// Guardians: the court, the floor of the hall in two waves, the first gallery, the ring.
const ZONES: [u32; 5] = [100, 101, 102, 103, 104];

#[derive(Default, Clone, Debug)]
pub(super) struct Archive {
    /// How far each work has got, 0..1.
    door: f32,
    bridge: f32,
    wheel: f32,
    shutters: f32,
    cap: f32,
    gate: f32,
    flood: f32,
    water: f32,
    lift: hall::Lift,
    /// Whether the names were there a moment ago, so that a new one is noticed.
    known: [bool; 4],
    /// She has seen the city from the terrace.
    seen: bool,
}
#[derive(Default)]
pub(super) struct Works {
    court: court::Court,
    hall: hall::Hall,
    well: well::Shaft,
}
const NAMES: [Flag; 4] = [Wave, LeafStone, NamesLift, CitySeal];

fn ease(t: f32) -> f32 {
    terrain::smooth(0., 1., t)
}
fn run(t: &mut f32, on: bool, dt: f32, seconds: f32) -> bool {
    let old = *t;
    *t = (*t + if on { dt } else { -dt } / seconds).clamp(0., 1.);
    old < 1. && *t >= 1.
}

impl Part for Archive {
    type Works = Works;
    const GROUND: Quarter = Quarter {
        pads: &[
            plot(0., 82., 19., 21., 0., G, 6., Grass),
            plot(0., 120., 17.6, 18., 0., G, 1.5, Floor),
            // The rim around the well, the clearing in the south and the place above the archive.
            disc(0., 166., 27., RIM_PATH, 9., Grass),
            disc(0., 192., 11., RIM_PATH, 14., Grass),
            disc(0., 136., 8., RIM_PATH, 5., Grass),
        ],
        roads: &[Road { pts: rim::PATH, half: 1.5, soft: 7., cover: Earth }],
        cuts: &[],
        holes: &[],
        mouths: &[Aabb { lo: vec3(-16.4, 18., 104.), hi: vec3(16.4, 50.4, 140.) }],
        clear: &[Shape2::Box(vec2(0., 82.), vec2(19., 21.), 0.), Shape2::Box(vec2(0., 114.), vec2(20., 14.), 0.), Shape2::Disc(vec2(0., 166.), 25.), Shape2::Disc(vec2(0., 135.), 11.)],
    };
    const KEYS: &'static [Flag] = &[Brake, Globe, Wave, LeafStone, NamesLift, Sleeve, WellCap, CitySeal];
    fn build(b: &mut Builder) -> Works {
        let court = court::build(b);
        let hall = hall::build(b);
        let well = well::build(b);
        rim::build(b);
        hall::way(b);
        well::way(b);
        rim::way(b);
        Works { court, hall, well }
    }
    fn reset(&mut self, f: &Keys) {
        let on = |k: Flag| if f.contains(&k) { 1. } else { 0. };
        *self = Self {
            door: on(Brake),
            bridge: on(Wave),
            wheel: on(LeafStone),
            shutters: on(NamesLift),
            cap: on(WellCap),
            gate: on(CitySeal),
            flood: on(CitySeal),
            water: on(AllWards),
            lift: Default::default(),
            known: NAMES.map(|k| f.contains(&k)),
            seen: false,
        };
    }
    fn operate(&mut self, a: &mut Act) -> bool {
        match a.key {
            Brake => a.look.show(vec3(-7.6, 27.4, 88.), vec3(0.8, 28.6, FRONT), 5.),
            WellCap => {}
            CitySeal => {
                a.flags.insert(CitySeal);
                a.ev.extend([Event::Sfx(Sfx::Relic, a.at), Event::Burst(Burst::Magic, a.at + Y, Y), Event::Shake(0.5), Event::Rumble(0.5, 1.2)]);
                return true;
            }
            _ => {}
        }
        a.done()
    }
    fn tick(&mut self, n: &mut Now) {
        let now = NAMES.map(|k| n.flags.contains(&k));
        for (k, on) in now.into_iter().enumerate() {
            if on && !self.known[k] {
                match k {
                    0 => n.look.show(vec3(-12.2, 34.4, 117.5), vec3(-4.6, 32., 127.), 5.2),
                    1 => n.look.show(vec3(11.6, 41.4, 117.2), vec3(3.4, 38., 126.), 4.6),
                    2 => n.look.show(vec3(-9.4, 40.6, 127.5), vec3(1.5, 42.5, 109.), 4.6),
                    _ => {}
                }
            }
        }
        self.known = now;
        if now[3] && !self.seen && n.player.distance(rim::TERRACE) < 3.4 {
            self.seen = true;
            n.look.show(vec3(-3.5, 68., 127.), vec3(1., 14., 5.), 5.5);
        }
        let dt = n.dt;
        let heavy = |n: &mut Now, at: Vec3| n.ev.extend([Event::Sfx(Sfx::HardLand, at), Event::Burst(Burst::Dust, at, Y), Event::Shake(0.35), Event::Rumble(0.35, 0.3)]);
        if run(&mut self.door, now_has(n, Brake), dt, 4.2) {
            heavy(n, vec3(0., G + 0.5, FRONT - 1.));
        }
        if run(&mut self.bridge, now[0], dt, 4.) {
            heavy(n, vec3(-9., F1, 123.5));
        }
        if run(&mut self.wheel, now[1], dt, 3.4) {
            heavy(n, hall::WHEEL.with_y(F2));
        }
        run(&mut self.shutters, now[2], dt, 2.6);
        if run(&mut self.cap, now_has(n, WellCap), dt, 3.) {
            heavy(n, vec3(4., F3, SOUTH + 1.));
        }
        let shut = now_has(n, JaguarSealed) && !now_has(n, JaguarFallen) || now[3];
        if shut && self.gate == 0. && !now[3] {
            // The guardian of the well gets up. Any move of hers ends this view.
            n.look.show(vec3(-4.6, 33.3, 170.5), vec3(0.6, 34.2, 158.), 3.);
        }
        if run(&mut self.gate, shut, dt, 1.1) {
            heavy(n, well::gate());
        }
        // The water waits until the gate is down.
        run(&mut self.flood, now[3] && self.gate > 0.9, dt, 24.);
        run(&mut self.water, now_has(n, AllWards), dt, 6.);
        self.lift.tick(now[2], n);
    }
    fn pose(&self, w: &Works, time: f32, f: &Keys, put: &mut dyn FnMut(Piece, Vec3, Quat)) {
        court::pose(&w.court, self, f, put);
        hall::pose(&w.hall, self, time, f, put);
        well::pose(&w.well, self, time, f, put);
    }
    fn ride(&self, m: &Mover) -> Option<Vec3> {
        (m.requires == Some(NamesLift)).then(|| m.a.lerp(m.b, self.lift.at()))
    }
    fn swell(&self, w: &Works, pool: usize) -> f32 {
        if w.well.pool == Some(pool) { self.level() - well::FULL } else { 0. }
    }
    fn objective(f: &Keys) -> Option<&'static str> {
        if !f.contains(&ArchivePower) {
            return None;
        }
        [(Brake, "objective.roots_archive"),
            (NamesLift, "objective.roots_names"),
            (WellCap, "objective.roots_cap"),
            (JaguarFallen, "objective.roots_jaguar"),
            (CitySeal, "objective.roots_seal")]
            .into_iter()
            .find(|(key, _)| !f.contains(key))
            .map(|(_, text)| text)
            .or(Some("objective.roots_flower"))
    }
    fn lights(&self, all: &mut Vec<PointLight>, f: &Keys) {
        hall::lights(self, all, f);
    }
    fn air(&self, frame: &mut Frame, f: &Keys) {
        hall::air(self, frame, f);
        well::air(self, frame, f);
    }
    fn sky(&self, env: &mut Environment, p: Vec3, f: &Keys) {
        if f.contains(&CitySeal) {
            rim::evening(env);
        } else if p.z > NORTH - 2. && p.z < SOUTH + 9. && p.x.abs() < WIDE + 4. && p.y < ROOF {
            // Inside only the windows let the day in.
            env.ambient *= if f.contains(&NamesLift) { 0.8 } else { 0.62 };
            env.fog_density = 0.006;
        }
    }
    fn falls(&self, w: &Works, time: f32, _f: &Keys, emit: &mut dyn FnMut(usize, Mat4, terrain::Waterfall)) {
        court::falls(&w.court, self, time, emit);
        hall::falls(&w.hall, self, time, emit);
        well::falls(&w.well, self, time, emit);
    }
}
fn now_has(n: &Now, k: Flag) -> bool {
    n.flags.contains(&k)
}
impl Archive {
    /// Where the water in the well stands.
    fn level(&self) -> f32 {
        let t = self.flood;
        land::WELL.y - 0.6 + (well::FULL - land::WELL.y + 0.6) * (t + 0.5 * t * (1. - t) * (1. - t) * 0.5)
    }
}
