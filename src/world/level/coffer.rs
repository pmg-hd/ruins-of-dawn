//! Chests with something in them that deserves a moment of its own: she lifts the lid, light pours out, and what lies inside rises to her
//! hands. Any level can have them, see `Builder::coffer`. The little things along the way are pickups instead.
use super::{build::*, shapes::{Buf, Frame3}};
use crate::{types::*, world::{UseKind, World, physics::Surface, terrain::smooth}};
use std::{collections::BTreeSet, f32::consts::{PI, TAU}};

/// Half of its length, its depth and the height of the rim, and where the floor of the box lies.
const LONG: f32 = 0.72;
const DEEP: f32 = 0.44;
const RIM: f32 = 0.86;
const BED: f32 = 0.34;
/// How far the lid falls back, in radians.
const WIDE: f32 = 1.92;
const GILT: Vec3 = vec3(1.0, 0.8, 0.42);
const VELVET: Vec3 = vec3(0.35, 0.09, 0.15);

/// Seconds since her hands began to lift: she lets go of the lid, the thing rises, comes to her, is hers, and it is over.
const LETS_GO: f32 = 0.72;
const RISES: f32 = 0.95;
const COMES: f32 = 2.35;
const HOLDS: f32 = 3.05;
const TAKEN: f32 = 4.0;
pub const DONE: f32 = 4.7;
/// The camera watches from the side in between.
const LOOK: (f32, f32) = (0.5, DONE);

#[derive(Clone, Copy, Debug)]
pub struct Coffer {
    pub usable: u32,
    foot: Vec3,
    /// Towards the side she opens it from.
    front: Vec3,
    needs: Option<Flag>,
    sets: Flag,
    then: Option<Flag>,
    lid: usize,
    prize: usize,
    /// Of the thing as it is drawn: its model measured one metre from the middle.
    size: f32,
}

impl Coffer {
    fn hinge(&self) -> Vec3 {
        self.foot - self.front * DEEP + Vec3::Y * RIM
    }
    fn turned(&self, angle: f32) -> Quat {
        Quat::from_rotation_y(dir_yaw(self.front)) * Quat::from_rotation_x(-angle)
    }
    /// Where the thing floats, how large it is and how far it has turned.
    fn floats(&self, t: f32) -> (Vec3, f32, f32) {
        let up = smooth(RISES, COMES, t);
        let near = smooth(COMES, HOLDS, t);
        let in_air = self.foot + Vec3::Y * (BED + 0.12 + (1.28 + self.size * 0.5 - BED) * up);
        let held = self.foot + self.front * 0.66 + Vec3::Y * 1.25;
        let gone = smooth(HOLDS + 0.55, TAKEN, t);
        let at = in_air.lerp(held, near) + Vec3::Y * (0.025 * (t * 2.2).sin() * up * (1.0 - near) + 0.12 * gone);
        // Faster while nothing holds it, and facing her in the end.
        let spin = TAU * 1.25 * smooth(RISES, HOLDS, t);
        (at, self.size * (0.45 + 0.55 * up) * (1.0 - 0.94 * gone), spin)
    }
    fn angle(t: f32) -> f32 {
        // Heavy at first, then it falls open and settles.
        let push = smooth(0.0, LETS_GO + 0.1, t) * 0.62;
        let fall = smooth(LETS_GO - 0.12, 1.2, t) * (WIDE - 0.62);
        let late = (t - 1.2).max(0.0);
        push + fall - 0.07 * (late * 15.0).sin() * (-late * 6.5).exp() * smooth(1.2, 1.24, t)
    }
}

/// What the chests of a level are doing.
#[derive(Clone, Debug, Default)]
pub struct Coffers {
    /// The one she is opening, and for how long.
    open: Option<(usize, f32)>,
}

/// What her body needs to know while she opens one.
pub struct Opening {
    /// Left and right.
    pub hands: Option<[Vec3; 2]>,
    pub look: Vec3,
    pub busy: bool,
}

/// After a reload nothing is half open, and what follows from the taking has followed.
pub(in crate::world) fn settle(all: &[Coffer], flags: &mut BTreeSet<Flag>) {
    let taken: Vec<Flag> = all.iter().filter(|c| flags.contains(&c.sets)).filter_map(|c| c.then).collect();
    flags.extend(taken);
}

