//! Black Glass Island. Only a successful quench survives leaving the
//! foundry. A half-filled mold never changes the walkable surface.
use super::{
    build::*,
    heights::{self, Device, crossing, device, lift, span, wheel},
    shapes::{Buf, Frame3},
};
use crate::{
    chapter::Chapter,
    types::*,
    world::{UseKind, physics::Surface, terrain},
};
use Flag::*;
use std::{
    collections::BTreeSet,
    f32::consts::{PI, TAU},
};
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const A: Vec3 = vec3(63., 4., -9.);
const B: Vec3 = vec3(178., 24., 109.);
const C: Vec3 = vec3(375., 3., 55.);
const D: Vec3 = vec3(534., 42., 230.);
const E: Vec3 = vec3(311., 65., 269.);
const F: Vec3 = vec3(48., 34., 280.);
const G: Vec3 = vec3(166., 75., 397.);
const H: Vec3 = vec3(382., 104., 409.);
const J: Vec3 = vec3(185., 13., -26.);
const K: Vec3 = vec3(287., 9., -3.);
const L: Vec3 = vec3(527., 22., 82.);
const M: Vec3 = vec3(428., 55., 291.);
const N: Vec3 = vec3(51., 27., 159.);
const O: Vec3 = vec3(269., 92., 355.);

pub(super) fn environment() -> Environment {
    Environment {
        chapter: Chapter::Basalt,
        sky_top: vec3(0.09, 0.22, 0.33),
        sky_horizon: vec3(0.94, 0.66, 0.53),
        sun_dir: vec3(-0.52, -0.69, 0.5),
        sun_color: vec3(1., 0.80, 0.64),
        ambient: vec3(0.62, 0.67, 0.82),
        fog_color: vec3(0.56, 0.59, 0.65),
        fog_density: 0.0031,
        ..super::sky::outdoors()
    }
}

