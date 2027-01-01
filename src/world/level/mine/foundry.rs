//! Linkages share the same slots as the logic. No animation changes the
//! result of a weighing, a stencil move or a transfer between sidings.
use super::*;
use codes::*;
use smith::*;
pub(super) const SCALE: Vec3 = vec3(-67., 29.81, 9.21);
pub(super) const GLASS: Vec3 = vec3(65., 22.87, 132.44);
pub(super) const RADIUS: f32 = 3.27;
pub(super) const DIAL: Vec3 = vec3(134., 41.85, 75.07);
pub(super) const PAINT: [Vec3; 5] = [TARNISH, RED, HONEY, WHITE, vec3(0.38, 0.204, 0.63)];
pub(super) const MOTOR: Vec3 = vec3(-6.89, 44.33, -7.74);
pub(super) const fn rail(i: usize) -> f32 {
    (i as f32 - 1.) * 3.25
}
pub(super) fn bay(i: usize, j: usize) -> Vec3 {
    L + vec3(
        rail(i),
        1.247,
        12.43 - j as f32 * 1.432 - if i == 0 { 0. } else { 2.864 },
    )
}
pub(super) fn tooth(i: usize) -> f32 {
    0.59 + i as f32 * 0.592
}
pub(super) fn line(x: f32) -> f32 {
    (x - 2.) * 1.544
}
pub(super) fn steam(x: f32) -> Vec3 {
    let a = (5. - x) * 0.447;
    vec3(a.sin(), a.cos(), 0.)
}
fn speculum(b: &mut Builder) -> usize {
    let mut m = Model::new();
    let g = part(&mut m, Mat::Silver, Vec3::ONE);
    let c = g.vert(Vec3::ZERO, -Z, [0.5, 0.5], Vec3::ONE, 0.);
    for i in 0..=72 {
        let p = radius(Vec3::ZERO, 1., i, 72);
        let v = g.vert(
            p * RADIUS,
            -Z,
            [0.5 + p.x * 0.5, 0.5 - p.y * 0.5],
            Vec3::ONE,
            0.,
        );
        if i > 0 {
            g.tri(c, v - 1, v);
        }
    }
    b.model(m)
}
fn lamp(b: &mut Builder, ok: bool) -> usize {
    let mut m = Model::new();
    ball(
        part(
            &mut m,
            if ok { Mat::Glow } else { Mat::Ember },
            if ok { WHITE } else { RED },
        ),
        Vec3::ZERO,
        0.172,
    );
    b.model(m)
}
fn drum(b: &mut Builder, i: usize) -> usize {
    let mut m = Model::new();
    let g = part(&mut m, Mat::Marble, PAINT[i]);
    g.lathe(
        Frame3::at(Vec3::ZERO),
        &[
            (0., 0.),
            (0.461, 0.),
            (0.595, 0.171),
            (0.578, 1.121),
            (0.473, 1.31),
            (0., 1.311),
        ],
        14,
        true,
    );
    let g = part(&mut m, Mat::Gold, WHITE);
    for y in [0.137, 1.139] {
        ring(g, Y * y, Y, 0.571, 0.076, 14);
    }
    ticks(
        part(&mut m, Mat::Trim, NIGHT),
        Y * 0.646 - Z * 0.594,
        i + 1,
        1.026,
    );
    b.model(m)
}
fn key(b: &mut Builder, i: usize) -> usize {
    let mut m = Model::new();
    let height = tooth(i);
    box_at(
        &mut m,
        Mat::Trim,
        Y * height * 0.5,
        vec3(0.684, height * 0.5, 0.267),
        PAINT[i],
    );
    box_at(
        &mut m,
        Mat::Gold,
        Y * height,
        vec3(0.655, 0.061, 0.284),
        WHITE,
    );
    ticks(
        part(&mut m, Mat::Marble, WHITE),
        Y * 0.275 - Z * 0.287,
        i + 1,
        1.14,
    );
    b.model(m)
}

