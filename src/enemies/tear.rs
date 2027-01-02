//! What the hook tears off a body, in one language for all of them: a loose plate rattles on its rivets and leaks light, gives way pull by
//! pull, and ends up as an object of its own that flies, bounces, slides and stays on the floor for the rest of the fight.
use super::{
    Field,
    forge::hash,
    rig::{Joint, Rig, smooth},
    steer::{self, flat},
};
use crate::types::*;
use std::f32::consts::TAU;

/// The hook in a plate. Whoever pulls renews it in every step.
#[derive(Clone, Copy, Debug)]
pub struct Tug {
    /// Where the rope comes from.
    pub from: Vec3,
    /// 0..1: how hard it is pulled now.
    pub strain: f32,
    /// 0..1: how much of the work is done.
    pub given: f32,
}

/// A plate that rattles: when that began, and how far it stands off its seat.
#[derive(Clone, Copy, Debug, Default)]
pub struct Loose {
    /// 0..1.
    pub gap: f32,
    /// Trembling of the metal, in metres.
    pub shake: Vec3,
}
/// How long it rattles before the hook finds a hold.
pub const WARNING: f32 = 0.85;

/// `t`: seconds since it came loose.
pub fn loose(t: f32, clock: f32, tug: Option<&Tug>) -> Loose {
    let ease = smooth(t / 0.45);
    // It claps in bursts, like the lid of a pot over steam.
    let burst = 0.35 + 0.65 * (clock * 5.2).sin().max(0.0).powi(2);
    let (give, strain) = tug.map_or((0.0, 0.0), |p| (p.given, p.strain));
    let calm = 1.0 - 0.75 * strain;
    let shake = vec3((clock * 43.0).sin(), (clock * 37.0 + 1.0).sin(), (clock * 51.0 + 2.0).sin()) * 0.024 * ease * burst * calm;
    Loose { gap: ease * (0.20 + 0.06 * burst * calm) + 0.42 * give + 0.30 * strain, shake }
}

/// Which body a scrap comes from. The picture finds the mesh by it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum From {
    Colossus,
    Simurgh,
    Jaguar,
    /// Buckler of a warrior: 0 or 1.
    Warrior(usize),
    Brute,
}
impl From {
    /// Middle and half size of that piece in its own space.
    fn shape(self, piece: usize) -> (Vec3, Vec3) {
        use super::{models::jaguar::extra, simurgh::piece as bird};
        match self {
            From::Colossus => (vec3(0.0, 0.08, 0.10), vec3(0.72, 0.62, 0.17)),
            From::Simurgh if piece >= bird::GUARD => (vec3(0.0, 0.05, 0.0), vec3(0.34, 0.11, 0.42)),
            From::Simurgh => (vec3(0.0, -0.06, 0.22), vec3(0.27, 0.36, 0.12)),
            From::Jaguar if piece == extra::COLLAR + 2 => (vec3(0.0, 0.52, 0.24), vec3(0.42, 0.34, 0.14)),
            From::Jaguar if (extra::COLLAR..extra::COLLAR + 2).contains(&piece) => {
                let s = if piece == extra::COLLAR { 1.0 } else { -1.0 };
                (vec3(0.42 * s, -0.10, 0.30), vec3(0.26, 0.50, 0.26))
            }
            From::Jaguar => (vec3(0.0, -0.30, 0.16), vec3(0.22, 0.12, 0.28)),
            From::Warrior(_) => (vec3(0.0, -0.05, -0.02), vec3(0.37, 0.42, 0.06)),
            From::Brute => (Vec3::ZERO, vec3(0.70, 1.07, 0.12)),
        }
    }
}

const GRAVITY: f32 = 16.0;
/// Pieces that lie about at most; the oldest sinks into the floor for the next one.
const MOST: usize = 14;
const SINK: f32 = 1.2;