impl World {
    pub(in crate::world) fn coffer_ready(&self, usable: u32) -> bool {
        self.level.coffers.iter().find(|c| c.usable == usable).is_some_and(|c| c.needs.is_none_or(|f| self.state.has(f)) && !self.state.has(c.sets))
    }
    pub(in crate::world) fn open_coffer(&mut self, usable: u32, ev: &mut Vec<Event>) {
        let Some((k, c)) = self.level.coffers.iter().enumerate().find(|(_, c)| c.usable == usable) else { return };
        // Hers from the first moment: whoever leaves now finds it taken.
        self.state.flags.insert(c.sets);
        self.state.coffers.open = Some((k, 0.0));
        ev.extend([Event::Sfx(Sfx::Lever, c.foot + Vec3::Y * RIM), Event::Rumble(0.3, 0.2), Event::Progress(self.state.checkpoint)]);
    }
    pub(in crate::world) fn tick_coffers(&mut self, dt: f32, ev: &mut Vec<Event>) {
        let Some((k, t)) = &mut self.state.coffers.open else { return };
        let c = self.level.coffers[*k];
        let before = *t;
        *t += dt;
        let passed = |at: f32| before < at && *t >= at;
        let inside = c.foot + Vec3::Y * (RIM - 0.1);
        if passed(0.3) {
            ev.push(Event::Sfx(Sfx::BlockPush, inside));
        }
        if passed(LETS_GO) {
            ev.extend([Event::Sfx(Sfx::Chime, inside), Event::Burst(Burst::Magic, inside, Vec3::Y * 1.4), Event::Burst(Burst::Sparkle, inside, Vec3::Y)]);
        }
        if passed(1.2) {
            ev.extend([Event::Sfx(Sfx::HardLand, inside), Event::Burst(Burst::Dust, inside - c.front * DEEP, Vec3::Y * 0.3), Event::Rumble(0.35, 0.12)]);
        }
        if passed(COMES - 0.25) {
            ev.push(Event::Sfx(Sfx::Relic, c.floats(*t).0));
        }
        if passed(HOLDS + 0.6) {
            let at = c.floats(*t).0;
            ev.extend([Event::Burst(Burst::Sparkle, at, Vec3::Y), Event::Burst(Burst::Sparkle, at, -self.level.coffers[*k].front), Event::Rumble(0.4, 0.3)]);
        }
        if *t >= DONE {
            self.state.coffers.open = None;
            self.state.flags.extend(c.then);
            ev.push(Event::Progress(self.state.checkpoint));
        }
    }
    /// Where her hands and eyes belong while she works on that chest: also in the moment before the lid moves.
    pub fn coffer_opening(&self, usable: u32) -> Option<Opening> {
        let (k, c) = self.level.coffers.iter().enumerate().find(|(_, c)| c.usable == usable)?;
        let t = self.state.coffers.open.filter(|o| o.0 == k).map(|o| o.1);
        let now = t.unwrap_or(0.0);
        // Left is at +X of whoever looks along +Z, and she looks against the front.
        let left = Vec3::Y.cross(-c.front);
        let hands = if now < LETS_GO {
            let edge = c.hinge() + c.turned(Coffer::angle(now)) * vec3(0.0, 0.05, 2.0 * DEEP + 0.03);
            Some([edge + left * 0.24, edge - left * 0.24])
        } else if (COMES + 0.15..HOLDS + 0.75).contains(&now) {
            let at = c.floats(now).0 - Vec3::Y * 0.06;
            Some([at + left * (c.size * 0.8), at - left * (c.size * 0.8)])
        } else {
            None
        };
        let look = if now < RISES { c.foot + Vec3::Y * RIM } else { c.floats(now).0 };
        Some(Opening { hands, look, busy: t.is_some() })
    }
    pub(in crate::world) fn coffer_shows(&self) -> bool {
        self.state.coffers.open.is_some_and(|(_, t)| (LOOK.0..LOOK.1).contains(&t))
    }
    pub(in crate::world) fn coffer_view(&self, c: &mut Camera, reduced: bool) {
        let Some((k, t)) = self.state.coffers.open.filter(|_| self.coffer_shows()) else { return };
        let b = self.level.coffers[k];
        let side = Vec3::Y.cross(b.front);
        let run = if reduced { 0.5 } else { smooth(LOOK.0, LOOK.1, t) };
        c.eye = b.foot + side * (2.5 - 0.45 * run) + b.front * (-0.75 + 0.5 * run) + Vec3::Y * (1.75 - 0.15 * run);
        c.target = b.foot + b.front * 0.42 + Vec3::Y * (1.02 + 0.2 * smooth(RISES, COMES, t));
        c.fov_y = 0.86;
    }
    /// The rest can be skipped as soon as the lid is open, but the thing still comes to her.
    pub(in crate::world) fn steer_coffer(&mut self, i: &Input) -> bool {
        let Some((_, t)) = &mut self.state.coffers.open else { return false };
        if *t > 1.3 && *t < HOLDS && (i.jump.pressed || i.interact.pressed || i.fire.pressed) {
            *t = HOLDS;
        }
        true
    }

