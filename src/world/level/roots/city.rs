//! Inspection cameras can be cancelled without cancelling a move. The only
//! time she gives up control is when she deliberately rides out of the well.
use super::*;
use cable::Ride;
use puzzle::*;

#[derive(Default, Clone, Debug)]
pub struct City {
    pub(super) rides: [Ride; 4],
    pub(super) time: f32,
    pub(super) start: Option<(Flag, usize, f32)>,
    pub(super) bounced: Option<(Vec3, f32)>,
    pub(super) roll: Option<(usize, Seed, Seed, f32)>,
    pub(super) departed: Option<f32>,
    pub(super) hands: [f32; 3],
    pub(super) clutch: f32,
    pub(super) damage: f32,
    hold: f32,
    focus: Camera,
    finished: bool,
    skip: bool,
}
pub(super) fn ease(t: f32) -> f32 {
    let u = t.clamp(0., 1.);
    u * u * (3. - 2. * u)
}
pub(super) fn lever(center: Vec3, n: usize, i: usize) -> Vec3 {
    center + X * (i as f32 - (n as f32 - 1.) * 0.5) * 3.06 + Z * 4.07
}
pub(super) fn index(center: Vec3, n: usize, p: Vec3) -> usize {
    ((p.x - lever(center, n, 0).x) / 3.06)
        .round()
        .clamp(0., (n - 1) as f32) as usize
}
pub(super) fn arrived(f: &Keys) -> usize {
    HANDS.iter().filter(|x| f.contains(*x)).count()
}
pub(crate) fn objective(f: &Keys, cp: u32) -> &'static str {
    let has = |k| f.contains(&k);
    // A late return to an unfinished trade can earn the armillary.
    // Show its next reachable operation while she is in that trade.
    match cp {
        2 if !has(CanalPaddle) && !has(WheelPath) => "objective.roots_dyers",
        2 | 3 if !has(FlourGate) && !has(WheelPath) => "objective.roots_flour",
        2 | 3 if !has(Mill) && !has(WheelPath) => "objective.roots_wheel",
        2..=4 if !has(WheelPath) => "objective.roots_channel",
        5 if !has(Duct) && !has(WindPath) => "objective.roots_kite",
        5 | 6 if !has(Outlet) && !has(WindPath) => "objective.roots_duct",
        5 | 6 if !has(Fan) && !has(WindPath) => "objective.roots_fan",
        5..=7 if !has(WindPath) => "objective.roots_organ",
        8 if !has(Vine) && !has(GardenRoot) => "objective.roots_vine",
        8 | 9 if !has(Basket) && !has(GardenRoot) => "objective.roots_basket",
        8 | 9 if !has(GardenRoot) => "objective.roots_seed",
        _ => {
            if has(CitySeal) {
                return "objective.roots_flower";
            }
            if has(WellCap) {
                return "objective.roots_seal";
            }
            if has(NamesLift) {
                return if has(Sleeve) {
                    "objective.roots_cap"
                } else {
                    "objective.roots_sleeve"
                };
            }
            if has(Brake) {
                return "objective.roots_names";
            }
            if arrived(f) >= 2 {
                return "objective.roots_brake";
            }
            if cp == 10 || arrived(f) == 1 {
                return "objective.roots_one";
            }
            "objective.roots"
        }
    }
}
pub(super) const TURN: f32 = 7.8;
pub(super) fn mill_angle(t: f32) -> f32 {
    t.rem_euclid(TURN) * TAU / TURN
}
pub(super) fn aligned(t: f32) -> bool {
    mill_angle(t).cos() > 0.723
}
impl City {
    pub(crate) fn reset(&mut self, f: &Keys) {
        *self = Self {
            hands: HANDS.map(|key| if f.contains(&key) { 1. } else { 0. }),
            clutch: if f.contains(&FlourGate) { 1. } else { 0. },
            ..Self::default()
        };
    }
    pub(crate) fn ready(&self, d: Device, p: Vec3, f: &Keys) -> bool {
        if self.departed.is_some() || !d.ready(f) {
            return false;
        }
        match d.sets {
            Some(GardenRoot | Sleeve) => self.roll.is_none(),
            Some(Duct) => match index(K, 5, p) {
                1 => !f.contains(&SLACK[0]),
                3 => !f.contains(&SLACK[1]),
                _ => true,
            },
            Some(CanalPaddle | WheelPath | Globe | WindPath) => self
                .start
                .is_none_or(|(key, _, u)| Some(key) != d.sets || u > 0.72),
            _ => true,
        }
    }
    pub(super) fn inspect(&mut self, eye: Vec3, target: Vec3, hold: f32) {
        self.hold = hold;
        self.focus = Camera {
            eye,
            target,
            fov_y: 0.914,
            ..Default::default()
        };
    }
    fn wrong(&mut self, p: Vec3, ev: &mut Vec<Event>) -> bool {
        self.bounced = Some((p, 0.85));
        ev.push(Event::Sfx(Sfx::BlockPush, p));
        ev.push(Event::Burst(Burst::Dust, p + Y * 1.21, Y));
        ev.push(Event::Rumble(0.145, 0.16));
        false
    }
    pub(crate) fn looking(&self) -> bool {
        self.hold > 0. || self.departed.is_some()
    }
    pub(crate) fn steer(&mut self, i: &Input) -> bool {
        if i.mv.length_squared() > 0.029 || i.look.length_squared() > 0.0001 || i.jump.pressed {
            self.hold = 0.
        }
        if self.departed.is_some_and(|u| u > 1.) && i.interact.pressed {
            self.skip = true
        }
        self.departed.is_some()
    }
    pub(crate) fn view(&self, c: &mut Camera, reduced: bool) {
        if let Some(t) = self.departed {
            well::view(c, t, reduced)
        } else if self.hold > 0. {
            *c = self.focus
        }
    }
    // The physical, rising central disk already carries her skinned
    // skeleton. Translating the palette would move her twice.
    pub(crate) fn passage(&self) -> Option<Mat4> {
        self.departed.map(|_| Mat4::IDENTITY)
    }
    pub(crate) fn tick(&mut self, t: f32, dt: f32, p: Vec3, f: &Keys, ev: &mut Vec<Event>) {
        self.time = t;
        self.damage = (self.damage - dt).max(0.);
        self.hold = (self.hold - dt).max(0.);
        self.start = self
            .start
            .and_then(|(k, j, u)| (u + dt < 1.62).then_some((k, j, u + dt)));
        self.bounced = self
            .bounced
            .and_then(|(p, u)| (u > dt).then_some((p, u - dt)));
        self.roll = self
            .roll
            .and_then(|(i, a, c, u)| (u + dt < 1.21).then_some((i, a, c, u + dt)));
        for (i, flag) in HANDS.into_iter().enumerate() {
            if f.contains(&flag) {
                self.hands[i] = (self.hands[i] + dt / 2.63).min(1.)
            }
        }
        if f.contains(&FlourGate) {
            self.clutch += dt;
        }
        self.lifts(p, dt, f, ev);
        if let Some(u) = self.departed {
            if self.finished {
                return;
            }
            let v = u + dt;
            for (mark, sound) in [
                (0.21, Sfx::Lever),
                (1.46, Sfx::Bell),
                (3.72, Sfx::DoorOpen),
                (6.13, Sfx::Flutter),
                (9.21, Sfx::Bell),
                (12.47, Sfx::Relic),
            ] {
                if u < mark && v >= mark {
                    ev.push(Event::Sfx(sound, p + well::offset(v)));
                    ev.push(Event::Rumble(0.17, 0.25));
                }
            }
            // The disk must remain under the rider through the curtain.
            // A skip ends at the current height instead of teleporting her.
            self.departed = Some(v.min(well::TIME));
            if v >= well::TIME || self.skip {
                self.finished = true;
                ev.push(Event::RelicTaken)
            }
        } else {
            self.hazards(t, dt, p, f, ev);
        }
    }
    pub(crate) fn operate(
        &mut self,
        d: Device,
        p: Vec3,
        f: &mut Keys,
        ev: &mut Vec<Event>,
    ) -> bool {
        if !self.ready(d, p, f) {
            return false;
        }
        let Some(key) = d.sets else {
            self.departed = Some(0.);
            return false;
        };
        let mut i = 0;
        let mut complete = true;
        match key {
            CanalPaddle | WheelPath => {
                let big = key == WheelPath;
                let (place, n) = if big { (M, 4) } else { (J, 3) };
                i = index(place, n, p);
                let rack = Rack::read(f, big).shift(i, n);
                rack.store(f, big);
                complete = rack.clear(n);
                self.inspect(
                    place + vec3(0., 5.32, -3.32),
                    place + vec3(0., 5.17, 9.51),
                    1.87,
                );
            }
            FlourGate => {
                self.inspect(
                    C + vec3(-5.98, 6.49, -6.47),
                    C + vec3(0., 5.68, 10.22),
                    2.43,
                );
            }
            Mill => {
                self.inspect(C + vec3(0., 6.5, -6.47), C + vec3(0., 6.56, 10.22), 2.23);
                if !aligned(self.clutch) {
                    return self.wrong(p, ev);
                }
            }
            Duct => {
                i = index(K, 5, p);
                let slot = match i {
                    1 => 0,
                    3 => 1,
                    _ => return self.wrong(p, ev),
                };
                f.insert(SLACK[slot]);
                complete = SLACK.iter().all(|k| f.contains(k));
                self.inspect(K + vec3(0., 4.1, -6.39), K + vec3(0., 7.3, 9.128), 1.67)
            }
            Inlet | Outlet | Vine | Basket => {
                let (place, j) = match key {
                    Inlet => (D, 2),
                    Outlet => (HIGH, 0),
                    Vine => (L, 1),
                    _ => (BASKETS, 2),
                };
                i = index(place, 3, p);
                self.inspect(
                    place + vec3(0., 3.756, -3.96),
                    place + vec3(0., 4.056, 8.29),
                    1.59,
                );
                if i != j {
                    return self.wrong(p, ev);
                }
            }
            Fan => {
                self.inspect(
                    FAN + vec3(0., 6.48, -8.446),
                    FAN + vec3(0., 6.27, 7.821),
                    2.26,
                );
            }
            WindPath => {
                i = index(N, 4, p);
                complete = swap(f, i);
                self.inspect(N + vec3(0., 6.767, -5.437), N + vec3(0., 5.278, 9.26), 1.86);
            }
            GardenRoot | Sleeve => {
                let n = usize::from(key == Sleeve);
                let place = [E, O][n];
                let bed = BEDS[n];
                i = index(place, 5, p);
                let a = bed.read(f);
                let c = bed.roll(a, i);
                self.inspect(
                    place + vec3(0., 15.5, 1.513),
                    place + vec3(0., 1.34, 11.183),
                    2.28,
                );
                if a == c {
                    return self.wrong(p, ev);
                }
                bed.save(f, c);
                self.roll = Some((n, a, c, 0.));
                complete = c.passed == bed.goals;
            }
            Brake => {
                self.inspect(
                    F + vec3(0., 6.753, -10.711),
                    F + vec3(0., 7.688, 9.276),
                    2.42,
                );
                if !f.contains(&ArchivePower) {
                    return self.wrong(p, ev);
                }
            }
            Globe => {
                i = index(MAPROOM, 2, p);
                let map = GlobePose::read(f).turn(i);
                map.store(f);
                complete = map.0 == 0;
                self.inspect(
                    MAPROOM + vec3(0., 8.473, -8.137),
                    MAPROOM + vec3(0., 5.856, 8.934),
                    2.24,
                );
            }
            Wave | LeafStone | NamesLift => {
                let k = NAMES.iter().position(|&v| v == key).unwrap();
                i = index(DIALS[k], 3, p);
                self.inspect(
                    DIALS[k] + vec3(0., 3.479, -4.111),
                    DIALS[k] + vec3(0., 4.341, 9.819),
                    1.72,
                );
                if i != [0, 2, 1][k] || k > 0 && !f.contains(&NAMES[k - 1]) {
                    return self.wrong(p, ev);
                }
            }
            WellCap => {
                self.inspect(
                    LID + vec3(2.71, 4.613, -6.347),
                    LID + vec3(2.81, 3.731, 6.482),
                    2.607,
                );
                ev.push(Event::Sfx(Sfx::DoorOpen, LID + Z * 6.1));
            }
            CitySeal => {
                self.inspect(
                    H + vec3(8.467, 7.488, 5.493),
                    H + vec3(-12.988, 2.434, 14.84),
                    5.948,
                );
            }
            _ => {}
        }
        self.start = Some((key, i, 0.));
        if complete {
            f.insert(key);
            if let Some(slot) = HANDS.iter().position(|v| *v == key) {
                let x = [25.68, 0., -25.68][slot];
                self.inspect(vec3(0.71, 39.48, -17.374), vec3(x * 0.73, 51., 36.), 3.39);
            }
            ev.push(Event::Sfx(
                if key == CitySeal {
                    Sfx::Relic
                } else {
                    Sfx::Bell
                },
                p,
            ));
            ev.push(Event::Rumble(0.16, 0.236));
        } else {
            ev.push(Event::Sfx(Sfx::Lever, p));
        }
        true
    }
}