/// A torn plate on its own way.
#[derive(Clone, Debug)]
pub struct Scrap {
    pub from: From,
    pub piece: usize,
    /// Middle of it.
    pub joint: Joint,
    pub vel: Vec3,
    pub age: f32,
    /// Seconds on the floor without moving.
    pub still: f32,
    center: Vec3,
    half: Vec3,
    spin: Vec3,
    bounces: u32,
    /// Distance slid since the last sparks.
    scraped: f32,
    sinking: f32,
}
impl Scrap {
    /// Where the mesh has to be drawn.
    pub fn place(&self) -> Mat4 {
        self.joint.mat() * Mat4::from_translation(-self.center - self.joint.rot.inverse() * Vec3::Y * 0.9 * self.sinking)
    }
    /// Half of its size along its longest side.
    pub fn size(&self) -> f32 {
        self.half.max_element()
    }
    pub fn resting(&self) -> bool {
        self.still > 0.0
    }
    /// Half of its height as it lies now.
    fn reach(&self) -> f32 {
        let m = glam::Mat3::from_quat(self.joint.rot);
        m.x_axis.y.abs() * self.half.x + m.y_axis.y.abs() * self.half.y + m.z_axis.y.abs() * self.half.z
    }
    /// The thin side, along which it is flat.
    fn thin(&self) -> Vec3 {
        let h = self.half;
        if h.x <= h.y && h.x <= h.z { Vec3::X } else if h.y <= h.z { Vec3::Y } else { Vec3::Z }
    }

    fn advance(&mut self, f: &mut Field) {
        self.age += f.dt;
        if self.still > 0.0 {
            self.still += f.dt;
            return;
        }
        self.vel.y -= GRAVITY * f.dt;
        let step = self.vel * f.dt;
        // Walls and pillars throw it back.
        let way = flat(step);
        let wide = self.half.max_element() * 0.6;
        if way.length() > 1e-4 && let Some(hit) = f.ph.ray(self.joint.pos, way.normalize(), way.length() + wide) && hit.normal.y.abs() < 0.6 {
            let n = flat(hit.normal).normalize_or(-way.normalize());
            self.vel -= n * self.vel.dot(n).min(0.0) * 1.35;
            self.knock(f, 0.5);
        }
        self.joint.pos += self.vel * f.dt;
        if let Some((c, r)) = f.arena {
            let d = flat(self.joint.pos - c);
            if d.length() > r - wide {
                let n = -d.normalize();
                self.joint.pos = (c + d.clamp_length_max(r - wide)).with_y(self.joint.pos.y);
                self.vel -= n * self.vel.dot(n).min(0.0) * 1.35;
            }
        }
        self.joint.rot = (Quat::from_scaled_axis(self.spin * f.dt) * self.joint.rot).normalize();
        let Some(floor) = steer::ground(f.ph, self.joint.pos, 12.0) else { return };
        let under = floor + self.reach();
        if self.joint.pos.y > under {
            return;
        }
        self.joint.pos.y = under;
        if self.vel.y < -2.2 && self.bounces < 3 {
            let force = (-self.vel.y / 9.0).min(1.0);
            self.knock(f, force);
            self.vel = vec3(self.vel.x * 0.72, -self.vel.y * 0.30, self.vel.z * 0.72);
            self.spin *= 0.45;
            return;
        }
        // On its face, slower and slower.
        self.vel.y = 0.0;
        let pace = flat(self.vel).length();
        let drag = (pace - 7.5 * f.dt).max(0.0) / pace.max(1e-4);
        self.vel *= drag;
        self.scraped += pace * f.dt;
        if self.scraped > 0.32 && pace > 1.2 {
            self.scraped = 0.0;
            let at = self.joint.pos.with_y(floor + 0.05);
            f.burst(Burst::Impact, at, -flat(self.vel).normalize_or_zero() + Vec3::Y * 0.5);
        }
        let axis = self.joint.rot * self.thin();
        let flat_way = Vec3::Y * if axis.y < 0.0 { -1.0 } else { 1.0 };
        let calm = 1.0 - (-7.0 * f.dt).exp();
        self.joint.rot = (Quat::IDENTITY.slerp(Quat::from_rotation_arc(axis, flat_way), calm) * self.joint.rot).normalize();
        self.spin = Vec3::Y * self.spin.y * (-3.5 * f.dt).exp();
        self.joint.pos.y = floor + self.reach();
        if pace * drag < 0.05 && axis.y.abs() > 0.9985 && self.spin.length() < 0.15 {
            self.still = f.dt.max(1e-3);
        }
    }
    /// Metal on stone.
    fn knock(&mut self, f: &mut Field, force: f32) {
        self.bounces += 1;
        let at = self.joint.pos - Vec3::Y * self.reach();
        let heavy = self.size() > 0.6;
        f.burst(Burst::Impact, at, Vec3::Y);
        f.burst(Burst::Dust, at, Vec3::Y * 0.5);
        f.sfx(if heavy && force > 0.5 { Sfx::PlateFall } else { Sfx::PlateClank }, at);
        let near = (1.0 - f.player.distance(at) / 22.0).clamp(0.0, 1.0);
        f.ev.extend([Event::Shake(0.30 * force * self.size().min(1.0) * near), Event::Rumble(0.5 * force * near, 0.12)]);
    }
}

