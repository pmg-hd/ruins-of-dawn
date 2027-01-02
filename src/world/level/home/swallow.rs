//! The swallow that knows the way. It is no marker: it flies the line she has to take and stays a few metres ahead of her, more of
//! them the faster she goes. Where she gets along the whole course is all that counts, never whether she touched anything. Only when
//! she dawdles does it settle on the next landing, look back and call, and when she is lost it comes back for her.
use super::*;
use std::sync::LazyLock;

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
const SIZE: f32 = 1.75;
const BRIGHT: Vec4 = vec4(1.35, 1.35, 1.4, 1.);
/// Seconds without progress until it goes back for her.
const PATIENCE: f32 = 6.;
const GRAIN: f32 = 0.2;
/// Over the landings: seen from behind her it flies above her head, not in front of her back.
const HIGH: f32 = 2.3;
/// How far it swings to both sides of its line.
const WEAVE: f32 = 0.75;
/// Landings she may leave out at once and still fly the same lap.
const SKIP: usize = 3;
/// And in a whole lap. Whoever has used them up comes back for the next landing, where the swallow waits.
const SPARE: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Mode {
    Sit,
    /// Along the course, ahead of her.
    Lead,
    /// Along a path of its own: home, or around her head.
    Roam,
}

/// The course as one even line, a little above the landings.
struct Course {
    line: Vec<Vec3>,
    /// How far along she is at each landing, and where the swallow turns off to sit down there.
    marks: [f32; STAGES],
    posts: [f32; STAGES],
}
static COURSE: LazyLock<Course> = LazyLock::new(Course::new);

impl Course {
    fn new() -> Self {
        let mut way = vec![BELL + Y * LEGS];
        let mut over = [Vec3::ZERO; STAGES];
        for (k, leg) in WAY.iter().enumerate() {
            let (perch, between) = leg.split_last().unwrap();
            way.extend(between);
            // After the first one it dives under the low beam.
            over[k] = if k + 1 < STAGES { perch.lerp(GATES[k].at, 0.5).with_y(GATES[k].at.y + if k == 0 { 1.5 } else { HIGH }) } else { *perch + Y * LEGS };
            way.push(over[k]);
        }
        let line = smooth(&way);
        let mut from = 0;
        let mut after = |p: Vec3| {
            let span = from..line.len().min(from + (34. / GRAIN) as usize);
            from = span.min_by(|a, b| line[*a].distance_squared(p).total_cmp(&line[*b].distance_squared(p))).unwrap();
            from as f32 * GRAIN
        };
        let mut marks = [0.; STAGES];
        for k in 0..STAGES - 1 {
            marks[k] = after(over[k]);
        }
        let mut posts = marks;
        marks[STAGES - 1] = after(GATES[STAGES - 1].at + Y * HIGH);
        posts[STAGES - 1] = (line.len() - 1) as f32 * GRAIN;
        Self { line, marks, posts }
    }
    fn at(&self, s: f32) -> Vec3 {
        let k = (s / GRAIN).clamp(0., self.line.len() as f32 - 1.001);
        self.line[k as usize].lerp(self.line[k as usize + 1], k.fract())
    }
    fn along(&self, s: f32) -> Vec3 {
        (self.at(s + 0.7) - self.at(s - 0.7)).normalize_or(Z)
    }
    /// Where along it `p` is, and how far off. The course crosses itself: a place close to the `last` one is likelier.
    fn find(&self, p: Vec3, last: f32) -> (f32, f32) {
        let (a, b) = ((last - 30.).max(0.), (last + 40.).min(self.posts[STAGES - 1]));
        let mut best = (f32::MAX, last, 0.);
        for k in ((a / GRAIN) as usize..=(b / GRAIN) as usize).step_by(2) {
            let (s, d) = (k as f32 * GRAIN, self.line[k].distance(p));
            let cost = d + if s > last { 0.05 * (s - last) } else { 0.09 * (last - s) };
            if cost < best.0 {
                best = (cost, s, d);
            }
        }
        (best.1, best.2)
    }
    /// Of the landings before and after, the floor of the lower one.
    fn floor(&self, s: f32) -> f32 {
        let next = self.marks.iter().position(|m| *m >= s).unwrap_or(STAGES - 1);
        GATES[next].at.y.min(if next == 0 { START.y } else { GATES[next - 1].at.y })
    }
}

