//! Physical controls advance one detent. Movement releases inspection.
//! The model, the moving collision and the profile use one set of keys.
use super::*;
use signals::*;
pub(super) const WHEEL: &str = "prompt.keep_wheel";
pub(super) const GAP: f32 = 2.97;
pub(super) fn handle(p: Vec3, n: usize, i: usize) -> Vec3 {
    if p == C && i < 2 {
        return glasshouse::STOPS[i];
    }
    p + X * ((i as f32 - (n as f32 - 1.) * 0.5) * GAP) + Z * 3.84
}
fn index(at: Vec3, p: Vec3, n: usize) -> usize {
    if p == C {
        return (0..n)
            .min_by(|&a, &b| {
                at.distance_squared(handle(p, n, a))
                    .total_cmp(&at.distance_squared(handle(p, n, b)))
            })
            .unwrap();
    }
    ((at.x - handle(p, n, 0).x) / GAP)
        .round()
        .clamp(0., (n - 1) as f32) as usize
}
#[derive(Clone, Debug)]
pub struct Clock {
    cable: f32,
    upper: bool,
    aboard: bool,
    pub(super) tiles: [Vec3; 2],
    pub(super) turns: [[f32; 4]; 4],
    pub(super) swing: f32,
    pub(super) tide: f32,
    pub(super) hour: f32,
    pub(super) beat: Option<(usize, f32)>,
    pub(super) miss: Option<(Vec3, f32)>,
    pub(super) seat: f32,
    pub(super) depart: Option<f32>,
    focus: Camera,
    hold: f32,
    detent: f32,
}
impl Default for Clock {
    fn default() -> Self {
        Self {
            cable: 1.,
            upper: true,
            aboard: false,
            tiles: GAMES.map(|g| g.tile(g.start().pos)),
            turns: TRAINS.map(|t| display(t, &Keys::new()).map(f32::from)),
            swing: 0.,
            tide: 0.,
            hour: 0.,
            beat: None,
            miss: None,
            seat: -5.62,
            depart: None,
            focus: Camera::default(),
            hold: 0.,
            detent: 0.,
        }
    }
}
fn display(t: Train, f: &Keys) -> [u8; 4] {
    if t.key == BoarScreen {
        // A solved old profile already has the screen deed. Earlier
        // three-drum positions never count as a seated counterweight.
        let mut pose = t.end;
        for (i, key) in mews::PAWLS.into_iter().enumerate() {
            if !f.contains(&BoarScreen) && !f.contains(&key) {
                pose[i] = (pose[i] + 1) % 3;
            }
        }
        pose
    } else {
        t.read(f)
    }
}
fn travel(f: &Keys) -> f32 {
    if f.contains(&BenchTwo) {
        10.2
    } else if f.contains(&BenchOne) {
        4.73
    } else {
        -5.62
    }
}
fn ease(x: &mut f32, to: f32, r: f32) {
    *x += (to - *x).clamp(-r, r);
}
fn detent(x: &mut f32, to: f32, base: f32, r: f32) {
    let mut delta = (to - *x).rem_euclid(base);
    if delta > base * 0.5 {
        delta -= base;
    }
    *x += delta.clamp(-r, r);
    *x = x.rem_euclid(base);
}
pub(super) fn operate(d: Device, p: Vec3, f: &mut Keys, ev: &mut Vec<Event>) -> bool {
    if !d.ready(f) {
        return false;
    }
    if matches!(d.sets, Some(DeckWest | DeckEast | DeckNorth)) {
        for k in [DeckWest, DeckEast, DeckNorth] {
            f.remove(&k);
        }
    }
    d.activate(f, p, ev)
}
impl Clock {
    pub(crate) fn restore(&mut self, f: &Keys) {
        *self = Self {
            tiles: GAMES.map(|g| g.tile(g.read(f).pos)),
            turns: TRAINS.map(|t| display(t, f).map(f32::from)),
            swing: bird(f) as f32,
            tide: moon(f) as f32,
            hour: sequence(f) as f32,
            seat: travel(f),
            ..Default::default()
        };
    }
    pub(crate) fn platform(&self, m: &Mover) -> Vec3 {
        let t = self.cable;
        m.a.lerp(m.b, t * t * (3. - 2. * t))
    }
    // Either landing can call the empty carriage. A held station is
    // released only after the passenger has stepped off the deck.
    fn cable_car(&mut self, p: Vec3, dt: f32, ev: &mut Vec<Event>) {
        let edge = if self.upper { 1. } else { 0. };
        if self.cable != edge {
            let up = self.upper;
            ease(&mut self.cable, edge, dt / 6.89);
            if self.cable == edge {
                ev.push(Event::Sfx(Sfx::Bell, if up { O } else { G }));
            }
            return;
        }
        for (high, stop, dir) in [
            (false, G + vec3(8., 0., 15.), -Z),
            (true, O + vec3(8., 0., -15.), Z),
        ] {
            let delta = p - stop;
            if delta.y.abs() > 0.61 || delta.x.abs() > 3.37 {
                continue;
            }
            let z = delta.dot(dir);
            if z > 2.95 && z < 10.63 {
                self.aboard = false;
                self.upper = high;
            } else if z.abs() < 1.52 && delta.x.abs() < 1.841 && !self.aboard && high == self.upper
            {
                self.aboard = true;
                self.upper = !high;
                ev.push(Event::Sfx(Sfx::Lever, p));
            }
        }
    }
    pub(super) fn trolley(&self) -> Vec3 {
        G - X * 2.64 + Y * 0.48 + Z * self.seat
    }
    pub(crate) fn tick(&mut self, dt: f32, player: Vec3, f: &mut Keys, ev: &mut Vec<Event>) {
        if f.contains(&FalconPerch) {
            self.cable_car(player, dt, ev);
        }
        self.hold = (self.hold - dt).max(0.);
        self.detent = (self.detent - dt).max(0.);
        ease(&mut self.hour, sequence(f) as f32, dt * 2.132);
        for (i, g) in GAMES.iter().enumerate() {
            let p = g.tile(g.read(f).pos);
            self.tiles[i] = self.tiles[i].move_towards(p, dt * 14.);
        }
        for (t, angle) in TRAINS.iter().zip(&mut self.turns) {
            for (x, y) in angle.iter_mut().zip(display(*t, f)) {
                if t.key == SpearRack {
                    ease(x, y as f32, dt * 2.36);
                } else {
                    detent(x, y as f32, t.base as f32, dt * 2.16);
                }
            }
        }
        detent(&mut self.swing, bird(f) as f32, 8., dt * 4.6);
        detent(&mut self.tide, moon(f) as f32, 8., dt * 4.2);
        self.beat = self
            .beat
            .and_then(|(i, t)| (t + dt < 0.94).then_some((i, t + dt)));
        self.miss = self.miss.and_then(|(p, t)| (t > dt).then_some((p, t - dt)));
        ease(&mut self.seat, travel(f), dt * 4.97);
        if f.contains(&BenchOne)
            && self.seat >= 4.72
            && (player - G - Z * 5.5).abs().cmple(vec3(5., 2.6, 2.9)).all()
            && f.insert(RatchetDoor)
        {
            ev.push(Event::Sfx(Sfx::BlockPush, player));
        }
        if let Some(t) = self.depart {
            let now = t + dt;
            for (beat, s) in [
                (0.29, Sfx::BlockPush),
                (1.52, Sfx::Bell),
                (3.24, Sfx::DoorOpen),
                (6.69, Sfx::HardLand),
                (9.11, Sfx::Bell),
                (11.33, Sfx::Relic),
            ] {
                if t < beat && now >= beat {
                    ev.push(Event::Sfx(s, H));
                    ev.push(Event::Rumble(0.18, 0.25));
                }
            }
            if now >= crown::DURATION {
                self.depart = None;
                ev.push(Event::RelicTaken);
            } else {
                self.depart = Some(now);
            }
        }
    }
    fn inspect(&mut self, p: Vec3, h: f32, z: f32, duration: f32) {
        self.focus = Camera {
            target: p + vec3(0., h, 10.31),
            eye: p + vec3(0., h - 0.13, z),
            fov_y: 0.932,
            ..Default::default()
        };
        self.hold = duration;
    }
    fn fail(&mut self, p: Vec3, ev: &mut Vec<Event>) {
        self.miss = Some((p, 0.85));
        ev.push(Event::Sfx(Sfx::BlockPush, p));
        ev.push(Event::Rumble(0.11, 0.09));
    }
    pub(crate) fn ready(&self, d: Device, f: &Keys, bearing: f32) -> bool {
        // The mews lift is driven by the three block catches, including
        // when restoring older saves with the former drum position bits.
        if d.sets == Some(BoarScreen) || self.depart.is_some() || self.detent > 0. || !d.ready(f) {
            return false;
        }
        if d.prompt == WHEEL {
            return (bearing - drum::bearing(f)).abs() < 0.002;
        }
        true
    }
    pub(crate) fn control(
        &mut self,
        mut d: Device,
        at: Vec3,
        yaw: f32,
        f: &mut Keys,
        ev: &mut Vec<Event>,
    ) -> bool {
        if !self.ready(d, f, yaw) {
            return false;
        }
        self.miss = None;
        if d.prompt == WHEEL {
            d.sets = Some(if f.contains(&BothWings) && !f.contains(&DeckNorth) {
                DeckNorth
            } else if f.contains(&DeckEast) || f.contains(&DeckNorth) {
                DeckWest
            } else {
                DeckEast
            });
        }
        let Some(k) = d.sets else {
            self.depart = Some(0.);
            self.hold = 0.;
            ev.push(Event::Sfx(Sfx::Lever, at));
            return false;
        };
        let solved = if let Some(g) = GAMES.iter().find(|g| g.goal == k) {
            self.inspect(g.hub, 5.71, -1.34, 2.46);
            let prev = g.read(f);
            let next = g.slide(prev, index(at, g.hub, 4));
            if next == prev {
                self.fail(at, ev);
                return false;
            }
            self.detent = 0.57;
            g.store(f, next);
            if prev.ivory != next.ivory {
                ev.push(Event::Sfx(Sfx::Bell, at));
            }
            next == g.complete()
        } else if let Some(t) = TRAINS.iter().find(|t| t.key == k) {
            if k == ChoirStep && index(at, C, 4) < 2 {
                self.focus = Camera {
                    eye: glasshouse::ROSE - Z * 13.84 - Y * 1.186,
                    target: glasshouse::ROSE,
                    fov_y: 0.863,
                    ..Default::default()
                };
                self.hold = 2.08;
            } else if k == SpearRack {
                self.focus = Camera {
                    eye: E + vec3(-16.4, 3.491, 19.97),
                    target: E + vec3(-3.949, 1.983, 20.),
                    fov_y: 0.718,
                    ..Default::default()
                };
                self.hold = 2.41;
            } else {
                self.inspect(t.hub, if k == ChoirStep { 5.61 } else { 4.61 }, -1.83, 2.04);
            }
            let v = t.advance(t.read(f), index(at, t.hub, t.count));
            t.store(f, v);
            self.detent = if k == SpearRack { 0.86 } else { 0.46 };
            v == t.end
        } else if k == Belfry {
            self.inspect(N, 6.362, -3.353, 2.41);
            let i = index(at, N, 3);
            let step = sequence(f);
            let n = strike(step, i);
            self.beat = Some((i, 0.));
            record(f, n);
            if n != step + 1 {
                self.fail(at, ev);
            } else {
                ev.push(Event::Sfx([Sfx::Bell, Sfx::Gem, Sfx::Checkpoint][i], at));
            }
            n == SCORE.len()
        } else if k == FalconPerch {
            self.focus = Camera {
                eye: O + vec3(0., 15.811, 6.834),
                target: O + vec3(0., 1.7, 9.4),
                fov_y: 0.934,
                ..Default::default()
            };
            self.hold = 2.21;
            self.detent = 0.72;
            wind(f, index(at, O, 2))
        } else {
            if matches!(k, BenchOne | BenchTwo) {
                self.focus = Camera {
                    eye: G + if k == BenchOne {
                        vec3(-8.36, 5.26, -7.75)
                    } else {
                        vec3(3.57, 5.78, 4.88)
                    },
                    target: G + if k == BenchOne {
                        vec3(-2.57, 1.26, 5.21)
                    } else {
                        vec3(-5.51, 1.89, 10.81)
                    },
                    fov_y: 0.927,
                    ..Default::default()
                };
                self.hold = 2.49;
            }
            return operate(d, at, f, ev);
        };
        if solved {
            f.insert(k);
            ev.push(Event::Rumble(0.17, 0.43));
            ev.push(Event::Sfx(Sfx::DoorOpen, at));
        } else if k != Belfry {
            ev.push(Event::Sfx(Sfx::Lever, at));
        }
        true
    }
    pub(crate) fn looking(&self) -> bool {
        self.depart.is_some() || self.hold > 0.
    }
    pub(crate) fn steer(&mut self, i: &Input) -> bool {
        if i.mv.length_squared() > 0.032 || i.look.length_squared() > 0.0001 || i.jump.pressed {
            self.hold = 0.;
        }
        if self.depart.is_some_and(|t| t > 1.02) && i.interact.pressed {
            self.depart = Some(crown::DURATION);
        }
        self.depart.is_some()
    }
    pub(crate) fn view(&self, c: &mut Camera, reduced: bool) {
        if let Some(t) = self.depart {
            crown::view(c, t, reduced);
        } else if self.hold > 0. {
            *c = self.focus;
        }
    }
}
pub(crate) fn objective(f: &Keys, _cp: u32) -> &'static str {
    if f.contains(&RookCrown) {
        "objective.keep_crown"
    } else if f.contains(&IvoryRook) {
        "objective.keep_rook"
    } else if f.contains(&BenchTwo) && !f.contains(&FalconPerch) {
        "objective.keep_hawk"
    } else if f.contains(&BothWings) {
        "objective.keep_ivory"
    } else {
        "objective.keep_pair"
    }
}