/// Every scrap of the arena. Nothing takes part in the fight any more: they only lie there.
#[derive(Clone, Debug, Default)]
pub struct Scraps(pub Vec<Scrap>);
impl Scraps {
    pub fn update(&mut self, f: &mut Field) {
        let extra = self.0.len().saturating_sub(MOST);
        for (k, s) in self.0.iter_mut().enumerate() {
            s.advance(f);
            if k < extra || s.sinking > 0.0 {
                s.sinking += f.dt / SINK;
            }
        }
        self.0.retain(|s| s.sinking < 1.0 && s.joint.pos.is_finite() && s.joint.pos.y > f.player.y - 60.0);
    }
    pub fn clear(&mut self) {
        self.0.clear();
    }

    /// Off the body it goes, towards whoever pulled and past her. Returns where it was.
    pub fn tear(&mut self, rig: &mut Rig, from: From, piece: usize, towards: Vec3, force: f32) -> Option<Joint> {
        let j = rig.take(piece)?;
        let (center, half) = from.shape(piece);
        let at = j.child(center, Quat::IDENTITY);
        let h = |n: u32| hash(piece as u32 * 13 + self.0.len() as u32 * 7 + n) - 0.5;
        let way = flat(towards - at.pos).normalize_or(Vec3::Z);
        let far = flat(towards - at.pos).length();
        let side = Vec3::Y.cross(way) * if self.0.len().is_multiple_of(2) { 1.0 } else { -1.0 };
        // It comes down beside her, never on her head, and not on the one before it.
        let up = 4.4 + 1.2 * force;
        let fall = (at.pos.y - towards.y).clamp(0.0, 4.0);
        let time = (up + (up * up + 2.0 * GRAVITY * fall).sqrt()) / GRAVITY;
        let goal = at.pos + way * (far * (0.84 - 0.11 * (self.0.len() % 4) as f32)).clamp(1.8, 9.0) + side * (2.6 + 0.8 * half.max_element());
        let vel = flat(goal - at.pos) / time + Vec3::Y * up;
        let spin = (side * -5.5 + way * 2.0 + vec3(h(1), h(2), h(3)) * 5.0) * (0.75 + 0.5 * force);
        self.0.push(Scrap { from, piece, joint: at, vel, age: 0.0, still: 0.0, center, half, spin, bounces: 0, scraped: 0.0, sinking: 0.0 });
        Some(j)
    }
}

/// The noise and the light of the tear itself, the same for every body; `mass` 0..1.
pub fn rupture(f: &mut Field, at: Vec3, way: Vec3, mass: f32) {
    f.burst(Burst::Rivets, at, way);
    f.sfx(Sfx::PlateTear, at);
    f.ev.extend([Event::Shake(0.25 + 0.40 * mass), Event::SlowMo(0.28 + 0.34 * mass), Event::Rumble(0.6 + 0.4 * mass, 0.25 + 0.2 * mass)]);
}
/// One pull that it withstands.
pub fn groan(f: &mut Field, at: Vec3, way: Vec3, mass: f32) {
    f.burst(Burst::Impact, at, way);
    f.burst(Burst::Sparkle, at, way);
    f.sfx(Sfx::PlateBend, at);
    f.ev.extend([Event::Shake(0.10 + 0.14 * mass), Event::Rumble(0.45 + 0.25 * mass, 0.16)]);
}
/// The hook finds its hold.
pub fn bite(f: &mut Field, at: Vec3, way: Vec3) {
    f.burst(Burst::Impact, at, way);
    f.sfx(Sfx::HookBite, at);
    f.ev.extend([Event::Shake(0.08), Event::Rumble(0.35, 0.08)]);
}

/// What the health bar tells about the armour of a boss.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Armour {
    /// One bit for each plate that is off.
    pub torn: u8,
    pub count: u8,
    /// The one that can be torn off now.
    pub loose: Option<u8>,
}
impl Armour {
    pub fn of(rig: &Rig, pieces: &[usize], loose: Option<usize>) -> Self {
        let torn = pieces.iter().enumerate().filter(|(_, k)| rig.is_gone(**k)).fold(0, |bits, (n, _)| bits | 1 << n);
        Self { torn, count: pieces.len() as u8, loose: loose.and_then(|k| pieces.iter().position(|p| *p == k)).map(|n| n as u8) }
    }
    pub fn off(&self) -> u32 {
        self.torn.count_ones()
    }
}