pub(super) fn build(b: &mut Builder) {
    b.area = Area::Highlands;
    b.level.rules.objective = "objective.basalt";
    b.level
        .rules
        .joins
        .push((vec![RibCart, HeaderTank], RibReady));
    for (i, (p, next)) in [
        (A, J),
        (J, B),
        (B, K),
        (K, C),
        (C, L),
        (L, D),
        (D, M),
        (M, E),
        (E, B),
        (N, F),
        (F, G),
        (G, O),
        (O, H),
        (H, F),
    ]
    .into_iter()
    .enumerate()
    {
        heights::terrace(b, p, next - p, 600 + i as u32, p == K, false);
    }
    for (a, c, key) in [
        (E, B, Some(GlassCast)),
        (F, G, None),
        (G, E, Some(VentOpen)),
        (A, J, None),
        (J, B, Some(Pumice)),
        (B, K, None),
        (K, C, Some(SaltFlap)),
        (C, L, None),
        (L, D, Some(HammerLock)),
        (D, M, Some(RibReady)),
        (M, E, Some(RibSocket)),
        (B, N, Some(GlassCast)),
        (N, F, Some(SprayShield)),
        (G, O, Some(VentOpen)),
        (O, H, Some(ArrestCar)),
        (L, B, Some(HammerLock)),
        (M, C, Some(RibSocket)),
    ] {
        coast(b, a, c, key);
    }
    heights::bypass(b, B, K, 22., 9., Mat::StoneDeep);
    // The two approaches to the hammer share the same stop.
    let u = L.lerp(D, 0.26) - X * 16. - Y * 3.;
    let v = L.lerp(D, 0.74) - X * 16. - Y * 3.;
    span(b, L + vec3(-11.22, 0., 11.22), u, 4.5, Mat::Stone, None);
    span(b, u, v, 4.5, Mat::Stone, Some(HammerLock));
    span(b, v, D - vec3(11.22, 0., 11.22), 4.5, Mat::Stone, None);
    for (a, c, key, offset) in [
        (M, C, RibSocket, 9.),
        (E, B, GlassCast, 9.),
        (G, O, VentOpen, -9.),
    ] {
        heights::shuttle(b, a, c, key, offset);
    }
    heights::inlet(b, C, -1., true);
    for (p, d, prompt, needs, sets) in [
        (J, -Z, "prompt.pumice", None, Pumice),
        (K, -Z, "prompt.saltflap", Some(Pumice), SaltFlap),
        (
            C - X * 29.,
            -X,
            "prompt.headtank",
            Some(SaltFlap),
            HeaderTank,
        ),
        (L, X, "prompt.brace", None, HammerLock),
        (D, X, "prompt.ribcart", Some(HammerLock), RibCart),
        (M, -Z, "prompt.forkleft", Some(RibReady), RibSocket),
        (M, Z, "prompt.forkright", Some(RibReady), RibSocket),
        (E, -Z, "prompt.spout", Some(RibSocket), MiddleSpout),
        (E, X, "prompt.pourglass", Some(RibSocket), GlassCast),
        (E, -X, "prompt.quench", Some(RibSocket), GlassCast),
        (E, Z, "prompt.recycle", Some(RibSocket), GlassCast),
        (N, -X, "prompt.shieldpipe", Some(GlassCast), SprayShield),
        (G, -Z, "prompt.seashutter", Some(SprayShield), SeaValve),
        (G, Z, "prompt.inland", Some(SprayShield), VentOpen),
        (O, -Z, "prompt.arrest", Some(VentOpen), ArrestCar),
        (H, Z, "prompt.collect", Some(ArrestCar), BlackLens),
    ] {
        device(b, p + d * 5., d, prompt, needs, sets);
    }
    b.item(Pickup::Medkit, B + X * 5. + Y * 0.55);
    // Recess behind the curtain of spray on the far bank.
    let cave = C - X * 32.;
    for sign in [-1., 1.] {
        let p = cave + Z * sign * 3.7;
        b.buf(Mat::Rock, p).tube(&[p - Y, p + Y * 5.], 1.12, 0.8, 8);
    }
    b.buf(Mat::StoneDeep, cave)
        .arch(Frame3::yaw(cave + Y * 4.5, PI * 0.5), 7., 1.5, 6., 0., PI);
    let sheet = cave + Z * 1.92;
    b.show(
        Mat::Fall,
        sheet - vec3(1.2, 0., 0.07),
        sheet + vec3(1.2, 4.8, 0.07),
    );
    b.item(Pickup::Secret, cave + Z * 3.16 + Y * 0.58);
    // A stepped side pocket below the last rib.
    for i in 0..12 {
        let p = F - X * (15.8 + i as f32 * 1.2) - Y * (i as f32 * 0.26);
        b.solid(Mat::StoneDeep, p - vec3(1.2, 1.3, 1.85), p + Z * 1.85);
    }
    b.item(Pickup::Secret, F - X * 29.4 - Y * 2.27);
    let path = H + X * 15.88;
    let boat = path + X * 28. - Y * 7.;
    span(b, path, boat, 6., Mat::StoneDeep, None);
    span(b, boat, boat + X * 6., 6., Mat::Wood, None);
    for s in [-1., 1.] {
        b.column(boat + Z * s * 2.45, 4.6, 0.55);
    }
    b.usable(
        UseKind::Device(Device {
            prompt: "prompt.ashboat",
            needs: Some(BlackLens),
            sets: None,
        }),
        boat + X * 3.,
        -X,
        false,
    );
    foundry(b);
    shore(b);
}

fn coast(b: &mut Builder, a: Vec3, c: Vec3, gate: Option<Flag>) {
    let dir = (c - a).with_y(0.).normalize();
    let u = a + dir * 15.88;
    let v = c - dir * 15.88;
    if a == N {
        causeway(b, u, v);
        return;
    }
    let mid = (u + v) * 0.5;
    let swing = a == D || a == F;
    let gap = dir * if swing { 5. } else { 7. };
    if swing {
        crossing(b, mid, dir);
    } else {
        span(b, mid - gap, mid + gap, 6.6, Mat::StoneDeep, gate);
    }
    let side = Y.cross(dir);
    for (start, end) in [(u, mid - gap), (mid + gap, v)] {
        let n = (start.distance(end) / 10.).ceil() as i32;
        for i in 0..n {
            let p = start.lerp(end, i as f32 / n as f32);
            let q = start.lerp(end, (i + 1) as f32 / n as f32);
            let center = (p + q) * 0.5;
            let noise = terrain::hash(center.x as i32, center.z as i32, 130);
            let w = 6.4 + noise * 3.;
            let latch = if swing && start == u && i == 1 {
                gate
            } else {
                None
            };
            span(b, p, q, w, Mat::StoneDeep, latch);
            // Keep facets below the independently surveyed walking plane.

            let return_lane = a == L && c == B || a == M && c == C;
            if return_lane && center.x > 354. && center.x < 418. {
                continue;
            }
            stack(b, center - Y * (1.45 + noise * 1.2), w * 0.74, noise);
            for s in [-1., 1.] {
                if (a == M && c == C || a == E) && s > 0. || a == G && c == O && s < 0. {
                    continue;
                }
                let foot = center + side * s * (w * 0.5 + 2.1);
                let height = if a == C || a == L || a == F {
                    noise * 10.
                } else {
                    noise * 4. - 2.
                };
                stack(b, foot + Y * height, 2.25 + noise, 1. - noise);
            }
        }
    }
}

