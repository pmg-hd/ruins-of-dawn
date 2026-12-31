//! Optional dry encounters. Only the selection and irreversible events cross
//! a checkpoint. Movement, a missed attack and the warning always start clean.
use super::{
    forge::{Forge, Paint, Solid, at, turn},
    *,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
pub(crate) enum Group {
    #[default]
    Quiet,
    Rats,
    Bats,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default)]
pub(crate) struct Pocket {
    pub group: Group,
    pub disturbed: bool,
    pub fallen: u8,
    pub retired: u8,
}

impl Pocket {
    pub fn shed(slot: usize, run: u32) -> Self {
        let mut rng = crate::world::terrain::Rng::new(0x7651 ^ (slot as u32).rotate_left(16) ^ run);
        let value = rng.unit();
        let group = if value < 0.65 {
            Group::Rats
        } else if value < 0.85 {
            Group::Bats
        } else {
            Group::Quiet
        };
        #[cfg(any(test, debug_assertions))]
        let group = match std::env::var("SHED").as_deref() {
            Ok("rats") => Group::Rats,
            Ok("bats") => Group::Bats,
            Ok("quiet") => Group::Quiet,
            _ => group,
        };
        Self { group, ..Default::default() }
    }
}

const FIRST: u32 = 16_384;
const Y: Vec3 = Vec3::Y;

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
enum Phase {
    #[default]
    Rest,
    Approach,
    Warn,
    Strike,
    Recover,
    Retreat,
}

#[derive(Default, Clone, Copy)]
struct Animal {
    phase: Phase,
    at: Vec3,
    origin: Vec3,
    dir: Vec3,
    t: f32,
    lost: f32,
    misses: u8,
    touched: bool,
}

impl Animal {
    fn begin(&mut self, phase: Phase) {
        self.t = 0.;
        self.origin = self.at;
        self.phase = phase;
    }
}

#[derive(Default)]
pub(super) struct Nest {
    pub state: Option<Pocket>,
    pair: [Animal; 2],
    active: Option<usize>,
    cooldown: f32,
    ready: f32,
    age: f32,
    models: Option<[MeshId; 4]>,
}

fn home(i: usize, bat: bool) -> Vec3 {
    if bat { vec3(-30.5 + i as f32 * 1.3, 10.48, 44.) } else { vec3(-29.2, 0.19, 45.3 + i as f32 * 3.85) }
}
fn shelter(p: Vec3) -> bool {
    (-34.7..-28.3).contains(&p.x)
        && (44.65..50.35).contains(&p.z)
        && p.y.abs() < 0.18
        && (p - vec3(-36.4, 0., 51.)).length() > 4.
        && (p - vec3(-33.4, 0., 52.)).length() > 4.
}