pub(crate) struct Swallow {
    pos: Vec3,
    vel: Vec3,
    rot: Quat,
    mode: Mode,
    /// Since it sat down or took off.
    t: f32,
    /// On a lap, or at home.
    out: bool,
    /// The landing it sits on or is about to settle on, or the bell.
    post: Option<usize>,
    /// How far along the course it is, and how far she is. Her speed along it.
    s: f32,
    her: f32,
    pace: f32,
    seen: Option<Vec3>,
    /// She is up on the course, not on the grass below.
    up: bool,
    /// Since she last got anywhere, and where that was.
    stuck: f32,
    mark: f32,
    /// It joins the line from here, within so many seconds.
    gap: Vec3,
    join: f32,
    /// How far it has turned off the line towards this landing.
    settle: f32,
    near: usize,
    path: Vec<Vec3>,
    /// It circles over the landing where it waits, this far along the course.
    loops: Option<f32>,
    along: f32,
    speed: f32,
    wings: Wings,
    call: f32,
    yaw: f32,
    /// Of a hop, 1 to 0.
    hop: f32,
    seed: u32,
    /// Landings she has left out in this lap.
    missed: usize,
    /// Seconds it has been behind her, now and at the longest.
    #[cfg(test)]
    pub(crate) late: (f32, f32),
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
            pos: BELL + Y * LEGS, vel: Vec3::ZERO, rot: Quat::from_rotation_y(FRAC_PI_2), mode: Mode::Sit, t: 0., out: false, post: None, s: 0., her: 0.,
            pace: 0., seen: None, up: true, stuck: 0., mark: 0., gap: Vec3::ZERO, join: 1., settle: 0., near: 0, path: vec![], loops: None, along: 0., speed: 0.,
            wings: Wings::default(), call: 2., yaw: FRAC_PI_2, hop: 0., seed: 7, missed: 0,
            #[cfg(test)]
            late: (0., 0.),
        }
    }
}