// The shield closes the first gap. Three separate casts rise out of the
// channel. The intervening stone ribs never move under the player.
fn causeway(b: &mut Builder, u: Vec3, v: Vec3) {
    let dir = (v - u).normalize();
    let side = Y.cross(dir).normalize();
    let up = dir.cross(side);
    let rot = Quat::from_mat3(&glam::Mat3::from_cols(side, up, dir));
    let start = u.lerp(v, 0.095);
    span(b, u, start, 6.7, Mat::Stone, Some(SprayShield));
    let mut previous = start;
    for t in [0.17, 0.5, 0.83] {
        let center = u.lerp(v, t);
        let half = vec3(3.32, 0.47, 6.45);
        span(b, previous, center - dir * half.z, 7., Mat::StoneDeep, None);
        let mut plate = Model::new();
        let body = buf(&mut plate, Mat::Rock);
        body.tint = vec3(0.34, 0.35, 0.45);
        body.bevel_box(
            Frame3 {
                at: Vec3::ZERO,
                rot,
            },
            half,
            0.07,
        );
        heights::moving(
            b,
            plate,
            center - up * half.y - Y * 7.,
            half,
            rot,
            Y * 7.,
            GlassCast,
        );
        previous = center + dir * half.z;
    }
    span(b, previous, v, 7., Mat::StoneDeep, None);
    let p = (u + v) * 0.5 - Y * 10.;
    b.buf(Mat::Ember, p).bevel_box(
        Frame3 { at: p, rot },
        vec3(4., 0.43, (v - u).length() * 0.5),
        0.15,
    );
}
fn stack(b: &mut Builder, top: Vec3, r: f32, k: f32) {
    let mut rock = Buf::default();
    rock.tint = vec3(0.25 + k * 0.20, 0.27 + k * 0.15, 0.34 + k * 0.19);
    rock.lathe(
        Frame3::yaw(top, k * PI),
        &[
            (r * 1.22, -top.y - 18.),
            (r * 1.04, -7.),
            (r, -1.4),
            (r * 0.94, -0.26),
            (r * 0.86, 0.),
            (0., 0.),
        ],
        8,
        false,
    );
    b.buf(Mat::Rock, top).append(&rock, Mat4::IDENTITY);
}
fn shore(b: &mut Builder) {
    b.water_rect(vec2(-290., -310.), vec2(940., 780.), -3.8, 14.);
    for i in 0..115 {
        let t = terrain::hash(i, 1, 123) * TAU;
        let at = vec3(285. + t.cos() * 385., 0., 190. + t.sin() * 318.);
        let k = terrain::hash(i, 4, 63);
        for j in 0..5 {
            let h = terrain::hash(i, j, 96);
            stack(
                b,
                at + vec3(15. * j as f32, 6. + (k * h) * 108., 11. * h),
                10. + k * 13.,
                h,
            );
        }
    }
    // Dark volcanic cones around the open caldera.
    for i in 0..65 {
        let t = TAU * i as f32 / 65.;
        let k = terrain::hash(i, 7, 15);
        let p = vec3(216. + t.cos() * 64., 10. + k * 31., 226. + t.sin() * 48.);
        stack(b, p, 8.8, k);
        b.buf(Mat::Ember, p)
            .tube(&[p - Y * 22., p - Y * 3.], 0.24, 0.07, 6);
    }
    let lava = vec3(216., 1., 226.);
    b.buf(Mat::Ember, lava).lathe(
        Frame3::at(lava),
        &[(56., -1.), (56., 0.), (0., 0.)],
        32,
        false,
    );
    // The hammer is visible from the inlet and from the mold shed.
    let head = D + Z * 10. + Y * 33.;
    for s in [-1., 1.] {
        let foot = head + X * 12. * s;
        stack(b, foot, 3.6, 0.2);
        b.buf(Mat::Wood, foot)
            .tube(&[foot - Y * 10., head + Y * 4.], 0.88, 0.71, 8);
    }
    b.buf(Mat::StoneDeep, head)
        .arch(Frame3::at(head), 22., 3.7, 6., 0., PI);
    wheel(b, head + Y * 8., Z, 4.2, HammerLock, false);
    for s in [-1., 1.] {
        b.buf(Mat::Trim, head).tube(
            &[head + X * s * 2. + Y * 7., head + X * s * 2. - Y * 18.],
            0.22,
            0.22,
            8,
        );
    }
    lift(
        b,
        head - Y * 17.,
        vec3(7., 4.7, 4.),
        Mat::StoneDeep,
        Y * 4.5,
        HammerLock,
    );
    for (p, f) in [
        (L, HammerLock),
        (J, Pumice),
        (N, SprayShield),
        (G, VentOpen),
        (O, ArrestCar),
    ] {
        let foot = p + X * 10.;
        stack(b, foot + Y * 6., 2., 0.21);
        wheel(b, foot + Y * 6. - X * 2., -X, 3.1, f, false);
    }
    for s in [-1., 1.] {
        let p = C + Z * 9. * s;
        stack(b, p + Y * 10., 3.6, 0.42);
    }
    b.buf(Mat::Rock, C)
        .arch(Frame3::yaw(C + Y * 10., PI / 2.), 17., 4., 6., 0., PI);
    for p in [A, J, K] {
        let q = p + Z * 9.;
        b.buf(Mat::Ember, q)
            .tube(&[q - X * 4., q + Z * 1.6, q + X * 3.2], 0.14, 0.06, 7);
    }
}

