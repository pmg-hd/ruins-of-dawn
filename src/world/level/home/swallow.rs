//! The swallow that knows the way. It is no marker: it flies the line she has to take, settles where she has to arrive, calls,
//! and comes back for her when she takes long.
use super::*;

/// How it gets from one landing to the next, and where it waits. The last point is the perch.
const WAY: [&[Vec3]; STAGES] = [
    &[vec3(-26.83, 1.9, -8.6), vec3(-26.83, 2.3, -11.), vec3(-25.3, 0.727, -12.3)],
    &[vec3(-26.4, 1.25, -13.2), vec3(-26.83, 1.3, -14.1), vec3(-27., 1.6, -15.4), vec3(-27.9, 0.727, -17.4)],
    &[vec3(-28.9, 2.2, -16.7), vec3(-29.9, 3.9, -16.5), vec3(-31.4, 4.3, -16.4), vec3(-33.3, 2.965, -17.3)],
    &[vec3(-34.8, 4., -16.6), vec3(-36.6, 4.1, -16.1), vec3(-37.7, 2.965, -14.9)],
    &[vec3(-36.3, 4.7, -13.8), vec3(-36.3, 6.25, -12.), vec3(-36.3, 5.3, -9.2), vec3(-35.1, 3.143, -4.1)],
    &[vec3(-36.3, 5., -2.6), vec3(-36.3, 5.2, 0.4), vec3(-36.3, 4.9, 3.4), vec3(-36.3, 6.2, 7.), vec3(-34.9, 3.181, 11.9)],
    &[vec3(-36.3, 4.3, 14.), vec3(-35.6, 4.4, 16.6), vec3(-32.5, 4.3, 17.5), vec3(-31.3, 2.851, 18.9)],
    &[vec3(-30.1, 4.5, 19.9), vec3(-30., 4.6, 21.3), vec3(-29., 2.6, 24.1)],
    &[vec3(-31.4, 3.9, 23.7), vec3(-34., 3.9, 23.6), vec3(-36.8, 4.1, 23.7), vec3(-39.1, 2.6, 24.8)],
    &[vec3(-38.3, 4.6, 26.1), vec3(-38.2, 5.6, 27.1), vec3(-39.1, 7.2, 27.1), vec3(-39.2, 9.3, 27.6), vec3(-37.5, 9.8, 29.4), vec3(-36., 8.2, 31.9)],
    &[vec3(-34.9, 10.3, 30.2), vec3(-33.1, 11.5, 30.2), vec3(-29.9, 11.4, 30.2), vec3(-27., 9.6, 30.2), vec3(-22.5, 7.4, 31.5)],
    &[vec3(-23.7, 9.2, 28.4), vec3(-23.7, 9.4, 25.4), vec3(-23.7, 9.1, 21.9), vec3(-23.7, 10.5, 18.6), vec3(-22.5, 7.4, 14.4)],
    &[vec3(-23.3, 8.3, 13.), vec3(-22.7, 6.6, 10.6), vec3(-23.6, 5.4, 9.8), vec3(-25.7, 3.2, 10.3), vec3(-28.2, 1.451, 9.2)],
    &[vec3(-27., 2.9, 7.6), vec3(-26.83, 2., 4.4), vec3(-26.2, 2.1, -1.5), BELL],
];
/// On the arm of the bell, where it lives.
const BELL: Vec3 = vec3(START.x - 1.55, START.y + 1.811, START.z);
/// Its feet are this far below the middle of its body.
const LEGS: f32 = 0.066 * SIZE;
/// Bigger and brighter than the ones in the sky: she has to spot it from two landings away.
const SIZE: f32 = 1.5;
const BRIGHT: Vec4 = vec4(1.35, 1.35, 1.4, 1.);
/// Seconds without progress until it goes back for her.
const PATIENCE: f32 = 7.;
const GRAIN: f32 = 0.2;

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Sit,
    Fly,
}

pub(crate) struct Swallow {
    pos: Vec3,
    vel: Vec3,
    rot: Quat,
    mode: Mode,
    /// Since it sat down or took off.
    t: f32,
    /// Since she last got anywhere.
    stuck: f32,
    /// Where it is bound for: a landing, or the bell.
    to: Option<usize>,
    path: Vec<Vec3>,
    along: f32,
    speed: f32,
    wings: Wings,
    call: f32,
    yaw: f32,
    /// Of a hop, 1 to 0.
    hop: f32,
    seed: u32,
}