fn load(b: &mut Builder, i: usize) -> usize {
    let mut m = Model::new();
    box_at(
        &mut m,
        Mat::Wood,
        Y * 0.163,
        vec3(0.638, 0.138, 0.632),
        WHITE,
    );
    box_at(
        &mut m,
        Mat::Marble,
        Y * 0.54,
        vec3(0.563, 0.32, 0.554),
        PAINT[i],
    );
    for s in [-1., 1.] {
        let q = Z * s * 0.327;
        part(&mut m, Mat::Trim, IRON).tube(&[q - X * 0.692, q + X * 0.692], 0.168, 0.168, 10);
        box_at(
            &mut m,
            Mat::Gold,
            Z * s * 0.519 + Y * 0.848,
            vec3(0.588, 0.063, 0.058),
            WHITE,
        );
    }
    let mut stripe = Buf {
        tint: NIGHT,
        ..Default::default()
    };
    ticks(&mut stripe, Vec3::ZERO, i + 1, 1.296);
    buf(&mut m, Mat::Trim).append(
        &stripe,
        Mat4::from_rotation_translation(Quat::from_rotation_x(PI * 0.5), Y * 0.872),
    );
    ticks(
        part(&mut m, Mat::Trim, NIGHT),
        Y * 0.558 - Z * 0.542,
        i + 1,
        1.,
    );
    b.model(m)
}
pub(crate) struct Foundry {
    pub(crate) silver: usize,
    scale: usize,
    pan: usize,
    drums: [usize; 5],
    key: [usize; 5],
    loads: [usize; 4],
    needle: usize,
    ok: usize,
    error: usize,
    wheel: usize,
    bridge: usize,
    reed: usize,
    loop_id: usize,
    engine: engine::Train,
}
pub(super) fn build(b: &mut Builder) -> Foundry {
    let mut beam = Model::new();
    let mut pan = Model::new();
    box_at(
        &mut beam,
        Mat::Trim,
        Vec3::ZERO,
        vec3(3.576, 0.161, 0.228),
        TARNISH,
    );
    for k in [-1., 1.] {
        let q = X * k * 3.04;
        part(&mut beam, Mat::Gold, WHITE).tube(&[q, Y * 0.77], 0.112, 0.113, 7);
        part(&mut beam, Mat::Gold, WHITE).tube(&[q, Y * (-0.41)], 0.116, 0.113, 8);
        for j in [-1., 1.] {
            let p = X * k * 1.302 + Z * j * 0.53 - Y * 2.911;
            part(&mut pan, Mat::Gold, WHITE).tube(&[Vec3::ZERO, p], 0.045, 0.049, 6);
        }
    }
    box_at(&mut pan, Mat::Trim, -Y * 3., vec3(1.472, 0.134, 0.796), RED);
    box_at(
        &mut pan,
        Mat::Gold,
        -Y * 2.851,
        vec3(1.433, 0.044, 0.761),
        WHITE,
    );
    let mut needle = Model::new();
    part(&mut needle, Mat::Trim, RED).tube(&[-Y * 0.47, Y * 2.48], 0.154, 0.064, 6);
    ball(part(&mut needle, Mat::Ember, WHITE), Y * 2.48, 0.122);
    let mut fly = Model::new();
    wheel(&mut fly, 6.63, 0.287, 16, RED);
    for i in 0..32 {
        let p = radius(Vec3::ZERO, 6.54, i, 32);
        let frame = Frame3 {
            at: p,
            rot: Quat::from_rotation_z(-TAU * i as f32 / 32.),
        };
        part(&mut fly, Mat::Trim, IRON).bevel_box(frame, vec3(0.274, 0.432, 0.492), 0.042);
    }
    let mut bridge = Model::new();
    box_at(
        &mut bridge,
        Mat::Trim,
        Vec3::ZERO,
        vec3(0.94, 0.172, 0.755),
        RED,
    );
    for k in [-1., 1.] {
        box_at(
            &mut bridge,
            Mat::Gold,
            X * 0.47 * k + Y * 0.181,
            vec3(0.064, 0.05, 0.741),
            WHITE,
        );
    }
    let mut reed = Model::new();
    part(&mut reed, Mat::Gold, WHITE).tube(&[-X * 0.35, X * 0.35], 0.088, 0.088, 8);
    Foundry {
        silver: speculum(b),
        scale: b.model(beam),
        pan: b.model(pan),
        drums: std::array::from_fn(|i| drum(b, i)),
        key: std::array::from_fn(|i| key(b, i)),
        loads: std::array::from_fn(|i| load(b, i)),
        needle: b.model(needle),
        ok: lamp(b, true),
        error: lamp(b, false),
        wheel: b.model(fly),
        bridge: b.model(bridge),
        reed: b.model(reed),
        loop_id: machines::loop_model(b),
        engine: engine::build(b),
    }
}
pub(super) fn shuttle(row: Sidings, id: u8) -> Vec3 {
    let (i, j) = row.slot(id);
    bay(i, j)
}
pub(super) fn moving(s: &works::Works, id: u8) -> Vec3 {
    let at = shuttle(s.cut, id);
    if let Some((old, car, t)) = s.shift
        && car == id
    {
        let a = shuttle(old, id);
        let x = (t / works::SHUNT_TIME * 3.).clamp(0., 2.999);
        let stops = [a, a.with_z(L.z + 6.531), at.with_z(L.z + 6.531), at];
        let idx = x as usize;
        let u = x.fract();
        stops[idx].lerp(stops[idx + 1], u * u * (3. - 2. * u))
    } else {
        at
    }
}
const ID: Quat = Quat::IDENTITY;
impl Foundry {
    pub(crate) fn reflection(&self, eye: Vec3) -> Option<Mirror> {
        let rel = eye - GLASS;
        (rel.z < -0.07 && rel.length_squared() < 24. * 24.).then_some(Mirror {
            center: GLASS,
            rotation: ID,
            radius: RADIUS,
        })
    }
    pub(crate) fn draw(
        &self,
        traffic: &Traffic,
        time: f32,
        f: &Keys,
        mut put: impl FnMut(usize, Vec3, Quat),
    ) {
        let s = &traffic.works;
        let u = s.rope.abs();
        let x = s.rope.signum() * 9.474 * (u * 1.35).min(1.);
        let y = 6.08 - 2.28 * ((u - 0.74) / 0.26).max(0.);
        put(self.loop_id, G + vec3(x, y, 0.), ID);
        let tilt = Quat::from_rotation_z(s.tilt * 0.238);
        put(self.scale, SCALE, tilt);
        for side in [-1., 1.] {
            put(self.pan, SCALE + tilt * X * side * 3.04, ID);
        }
        for i in 0..5 {
            let rack = &PAIRS[s.weigh];
            let p = match rack[i] {
                0 => J + vec3(if s.weigh == 0 { line(i as f32) } else { 0. }, 1.064, 8.31),
                k => {
                    let pos = if rack[..i].contains(&k) {
                        0.693
                    } else {
                        -0.693
                    };
                    SCALE + tilt * X * k as f32 * 3.04 + X * pos - Y * 2.793
                }
            };
            put(self.drums[i], p, ID);
            if i == s.marked as usize {
                put(
                    if f.contains(&TipBridge) {
                        self.ok
                    } else {
                        self.error
                    },
                    p + Y * (1.648 + 0.13 * (time * 3.16).sin()),
                    ID,
                );
            }
            let dest = s.key.iter().position(|&v| v as usize == i + 1).unwrap() as f32;
            let x = s.x[i];
            let y = (x - dest).abs().min(1.);
            put(
                self.key[i],
                K + vec3(line(x), 2.11, 9.187 - 0.541 * (i % 2) as f32 * y - 0.78 * y),
                ID,
            );
        }
        let mut deck = L + vec3(rail(s.held.unwrap_or(0)), 1.016, 6.531);
        for id in 1..5 {
            let p = moving(s, id);
            if s.shift.is_some_and(|(_, k, _)| k == id) {
                deck.x = p.x;
            }
            put(self.loads[id as usize - 1], p, ID);
        }
        if let Some(k) = s.held {
            let p = bay(k, s.cut.lengths[k] - 1);
            put(self.ok, p + Y * (1.181 + 0.083 * (time * 6.).sin()), ID);
        }
        put(self.bridge, deck, ID);
        for i in 0..s.pedal {
            put(self.ok, M + vec3((2. - i as f32) * 0.893, 1.01, 8.786), ID);
        }
        put(
            self.needle,
            DIAL,
            Quat::from_rotation_z((s.needle - 5.) * 0.447),
        );
        for k in STOPS.into_iter().take(s.index) {
            put(self.ok, DIAL + steam(k as f32) * 3.236 - Z * 0.114, ID);
        }
        if let Some((at, _)) = s.error {
            put(self.error, at + Y * 2.279 + Z * 0.931, ID);
        }
        for (i, tag) in [RailUp, ShortRail].into_iter().enumerate() {
            let p = E + vec3(-3. + 5. * i as f32, 1.137, -8.75);
            put(
                if f.contains(&tag) {
                    self.ok
                } else {
                    self.error
                },
                p,
                ID,
            );
        }
        let theta = time * (if f.contains(&Dispatch) { 0.45 } else { 0.163 });
        let turn = Quat::from_rotation_z(theta);
        put(self.wheel, MOTOR, turn);
        let q = MOTOR + turn * X * 4.26 - Z * 0.84;
        put(self.reed, q, Quat::from_rotation_x(PI * 0.5));
        self.engine.draw(s.depart.unwrap_or(0.), time, put);
    }
}
