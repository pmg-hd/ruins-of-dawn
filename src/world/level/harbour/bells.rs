//! Marenza's visual language. Each cord keeps its own impulse, independent of
//! the retained answer. A wrong stroke drops all three flags, even on mute.
use super::*;
use Flag::*;
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Control {
    Mooring,
    Crown,
    Fish,
    Wing,
    Clapper,
    Hatch,
    Pin,
    Socket,
    Tide,
    Sail,
    Lookout,
}

impl Control {
    pub fn prompt(self) -> &'static str {
        use Control::*;
        match self {
            Lookout => "prompt.lookout",
            Mooring => "prompt.mooring",
            Crown => "prompt.crown",
            Fish => "prompt.fish",
            Wing => "prompt.wing",
            Clapper => "prompt.clapper",
            Hatch => "prompt.hatch",
            Pin => "prompt.pin",
            Socket => "prompt.socket",
            Tide => "prompt.tide",
            Sail => "prompt.sail",
        }
    }

    pub fn ready(self, f: &BTreeSet<Flag>) -> bool {
        use Control::*;
        let has = |v| f.contains(&v);
        match self {
            Lookout => true,
            Mooring => has(TowEye) && !has(BoatDocked),
            Crown | Fish | Wing => has(VaneFree) && !has(TowerChain),
            Clapper => has(TowerChain) && !has(StoreChain),
            Hatch => !has(ChapelOpen),
            Pin => has(FoundryOpen) && has(StoreChain) && !has(PinTaken) && !has(ClockStopped),
            Socket => has(PinTaken) && !has(ClockStopped),
            Tide => has(ShipReady) && !has(TideBell),
            Sail => has(ThirdPage) && has(ShipReady),
        }
    }

    pub fn pull(self, b: &mut Bells, f: &mut BTreeSet<Flag>, at: Vec3, ev: &mut Vec<Event>) {
        use Control::*;
        if !self.ready(f) {
            return;
        }
        b.shot = match self {
            Lookout => Some((View::Lookout, 0.)),
            Mooring => Some((View::Boat, 0.)),
            Fish | Wing | Crown => Some((View::Flags, 0.)),
            Socket => Some((View::Arsenal, 0.)),
            Sail => Some((View::Sail, 0.)),
            _ => None,
        };
        let mut sound = Sfx::Lever;
        let set = match self {
            Mooring => BoatDocked,
            Crown | Fish | Wing => {
                let k = match self {
                    Fish => 0,
                    Wing => 1,
                    _ => 2,
                };
                b.stroke[k] = 1.0;
                if k != b.notes {
                    b.notes = 0;
                    ev.push(Event::Sfx(Sfx::BlockPush, at));
                    return;
                }
                b.notes += 1;
                ev.push(Event::Sfx(Sfx::Bell, at));
                if b.notes < 3 {
                    return;
                }
                TowerChain
            }
            Clapper => {
                sound = Sfx::Bell;
                StoreChain
            }
            Hatch => ChapelOpen,
            Pin => PinTaken,
            Socket => ClockStopped,
            Tide => {
                b.stroke[4] = 1.;
                ev.push(Event::Say("say.harbour_tide"));
                sound = Sfx::Bell;
                TideBell
            }
            Lookout => {
                ev.push(Event::Say("say.harbour_tower"));
                return;
            }
            Sail => {
                ev.push(Event::Say("say.harbour_sail"));
                return;
            }
        };
        f.insert(set);
        ev.push(Event::Sfx(sound, at));
    }
}

pub fn objective(f: &BTreeSet<Flag>) -> &'static str {
    let has = |v| f.contains(&v);
    if has(ThirdPage) {
        "objective.sail"
    } else if has(ShipReady) {
        "objective.page"
    } else if has(WharfWon) {
        "objective.trabuco"
    } else if has(ArsenalOpen) {
        "objective.captain"
    } else if has(PinTaken) {
        "objective.socket"
    } else if has(TowerChain) && has(StoreChain) && !has(FoundryOpen) {
        "objective.foundry"
    } else if has(TowerChain) && has(StoreChain) {
        "objective.clock"
    } else if has(TowerChain) && !has(SluiceOpen) {
        "objective.sluice"
    } else if has(TowerChain) {
        "objective.clapper"
    } else if has(BoatDocked) {
        "objective.peal"
    } else {
        "objective.lines"
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    Boat,
    Flags,
    Lookout,
    Arsenal,
    Garden,
    Page,
    Sail,
}