/// Flaps in bursts and glides in between.
#[derive(Clone, Copy, Default)]
pub(super) struct Wings {
    beat: f32,
    strength: f32,
    clock: f32,
}
impl Wings {
    fn update(&mut self, dt: f32, effort: f32) {
        self.clock += dt;
        let burst = (self.clock * 1.9).sin() > 0.25 - effort * 1.3;
        self.strength += (if burst { 0.55 + 0.45 * effort } else { 0. } - self.strength) * (dt * 9.).min(1.);
        self.beat = (self.beat + dt * TAU * (5.2 + 3.4 * effort)) % (TAU * 8.);
    }
    /// Angles at the shoulder and at the wrist.
    fn angles(&self) -> (f32, f32) {
        let a = self.strength;
        (0.16 + 0.82 * a * self.beat.sin(), -0.13 + 0.68 * a * (self.beat - 0.95).sin())
    }
}

/// The models it is made of.
#[derive(Clone, Copy, Default)]
pub(super) struct Plumage {
    fly: usize,
    sit: usize,
    wings: [usize; 4],
}
impl Plumage {
    pub(super) fn new(b: &mut Builder) -> Self {
        let mut add = |name: &str| b.model(pieces::model(name));
        Self { fly: add("bird_fly"), sit: add("bird_sit"), wings: ["wing_inner_l", "wing_outer_l", "wing_inner_r", "wing_outer_r"].map(&mut add) }
    }
    pub(super) fn sitting(&self, at: Mat4, show: &mut impl FnMut(usize, Mat4, Vec4)) {
        show(self.sit, at, Vec4::ONE);
    }
    pub(super) fn flying(&self, at: Mat4, w: &Wings, show: &mut impl FnMut(usize, Mat4, Vec4)) {
        show(self.fly, at, Vec4::ONE);
        let (a, b) = w.angles();
        for (k, s) in [1., -1.].into_iter().enumerate() {
            let inner = at * Mat4::from_rotation_translation(Quat::from_rotation_z(a * s), vec3(0.036 * s, 0.024, 0.045));
            let outer = inner * Mat4::from_rotation_translation(Quat::from_rotation_z(b * s) * Quat::from_rotation_y(0.22 * s), vec3(0.162 * s, 0., 0.));
            show(self.wings[2 * k], inner, Vec4::ONE);
            show(self.wings[2 * k + 1], outer, Vec4::ONE);
        }
    }
}

/// The ones that only play around in the sky.
pub(super) fn carefree(at: Vec3, s: f32, t: f32, p: &Plumage, show: &mut impl FnMut(usize, Mat4, Vec4)) {
    let a = t * 0.54 + s;
    let [here, next] = [a, a + 0.03].map(|a| at + yaw_dir(a) * (7. + 1.6 * (a * 1.7).sin()) + Y * (0.9 * (a * 2.9).sin()));
    let d = (next - here).normalize();
    let w = Wings { beat: t * TAU * 6.1 + s, strength: (0.5 + 1.2 * (t * 1.3 + s * 4.).sin()).clamp(0., 0.9), clock: 0. };
    let rot = Quat::from_rotation_arc(Z, d.with_y(0.).normalize()) * Quat::from_rotation_x(-d.y.asin()) * Quat::from_rotation_z(-0.42);
    p.flying(Mat4::from_rotation_translation(rot, here), &w, show);
}

fn smooth(way: &[Vec3]) -> Vec<Vec3> {
    let at = |k: isize| way[k.clamp(0, way.len() as isize - 1) as usize];
    let mut out = vec![way[0]];
    for k in 0..way.len() as isize - 1 {
        let (a, b, c, d) = (at(k - 1), at(k), at(k + 1), at(k + 2));
        let n = ((c - b).length() / GRAIN).ceil().max(1.);
        for j in 1..=n as usize {
            let t = j as f32 / n;
            let p = 0.5 * (2. * b + (c - a) * t + (2. * a - 5. * b + 4. * c - d) * t * t + (3. * b - a - 3. * c + d) * t * t * t);
            out.push(p);
        }
    }
    // The curve swings wider than its points: measure it again, so that a step along it is always as long.
    let (mut even, mut over) = (vec![out[0]], 0.);
    for w in out.windows(2) {
        let long = w[0].distance(w[1]);
        let mut at = GRAIN - over;
        while at <= long {
            even.push(w[0].lerp(w[1], at / long));
            at += GRAIN;
        }
        over = long - (at - GRAIN);
    }
    even.push(*way.last().unwrap());
    even
}

impl Default for Swallow {
    fn default() -> Self {
        Self {
            pos: BELL + Y * LEGS, vel: Vec3::ZERO, rot: Quat::from_rotation_y(FRAC_PI_2), mode: Mode::Sit, t: 0., stuck: 0., to: None, path: vec![], along: 0.,
            speed: 0., wings: Wings::default(), call: 2., yaw: FRAC_PI_2, hop: 0., seed: 7,
        }
    }
}