fn soft(x: f32) -> f32 {
    let x = x.clamp(0., 1.);
    x * x * (3. - 2. * x)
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
    /// How many metres of the course it has on her.
    #[cfg(test)]
    pub(crate) fn lead(&self) -> f32 {
        self.s - self.her
    }

    /// How many landings she has behind her, if the last one counted was `gate`. She need not touch down on any of them: to come by
    /// at its height is enough, and a few may be left out.
    pub(crate) fn passed(&mut self, gate: usize, p: Vec3) -> usize {
        let over = |k: &usize| {
            let (g, d) = (GATES[*k], (p - GATES[*k].at).abs());
            d.x < g.zone.x + 1.1 && d.z < g.zone.z + 1.1 && (-0.5..3.2).contains(&(p.y - g.at.y))
        };
        let beyond = |k: &usize| self.out && self.up && self.her > COURSE.marks[*k] + 1.5;
        // The one she comes by costs nothing, all others between it and the last one do.
        let lost = |k: usize| k - gate + usize::from(!over(&k));
        let Some(k) = (gate..=self.last(gate)).rev().find(|k| (over(k) || beyond(k)) && self.missed + lost(*k) <= SPARE) else { return gate };
        self.missed += lost(k);
        k + 1
    }
    /// The furthest landing that would count now.
    fn last(&self, gate: usize) -> usize {
        (gate + SKIP.min(SPARE - self.missed)).min(STAGES - 1)
    }

    /// Where she is and how fast she gets on.
    fn watch(&mut self, dt: f32, player: Vec3) {
        let step = player - self.seen.replace(player).unwrap_or(player);
        let v = if step.length() < 1. { step / dt } else { Vec3::ZERO };
        self.pace += (v.dot(COURSE.along(self.her)).max(0.) - self.pace) * (dt * 5.).min(1.);
        let (s, off) = COURSE.find(player + Y * (HIGH - 0.2), self.her);
        if off < 6.5 {
            self.her = s.max(self.her - 9. * dt);
        }
        self.up = player.y > COURSE.floor(self.her) - 0.6;
        if (self.her - self.mark).abs() > 0.7 {
            (self.mark, self.stuck) = (self.her, 0.);
        }
    }

    fn take_off(&mut self, ev: &mut Vec<Event>) {
        (self.mode, self.t, self.settle) = (Mode::Lead, 0., 0.);
        self.speed = self.speed.max(1.5);
        ev.push(Event::Sfx(Sfx::Flutter, self.pos));
    }
    /// Off along the course from wherever it is now.
    fn lead_on(&mut self, s: f32, ev: &mut Vec<Event>) {
        self.take_off(ev);
        self.s = s;
        self.gap = self.pos - COURSE.at(s);
        self.join = (self.gap.length() / 8.).clamp(0.6, 1.6);
    }
    /// Somewhere else, by way of these points, and down on the bell if it is done for today.
    fn roam(&mut self, way: impl IntoIterator<Item = Vec3>, ev: &mut Vec<Event>) {
        let mut all = vec![self.pos];
        all.extend(way);
        if !self.out {
            let end = Self::perch(None);
            let last = *all.last().unwrap();
            // In from above, against its own speed.
            all.push(end + (last - end).with_y(0.).normalize_or(Z) * 0.45 + Y * 0.34);
            all.push(end);
            self.post = None;
        }
        self.path = smooth(&all);
        self.loops = None;
        self.take_off(ev);
        (self.mode, self.along) = (Mode::Roam, 0.);
    }

    /// `lap`: how many landings she has behind her, if she is on the way at all.
    pub(crate) fn update(&mut self, dt: f32, lap: Option<usize>, player: Vec3, ev: &mut Vec<Event>) {
        self.t += dt;
        self.stuck += dt;
        self.call -= dt;
        let gap = player.distance(self.pos);
        if lap.is_some() != self.out {
            (self.out, self.missed) = (lap.is_some(), 0);
            self.call = self.call.min(0.25);
            if self.out {
                (self.her, self.pace, self.seen, self.stuck, self.mark) = (0., 0., None, 0., 0.);
                self.lead_on(0., ev);
            } else if self.mode != Mode::Lead || self.s < COURSE.posts[STAGES - 2] {
                let over = (self.pos + BELL) * 0.5 + Y * 3.;
                self.roam([over, BELL + vec3(1.6, 1.3, 1.2)], ev)
            }
        }
        if self.call <= 0. {
            self.call = if self.out { 1.9 + 1.6 * self.dice() } else { 5. + 6. * self.dice() };
            ev.push(Event::Sfx(Sfx::Chirp, self.pos));
        }
        // Further than the last landing that would count it does not go, and from the grass only the next one does.
        let most = match lap {
            Some(gate) => {
                self.watch(dt, player);
                if self.up { self.last(gate) } else { gate.min(STAGES - 1) }
            }
            None => STAGES - 1,
        };
        let goal = if self.out { (self.her + 4.5 + 0.8 * self.pace.min(9.)).min(COURSE.posts[most]) } else { COURSE.posts[most] };
        match self.mode {
            Mode::Sit => self.sit(dt, goal, player, gap, ev),
            Mode::Lead => self.lead_her(dt, goal, gap),
            Mode::Roam => self.fly(dt, gap, ev),
        }
        #[cfg(test)]
        {
            self.late.0 = if self.out && self.lead() < 0.5 { self.late.0 + dt } else { 0. };
            self.late.1 = self.late.1.max(self.late.0);
        }
        if self.mode != Mode::Sit && self.out && (self.t * 24.).floor() != ((self.t - dt) * 24.).floor() {
            ev.push(Event::Burst(Burst::Glint, self.pos - self.rot * Z * 0.3, Vec3::ZERO));
        }
    }

    fn sit(&mut self, dt: f32, goal: f32, player: Vec3, gap: f32, ev: &mut Vec<Event>) {
        let end = Self::perch(self.post);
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
        if !self.out {
            // At home it lets her come near, but not that near.
            if gap < 1.25 && self.t > 2. {
                let side = d.with_y(0.).normalize_or(X);
                let ring = [0.7, 2.1, 3.6, 5.1].map(|a| end - side * 1.4 + yaw_dir(a + self.yaw) * 2.6 + Y * (1.6 + 0.4 * a.sin()));
                self.roam(ring, ev);
            }
            return;
        }
        let here = self.post.map_or(0., |k| COURSE.posts[k]);
        if goal > here + 0.5 {
            return self.lead_on(here, ev);
        }
        // Far behind, standing about, or on beyond a landing that she still needs.
        let lost = gap > 3.2 && (self.stuck > PATIENCE || self.t > 1.5 && (gap > 21. || self.her > here + 2.5));
        // From afar a bird that sits is a speck: now and then it takes off, circles over the landing and sits down again.
        if !lost && gap > 6. && self.t > 1.3 {
            let back = d.with_y(0.).normalize_or(Z);
            let side = Y.cross(back);
            self.roam([side * 1.1 + Y * 1.2, back * 1.3 + Y * 2.1, -side * 1.3 + Y * 2.3, -back * 1.1 + Y * 1.9, side * 1.2 + Y * 1.5].map(|o| end + o), ev);
            self.loops = Some(here);
            return;
        }
        if lost {
            self.stuck = 0.;
            // Around her once. The course goes on from there.
            let from = (end - player).with_y(0.).normalize_or(Z);
            let side = Y.cross(from);
            let head = player + Y * 1.75;
            self.roam([side * 1.9, -from * 1.7 + Y * 0.25, -side * 1.9, from * 2.2].map(|o| head + o), ev);
            self.call = 0.1;
        }
    }

    /// Ahead of her along the course. It passes over a landing that she is about to reach, and settles on one that will take her longer.
    fn lead_her(&mut self, dt: f32, goal: f32, gap: f32) {
        let n = COURSE.posts.iter().position(|q| *q > self.s - 0.01).unwrap_or(STAGES - 1);
        let post = COURSE.posts[n];
        let landing = !self.out || goal <= post + if self.settle > 0.01 { 0.9 } else { 0.5 };
        let behind = self.out && self.s < self.her + 1.5;
        let left = post - self.s;
        let want = if landing {
            // Never so far ahead that she loses sight of it, and always faster than a stroll.
            let free = if behind { 15. } else { 8.4 - 4.9 * ((gap - 6.) / 8.).clamp(0., 1.) };
            free.max(self.pace).min(1.3 + left * 2.1)
        } else {
            (self.pace + 2.4 * (goal - self.s)).clamp(2.6, if behind { 22. } else { 17. })
        };
        self.speed += (want - self.speed).clamp(-17. * dt, if behind { 60. } else { 15. } * dt);
        self.s += self.speed * dt;
        if landing {
            self.s = self.s.min(post);
        }
        let left = post - self.s;
        // Called away from a landing it was about to settle on, it swings back to the line first.
        let goal = if landing && self.near == n { soft(1. - left / 2.6) } else { 0. };
        self.settle += (goal - self.settle).clamp(-3.2 * dt, 3.2 * dt);
        if self.settle < 0.001 {
            self.near = n;
        }
        let end = Self::perch(Some(self.near));
        let free = (1. - soft(self.t / self.join)).max(0.);
        // The line bobs with the strokes.
        let bob = 0.05 * self.t.min(1.) * (self.t * 7.).sin() * (1. - self.settle);
        let aside = Y.cross(COURSE.along(self.s)) * (WEAVE * (self.s * 0.37).sin() * self.t.min(1.) * (1. - self.settle));
        let here = COURSE.at(self.s) + aside + self.gap * free + (end - COURSE.at(COURSE.posts[self.near])) * self.settle + Y * bob;
        // A look over its shoulder now and then.
        let back = (((self.t * 0.37).fract() - 0.8).max(0.) * PI / 0.2).sin() * (1. - self.settle);
        self.glide(dt, here, self.settle, 0.75 * back);
        if landing && self.near == n && left < 0.02 && self.settle > 0.985 && self.t > self.join {
            (self.mode, self.t, self.hop, self.post) = (Mode::Sit, 0., 0., Some(n));
            self.pos = end;
        }
    }

    /// To the next point of its flight, and how it holds itself on the way. `flare`: how much it brakes for a perch.
    fn glide(&mut self, dt: f32, here: Vec3, flare: f32, glance: f32) {
        let before = self.vel.normalize_or(self.rot * Z);
        self.vel = self.vel.lerp((here - self.pos) / dt, (dt * 22.).min(1.));
        let ahead = self.vel.normalize_or(before);
        let level = ahead.with_y(0.).normalize_or((self.rot * Z).with_y(0.).normalize_or(Z));
        let bank = (before.cross(ahead).y / dt * 0.17).clamp(-1., 1.);
        self.yaw = level.x.atan2(level.z);
        let climb = ahead.y.clamp(-0.8, 0.8).asin() * (1. - flare) + 0.85 * flare;
        let rot = Quat::from_rotation_y(self.yaw + glance) * Quat::from_rotation_x(-climb) * Quat::from_rotation_z(-bank - 0.5 * glance);
        self.rot = self.rot.slerp(rot, (dt * 11.).min(1.));
        let effort = (0.25 + ahead.y * 0.9 + flare + (1. - self.t * 1.6).max(0.) + (4.5 - self.speed).max(0.) * 0.13).clamp(0., 1.);
        self.wings.update(dt, effort);
        self.pos = here;
    }

    fn fly(&mut self, dt: f32, gap: f32, ev: &mut Vec<Event>) {
        let whole = (self.path.len() - 1) as f32 * GRAIN;
        let left = whole - self.along;
        let free = 8.4 - 4.9 * ((gap - 6.) / 8.).clamp(0., 1.);
        let want = if self.out { free } else { 8_f32.min(1.3 + left * 2.1) };
        self.speed += (want - self.speed).clamp(-16. * dt, 12. * dt);
        self.along += self.speed * dt;
        let k = (self.along / GRAIN).clamp(0., self.path.len() as f32 - 1.001);
        let here = self.path[k as usize].lerp(self.path[k as usize + 1], k.fract());
        let bob = 0.05 * self.t.min(1.) * (self.t * 7.).sin() * (left * 0.5).min(1.);
        self.glide(dt, here + Y * bob, if self.out { 0. } else { (1. - left / 1.3).clamp(0., 1.) }, 0.);
        // She is off again, or it has been around her.
        if self.out && (self.along >= whole - 0.01 || self.pace > 2.5 && self.t > 0.5) {
            let on = self.loops.take().filter(|s| *s > self.her + 1.).unwrap_or(self.her + 2.5);
            self.lead_on(on, ev);
        } else if self.along >= whole - 0.01 {
            (self.mode, self.t, self.hop) = (Mode::Sit, 0., 0.);
            self.pos = Self::perch(None);
        }
    }

    pub(super) fn draw(&self, p: &Plumage, show: &mut impl FnMut(usize, Mat4, Vec4)) {
        let at = Mat4::from_scale_rotation_translation(Vec3::splat(SIZE), self.rot, self.pos);
        let show = &mut |m: usize, at: Mat4, c: Vec4| show(m, at, c * BRIGHT);
        match self.mode {
            Mode::Sit => p.sitting(at, show),
            Mode::Lead | Mode::Roam => p.flying(at, &self.wings, show),
        }
    }
}