    pub(in crate::world) fn draw_coffers(&self, f: &mut Frame, mesh: impl Fn(usize) -> MeshId) {
        for (k, c) in self.level.coffers.iter().enumerate() {
            if f.camera.eye.distance(c.foot) > 60.0 {
                continue;
            }
            let taken = self.state.has(c.sets);
            let t = match self.state.coffers.open {
                Some((open, t)) if open == k => Some(t),
                _ => None,
            };
            let angle = t.map_or(if taken { WIDE } else { 0.0 }, Coffer::angle);
            f.draws.push(Draw::new(mesh(c.lid), Mat4::from_rotation_translation(c.turned(angle), c.hinge())));
            let mut glow = |pos: Vec3, size: f32, color: Vec3, alpha: f32, sprite: Sprite| {
                f.particles.push(Particle { pos, size, rot: 0.0, color: color.extend(alpha), sprite, additive: true, stretch: Vec3::ZERO });
            };
            let inside = c.foot + Vec3::Y * (RIM - 0.14);
            let Some(t) = t else {
                if !taken && self.coffer_ready(c.usable) {
                    // Light leaks out under the lid.
                    let k = 0.6 + 0.4 * (f.time * 1.7).sin();
                    for n in -2..=2 {
                        let side = Vec3::Y.cross(c.front) * (n as f32 * 0.28);
                        glow(c.foot + c.front * (DEEP + 0.04) + side + Vec3::Y * RIM, 0.2, GILT, 0.22 * k, Sprite::Soft);
                    }
                    f.lights.push(PointLight { pos: inside + c.front * 0.9, color: GILT * 0.5 * k, radius: 3.0 });
                }
                continue;
            };
            let shine = smooth(0.25, 1.0, t) * (1.0 - smooth(HOLDS, DONE, t));
            // A sheaf of light as wide as the gap, and dust that climbs in it.
            for n in 0..7 {
                let h = |s: i32| crate::world::terrain::hash(n, s, 311);
                let side = Vec3::Y.cross(c.front) * ((h(1) - 0.5) * 1.1);
                let way = (Vec3::Y * 1.7 + c.front * (0.5 * h(2) - 0.1) + side * 0.5).normalize();
                let sway = 0.75 + 0.25 * (f.time * (1.1 + h(3)) + h(4) * 9.0).sin();
                f.particles.push(Particle { pos: inside + side + way * 0.75, size: 0.17, rot: 0.0, color: GILT.extend(0.2 * shine * sway), sprite: Sprite::Soft, additive: true, stretch: way * 0.9 });
            }
            let mut glow = |pos: Vec3, size: f32, color: Vec3, alpha: f32, sprite: Sprite| {
                f.particles.push(Particle { pos, size, rot: 0.0, color: color.extend(alpha), sprite, additive: true, stretch: Vec3::ZERO });
            };
            for n in 0..22 {
                let h = |s: i32| crate::world::terrain::hash(n, s, 312);
                let life = (t * (0.35 + 0.3 * h(1)) + h(2)).fract();
                let turn = h(3) * TAU + t * 1.3;
                let at = inside + (Vec3::Y.cross(c.front) * turn.cos() * 0.5 + c.front * turn.sin() * 0.26) * (1.0 - 0.5 * life) + Vec3::Y * life * 1.5;
                glow(at, 0.02 + 0.02 * h(4), GILT.lerp(Vec3::ONE, 0.5), shine * (life * PI).sin(), Sprite::Spark);
            }
            glow(inside, 0.9, GILT, 0.5 * shine, Sprite::Soft);
            f.lights.push(PointLight { pos: inside + Vec3::Y * 0.5 + c.front * 0.35, color: GILT * 2.1 * shine, radius: 5.5 });
            if t < TAKEN {
                let (at, size, spin) = c.floats(t);
                let turn = Quat::from_rotation_y(dir_yaw(c.front) + spin);
                f.draws.push(Draw::new(mesh(c.prize), Mat4::from_scale_rotation_translation(Vec3::splat(size), turn, at)));
                let near = smooth(RISES, COMES, t);
                let gone = smooth(HOLDS + 0.55, TAKEN, t);
                glow(at, (1.1 + 0.9 * gone) * c.size * 2.0, GILT, 0.3 * near * (1.0 - gone * 0.5), Sprite::Soft);
                glow(at, c.size * (2.2 + 4.0 * gone), vec3(1.0, 0.95, 0.8), (PI * gone).sin() * 0.9 + 0.12 * near, Sprite::Star);
            }
        }
    }
}