impl Swallow {
    fn dice(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.seed >> 8) as f32 / (1 << 24) as f32
    }
    fn perch(to: Option<usize>) -> Vec3 {
        to.map_or(BELL, |k| *WAY[k].last().unwrap()) + Y * LEGS
    }
    #[cfg(test)]
    pub(crate) fn at(&self) -> Vec3 {
        self.pos
    }
    #[cfg(test)]
    pub(crate) fn settled(&self) -> bool {
        self.mode == Mode::Sit
    }

    fn take_off(&mut self, way: impl IntoIterator<Item = Vec3>, ev: &mut Vec<Event>) {
        let mut all = vec![self.pos];
        all.extend(way);
        let end = Self::perch(self.to);
        let last = *all.last().unwrap();
        // In from above, against its own speed.
        all.push(end + (last - end).with_y(0.).normalize_or(Z) * 0.45 + Y * 0.34);
        all.push(end);
        self.path = smooth(&all);
        (self.mode, self.t, self.along) = (Mode::Fly, 0., 0.);
        self.speed = self.speed.max(1.5);
        ev.push(Event::Sfx(Sfx::Flutter, self.pos));
    }

    /// `to`: the landing she has to reach next, if she is on the way at all.
    pub(crate) fn update(&mut self, dt: f32, to: Option<usize>, player: Vec3, ev: &mut Vec<Event>) {
        self.t += dt;
        self.stuck += dt;
        self.call -= dt;
        let gap = player.distance(self.pos);
        if to != self.to {
            self.to = to;
            self.stuck = 0.;
            self.call = self.call.min(0.25);
            match to {
                Some(k) => self.take_off(WAY[k][..WAY[k].len() - 1].iter().copied(), ev),
                None => {
                    let over = (self.pos + BELL) * 0.5 + Y * 3.;
                    self.take_off([over, BELL + vec3(1.6, 1.3, 1.2)], ev)
                }
            }
        }
        if self.call <= 0. {
            self.call = if self.to.is_some() { 1.9 + 1.6 * self.dice() } else { 5. + 6. * self.dice() };
            ev.push(Event::Sfx(Sfx::Chirp, self.pos));
        }
        match self.mode {
            Mode::Sit => self.sit(dt, player, gap, ev),
            Mode::Fly => self.fly(dt, gap, ev),
        }
    }

    fn sit(&mut self, dt: f32, player: Vec3, gap: f32, ev: &mut Vec<Event>) {
        let end = Self::perch(self.to);
        self.speed = 0.;
        // It turns towards her in hops, as birds do.
        let d = player - end;
        let turn = wrap(d.x.atan2(d.z) - self.yaw);
        self.hop = (self.hop - dt / 0.17).max(0.);
        if self.hop > 0. {
            self.yaw = wrap(self.yaw + turn.clamp(-5.5, 5.5) * (dt * 9.).min(1.));
        } else if self.t > 0.5 && turn.abs() > 0.55 {
            self.hop = 1.;
        }
        let nod = (self.t * 2.3).sin().max(0.).powi(9) * 0.34;
        let look = ((player + Y * 1.3 - end).normalize_or(Z).y * 0.45).clamp(-0.2, 0.5);
        self.pos = end + Y * 0.10 * (PI * self.hop).sin();
        let rot = Quat::from_rotation_y(self.yaw) * Quat::from_rotation_x(nod - 0.16 - look);
        self.rot = self.rot.slerp(rot, (dt * 16.).min(1.));
        let Some(k) = self.to else {
            // At home it lets her come near, but not that near.
            if gap < 1.25 && self.t > 2. {
                let side = d.with_y(0.).normalize_or(X);
                let ring = [0.7, 2.1, 3.6, 5.1].map(|a| end - side * 1.4 + yaw_dir(a + self.yaw) * 2.6 + Y * (1.6 + 0.4 * a.sin()));
                self.take_off(ring, ev);
            }
            return;
        };
        if self.stuck > PATIENCE && gap > 3.2 {
            self.stuck = 0.;
            // Around her once, and off along the part of the way that lies ahead.
            let near = |p: &Vec3| (*p - player - Y * 1.3).length_squared();
            let way = WAY[k];
            let next = (0..way.len() - 1).min_by(|a, b| near(&way[*a]).total_cmp(&near(&way[*b]))).unwrap_or(0);
            let from = (end - player).with_y(0.).normalize_or(Z);
            let side = Y.cross(from);
            let head = player + Y * 1.75;
            let ring = [side * 1.9, -from * 1.7 + Y * 0.25, -side * 1.9, from * 2.2].map(|o| head + o);
            self.take_off(ring.into_iter().chain(way[next..way.len() - 1].iter().copied()), ev);
            self.call = 0.1;
        }
    }

    fn fly(&mut self, dt: f32, gap: f32, ev: &mut Vec<Event>) {
        let whole = (self.path.len() - 1) as f32 * GRAIN;
        let left = whole - self.along;
        // Never so far ahead that she loses sight of it, and always faster than a stroll.
        let free = 8.4 - 4.9 * ((gap - 6.) / 8.).clamp(0., 1.);
        let want = if self.to.is_some() { free } else { 8. }.min(1.3 + left * 2.1);
        self.speed += (want - self.speed).clamp(-16. * dt, 12. * dt);
        self.along += self.speed * dt;
        let spot = |s: f32| {
            let k = (s / GRAIN).clamp(0., self.path.len() as f32 - 1.001);
            self.path[k as usize].lerp(self.path[k as usize + 1], k.fract())
        };
        // The line bobs with the strokes.
        let here = spot(self.along) + Y * (0.05 * self.t.min(1.) * (self.t * 7.).sin() * (left * 0.5).min(1.));
        let ahead = (spot(self.along + 0.9) - spot(self.along)).normalize_or(self.rot * Z);
        let before = self.vel.normalize_or(ahead);
        self.vel = ahead * self.speed;
        let level = ahead.with_y(0.).normalize_or((self.rot * Z).with_y(0.).normalize_or(Z));
        let bank = (before.cross(ahead).y / dt * 0.17).clamp(-1., 1.);
        let flare = (1. - left / 1.3).clamp(0., 1.);
        self.yaw = level.x.atan2(level.z);
        let climb = ahead.y.clamp(-0.8, 0.8).asin() * (1. - flare) + 0.85 * flare;
        let rot = Quat::from_rotation_y(self.yaw) * Quat::from_rotation_x(-climb) * Quat::from_rotation_z(-bank);
        self.rot = self.rot.slerp(rot, (dt * 11.).min(1.));
        let effort = (0.25 + ahead.y * 0.9 + flare + (1. - self.t * 1.6).max(0.) + (4.5 - self.speed).max(0.) * 0.13).clamp(0., 1.);
        self.wings.update(dt, effort);
        self.pos = here;
        if self.to.is_some() && (self.t * 24.).floor() != ((self.t - dt) * 24.).floor() {
            ev.push(Event::Burst(Burst::Glint, self.pos - self.rot * Z * 0.3, Vec3::ZERO));
        }
        if self.along >= whole - 0.01 {
            (self.mode, self.t, self.hop) = (Mode::Sit, 0., 0.);
            self.pos = Self::perch(self.to);
        }
    }

    pub(super) fn draw(&self, p: &Plumage, show: &mut impl FnMut(usize, Mat4, Vec4)) {
        let at = Mat4::from_scale_rotation_translation(Vec3::splat(SIZE), self.rot, self.pos);
        let show = &mut |m: usize, at: Mat4, c: Vec4| show(m, at, c * BRIGHT);
        match self.mode {
            Mode::Sit => p.sitting(at, show),
            Mode::Fly => p.flying(at, &self.wings, show),
        }
    }
}

