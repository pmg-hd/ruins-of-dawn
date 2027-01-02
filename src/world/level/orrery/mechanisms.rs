//! Light circuits. The only persistent states are the latched mechanisms.
//! Every intermediate arrangement can be undone at the same controls.
use super::*;

mod brass;
mod controls;
mod sluice;
#[cfg(test)]
mod tests;
pub(super) use brass::instruments;
use controls::device;
pub(super) use controls::seat;

const MOON: u8 = 2;
const IRIS: [u8; 3] = [2, 1, 0];
const STOPS: [u8; 2] = [2, 3];
const WING: u8 = 0b10101;
const AXLE: u8 = 5;
const ARM: u8 = 3;
const PITCH: u8 = 2;

pub(crate) fn objective(keys: &Keys) -> &'static str {
    if keys.contains(&Astrolabe) {
        // Until January 2027 the relic came before the bird: a run from then may hold it with the fight still ahead.
        if keys.contains(&SimurghFallen) { "objective.orrery_leave" } else { "objective.orrery_simurgh" }
    } else if keys.contains(&RoseWon) && !keys.contains(&GaleVane) {
        "objective.orrery_vane"
    } else if keys.contains(&StarDisk) && !keys.contains(&GaleVane) && !keys.contains(&BirdAligned) {
        "objective.orrery_storm"
    } else if keys.contains(&BirdAligned) {
        "objective.orrery_dawn"
    } else {
        "objective.orrery"
    }
}

pub(super) fn controls(b: &mut Builder) {
    for (p, dir, prompt, needs, sets) in [
        (J + Z * 5., Z, "prompt.transit", None, TransitStep),
        (
            L - X * 4.,
            Z,
            "prompt.lightwheel",
            Some(MirrorDrain),
            CrescentRail,
        ),
        (
            L + X * 4.,
            Z,
            "prompt.finewheel",
            Some(MirrorDrain),
            CrescentRail,
        ),
        (
            D - X * 3. - Z * 4.,
            -Z,
            "prompt.moonpush",
            Some(CrescentRail),
            MoonAligned,
        ),
        (
            D + X * 3. - Z * 4.,
            -Z,
            "prompt.moonlock",
            Some(CrescentRail),
            MoonAligned,
        ),
        (
            F - X * 5.,
            -X,
            "prompt.rayleft",
            Some(StarAperture),
            HorizonRay,
        ),
        (
            F + X * 5.,
            X,
            "prompt.rayright",
            Some(StarAperture),
            HorizonRay,
        ),
        (F + Z * 5., Z, "prompt.tiltup", Some(HorizonRay), StarDisk),
        (
            F - Z * 5.,
            -Z,
            "prompt.tiltdown",
            Some(HorizonRay),
            StarDisk,
        ),
    ] {
        device(b, p, dir, prompt, needs, sets);
    }
    for (p, n, prompt, need, key) in [
        (K, 3, "prompt.netleaf", TransitStep, CloudScreen),
        (M, 3, "prompt.irisleaf", MoonAligned, IrisLeaf),
        (N, 5, "prompt.pinholes", BeamReady, StarAperture),
    ] {
        for i in 0..n {
            device(
                b,
                if p == K {
                    ridge::HANDS[i as usize]
                } else {
                    p + Z * 4.5 + X * ((i - n / 2) as f32 * 3.)
                },
                Z,
                prompt,
                Some(need),
                key,
            );
        }
    }
    for (p, turn, need, key) in [
        (E, "prompt.lowdisc", IrisLeaf, LowerPrism),
        (UPPER, "prompt.highdisc", LowerPrism, BeamReady),
    ] {
        for (x, s) in [(-2.5, turn), (2.5, "prompt.prismlock")] {
            let base = if p == UPPER && s == "prompt.prismlock" {
                ridge::CATCH
            } else {
                p + X * x + Z * 2.5
            };
            device(b, base, Z, s, Some(need), key);
        }
    }
    b.inscription(vec3(43.8, 20., 1.94), -X, "tablet.cloud");
    b.inscription(vec3(100.6, 14., -7.25), Z, "tablet.rain");
    b.inscription(vec3(-55.83, 44., 97.05), X, "tablet.stars");
}

#[derive(Default, Clone, Debug)]
pub struct Optics {
    flight: flight::Flight,
    pub(crate) car: funicular::Car,
    balance: sluice::Balance,
    levers: [u8; 2],
    shutters: u8,
    axle: u8,
    notch: u8,
    iris: [u8; 3],
    stops: [u8; 2],
    pins: u8,
    arm: u8,
    pitch: u8,
    from: Pose,
    travel: f32,
    /// 0..1: how far the astrolabe has come down from over the perch.
    lowered: f32,
    reveal: bool,
    viewing: f32,
    view: Camera,
}