impl Builder {
    /// A chest on its plinth. `front` is the side she opens it from; to her right and behind it three metres stay free for the camera.
    /// It waits for `needs`, sets `sets` at once and `then` when the moment is over. The model of `prize` reaches one metre from its middle
    /// and is drawn at `size`.
    pub fn coffer(&mut self, foot: Vec3, front: Vec3, needs: Option<Flag>, sets: Flag, then: Option<Flag>, prize: Model, size: f32) -> u32 {
        let front = front.with_y(0.0).normalize();
        let yaw = dir_yaw(front);
        let usable = self.usable(UseKind::Chest, foot + front * 0.5, front, false);
        self.hull_at(Frame3::yaw(foot + Vec3::Y * 0.55, yaw), vec3(LONG + 0.02, 0.55, DEEP + 0.02), Surface::Wood);
        let mut body = Model::new();
        shell(&mut body);
        for (mat, part) in &body {
            self.buf(*mat, foot).append(part, Mat4::from_rotation_translation(Quat::from_rotation_y(yaw), foot));
        }
        let lid = self.model(cover());
        let prize = self.model(prize);
        self.level.coffers.push(Coffer { usable, foot, front, needs, sets, then, lid, prize, size });
        usable
    }
}

fn plate(m: &mut Model, mat: Mat, at: Vec3, half: Vec3, tint: Vec3) {
    let g = buf(m, mat);
    let old = std::mem::replace(&mut g.tint, tint);
    g.bevel_box(Frame3::at(at), half, half.min_element() * 0.4);
    g.tint = old;
}
fn stud(m: &mut Model, at: Vec3, n: Vec3, r: f32) {
    let f = Frame3 { at, rot: Quat::from_rotation_arc(Vec3::Y, n) };
    buf(m, Mat::Gold).lathe(f, &[(r, 0.0), (r * 0.8, r * 0.5), (0.0, r * 0.7)], 8, true);
}

/// The box, open at the top, with its front at +Z.
fn shell(m: &mut Model) {
    let wood = vec3(0.62, 0.4, 0.3);
    let (w, d) = (LONG, DEEP);
    plate(m, Mat::Marble, Vec3::Y * 0.05, vec3(w + 0.2, 0.05, d + 0.17), Vec3::ONE);
    plate(m, Mat::StoneDeep, Vec3::Y * 0.13, vec3(w + 0.1, 0.05, d + 0.08), Vec3::ONE);
    let (lo, hi) = (0.24, RIM);
    let mid = (lo + hi) * 0.5;
    let h = (hi - lo) * 0.5;
    plate(m, Mat::Cloth, Vec3::Y * (BED - 0.03), vec3(w - 0.05, 0.03, d - 0.05), VELVET);
    for s in [-1.0, 1.0] {
        // Three boards each in front and behind, one at both ends.
        for n in -1..=1 {
            plate(m, Mat::Wood, vec3(0.0, mid + n as f32 * h * 0.667, s * (d - 0.03)), vec3(w - 0.01, h * 0.325, 0.03), wood * (1.0 - 0.06 * (n as f32 * s).abs()));
        }
        plate(m, Mat::Wood, vec3(s * (w - 0.03), mid, 0.0), vec3(0.03, h, d - 0.03), wood);
        plate(m, Mat::Cloth, vec3(0.0, mid, s * (d - 0.07)), vec3(w - 0.06, h - 0.02, 0.012), VELVET);
        plate(m, Mat::Cloth, vec3(s * (w - 0.07), mid, 0.0), vec3(0.012, h - 0.02, d - 0.07), VELVET);
        for z in [-1.0, 1.0] {
            let corner = vec3(s * (w - 0.02), 0.0, z * (d - 0.02));
            plate(m, Mat::Gold, corner + Vec3::Y * mid, vec3(0.05, h + 0.005, 0.05), Vec3::ONE);
            // Feet like paws.
            buf(m, Mat::Gold).lathe(Frame3::at(corner.with_y(0.17)), &[(0.07, 0.0), (0.1, 0.03), (0.085, 0.08), (0.05, 0.1)], 10, true);
        }
        // Bands that go on over the lid.
        for x in [-0.42, 0.42] {
            plate(m, Mat::Gold, vec3(x, mid, s * d), vec3(0.045, h, 0.014), Vec3::ONE);
            for n in -1..=1 {
                stud(m, vec3(x, mid + n as f32 * h * 0.66, s * (d + 0.012)), Vec3::Z * s, 0.024);
            }
        }
        for y in [lo + 0.02, hi - 0.03] {
            plate(m, Mat::Gold, vec3(0.0, y, s * (d + 0.002)), vec3(w, 0.026, 0.014), Vec3::ONE);
            plate(m, Mat::Gold, vec3(s * (w + 0.002), y, 0.0), vec3(0.014, 0.026, d), Vec3::ONE);
        }
        // A ring to carry it by.
        let ring: Vec<_> = (0..=14).map(|k| { let a = PI * k as f32 / 14.0; vec3(s * (w + 0.05), mid + 0.05 - 0.13 * a.sin(), 0.13 * a.cos()) }).collect();
        buf(m, Mat::Gold).tube(&ring, 0.017, 0.017, 7);
    }
    // Waves in relief between the bands.
    for n in 0..3 {
        let y = mid - 0.13 + n as f32 * 0.12;
        let wave: Vec<_> = (0..=24).map(|k| { let x = (k as f32 / 24.0 - 0.5) * 0.66; vec3(x, y + 0.028 * (x * 28.0 + n as f32 * 1.6).sin(), d + 0.004) }).collect();
        buf(m, Mat::Gold).tube(&wave, 0.009, 0.009, 5);
    }
}