fn wrap(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_leads_waits_and_comes_back_for_her() {
        let (mut s, mut ev) = (Swallow::default(), vec![]);
        const DT: f32 = 1. / 60.;
        for _ in 0..300 {
            s.update(DT, None, START + X * 3., &mut ev);
        }
        assert!(s.settled() && s.at().distance(BELL) < 0.2);
        let mut player = START;
        for (k, gate) in GATES.into_iter().enumerate() {
            let (mut fastest, mut last) = (0.0_f32, s.at());
            for _ in 0..600 {
                s.update(DT, Some(k), player, &mut ev);
                fastest = fastest.max(s.at().distance(last) / DT);
                last = s.at();
                if s.settled() {
                    break;
                }
            }
            assert!(s.settled() && fastest < 11., "landing {k}: {fastest}");
            if k + 1 < STAGES {
                assert!(s.at().distance(gate.at) < 3.2, "landing {k}: it waits {:.1} m away", s.at().distance(gate.at));
            }
            // She dawdles: it fetches her.
            let mut nearest = f32::MAX;
            for _ in 0..900 {
                s.update(DT, Some(k), player, &mut ev);
                nearest = nearest.min(s.at().distance(player + Y * 1.7));
            }
            assert!(player.distance(s.at()) < 3.3 || nearest < 2.6, "landing {k}: {nearest}");
            player = gate.at;
        }
        assert!(ev.iter().any(|e| matches!(e, Event::Sfx(Sfx::Chirp, _))));
    }
}