// Keep logic discrete. Cogs that wrap past zero continue through the
// nearest detent. Sliding carriages and limited mirrors return along
// their actual track. A second click picks up the current animation.
#[derive(Default, Debug, Clone, Copy)]
struct Pose {
    axle: f32,
    notch: f32,
    iris: [f32; 3],
    stops: [f32; 2],
    arm: f32,
    pitch: f32,
}

const TRAVEL: f32 = 0.54;
/// Seconds the astrolabe takes to come down, and its height over the foot of the seat.
const LOWERING: f32 = 3.4;
const SEATED: f32 = 1.67;
fn turn(from: f32, to: u8, stops: f32, phase: f32) -> f32 {
    let half = stops * 0.5;
    let arc = (to as f32 - from + half).rem_euclid(stops) - half;
    from + arc * phase
}

// The outer flywheel carries its inner neighbour. Each spoke can
// advance a quarter turn at a time, even past the zero mark.
fn turn_iris(state: &mut [u8; 3], i: usize) {
    for k in state.iter_mut().skip(i).take(2) {
        *k = (*k + 1) % 4;
    }
}

// Straight shutters at the mill. The upper gallery wraps the same
// linkage around a cylinder, connecting the first and last lamps.
fn switch(i: usize, ring: bool) -> u8 {
    if ring {
        1 << i | 1 << ((i + 1) % 5) | 1 << ((i + 4) % 5)
    } else {
        [0b011, 0b111, 0b110][i]
    }
}

fn center(i: usize) -> Vec3 {
    [E + Z * 8.5, UPPER + Z * 6.8][i] + Y * 3.15
}

fn rotation(i: usize, step: impl Into<f32>) -> Quat {
    Quat::from_rotation_y([0.14, -0.112][i] * step.into())
}

fn incident(i: usize) -> Vec3 {
    vec3([1., -1.][i], 0., 0.52).normalize()
}

fn outgoing(i: usize, step: u8) -> Vec3 {
    let n = rotation(i, step) * -Z;
    reflect(i, n)
}
fn reflect(i: usize, n: Vec3) -> Vec3 {
    incident(i) - 2. * n * incident(i).dot(n)
}

pub(super) fn moon_socket() -> Vec3 {
    center(1) + outgoing(1, STOPS[1]) * 9.6
}

fn aligned(i: usize, step: u8) -> bool {
    outgoing(i, step).dot(outgoing(i, STOPS[i])) > 0.999
}