/// The lid around its hinge, closed: it reaches from there to +Z.
fn cover() -> Model {
    let mut m = Model::new();
    let (w, d) = (LONG, DEEP);
    // Flatter than a half circle.
    let squash = Mat4::from_scale_rotation_translation(vec3(1.0, 0.72, 1.0), Quat::IDENTITY, vec3(0.0, 0.03, d));
    let lie = Frame3 { at: Vec3::ZERO, rot: Quat::from_rotation_z(-PI * 0.5) };
    let mut wood = Buf { tint: vec3(0.62, 0.4, 0.3), uv_scale: 0.9, ..Default::default() };
    wood.lathe_arc(lie, &[(0.0, -w + 0.01), (d - 0.01, -w + 0.01), (d - 0.01, w - 0.01), (0.0, w - 0.01)], 18, false, PI, TAU);
    buf(&mut m, Mat::Wood).append(&wood, squash);
    let mut bands = Buf::default();
    for (x, half) in [(-w + 0.03, 0.035), (-0.42, 0.045), (0.42, 0.045), (w - 0.03, 0.035)] {
        bands.lathe_arc(lie, &[(d - 0.03, x - half), (d + 0.018, x - half), (d + 0.018, x + half), (d - 0.03, x + half)], 18, false, PI, TAU);
    }
    for k in 1..6 {
        let a = PI * k as f32 / 6.0;
        bands.tube(&[vec3(-w + 0.06, a.sin() * (d - 0.002), -a.cos() * (d - 0.002)), vec3(w - 0.06, a.sin() * (d - 0.002), -a.cos() * (d - 0.002))], 0.008, 0.008, 5);
    }
    buf(&mut m, Mat::Gold).append(&bands, squash);
    plate(&mut m, Mat::Cloth, vec3(0.0, 0.012, d), vec3(w - 0.03, 0.012, d - 0.03), VELVET);
    for s in [-1.0, 1.0] {
        plate(&mut m, Mat::Gold, vec3(0.0, 0.03, d + s * d), vec3(w + 0.012, 0.03, 0.022), Vec3::ONE);
        plate(&mut m, Mat::Gold, vec3(s * w, 0.03, d), vec3(0.022, 0.03, d), Vec3::ONE);
    }
    // The sun that keeps it shut.
    let lock = vec3(0.0, 0.0, 2.0 * d + 0.025);
    buf(&mut m, Mat::Gold).lathe(Frame3 { at: lock, rot: Quat::from_rotation_x(PI * 0.5) }, &[(0.105, 0.0), (0.1, 0.022), (0.07, 0.034), (0.0, 0.034)], 20, false);
    for k in 0..12 {
        let a = k as f32 * TAU / 12.0;
        let r = vec3(a.sin(), a.cos(), 0.0);
        buf(&mut m, Mat::Gold).tube(&[lock + r * 0.09 + Vec3::Z * 0.01, lock + r * if k % 2 == 0 { 0.175 } else { 0.14 }], 0.016, 0.003, 5);
    }
    buf(&mut m, Mat::Ember).lathe(Frame3 { at: lock + Vec3::Z * 0.03, rot: Quat::from_rotation_x(PI * 0.5) }, &[(0.05, 0.0), (0.035, 0.022), (0.0, 0.03)], 10, true);
    m
}