#[derive(Clone, Debug, Default)]
pub struct Bells {
    shot: Option<(View, f32)>,
    board: bool,
    notes: usize,
    stroke: [f32; 5],
    raised: [f32; 3],
    clapper: f32,
    sign: f32,
    stair: f32,
}

impl Bells {
    pub fn showing(&self) -> bool {
        self.shot.is_some()
    }
    pub fn voyage(&self) -> Option<Mat4> {
        let (View::Sail, t) = self.shot? else { return None };
        let pos = vec3(-6. + t * 2.2, 0.11 * (t * 2.6).sin(), 222. + t * 2.91);
        let roll = Quat::from_rotation_x((t * 1.7).sin() * 0.019);
        Some(Mat4::from_rotation_translation(Quat::from_rotation_y(-0.93) * roll, pos) * Mat4::from_translation(-SHIP))
    }
    pub fn read(&mut self) {
        self.shot = Some((View::Page, 0.));
    }
    pub fn reading(&self) -> bool {
        matches!(self.shot, Some((View::Page, _)))
    }
    pub fn garden(&mut self) {
        self.shot = Some((View::Garden, 0.));
    }
    pub fn on_watch(&self) -> bool {
        matches!(self.shot,Some((View::Arsenal,t)) if t>3.25)
    }
    pub fn sailing(&self) -> bool {
        matches!(self.shot, Some((View::Sail, _)))
    }
    pub fn steer(&mut self, i: &Input) {
        if let Some((kind, t)) = self.shot {
            if kind == View::Sail {
                if t > 0.7 && i.interact.pressed {
                    self.shot = Some((kind, 6.));
                }
            } else if i.mv.length() > 0.12
                || i.look.length() > 0.01
                || i.jump.pressed
                || i.fire.pressed
                || i.aim.held
                || (t > 0.3 && i.interact.pressed)
            {
                self.shot = None;
            }
        }
    }
    pub fn view(&self, cam: &mut Camera, still: bool) {
        let Some((kind, t)) = self.shot else { return };
        let k = if still { 0.5 } else { t };
        let (eye, target, fov) = match kind {
            View::Flags => (vec3(0.96, 11.51, 71.15), vec3(0., 11.74, 78.), 0.88),
            View::Page => (vec3(4.4, 3.56, 166.54), vec3(5.6, 3.27, 166.6), 0.99),
            View::Lookout => (vec3(-3.5, 34.3 + k * 0.3, 86.1), vec3(4., 12., 170.), 0.56),
            View::Arsenal if self.on_watch() => (vec3(14.2, 1.62, 151.31), vec3(22.45, 0.99, 140.1), 0.244),
            View::Arsenal => (vec3(-5., 3.7, 119.3), vec3(0., 5.2, 129.), 0.86),
            View::Boat => (vec3(-29.65, 5.8, 49.3), vec3(-33.9 - k, 0.95, 57.5), 0.96),
            View::Garden => (vec3(42., 9.2, 54.), vec3(-11., 10.4, 71.), 0.70),
            View::Sail => (vec3(15., 11.1 + k * 0.45, 186. + k * 1.4), vec3(-5.2 + 2.2 * k, 7.4, 224. + k * 2.9), 0.81 - k * 0.014),
        };
        (cam.eye, cam.target, cam.fov_y) = (eye, target, fov);
    }

    pub fn reset(&mut self, flags: &BTreeSet<Flag>, taken: &[bool]) {
        let solved = flags.contains(&TowerChain);
        *self = Self {
            notes: if solved { 3 } else { 0 },
            raised: [solved as u8 as f32; 3],
            sign: taken.get(8).copied().unwrap_or(false) as u8 as f32,
            stair: flags.contains(&ClockStopped) as u8 as f32,
            clapper: flags.contains(&StoreChain) as u8 as f32,
            ..Default::default()
        };
    }
    pub fn tick(&mut self, dt: f32, p: Vec3, flags: &BTreeSet<Flag>, taken: &[bool], ev: &mut Vec<Event>) {
        if taken[8] {
            self.sign = (self.sign + dt * 1.65).min(1.);
        }
        if flags.contains(&ClockStopped) {
            self.stair = (self.stair + dt * 0.44).min(1.);
        }
        if let Some((kind, t)) = &mut self.shot {
            *t += dt;
            let duration = match kind {
                View::Page => 4.5,
                View::Flags => 1.9,
                View::Sail => 5.6,
                View::Lookout => 5.,
                View::Boat => 3.1,
                View::Garden => 3.3,
                View::Arsenal => 5.8,
            };
            if *t >= duration {
                if *kind == View::Sail {
                    ev.push(Event::RelicTaken);
                }
                self.shot = None;
            }
        }
        let on = (8.0..14.0).contains(&p.x) && (16.0..17.5).contains(&p.z) && p.y.abs() < 0.22;
        if on && !self.board {
            self.stroke[3] = 1.;
            ev.push(Event::Sfx(Sfx::Bell, p));
        }
        self.board = on;
        if flags.contains(&TowerChain) {
            self.notes = 3;
        }
        for (i, up) in self.raised.iter_mut().enumerate() {
            let goal = (i < self.notes) as u8 as f32;
            *up += (goal - *up).clamp(-dt * 3.5, dt * 2.5);
        }
        if flags.contains(&StoreChain) {
            self.clapper = (self.clapper + dt / 2.2).min(1.);
        }
        for s in &mut self.stroke {
            *s = (*s - dt * 1.15).max(0.);
        }
    }
}