fn wrap(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}

#[cfg(test)]
mod tests {
    use super::*;
    const DT: f32 = 1. / 60.;

    /// She goes from point to point at `speed`, with a hop over every gap.
    struct Run {
        bird: Swallow,
        gate: usize,
        p: Vec3,
        ev: Vec<Event>,
        /// The longest gap to her, and its highest speed.
        far: f32,
        fastest: f32,
    }
    impl Run {
        fn new() -> Self {
            let mut r = Self { bird: Swallow::default(), gate: 0, p: START, ev: vec![], far: 0., fastest: 0. };
            for _ in 0..240 {
                r.bird.update(DT, None, START, &mut r.ev);
            }
            assert!(r.bird.settled() && r.bird.at().distance(BELL) < 0.2);
            r
        }
        fn tick(&mut self, p: Vec3) {
            self.p = p;
            let last = self.bird.at();
            self.gate = self.bird.passed(self.gate, p).max(self.gate);
            self.bird.update(DT, (self.gate < STAGES).then_some(self.gate), p, &mut self.ev);
            self.fastest = self.fastest.max(self.bird.at().distance(last) / DT);
        }
        fn go(&mut self, to: Vec3, speed: f32) {
            let (from, long) = (self.p, self.p.distance(to));
            let n = (long / speed / DT).ceil().max(1.) as usize;
            // A hop over level ground, and nothing to speak of on a short stretch.
            let hop = if long > 3. { (0.12 * long).min(1.6) } else { 0. };
            for k in 1..=n {
                let t = k as f32 / n as f32;
                self.tick(from.lerp(to, t) + Y * (4. * hop * t * (1. - t)));
                self.far = self.far.max(self.bird.at().distance(self.p));
            }
        }
        fn rest(&mut self, seconds: f32) {
            for _ in 0..(seconds / DT) as usize {
                self.tick(self.p);
                self.far = self.far.max(self.bird.at().distance(self.p));
            }
        }
        fn nearest(&mut self, seconds: f32) -> f32 {
            (0..(seconds / DT) as usize).fold(f32::MAX, |n, _| {
                self.tick(self.p);
                n.min(self.bird.at().distance(self.p + Y * 1.7))
            })
        }
    }
    /// The way over the landings, as she takes it.
    fn over(k: usize) -> Vec<Vec3> {
        let to = GATES[k].at;
        // Up the wall of the dovecote.
        if k == 9 { vec![vec3(-38.6, 2.6, 27.2), vec3(-39.2, 6.6, 27.3), vec3(-38.6, 8.2, 28.3), to] } else { vec![to] }
    }