#[derive(Default, Clone, Debug)]
pub struct Kiln {
    elapsed: f32,
    filling: bool,
    spoiled: bool,
    wrong: f32,
    notch: u8,
    cooldown: f32,
}
const BELL: f32 = 5.4;
type Keys = BTreeSet<Flag>;
impl Kiln {
    pub(crate) fn reset(&mut self, f: &Keys) {
        *self = Self {
            notch: u8::from(f.contains(&MiddleSpout)),
            ..Default::default()
        };
    }
    pub(crate) fn ready(&self, d: Device, f: &Keys) -> bool {
        if d.needs.is_some_and(|k| !f.contains(&k)) {
            return false;
        }
        if d.sets == Some(RibSocket) {
            return self.wrong <= 0. && !f.contains(&RibSocket);
        }
        if d.sets == Some(MiddleSpout) {
            return !self.filling && !self.spoiled && !f.contains(&GlassCast);
        }
        if d.sets == Some(GlassCast) {
            return !f.contains(&GlassCast)
                && match d.prompt {
                    "prompt.recycle" => self.spoiled,
                    "prompt.quench" => self.filling,
                    _ => !self.filling && !self.spoiled,
                };
        }
        d.ready(f)
    }
    pub(crate) fn operate(
        &mut self,
        d: Device,
        pos: Vec3,
        f: &mut Keys,
        ev: &mut Vec<Event>,
    ) -> bool {
        if !self.ready(d, f) {
            return false;
        }
        match d.prompt {
            "prompt.forkleft" => {
                self.wrong = 3.;
            }
            "prompt.spout" => {
                self.notch = (self.notch + 1) % 3;
                if self.notch == 1 {
                    f.insert(MiddleSpout);
                } else {
                    f.remove(&MiddleSpout);
                }
                ev.push(Event::Sfx(Sfx::Lever, pos));
                return true;
            }
            "prompt.pourglass" => {
                self.filling = true;
                self.elapsed = 0.;
            }
            "prompt.quench" => {
                self.filling = false;
                ev.push(Event::Burst(Burst::Splash, pos, Y));
                if self.elapsed >= BELL
                    && f.contains(&MiddleSpout)
                    && f.contains(&HeaderTank)
                    && f.contains(&RibSocket)
                {
                    return d.activate(f, pos, ev);
                }
                self.spoiled = true;
            }
            "prompt.recycle" => {
                self.spoiled = false;
                self.elapsed = 0.;
            }
            "prompt.inland" if !f.contains(&SeaValve) => {
                ev.push(Event::Burst(Burst::Dust, pos, Y));
            }
            _ => return d.activate(f, pos, ev),
        }
        ev.push(Event::Sfx(Sfx::BlockPush, pos));
        false
    }
    pub(crate) fn tick(&mut self, t: f32, dt: f32, p: Vec3, ev: &mut Vec<Event>) {
        self.wrong = (self.wrong - dt).max(0.);
        if self.filling {
            let old = self.elapsed;
            self.elapsed = (old + dt).min(BELL);
            for threshold in [1.8, 3.6, BELL] {
                if old < threshold && self.elapsed >= threshold {
                    ev.push(Event::Sfx(Sfx::Bell, E));
                }
            }
        }
        self.cooldown -= dt;
        for (i, at) in jets().into_iter().enumerate() {
            let k = phase(t, i);
            if p.distance(at) > 14. {
                continue;
            }
            if k < dt {
                ev.push(Event::Sfx(Sfx::Slip, at));
            }
            if (2.0..4.).contains(&k) {
                if (k * 12.).fract() < dt * 12. {
                    ev.push(Event::Burst(
                        if i < 2 { Burst::Splash } else { Burst::Dust },
                        at,
                        Y,
                    ));
                }
                if self.cooldown <= 0. && p.distance(at) < 2.45 {
                    ev.push(Event::HurtPlayer {
                        amount: 0.08,
                        from: at,
                        melee: None,
                    });
                    self.cooldown = 2.;
                }
            }
        }
    }
}
fn phase(t: f32, i: usize) -> f32 {
    (t + 3.2 * i as f32).rem_euclid(10.)
}
fn jets() -> [Vec3; 6] {
    [
        A + Z * 6.,
        B.lerp(K, 0.5),
        J + X * 5.,
        L.lerp(D, 0.5),
        N.lerp(F, 0.33),
        N.lerp(F, 0.67),
    ]
}
pub struct Molds {
    caps: [usize; 6],
    floats: [usize; 3],
    chute: usize,
    pub cart: usize,
    cap: usize,
    steam: usize,
    gutter: usize,
    float: usize,
    rib: usize,
}
impl Molds {
    pub(crate) fn collision(
        &self,
        k: &Kiln,
        t: f32,
        f: &Keys,
        mut put: impl FnMut(usize, Vec3, Quat),
    ) {
        let mut caps = self.caps.into_iter();
        let mut floats = self.floats.into_iter();
        self.pose(k, t, f, |model, at, q| {
            let col = if model == self.cap {
                caps.next()
            } else if model == self.float {
                floats.next()
            } else if model == self.rib {
                Some(self.cart)
            } else if model == self.gutter {
                Some(self.chute)
            } else {
                None
            };
            if let Some(col) = col {
                put(col, at, q);
            }
        });
    }
    pub(crate) fn pose(&self, k: &Kiln, t: f32, f: &Keys, mut put: impl FnMut(usize, Vec3, Quat)) {
        for (i, p) in jets().into_iter().enumerate() {
            let u = phase(t, i);
            let lift = if u < 2. {
                0.11 * (t * 30.).sin().abs()
            } else if u < 4. {
                0.84
            } else {
                0.
            };
            let side = if i >= 3 { X } else { Z };
            put(
                self.cap,
                p + side * 2.45 + Y * (0.41 + lift),
                Quat::IDENTITY,
            );
            if (2.0..4.).contains(&u) {
                put(self.steam, p, Quat::IDENTITY);
            }
        }
        put(
            self.gutter,
            E + Z * 9. + Y * 4. + X * (k.notch as f32 - 1.) * 3.,
            Quat::IDENTITY,
        );
        for i in 0..3 {
            let height = if f.contains(&GlassCast) {
                1.
            } else if k.spoiled {
                0.
            } else {
                (k.elapsed / 1.8 - i as f32).clamp(0., 1.)
            };
            put(
                self.float,
                E + vec3((i as f32 - 1.) * 3., 1.1 + height * 2., 9.),
                Quat::from_rotation_z(if k.spoiled { 0.64 } else { 0. }),
            );
        }
        if f.contains(&RibCart) {
            let slide = if f.contains(&RibSocket) {
                4.
            } else {
                -4. * (PI * k.wrong / 3.).sin()
            };
            put(self.rib, M + X * 8. + Z * slide + Y * 1.5, Quat::IDENTITY);
        }
    }
}
fn foundry(b: &mut Builder) {
    let mut cap = Model::new();
    buf(&mut cap, Mat::StoneDeep).lathe(
        Frame3::at(Vec3::ZERO),
        &[
            (0., -0.25),
            (0.64, -0.22),
            (0.9, 0.),
            (0.7, 0.2),
            (0., 0.24),
        ],
        10,
        false,
    );
    let mut mist = Model::new();
    buf(&mut mist, Mat::Mist).tube(&[Vec3::ZERO, Y * 4.5], 0.52, 1.35, 9);
    for (i, p) in jets().into_iter().enumerate() {
        let q = p + if i >= 3 { X } else { Z } * 2.45;
        b.buf(Mat::Rock, q)
            .tube(&[q - Y * 0.35, q + Y * 0.26], 0.95, 0.59, 9);
    }
    let parts = |b: &mut Builder, mat, h| {
        let mut m = Model::new();
        buf(&mut m, mat).bevel_box(Frame3::at(Vec3::ZERO), h, 0.055);
        b.model(m)
    };
    let cap = b.model(cap);
    let steam = b.model(mist);
    let gutter = parts(b, Mat::Wood, vec3(0.65, 0.33, 2.25));
    let float = parts(b, Mat::Trim, vec3(0.53, 0.45, 0.58));
    let rib = parts(b, Mat::StoneDeep, vec3(0.51, 0.39, 1.95));
    let hull = |b: &mut Builder, h| b.hull_at(Frame3::at(Vec3::ZERO), h, Surface::Stone);
    b.level.molds = Some(Molds {
        caps: std::array::from_fn(|_| hull(b, vec3(0.7, 0.22, 0.7))),
        floats: std::array::from_fn(|_| hull(b, vec3(0.53, 0.45, 0.58))),
        cart: hull(b, vec3(0.51, 0.39, 1.95)),
        chute: hull(b, vec3(0.65, 0.33, 2.25)),
        cap,
        steam,
        gutter,
        float,
        rib,
    });
    for i in -1..=1 {
        let q = E + X * (i as f32 * 3.) + Z * 9.;
        b.buf(Mat::Wood, q).tube(&[q, q + Y * 4.], 0.14, 0.14, 8);
        b.show(
            Mat::StoneDeep,
            q - vec3(1.25, 0., 1.25),
            q + vec3(1.25, 0.63, 1.25),
        );
        let base = N.lerp(F, 0.5 + i as f32 * 0.25);
        // Independent ribs settle into their beds once the pour has cooled.
        for side in [-1., 1.] {
            for j in -3..=3 {
                let s = j as f32 * 2.;
                let pos = base + vec3(side * 2.68, s * 0.08, s);
                lift(
                    b,
                    pos - Y * 4.,
                    vec3(0.53, 0.23, 0.65),
                    Mat::StoneDeep,
                    Y * 4.3,
                    GlassCast,
                );
            }
        }
    }
    let stop = M + X * 8.;
    for s in [-1., 1.] {
        let q = stop + X * s * 0.72;
        b.buf(Mat::Wood, q)
            .tube(&[q - Z * 6. + Y, q + Z * 6. + Y], 0.14, 0.14, 7);
    }
    b.show(Mat::Rock, stop - Z * 6. - X, stop - Z * 5. + X + Y * 2.);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn early_water_recycles_and_a_reload_keeps_the_materials() {
        let mut kiln = Kiln::default();
        let mut flags = Keys::from([RibSocket, HeaderTank, MiddleSpout]);
        let mut ev = vec![];
        let control = |prompt| Device {
            prompt,
            needs: Some(RibSocket),
            sets: Some(GlassCast),
        };
        let pour = control("prompt.pourglass");
        let release = control("prompt.quench");
        let recycle = control("prompt.recycle");
        kiln.operate(pour, E, &mut flags, &mut ev);
        kiln.tick(1., 1., E, &mut ev);
        assert!(!kiln.operate(release, E, &mut flags, &mut ev));
        assert!(!kiln.ready(pour, &flags));
        kiln.operate(recycle, E, &mut flags, &mut ev);
        kiln.operate(pour, E, &mut flags, &mut ev);
        kiln.reset(&flags);
        assert!(kiln.ready(pour, &flags));
        assert!(!kiln.ready(release, &flags));
        kiln.operate(pour, E, &mut flags, &mut ev);
        kiln.tick(6., 6., E, &mut ev);
        assert_eq!(
            ev.iter()
                .filter(|e| matches!(e, Event::Sfx(Sfx::Bell, _)))
                .count(),
            3
        );
        assert!(kiln.operate(release, E, &mut flags, &mut ev));
        kiln.reset(&flags);
        assert!(!kiln.ready(recycle, &flags) && !kiln.ready(pour, &flags));
    }
}