impl Nest {
    pub fn load(&mut self, gpu: &Gpu, r: &mut Renderer) {
        let mat = r.add_material(gpu, &Material { outline: 0.002, shade: vec3(0.66, 0.59, 0.74), ..Default::default() });
        self.models = Some([rat(), bat(), wing(), tail()].map(|f| r.add_mesh(gpu, &f.build(mat, mat))));
    }
    pub fn restore(&mut self, state: Option<Pocket>) {
        let bat = state.is_some_and(|s| s.group == Group::Bats);
        self.state = state;
        self.pair = std::array::from_fn(|i| Animal { at: home(i, bat), dir: -Vec3::X, ..Default::default() });
        (self.ready, self.cooldown, self.active) = (0., 0., None);
    }
    pub fn targets(&self, out: &mut Vec<Target>) {
        let Some(s) = self.state else { return };
        for (i, a) in self.pair.iter().enumerate() {
            if !matches!(a.phase, Phase::Rest | Phase::Retreat) && s.fallen & (1 << i) == 0 {
                out.push(Target { id: FIRST + i as u32, pos: a.at, radius: 0.31, hp: 1., boss: false });
            }
        }
    }
    pub fn advance(&mut self, dt: f32, p: Vec3, manual: bool, docked: bool, ph: &Physics, ev: &mut Vec<Event>) {
        let Some(s) = &mut self.state else { return };
        let bat = s.group == Group::Bats;
        if s.group == Group::Quiet || (s.fallen | s.retired) == 3 && self.pair.iter().all(|a| a.phase == Phase::Rest) {
            return;
        }
        if !shelter(p) && self.pair.iter().all(|a| a.phase == Phase::Rest) {
            self.ready = 0.;
            return;
        }
        self.age += dt;
        let here = shelter(p) && (!bat || docked);
        self.ready = if manual && here { self.ready + dt } else { 0. };
        self.cooldown -= dt;
        let mut hit = 0;
        ev.retain(|e| {
            if let Event::HitEnemy { id, .. } = *e
                && (FIRST..FIRST + 2).contains(&id)
            {
                hit |= 1 << (id - FIRST);
                return false;
            }
            true
        });
        if hit != 0 {
            self.active = None;
            self.cooldown = 1.35;
        }
        for (i, a) in self.pair.iter_mut().enumerate() {
            let bit = 1 << i;
            if s.fallen & bit != 0 {
                continue;
            }
            if hit & bit != 0 && !matches!(a.phase, Phase::Rest | Phase::Retreat) {
                s.fallen |= bit;
                ev.push(Event::Sfx(Sfx::Rustle, a.at));
                ev.push(Event::Burst(Burst::Dust, a.at, Y));
                ev.push(Event::EnemyDied(FIRST + i as u32));
                a.begin(Phase::Rest);
                continue;
            }
            let perch = home(i, bat);
            let height = if bat { 1.22 } else { 0.19 };
            let pos = p.with_y(height);
            let sight = p + Y * 1.12 - a.at;
            let seen = here && ph.ray(a.at, sight, (sight.length() - 0.18).max(0.)).is_none();
            a.lost = if seen { 0. } else { a.lost + dt };
            a.t += dt;
            if a.phase != Phase::Rest && a.phase != Phase::Retreat && (!here || a.lost >= 3. || hit != 0 || !manual && a.phase == Phase::Warn) {
                if self.active == Some(i) {
                    self.active = None;
                    self.cooldown = 1.2;
                }
                a.begin(Phase::Retreat);
            }
            match a.phase {
                Phase::Rest if self.ready > 0.35 && seen && s.retired & bit == 0 => {
                    s.disturbed = true;
                    a.begin(Phase::Approach);
                    ev.push(Event::Sfx(if bat { Sfx::Flutter } else { Sfx::Rustle }, a.at));
                    ev.push(Event::Burst(Burst::Dust, a.at, Y));
                }
                Phase::Rest => {}
                Phase::Retreat => {
                    a.at = a.at.move_towards(perch, dt * if bat { 5. } else { 2.6 });
                    if a.at == perch {
                        a.begin(Phase::Rest);
                    }
                }
                Phase::Approach => {
                    let d = pos - a.at;
                    a.dir = d.with_y(0.).normalize_or_zero();
                    let gap = if bat { 3.5 } else { 1.75 };
                    if d.length() > gap {
                        a.at = a.at.move_towards(pos, dt * if bat { 4.6 } else { 1.65 });
                    } else if seen && self.active.is_none() && self.cooldown < 0. && self.ready > 0.35 {
                        self.active = Some(i);
                        a.touched = false;
                        a.begin(Phase::Warn);
                        ev.push(Event::Sfx(if bat { Sfx::Flutter } else { Sfx::Rustle }, a.at));
                    } else {
                        a.at = a.at.move_towards(perch.with_y(height), dt * 0.63);
                    }
                }
                Phase::Warn => {
                    let t = a.t / if bat { 1.3 } else { 0.7 };
                    if bat {
                        let angle = t * std::f32::consts::TAU;
                        a.at = a.origin + Y * (angle.sin() * 0.38) + a.dir.cross(Y) * (angle.cos() - 1.) * 0.4;
                    }
                    if t >= 1. {
                        a.at = a.at.with_y(height);
                        a.begin(Phase::Strike);
                    }
                }
                Phase::Strike => {
                    let k = (a.t / if bat { 0.50 } else { 0.36 }).min(1.);
                    let next = a.origin + a.dir * (k * if bat { 4. } else { 2. });
                    if shelter(next.with_y(0.)) {
                        a.at = next;
                    }
                    if !a.touched && a.at.distance(pos) < 0.58 && seen && manual {
                        ev.push(Event::HurtPlayer { amount: 0.03, from: a.at, melee: None });
                        a.touched = true;
                    }
                    if k >= 1. {
                        self.active = None;
                        self.cooldown = 1.3;
                        if !a.touched {
                            a.misses += 1;
                        }
                        a.begin(Phase::Recover);
                    }
                }
                Phase::Recover => {
                    if a.t > if bat { 1.8 } else { 1.35 } {
                        if bat && a.misses >= 2 {
                            s.retired |= bit;
                            a.begin(Phase::Retreat);
                        } else {
                            a.begin(Phase::Approach);
                        }
                    }
                }
            }
        }
    }