pub enum Motion {
    Cord(usize),
    Bird(usize),
    Flag(usize),
    Bell(usize),
    Board,
    Pin(bool),
    Pendulum,
    Hand,
    Clapper,
    Sign(usize),
    Stair(usize, Quat),
}
pub struct Rigging {
    pub model: usize,
    pub at: Vec3,
    part: Motion,
}
impl Rigging {
    // Only traversable parts need a matching collision pose. An inclined
    // ramp under the individual treads keeps the same pitch as the flight.
    pub fn collision(&self) -> Option<(usize, Quat)> {
        match self.part {
            Motion::Sign(col) => Some((col, Quat::IDENTITY)),
            Motion::Stair(col, rot) => Some((col, rot)),
            _ => None,
        }
    }
    pub fn pose(&self, b: &Bells, f: &BTreeSet<Flag>, time: f32) -> (Vec3, Quat) {
        let mut at = self.at;
        let mut rot = Quat::IDENTITY;
        let pull = |k: usize| (b.stroke[k] * PI).sin();
        match self.part {
            Motion::Sign(_) => {
                rot = Quat::from_rotation_x(PI * 0.5 * (1. - b.sign * b.sign * (3. - 2. * b.sign)));
                at += rot * N * 0.55;
            }
            Motion::Stair(..) => at.y += 4.8 * (1. - b.stair * b.stair * (3. - 2. * b.stair)),
            Motion::Cord(k) => at.y -= pull(k) * 0.46,
            Motion::Bird(k) => rot = Quat::from_rotation_y(if k == 3 { pull(k) } else { b.raised[k] } * 1.64),
            Motion::Flag(k) => at.y += b.raised[k] * 1.48,
            Motion::Bell(k) => rot = Quat::from_rotation_z((b.stroke[k] * 14.).sin() * b.stroke[k] * 0.60),
            Motion::Board => at.y -= pull(3) * 0.055,
            Motion::Pin(socket) => {
                if (socket && !f.contains(&ClockStopped)) || (!socket && f.contains(&PinTaken)) {
                    at.y -= 1.4;
                }
            }
            Motion::Clapper => {
                // The taut line takes up the weight as soon as the weeds
                // let go. Clear the swimmer's turning arc, then brake at the bell.
                let left = 1. - b.clapper;
                at.y += 4.6 * (1. - left * left * left);
            }
            Motion::Hand => {
                let angle = if f.contains(&ClockStopped) { 0. } else { time * PI / 5. };
                rot = Quat::from_rotation_x(angle);
            }
            Motion::Pendulum => {
                let phase = (time * PI / 5.).cos();
                let angle = if f.contains(&ClockStopped) { 0.0 } else { phase * 0.71 };
                rot = Quat::from_rotation_x(angle);
            }
        }
        (at, rot)
    }
}

pub fn moving(b: &mut Builder, at: Vec3, part: Motion, m: Model) {
    let model = b.model(m);
    b.level.rigging.push(Rigging { model, at, part });
}

pub const TEAL: Vec3 = vec3(0.11, 0.48, 0.56);
pub const WINE: Vec3 = vec3(0.79, 0.19, 0.13);
pub const BRASS: Vec3 = vec3(1.0, 0.78, 0.31);
pub const IVORY: Vec3 = vec3(1.0, 0.91, 0.72);