/// Counts how long the chance has been there without being taken, and says so once when that gets long.
#[derive(Clone, Copy, Debug, Default)]
pub struct Patience {
    /// Seconds, with something on top for each chance that went by.
    waited: f32,
    open: bool,
    /// She knows how it is done.
    learnt: bool,
}
impl Patience {
    const LONG: f32 = 13.0;
    const MISSED: f32 = 3.2;
    /// True in the step in which the tip is due.
    pub fn watch(&mut self, dt: f32, open: bool) -> bool {
        if self.learnt {
            return false;
        }
        if self.open && !open {
            self.waited += Self::MISSED;
        }
        self.open = open;
        if open {
            self.waited += dt;
        }
        open && self.waited > Self::LONG
    }
    pub fn learn(&mut self) {
        self.learnt = true;
    }
}

/// Places around a plate, for the light and the steam that come out behind it: a point on its rim and the way out.
pub fn rim(j: Joint, half: Vec2, n: usize, of: usize) -> (Vec3, Vec3) {
    let a = (n as f32 + 0.5) / of as f32 * TAU;
    let out = vec3(a.sin(), a.cos(), 0.0);
    (j.point(out * half.extend(0.0)), j.rot * (out + Vec3::Z * 0.35).normalize())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::physics::{Physics, Surface};

    fn thrown(from: From, piece: usize, seed: f32) -> (Scrap, Vec<Event>) {
        let mut ph = Physics::new();
        ph.add_box(vec3(0.0, -1.0, 0.0), vec3(40.0, 1.0, 40.0), Quat::IDENTITY, Surface::Stone);
        ph.step(crate::game::STEP);
        let mut rig = Rig::new(&vec![Joint::new(vec3(0.0, 2.6, 0.0), Quat::from_rotation_y(seed)); 40], Vec3::ZERO);
        let mut all = Scraps::default();
        assert!(all.tear(&mut rig, from, piece, vec3(0.0, 1.0, 8.0), 1.0).is_some());
        assert!(rig.is_gone(piece) && all.tear(&mut rig, from, piece, Vec3::ZERO, 1.0).is_none(), "twice off");
        let (mut ev, mut near, mut hints, mut none) = (vec![], false, vec![], Scraps::default());
        for _ in 0..420 {
            let mut f = Field::bare(crate::game::STEP, vec3(0.0, 0.0, 8.0), &ph, Some((Vec3::ZERO, 12.0)), &mut ev, &mut near, &mut hints, &mut none);
            all.update(&mut f);
        }
        (all.0.remove(0), ev)
    }

    #[test]
    fn whatever_is_torn_off_comes_to_rest_flat_on_the_floor_beside_her() {
        use super::super::{models::jaguar::extra, simurgh::piece as bird};
        for (from, piece) in [(From::Colossus, 2), (From::Colossus, 3), (From::Simurgh, 1), (From::Simurgh, bird::GUARD), (From::Jaguar, extra::COLLAR), (From::Jaguar, extra::COLLAR + 2), (From::Warrior(0), 14), (From::Brute, 14)] {
            for n in 0..5 {
                let (s, ev) = thrown(from, piece, n as f32 * 1.3);
                assert!(s.resting(), "{from:?} {piece} still moves: {} {}", s.vel, s.spin);
                let thin = s.half.min_element();
                assert!((s.joint.pos.y - thin).abs() < 0.06, "{from:?} {piece} floats at {} instead of {thin}", s.joint.pos.y);
                assert!(flat(s.joint.pos).length() < 12.0 && flat(s.joint.pos - vec3(0.0, 0.0, 8.0)).length() > 1.0, "{}", s.joint.pos);
                assert!(ev.iter().any(|e| matches!(e, Event::Sfx(Sfx::PlateFall | Sfx::PlateClank, _))), "it lands without a sound");
            }
        }
    }

    #[test]
    fn the_tip_comes_late_once_and_never_after_the_first_plate() {
        let mut p = Patience::default();
        let due = (0..1200).position(|_| p.watch(1.0 / 60.0, true));
        assert!(due.is_some_and(|n| n as f32 / 60.0 > 12.0), "{due:?}");
        let mut p = Patience::default();
        let mut told = false;
        // Short chances, like the brace of the jaguar: each one that goes by counts.
        for _ in 0..4 {
            (0..70).for_each(|_| told |= p.watch(1.0 / 60.0, true));
            p.watch(1.0 / 60.0, false);
        }
        assert!(told);
        let mut p = Patience::default();
        (0..300).for_each(|_| assert!(!p.watch(1.0 / 60.0, true)));
        p.learn();
        assert!((0..9000).all(|_| !p.watch(1.0 / 60.0, true)));
    }
}