    pub fn draw(&self, f: &mut Frame) {
        let (Some(s), Some([rat, bat, wing, tail])) = (self.state, self.models) else { return };
        if s.group == Group::Quiet || f.camera.eye.distance_squared(home(0, false)) > 32. * 32. {
            return;
        }
        for (i, a) in self.pair.iter().enumerate() {
            if s.fallen & (1 << i) != 0 {
                continue;
            }
            let t = self.age + i as f32 * 0.79;
            let bird = s.group == Group::Bats;
            let rest = a.phase == Phase::Rest;
            let bob = if rest {
                0.
            } else if bird {
                (t * 9.).sin() * 0.066
            } else {
                (t * 21.).sin().abs() * 0.044
            };
            let root = Mat4::from_rotation_translation(Quat::from_rotation_y(dir_yaw(a.dir)), a.at + Y * bob);
            let tilt = if bird && rest {
                180.
            } else if a.phase == Phase::Warn {
                -15.
            } else {
                0.
            };
            let xf = root * turn(tilt, 0., 0.);
            f.draws.push(Draw::new(if bird { bat } else { rat }, xf));
            if bird {
                for side in [-1., 1.] {
                    let flap = if rest { 66. } else { (t * 23.).sin() * 46. };
                    f.draws.push(Draw::new(wing, xf * Mat4::from_scale(vec3(side, 1., 1.)) * turn(0., 0., flap)));
                }
            } else {
                f.draws.push(Draw::new(tail, root * at(0., -0.05, -0.22) * turn(0., (t * 6.).sin() * 22., 0.)));
            }
        }
        if let Some(i) = self.active
            && self.pair[i].phase == Phase::Warn
        {
            f.particles.push(Particle {
                pos: self.pair[i].at + Y * 0.46,
                size: 0.18,
                rot: 0.,
                color: vec4(1., 0.56, 0.16, 0.97),
                sprite: Sprite::Soft,
                additive: true,
                stretch: Vec3::ZERO,
            });
        }
    }
}

const FUR: Paint = Paint::new(0.49, 0.35, 0.30);
const EAR: Paint = Paint::new(0.91, 0.56, 0.48);
const INK: Paint = Paint::new(0.18, 0.15, 0.23);
const CREAM: Paint = Paint::new(0.94, 0.80, 0.65);