pub fn stripe(b: &mut Builder, a: Vec3, end: Vec3, r: f32) {
    let g = b.buf(Mat::Cloth, a);
    let n = (a.distance(end) * 2.8).round().max(2.);
    for j in 0..n as usize {
        g.tint = if j % 2 == 0 { WINE } else { IVORY };
        g.tube(&[a.lerp(end, j as f32 / n), a.lerp(end, (j + 1) as f32 / n)], r, r, 6);
    }
    g.tint = Vec3::ONE;
}

/// Raised brass silhouettes, always read from the south. 0 fish, 1 wing,
/// 2 crown, 3 the little processional boat.
pub fn emblem(b: &mut Builder, c: Vec3, k: usize, scale: f32) {
    let g = b.buf(Mat::Cloth, c);
    g.tint = BRASS;
    let mut line = |x, y, a, h, w: f32| {
        let points = [vec3(x, y, 0.), vec3(a, h, 0.)].map(|v| c + v * scale);
        g.tube(&points, w * scale, w * scale, 7);
    };
    match k {
        0 => {
            for s in [1., -1.] {
                line(-0.66, 0., -0.20, s * 0.29, 0.105);
                line(-0.20, s * 0.29, 0.31, 0., 0.10);
                line(0.31, 0., 0.68, s * 0.29, 0.11);
            }
            line(0.66, -0.30, 0.66, 0.30, 0.09);
            line(-0.38, -0.05, -0.38, 0.05, 0.08);
        }
        1 => {
            // A swept wing with separated primary feathers and a curled tip.
            line(0.52, -0.14, 0.24, 0.22, 0.092);
            line(0.24, 0.22, -0.70, 0.51, 0.099);
            line(-0.68, 0.49, -0.51, 0.29, 0.088);
            line(-0.56, 0.08, 0.11, 0.11, 0.085);
            line(-0.37, -0.22, 0.06, -0.12, 0.084);
            line(-0.09, -0.48, 0.18, -0.32, 0.084);
            line(0.18, -0.32, 0.30, -0.1, 0.087);
            line(0.30, -0.1, 0.12, 0.1, 0.085);
        }
        2 => {
            line(-0.48, -0.32, 0.48, -0.32, 0.12);
            for s in [1., -1.] {
                line(0., 0.52, s * 0.28, -0.14, 0.10);
                line(s * 0.28, -0.14, s * 0.61, 0.37, 0.10);
                line(s * 0.61, 0.37, s * 0.47, -0.34, 0.10);
            }
        }
        _ => {
            line(-0.72, 0., 0.65, 0., 0.09);
            line(0., 0., 0., 0.68, 0.08);
            line(-0.74, 0., -0.42, -0.28, 0.11);
            line(-0.42, -0.28, 0.41, -0.28, 0.12);
            line(0.41, -0.28, 0.62, 0., 0.11);
            line(0., 0.61, -0.42, 0.15, 0.09);
        }
    }
    g.tint = Vec3::ONE;
}

pub fn mural(b: &mut Builder, c: Vec3, s: f32) {
    for (z, half, tint) in [(0., vec3(4.32, 1.24, 0.13), BRASS), (-0.10, vec3(4.20, 1.11, 0.10), TEAL * 0.68)] {
        b.show_at(Mat::Cloth, Frame3::at(c + N * z * s), half * s, tint);
    }
    for (j, k) in [3, 0, 1, 2].into_iter().enumerate() {
        emblem(b, c + vec3(3.0 - j as f32 * 2., 0.08, -0.27) * s, k, s);
    }
    for i in 0..14 {
        let a = c + vec3(-3.92 + i as f32 * 0.56, -0.77, -0.26) * s;
        b.buf(Mat::Gold, c).tube(&[a, a + vec3(0.28, 0.08, 0.) * s, a + E * 0.56 * s], 0.04 * s, 0.04 * s, 5);
    }
}

pub fn bell(b: &mut Builder, at: Vec3, k: usize, s: f32) {
    let mut m = Model::new();
    let g = buf(&mut m, Mat::Gold);
    g.lathe(
        Frame3::at(Vec3::ZERO),
        &[(0.53, -1.), (0.64, -0.97), (0.56, -0.87), (0.48, -0.84), (0.32, -0.22), (0.19, -0.12), (0.09, 0.)].map(|(r, y)| (r * s, y * s)),
        16,
        true,
    );
    g.lathe(Frame3::at(Vec3::ZERO), &[(0., -1.2), (0.13, -1.09), (0.055, -1.), (0.06, -0.26)].map(|(r, y)| (r * s, y * s)), 10, true);
    moving(b, at, Motion::Bell(k), m);
}