    #[test]
    fn the_course_is_one_line_past_every_landing() {
        let c = &*COURSE;
        for k in 0..STAGES {
            let floor = GATES[k].at;
            let d = c.at(c.marks[k]) - floor;
            assert!(d.with_y(0.).length() < 2.3 && (0.5..3.6).contains(&d.y), "landing {k}: {d}");
            assert!(k == 0 || c.marks[k] > c.marks[k - 1] + 3., "landing {k} comes after the one before: {:?}", c.marks);
            let (s, _) = c.find(floor + Y * (HIGH - 0.2), c.marks[k] - 6.);
            assert!((s - c.marks[k]).abs() < 2.6, "landing {k}: found at {s}, not {}", c.marks[k]);
        }
    }

    #[test]
    fn it_stays_ahead_of_whoever_runs_well() {
        for (name, speed, skip, wide) in [
            ("perfect", 6.2, &[][..], 0.),
            ("sprint", 8.5, &[], 0.),
            ("skipping", 7., &[1, 4, 7, 12], 0.),
            ("two at once", 7., &[4, 5, 10], 0.),
            ("wide", 6.2, &[], 2.4),
            ("slow", 2.2, &[], 0.),
        ] {
            let mut r = Run::new();
            r.tick(START);
            for k in 0..STAGES {
                if !skip.contains(&k) {
                    for p in over(k) {
                        let side = Y.cross(GATES[k].dir) * if k % 2 == 0 { wide } else { -wide };
                        r.go(p + if k + 1 < STAGES { side } else { Vec3::ZERO }, speed);
                    }
                }
            }
            assert_eq!(r.gate, STAGES, "{name}: every landing counts");
            assert!(r.bird.late.1 < if skip.is_empty() { 0.5 } else { 0.85 }, "{name}: behind her for {:.2} s", r.bird.late.1);
            assert!(r.far < 20., "{name}: {:.1} m away", r.far);
            assert!(r.fastest < 32., "{name}: {:.1} m/s", r.fastest);
            r.rest(6.);
            assert!(r.bird.settled() && r.bird.at().distance(BELL) < 0.2, "{name}: home again, not at {}", r.bird.at());
        }
    }