impl Optics {
    pub(crate) fn restore(&mut self, keys: &Keys) {
        let solved = |k, v| if keys.contains(&k) { v } else { 0 };
        *self = Self {
            balance: sluice::Balance::restore(keys.contains(&MirrorDrain)),
            levers: [solved(CloudScreen, 0b101), solved(StarAperture, 0b01110)],
            shutters: solved(CloudScreen, 5),
            axle: solved(CrescentRail, AXLE),
            notch: solved(MoonAligned, MOON),
            iris: if keys.contains(&IrisLeaf) {
                IRIS
            } else {
                [0; 3]
            },
            stops: [solved(LowerPrism, STOPS[0]), solved(BeamReady, STOPS[1])],
            pins: solved(StarAperture, WING),
            arm: solved(HorizonRay, ARM),
            pitch: solved(StarDisk, PITCH),
            lowered: f32::from(keys.contains(&SimurghFallen)),
            ..Self::default()
        }
    }
    fn pose(&self) -> Pose {
        let t = 1. - terrain::smooth(0., TRAVEL, self.travel);
        let from = self.from;
        let slide = |a: f32, b: u8| a + (b as f32 - a) * t;
        Pose {
            axle: turn(from.axle, self.axle, 8., t),
            notch: slide(from.notch, self.notch),
            iris: std::array::from_fn(|i| turn(from.iris[i], self.iris[i], 4., t)),
            stops: std::array::from_fn(|i| slide(from.stops[i], self.stops[i])),
            arm: turn(from.arm, self.arm, 8., t),
            pitch: slide(from.pitch, self.pitch),
        }
    }
    pub(crate) fn passage(&self) -> Option<Mat4> {
        self.flight.passage()
    }
    pub(crate) fn tick(&mut self, dt: f32, ev: &mut Vec<Event>) {
        self.flight.tick(dt, ev);
        self.balance.tick(dt);
        self.travel = (self.travel - dt).max(0.);
        self.viewing = (self.viewing - dt).max(0.);
    }
    /// The bird lets go of what it kept: its chains pay out down to the seat in the nest.
    pub(crate) fn lower(&mut self, dt: f32, keys: &Keys, ev: &mut Vec<Event>) {
        if self.lowered >= 1. || !keys.contains(&SimurghFallen) {
            return;
        }
        if self.lowered == 0. {
            ev.push(Event::Sfx(Sfx::DoorOpen, arena::HELD));
        }
        self.lowered = (self.lowered + dt / LOWERING).min(1.);
        if self.lowered == 1. {
            ev.push(Event::Sfx(Sfx::PlateDown, arena::SEAT));
            ev.push(Event::Burst(Burst::Magic, arena::SEAT + Y * SEATED, Y));
        }
    }
    /// Whether a device can be used now. The flight takes both the fallen bird and the relic, in whichever order a saved run got them.
    pub(crate) fn ready(&self, d: Device, keys: &Keys) -> bool {
        d.ready(keys) && (d.sets != Some(Astrolabe) || self.lowered >= 1.) && (d.prompt != "prompt.sky_depart" || keys.contains(&SimurghFallen))
    }
    pub(crate) fn dawn(&self, env: &mut Environment) {
        if let Some(t) = self.flight.seconds {
            // The rising sun meets the flight path as the bird banks.
            let k = terrain::smooth(0., 8.3, t);
            env.sun_dir = env.sun_dir.lerp(vec3(-0.82, -0.148, -0.57), k);
            env.sun_color = env.sun_color.lerp(vec3(1.52, 1.13, 0.77), k);
            env.fog_color = env.fog_color.lerp(vec3(0.94, 0.71, 0.57), 0.55 * k);
        }
    }
    pub(crate) fn looking(&self) -> bool {
        self.flight.seconds.is_some() || self.viewing > 0.
    }
    pub(crate) fn view(&self, camera: &mut Camera, reduced: bool) {
        if self.flight.seconds.is_some() {
            self.flight.view(camera, reduced);
        } else if self.looking() {
            *camera = self.view;
            if self.reveal && self.viewing < 2.33 {
                camera.eye = vec3(65., 71., 64.8);
                camera.target = vec3(78., 61.4, 52.);
                camera.fov_y = 0.93;
            }
        }
    }
    pub(crate) fn release(&mut self, i: &Input) {
        if i.mv.length_squared() > 0.03 || i.jump.pressed || i.look.length_squared() > 0.0001 {
            self.viewing = 0.;
        }
    }
    fn watch(&mut self, eye: Vec3, target: Vec3, fov: f32, time: f32) {
        self.view = Camera {
            eye,
            target,
            fov_y: fov,
            ..Default::default()
        };
        self.viewing = time;
        self.reveal = false;
    }