pub fn bird(b: &mut Builder, at: Vec3, k: usize) {
    let mut m = Model::new();
    let g = buf(&mut m, Mat::Cloth);
    g.tint = BRASS;
    g.tube(&[vec3(-0.56, 0.28, 0.), vec3(-0.25, 0.22, 0.), vec3(0.04, 0.19, 0.), vec3(0.28, 0.42, 0.)], 0.06, 0.17, 8);
    g.tube(&[vec3(0.28, 0.42, 0.), vec3(0.63, 0.36, 0.)], 0.11, 0.01, 6);
    for s in [-1., 1.] {
        g.tube(&[vec3(0., 0.25, 0.12 * s), vec3(-0.18, 0.5, 0.29 * s), vec3(-0.31, 0.70, 0.36 * s)], 0.16, 0.018, 6);
    }
    moving(b, at, Motion::Bird(k), m);
}

pub fn board(b: &mut Builder) {
    let mut m = Model::new();
    let g = buf(&mut m, Mat::Wood);
    g.tint = vec3(1., 0.74, 0.55);
    for i in -1..=1 {
        g.bevel_box(Frame3::at(N * i as f32 * 0.48), vec3(2.94, 0.045, 0.23), 0.027);
    }
    moving(b, vec3(11., 0.052, 16.75), Motion::Board, m);
    let top = vec3(13.1, 3.9, 16.75);
    b.show_tinted(Mat::Wood, top - vec3(0.92, 0., 0.11), top + vec3(1., 0.18, 0.11), IVORY);
    stripe(b, vec3(13.65, 0.08, 16.75), top + E * 0.55, 0.045);
    b.hull(vec3(13.6, 0., 16.68), vec3(13.7, 3.9, 16.82), Surface::Wood);
    bird(b, top + Vec3::Y * 0.18, 3);
    bell(b, top - W * 0.04, 3, 0.88);
    b.near(vec3(11., 0., 16.75), 2., Action::Say("say.harbour_board"));
}

pub fn cords(b: &mut Builder) {
    for (k, x, kind) in [(0, 0., Control::Fish), (1, -3., Control::Wing), (2, 3., Control::Crown)] {
        let root = vec3(x, 8.5, 76.);
        b.usable(UseKind::Port(kind), root, S, true);
        stripe(b, root + Vec3::Y * 1.55, root + Vec3::Y * 7.5, 0.058);
        let mut c = Model::new();
        let g = buf(&mut c, Mat::Gold);
        g.tube(&[Vec3::Y * 0.85, Vec3::Y * 2.3], 0.075, 0.075, 8);
        g.lathe(Frame3::at(Vec3::Y * 0.75), &[(0., 0.), (0.16, 0.1), (0.13, 0.24), (0., 0.28)], 10, true);
        moving(b, root, Motion::Cord(k), c);
        let color = [TEAL, WINE, vec3(0.28, 0.26, 0.55)][k];
        // Set the signs back and above the orbit at the last cord.
        // The view must also clear them on the turn towards the stairs.
        let vane = root + vec3(0., 3.44, 2.63);
        b.show_at(Mat::Cloth, Frame3::at(vane + N * 0.102), vec3(1.11, 0.89, 0.094), BRASS);
        b.show_at(Mat::Cloth, Frame3::at(vane), vec3(1.05, 0.84, 0.095), color);
        emblem(b, vane + S * 0.16, k, 1.14);
        bird(b, vane + Vec3::Y * 0.84, k);
        bell(b, root + Vec3::Y * 7.1, k, 1.36);
        let mut flag = Model::new();
        let g = buf(&mut flag, Mat::Cloth);
        g.tint = color;
        // Wrap the signal flag around its post. The camera can orbit either
        // side of the hoist without passing through cloth on the way to the next cord.
        g.bevel_box(Frame3::at(Vec3::ZERO), vec3(0.227, 0.41, 0.227), 0.025);
        let trim = buf(&mut flag, Mat::Gold);
        for y in [-0.32, 0.32] {
            trim.bevel_box(Frame3::at(Vec3::Y * y), vec3(0.238, 0.042, 0.238), 0.014);
        }
        let foot = root + vec3(-0.95, 0., 2.81);
        moving(b, foot + Vec3::Y * 0.57, Motion::Flag(k), flag);
        post(b, foot, 15.7);
    }
}