    /// A few landings may be left out, half of the course may not.
    #[test]
    fn nobody_skips_half_the_course() {
        let mut r = Run::new();
        r.tick(START);
        let jump = |r: &mut Run, k: usize| over(k).into_iter().for_each(|p| r.go(p, 7.));
        for k in [0, 4] {
            jump(&mut r, k);
        }
        assert_eq!(r.gate, 5, "three at once are forgiven");
        for k in 8..STAGES {
            jump(&mut r, k);
        }
        assert!(r.gate < 8, "three more are not: {}", r.gate);
        // She goes back to where the swallow waits, and the rest of the lap counts.
        let next = r.gate;
        r.rest(8.);
        for k in next..STAGES {
            jump(&mut r, k);
        }
        assert_eq!(r.gate, STAGES);
    }

    #[test]
    fn it_waits_in_sight_and_comes_back_for_her() {
        let mut r = Run::new();
        r.tick(START);
        // She does not set off: it sits on the first landing and then comes for her.
        r.rest(3.);
        assert!(r.bird.at().distance(GATES[0].at) < 4.8, "{}", r.bird.at());
        assert!(r.nearest(9.) < 2.6);
        for k in 0..5 {
            for p in over(k) {
                r.go(p, 5.5);
            }
            r.rest(4.);
            let waits = (k + 1..k + 3).map(|k| r.bird.at().distance(Swallow::perch(Some(k)))).fold(f32::MAX, f32::min);
            assert!(r.bird.lead() > 2. && waits < 4., "landing {k}: {:.1} {waits:.1}", r.bird.lead());
            assert!(r.nearest(11.) < 2.6, "landing {k}");
        }
        // Down on the grass under the big swing. She walks back to the vines and climbs up again.
        r.go(vec3(-36.3, 0., 3.), 7.);
        assert_eq!(r.gate, 5);
        assert!(r.nearest(11.) < 2.6);
        r.go(vec3(-34., 0., -1.), 3.);
        r.go(vec3(-34., 3.1, -3.5), 2.);
        assert!(r.bird.lead() > 0.5);
        // From below the landings do not count, however far she gets.
        r.go(vec3(-33., 0., 2.), 5.);
        r.go(vec3(-33., 0., 16.), 5.);
        r.rest(1.);
        assert_eq!(r.gate, 5);
        r.go(GATES[5].at, 5.);
        r.bird.late.1 = 0.;
        for k in 6..STAGES {
            for p in over(k) {
                r.go(p, 6.);
            }
        }
        assert!(r.gate == STAGES && r.bird.late.1 < 0.5, "{} {}", r.gate, r.bird.late.1);
        assert!(r.ev.iter().any(|e| matches!(e, Event::Sfx(Sfx::Chirp, _))));
    }
}