    pub(crate) fn operate(
        &mut self,
        d: Device,
        pos: Vec3,
        keys: &mut Keys,
        ev: &mut Vec<Event>,
    ) -> bool {
        if !self.ready(d, keys) || self.flight.seconds.is_some() {
            return false;
        }
        let index = |p: Vec3, n: usize| {
            (((pos.x - p.x) / 3.).round() as i32 + (n / 2) as i32).clamp(0, n as i32 - 1) as usize
        };
        let mut blocked = false;
        self.from = self.pose();
        self.travel = TRAVEL;
        let complete = match d.prompt {
            CAR_BRAKE => {
                self.car.release(ev);
                return false;
            }
            "prompt.sky_depart" => {
                self.flight.seconds = Some(0.);
                self.viewing = 0.;
                ev.push(Event::Sfx(Sfx::Lever, pos));
                return false;
            }
            "prompt.big_tap" | "prompt.small_tap" | "prompt.pour_small" | "prompt.pour_big" => {
                let (open, jammed) = self.balance.adjust(pos.x - DRAIN.x);
                blocked = jammed;
                if open {
                    self.watch(
                        DRAIN + Y * 6.3 + Z * 17.,
                        DRAIN + Y * 1.6 - Z * 2.,
                        1.,
                        2.25,
                    );
                } else {
                    self.watch(
                        DRAIN + Y * 3.6 + Z * 9.,
                        DRAIN + Y * 2.88 - Z * 3.8,
                        0.79,
                        1.68,
                    );
                }
                open
            }
            "prompt.netleaf" | "prompt.pinholes" => {
                let circle = d.sets == Some(StarAperture);
                let p = if circle { N } else { K };
                let count = if circle { 5 } else { 3 };
                let bits = if circle {
                    &mut self.pins
                } else {
                    &mut self.shutters
                };
                let handle = if circle {
                    index(p, count)
                } else {
                    ridge::HANDS
                        .iter()
                        .position(|h| h.distance_squared(pos) < 0.01)
                        .expect("cloud winch")
                };
                self.levers[usize::from(circle)] ^= 1 << handle;
                *bits ^= switch(handle, circle);
                let correct = *bits == if circle { WING } else { 5 };
                self.watch(p + Y * 3.7 - Z * 3., p + Z * 9. + Y * 3.55, 0.78, 1.65);
                correct
            }
            "prompt.lightwheel" | "prompt.finewheel" => {
                self.axle = (self.axle + if pos.x < L.x { 3 } else { 1 }) % 8;
                self.watch(L + Y * 3.4 - Z * 3., L + Y * 3. + Z * 8., 0.79, 1.6);
                self.axle == AXLE
            }
            "prompt.moonpush" => {
                self.notch = (self.notch + 1) % 4;
                self.watch(D + Y * 3.5 + Z * 2., D + Y * 3.4 - Z * 9., 0.8, 1.8);
                false
            }
            "prompt.moonlock" => {
                blocked = self.notch != MOON;
                self.watch(D + Y * 3.5 + Z * 2., D + Y * 3.4 - Z * 9., 0.8, 1.8);
                !blocked
            }
            "prompt.irisleaf" => {
                turn_iris(&mut self.iris, index(M, 3));
                self.watch(M + Y * 4. - Z * 3., M + Y * 4. + Z * 9., 0.76, 1.8);
                self.iris == IRIS
            }
            "prompt.lowdisc" | "prompt.highdisc" | "prompt.prismlock" => {
                let i = usize::from(d.sets == Some(BeamReady));
                let p = center(i);
                if d.prompt == "prompt.prismlock" {
                    blocked = !aligned(i, self.stops[i]);
                } else {
                    self.stops[i] = (self.stops[i] + 1) % 5;
                }
                // The high angle keeps the complete path from source to
                // receiver visible, even for a failed attempt.
                if i == 1 && !blocked && d.prompt == "prompt.prismlock" {
                    self.watch(
                        ridge::CATCH + vec3(2., 7., -8.),
                        vec3(-70., 41.5, 84.),
                        1.09,
                        2.16,
                    );
                } else {
                    self.watch(p + Y * 12. - Z * 9., p - Z * 4., 0.97, 2.2);
                }
                d.prompt == "prompt.prismlock" && !blocked
            }
            "prompt.rayleft" | "prompt.rayright" => {
                self.arm = (self.arm + if pos.x < F.x { 7 } else { 1 }) % 8;
                self.watch(F + Y * 6. - Z * 14., F + Y * 6., 1., 1.75);
                self.arm == ARM
            }
            "prompt.tiltup" | "prompt.tiltdown" => {
                self.pitch = (self.pitch + if pos.z > F.z { 5 } else { 1 }) % 6;
                self.watch(
                    F + Y * 6. + X * 8.8 - Z * 2.46 + Y * 1.61,
                    F + Y * 6. + Z * 0.7,
                    1.23,
                    1.75,
                );
                self.pitch == PITCH
            }
            "prompt.eyepiece" => {
                let eye = viewpoint(pos);
                self.watch(eye, eye - Z * 15. + Y * 2.4, 0.59, 3.5);
                blocked = pos.distance(stop(2)) > 0.1;
                if !blocked {
                    self.reveal = true;
                    self.viewing = 4.09;
                }
                !blocked
            }
            _ => true,
        };
        if complete {
            d.activate(keys, pos, ev)
        } else {
            ev.push(Event::Sfx(
                if blocked { Sfx::BlockPush } else { Sfx::Lever },
                pos,
            ));
            false
        }
    }
}

pub struct Instruments {
    pub glass: [usize; 2],
    pub silver: usize,
    mirror: usize,
    beam: usize,
    lamp: usize,
    vane: usize,
    grips: [usize; 2],
    gear: usize,
    iris: [usize; 3],
    lens: usize,
    disk: usize,
    ray: usize,
    stars: [usize; 5],
    shadow: usize,
    /// The astrolabe and a link of its chains.
    relic: [usize; 2],
    bird: flight::Glider,
    gauges: sluice::Gauges,
}