fn ball(f: &mut Forge, p: Vec3, size: Vec3, col: Paint) {
    let shape = Solid::loft(9, &[(-0.98, 0.18, 0.18), (-0.59, 0.82, 0.82), (0., 1., 1.), (0.59, 0.82, 0.82), (0.98, 0.18, 0.18)]);
    f.lit(shape, Mat4::from_scale_rotation_translation(size, Quat::IDENTITY, p), 0., col);
}
fn rat() -> Forge {
    let mut f = Forge::default();
    ball(&mut f, Vec3::ZERO, vec3(0.176, 0.174, 0.31), FUR);
    ball(&mut f, vec3(0., 0.04, 0.23), vec3(0.14, 0.147, 0.19), FUR);
    ball(&mut f, vec3(0., 0.01, 0.37), vec3(0.091, 0.075, 0.097), CREAM);
    ball(&mut f, vec3(0., 0.027, 0.46), Vec3::splat(0.031), EAR);
    for s in [-1., 1.] {
        ball(&mut f, vec3(0.119 * s, 0.165, 0.19), vec3(0.076, 0.089, 0.032), EAR);
        ball(&mut f, vec3(0.094 * s, 0.098, 0.334), Vec3::splat(0.03), INK);
        for z in [-0.14, 0.16] {
            ball(&mut f, vec3(0.09 * s, -0.144, z), vec3(0.064, 0.04, 0.093), EAR);
        }
    }
    f
}
fn tail() -> Forge {
    let mut f = Forge::default();
    let shape = Solid::loft(6, &[(0., 0.032, 0.032), (0.41, 0.011, 0.011)]);
    f.lit(shape, turn(-102., 0., 0.), 0., EAR);
    f
}
fn bat() -> Forge {
    let mut f = Forge::default();
    ball(&mut f, Vec3::ZERO, vec3(0.121, 0.164, 0.139), INK);
    ball(&mut f, vec3(0., 0.047, 0.105), vec3(0.106, 0.104, 0.08), FUR);
    for s in [-1., 1.] {
        let ear = Solid::loft(6, &[(0., 0.069, 0.034), (0.14, 0.008, 0.008)]);
        f.lit(ear, at(0.064 * s, 0.11, 0.068) * turn(0., 0., -s * 15.), 0., EAR);
        ball(&mut f, vec3(0.052 * s, 0.065, 0.171), Vec3::splat(0.021), CREAM);
    }
    f
}
fn wing() -> Forge {
    let mut f = Forge::default();
    for (x, z, w, h, a) in [(0.16, -0.021, 0.135, 0.165, 0.), (0.32, 0.08, 0.15, 0.136, -0.34), (0.52, 0.057, 0.12, 0.086, 0.6)] {
        let membrane = Solid::block(vec3(w, 0.012, h), vec2(0.9, 0.91));
        f.lit(membrane, at(x, 0., z) * turn(0., a * 57.29578, 0.), 0.006, Paint::new(0.29, 0.23, 0.36));
    }
    f
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shed_waits_for_control_and_remembers_each_member() {
        let ph = Physics::new();
        let p = vec3(-31., 0., 47.);
        let dt = 1. / 60.;
        for group in [Group::Bats, Group::Rats, Group::Quiet] {
            let mut nest = Nest::default();
            nest.restore(Some(Pocket { group, ..Default::default() }));
            let mut ev = vec![];
            for _ in 0..240 {
                nest.advance(dt, p, group == Group::Bats, false, &ph, &mut ev);
            }
            assert!(ev.is_empty() && !nest.state.unwrap().disturbed);
            let mut damage = vec![];
            for frame in 0..720 {
                nest.advance(dt, p, true, true, &ph, &mut ev);
                for e in ev.drain(..) {
                    if let Event::HurtPlayer { amount, .. } = e {
                        assert_eq!(amount, 0.03);
                        damage.push(frame);
                    }
                }
                assert!(nest.pair.iter().filter(|a| matches!(a.phase, Phase::Strike | Phase::Warn)).count() <= 1);
            }
            if group == Group::Quiet {
                assert!(damage.is_empty());
                continue;
            }
            assert!(damage.len() >= 2 && damage.windows(2).all(|w| w[1] - w[0] >= 72), "{group:?} {damage:?}");
            ev.push(Event::HitEnemy { id: FIRST, amount: 1., at: p, dir: Y });
            nest.advance(dt, p, true, true, &ph, &mut ev);
            assert!(ev.iter().any(|e| matches!(e, Event::EnemyDied(FIRST))));
            let saved = serde_json::to_vec(&nest.state).unwrap();
            nest.restore(serde_json::from_slice(&saved).unwrap());
            assert_eq!(nest.state.unwrap(), Pocket { group, disturbed: true, fallen: 1, retired: 0 });
            for _ in 0..60 {
                nest.advance(dt, p, true, true, &ph, &mut ev);
            }
            let mut targets = vec![];
            nest.targets(&mut targets);
            assert_eq!(targets.iter().map(|t| t.id).collect::<Vec<_>>(), vec![FIRST + 1]);
            // The bypass and checkpoint never become part of the leash.
            for _ in 0..250 {
                nest.advance(dt, vec3(-36.4, 0., 51.), true, true, &ph, &mut ev);
            }
            assert!(nest.pair.iter().all(|a| a.phase == Phase::Rest));
            assert!(!ev.iter().any(|e| matches!(e, Event::HurtPlayer { .. })));
        }
    }
}