impl Instruments {
    pub(crate) fn mirrors(&self, state: &Optics) -> [(Vec3, Quat); 2] {
        let pose = state.pose();
        std::array::from_fn(|i| (center(i), rotation(i, pose.stops[i])))
    }
    pub(crate) fn reflection(&self, state: &Optics, eye: Vec3) -> Option<Mirror> {
        self.mirrors(state)
            .into_iter()
            .filter_map(|(p, rotation)| {
                let n = rotation * -Z;
                let center = p + n * 0.18;
                let v = eye - center;
                (v.length() < 22. && v.dot(n) > 0.05).then_some(Mirror {
                    center,
                    rotation,
                    radius: RADIUS,
                })
            })
            .min_by(|a, b| {
                eye.distance_squared(a.center)
                    .total_cmp(&eye.distance_squared(b.center))
            })
    }
    pub(crate) fn pose(&self, s: &Optics, keys: &Keys, mut put: impl FnMut(usize, Vec3, Quat)) {
        let id = Quat::IDENTITY;
        self.bird.pose(&s.flight, &mut put);
        self.gauges.pose(&s.balance, &mut put);
        if !keys.contains(&Astrolabe) {
            let t = terrain::smooth(0., 1., s.lowered);
            let at = arena::HELD.lerp(arena::SEAT + Y * SEATED, t);
            put(self.relic[0], at, Quat::from_rotation_y(TAU * t));
            for horn in arena::HORNS {
                let d = (horn - at).normalize();
                let (from, long) = (at + d * 0.66, horn.distance(at) - 0.66);
                let turn = Quat::from_rotation_arc(Y, d);
                for k in 0..(long / 0.3).ceil() as i32 {
                    put(self.relic[1], from + d * (0.3 * k as f32 + 0.13), turn);
                }
            }
        }
        for (i, (p, q)) in self.mirrors(s).into_iter().enumerate() {
            put(self.mirror, p, q);
            if keys.contains(&[IrisLeaf, LowerPrism][i]) {
                let out = reflect(i, q * -Z);
                // The inlaid cord goes live only when the round receiver
                // actually sees the beam, including during a turn or reload.
                if i == 1 && out.dot(outgoing(i, STOPS[i])) > 0.999 {
                    for rose in ridge::ROSES {
                        put(self.lamp, rose - Z * 0.19, id);
                    }
                }
                for dir in [-incident(i), out] {
                    put(self.beam, p - q * Z * 0.18, Quat::from_rotation_arc(Z, dir));
                }
                if out.dot(outgoing(i, STOPS[i])) > 0.999 || out.dot(outgoing(i, 0)) > 0.999 {
                    put(self.lamp, p + out * 9.36, Quat::from_rotation_arc(-Z, -out));
                }
            }
        }
        for (p, n, bits) in [(K, 3, s.shutters ^ 2), (N, 5, s.pins)] {
            for i in 0..n {
                let q = p + Z * 9. + Y * 3.35 + X * ((i as f32 - (n / 2) as f32) * 3.);
                let pulled = s.levers[usize::from(p == N)] & (1 << i) != 0;
                put(
                    self.grips[0],
                    if p == K {
                        ridge::HANDS[i] + Z * 0.92 + Y * 0.84
                    } else {
                        q - Z * 3.58 - Y * 2.51
                    },
                    Quat::from_rotation_x(if pulled { -0.69 } else { 0.48 }),
                );
                if bits & (1 << i) != 0 {
                    put(self.lamp, q - Z * 0.24, id);
                } else {
                    put(self.vane, q - Z * 0.17, id);
                }
            }
        }
        let pose = s.pose();
        let angle = (pose.axle - AXLE as f32) * PI / 4.;
        put(
            self.gear,
            L + Y * 3. + Z * 8.1,
            Quat::from_rotation_z(angle),
        );
        for i in 0..3 {
            let angle = (pose.iris[i] - IRIS[i] as f32) * PI / 2.;
            put(
                self.grips[1],
                M + X * ((i as f32 - 1.) * 3.) + Z * 5.17 + Y * 1.12,
                Quat::from_rotation_z(angle),
            );
            put(
                self.iris[i],
                M + Y * 4. + Z * 9.,
                Quat::from_rotation_z(angle),
            );
        }
        put(
            self.lens,
            D + vec3((pose.notch - 1.5) * 3.1, 3.35, -8.383),
            id,
        );
        let center = F + Y * 6.;
        put(
            self.disk,
            center,
            Quat::from_rotation_x((pose.pitch - PITCH as f32) * PI / 6. - PI / 6.),
        );
        put(
            self.ray,
            center - Z * 0.92,
            Quat::from_rotation_z((pose.arm - ARM as f32) * PI / 4.),
        );
        if keys.contains(&StarDisk) {
            for (i, p) in projection().into_iter().enumerate() {
                put(self.stars[i], p, id);
            }
        }
        if keys.contains(&BirdAligned) {
            for p in bird() {
                put(self.shadow, H + Y * 0.08 + X * p.x + Z * (p.y + 3.), id);
            }
        }
    }
}
