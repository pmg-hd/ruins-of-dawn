//! The ropewalk's tide clock is bolted into the gatehouse. The sun
//! wheel drives the moon backwards through a pinion. The little lunar
//! ratchet runs alone. Two sockets show where the high tide lies.
use super::super::{
    craft::{bits, fixtures::*, save},
    shapes::Buf,
};
use super::*;
use Flag::*;
use bells::{BRASS, IVORY, Motion, TEAL, WINE, moving};
use carver::{HONEY, INK, MINT, block};
use std::collections::BTreeSet;
use std::f32::consts::TAU;
type Flags = BTreeSet<Flag>;
const Y: Vec3 = Vec3::Y;
const KEYS: [[Flag; 3]; 2] = [
    [TideSun0, TideSun1, TideSun2],
    [TideMoon0, TideMoon1, TideMoon2],
];
const CENTRE: Vec3 = vec3(11.779, 5.348, 122.473);
const SUN: Vec3 = vec3(1., 0.607, 0.148);
const PEARL: Vec3 = vec3(0.648, 0.928, 1.);
const REST: [u8; 2] = [5, 3];
const MATCH: [u8; 2] = [0, 4];
const Z: [f32; 2] = [120.574, 124.372];
const TURN: f32 = TAU / 8.;
fn read(f: &Flags) -> [u8; 2] {
    if f.contains(&ChainLowered) {
        return MATCH;
    }
    let d = [bits(f, &KEYS[0]) ^ REST[0], bits(f, &KEYS[1]) ^ REST[1]];
    if d == MATCH { REST } else { d }
}
fn step([sun, moon]: [u8; 2], k: usize) -> [u8; 2] {
    if k == 0 {
        [(sun + 1) % 8, (moon + 7) % 8]
    } else {
        [sun, (moon + 1) % 8]
    }
}

#[derive(Default, Clone, Debug)]
pub(super) struct Clock {
    start: [f32; 2],
    dest: [f32; 2],
    roll: f32,
    stroke: [f32; 2],
}
impl Clock {
    pub fn reset(&mut self, f: &Flags) {
        let hands = read(f).map(f32::from);
        *self = Self {
            start: hands,
            dest: hands,
            roll: 1.,
            stroke: [0.; 2],
        };
    }
    fn value(&self, k: usize) -> f32 {
        let t = self.roll * self.roll * (3. - 2. * self.roll);
        self.start[k] + t * (self.dest[k] - self.start[k])
    }
    pub fn pull(&mut self, f: &mut Flags, k: usize, p: Vec3, ev: &mut Vec<Event>) {
        if !f.contains(&ArsenalOpen) || f.contains(&ChainLowered) {
            return;
        }
        let old = read(f);
        let result = step(old, k);
        for j in 0..2 {
            save(f, &KEYS[j], result[j] ^ REST[j]);
            // A quick second click must continue round the dial, including 7→0.
            let now = self.value(j);
            self.start[j] = now;
            let back = (old[j] + 7) % 8 == result[j];
            self.dest[j] += if back {
                -1.
            } else if result[j] != old[j] {
                1.
            } else {
                0.
            };
        }
        self.roll = 0.;
        self.stroke[k] = 1.;
        ev.push(Event::Sfx(Sfx::Lever, p));
        if result == MATCH {
            f.insert(ChainLowered);
            ev.push(Event::Sfx(Sfx::Bell, p));
        } else if (0..2).any(|i| old[i] != MATCH[i] && result[i] == MATCH[i]) {
            ev.push(Event::Sfx(Sfx::BlockPush, p));
        }
    }
    pub fn tick(&mut self, dt: f32) {
        self.roll = (self.roll + dt * 1.948).min(1.);
        for v in &mut self.stroke {
            *v = (*v - dt * 1.645).max(0.)
        }
    }
    pub fn pose(&self, part: Part, mut p: Vec3) -> (Vec3, Quat) {
        let angle = match part {
            Part::Hand(k) => TURN * self.value(k),
            Part::Key(k) => (self.stroke[k] * PI).sin() * if k == 0 { 0.83 } else { -0.83 },
            Part::Socket(k) => {
                let a = (self.value(k) - MATCH[k] as f32) * TURN;
                p += W * (0.089 * ((a.cos() - 0.927) * 14.7).clamp(0., 1.));
                0.
            }
        };
        (p, Quat::from_rotation_x(angle))
    }
}
#[derive(Clone, Copy, Debug)]
pub(super) enum Part {
    Hand(usize),
    Key(usize),
    Socket(usize),
}
pub(super) fn view(open: bool, t: f32) -> (Vec3, Vec3, f32) {
    if open && t > 1.171 {
        (vec3(2.481, 2.494, 118.971), vec3(0., 3.762, 127.6), 0.893)
    } else {
        (
            vec3(2.175, 5.539, 122.473),
            vec3(11.45, 4.916, 122.473),
            1.071,
        )
    }
}

fn disc(g: &mut Buf, base: Vec3, r: f32, height: f32, n: usize) {
    g.cylinder(
        Frame3 {
            at: base,
            rot: Quat::from_rotation_arc(Y, W),
        },
        r,
        r * 0.996,
        height,
        n,
    );
}

fn body(g: &mut Buf, p: Vec3, k: usize, r: f32) {
    if k == 0 {
        disc(g, p + E * r * 0.152, r * 0.584, 0.277 * r, 22);
        ring(g, p, W, 0.625 * r, 0.063 * r, 19);
        for j in 0..10 {
            let up = Quat::from_rotation_x(TAU * j as f32 / 10.) * Y;
            g.tube(
                &[p + up * 0.748 * r, p + up * r * 1.068],
                0.094 * r,
                0.035 * r,
                7,
            )
        }
    } else {
        let d = if p.y > 1. { S } else { N };
        let arc =
            |t: f32| p + r * (Y * (t * 2.19).sin() - d * (t * 2.19).cos() * 0.697 + d * 0.115);
        let a = (0..=22)
            .map(|j| arc((j as f32 - 11.) / 11.))
            .collect::<Vec<_>>();
        g.tube(&a[..12], 0.019 * r, 0.349 * r, 9);
        g.tube(&a[11..], 0.349 * r, 0.019 * r, 9);
        ball(g, p + d * (r * 0.427) + Y * (r * 0.097), 0.121 * r)
    }
}
fn hand(b: &mut Builder, k: usize) {
    let mut m = Model::new();
    let dye = if k == 0 { SUN } else { PEARL };
    let reach = if k == 0 { 2.688 } else { 1.819 };
    let axis = CENTRE + W * (0.343 + 0.241 * k as f32);
    let arm = part(&mut m, Mat::Trim, dye);
    arm.tube(&[-Y * 0.56, Y * (reach - 0.394)], 0.113, 0.067, 10);
    let medallion = Y * reach;
    let rim = part(&mut m, Mat::Cloth, if k == 0 { WINE * 0.685 } else { INK });
    disc(rim, medallion + E * 0.033, 0.496, 0.089, 22);
    let bevel = part(&mut m, Mat::Gold, dye);
    ring(bevel, medallion + W * 0.061, W, 0.519, 0.047, 24);
    ring(bevel, -Y * 0.604, W, 0.159, 0.057, 12);
    body(
        part(
            &mut m,
            if k == 0 { Mat::Gold } else { Mat::Cloth },
            if k == 0 { dye } else { PEARL * 1.171 },
        ),
        medallion + W * 0.127,
        k,
        0.394,
    );
    moving(b, axis, Motion::Astrolabe(Part::Hand(k)), m);

    let stop = CENTRE + Y * if k == 0 { 3.535 } else { -3.535 };
    let mut m = Model::new();
    let g = part(&mut m, Mat::Cloth, INK);
    disc(g, E * 0.066, 0.522, 0.171, 20);
    ring(part(&mut m, Mat::Trim, dye), W * 0.114, W, 0.541, 0.062, 20);
    body(part(&mut m, Mat::Cloth, dye * 1.176), W * 0.184, k, 0.406);
    moving(b, stop, Motion::Astrolabe(Part::Socket(k)), m);
    let mut g = Buf {
        tint: MINT,
        ..Default::default()
    };
    ring(&mut g, stop + W * 0.03, W, 0.593, 0.109, 20);
    cast(b, Mat::Trim, stop, &g);
    for s in [-1., 1.] {
        let tip = stop + N * s * 0.689;
        rod(b, Mat::Gold, tip + N * s * 0.609, tip, 0.071, dye);
    }
}

fn crank(b: &mut Builder, k: usize) {
    let foot = vec3(10.378, 0., Z[k]);
    let n = foot + Y * 1.269;
    block(
        b,
        Mat::Stone,
        foot + E * 0.391 + Y * 0.739,
        vec3(0.387, 0.865, 0.613),
        IVORY,
    );
    block(
        b,
        Mat::Trim,
        foot + E * 0.531 + Y * 1.983,
        vec3(0.216, 0.836, 0.368),
        INK,
    );
    let axle = n + E * 0.106;
    let mut mechanism = Buf {
        tint: MINT,
        ..Default::default()
    };
    disc(&mut mechanism, axle + E * 1.769, 0.742, 1.954, 22);
    cast(b, Mat::Trim, axle, &mechanism);
    let mut m = Model::new();
    let rim = part(&mut m, Mat::Wood, TEAL);
    ring(rim, Vec3::ZERO, W, 0.796, 0.097, 20);
    for j in 0..6 {
        let up = Quat::from_rotation_x(TAU * j as f32 / 6.) * Y;
        rim.tube(&[up * 0.33, up * 0.993], 0.052, 0.072, 8)
    }
    let dye = if k == 0 { SUN } else { PEARL };
    let g = part(&mut m, Mat::Gold, dye);
    ring(g, W * 0.058, W, 0.474, 0.072, 19);
    body(
        part(
            &mut m,
            if k == 0 { Mat::Gold } else { Mat::Cloth },
            if k == 0 { dye } else { PEARL * 1.171 },
        ),
        W * 0.093,
        k,
        0.381,
    );
    moving(b, n + W * 0.133, Motion::Astrolabe(Part::Key(k)), m);
    b.usable(
        UseKind::Port(Control::TideWheel(k)),
        foot + W * 0.341,
        W,
        true,
    );
}

fn dial(b: &mut Builder) {
    let c = CENTRE;
    // The west wall terminates the lane. A glazed double arch carries the
    // astronomical face, brass courses, minute teeth and stone capitals.
    block(
        b,
        Mat::Plaster,
        vec3(20.978, 6.241, 124.991),
        vec3(8.648, 6.531, 3.076),
        PAINT[4],
    );
    block(
        b,
        Mat::Plaster,
        vec3(12.676, 6.117, 119.756),
        vec3(0.439, 6.451, 2.731),
        PAINT[4],
    );
    roof(
        b,
        vec2(12.221, 117.112),
        vec2(29.66, 127.846),
        12.717,
        0.424,
        0.433,
    );
    let mut wood = Buf {
        tint: vec3(0.077, 0.201, 0.372),
        ..Default::default()
    };
    disc(&mut wood, c + E * 0.781, 4.388, 0.756, 64);
    cast(b, Mat::Tiles, c, &wood);
    let mut ringed = Buf {
        tint: BRASS,
        ..Default::default()
    };
    for r in [1.213, 1.846, 2.708, 3.35, 4.024, 4.326] {
        ringed.tint = if r > 3.3 { HONEY } else { TEAL };
        ring(
            &mut ringed,
            c + W * 0.024,
            W,
            r,
            if r > 4. { 0.089 } else { 0.039 },
            52,
        );
    }
    for j in 0..64 {
        let rot = Quat::from_rotation_x(TAU * j as f32 / 64.);
        let u = rot * Y;
        if j % 8 == 0 {
            ring(&mut ringed, c + W * 0.048 + u * 1.829, W, 0.364, 0.036, 16);
            ring(&mut ringed, c + W * 0.041 + u * 2.674, W, 0.369, 0.036, 16);
        }
        let r = if j % 8 == 0 {
            0.338
        } else if j % 2 == 0 {
            0.177
        } else {
            0.108
        };
        let p = c + u * (3.944 - r) + W * 0.053;
        ringed.tint = if j % 8 == 0 { IVORY } else { BRASS };
        ringed.bevel_box(Frame3 { at: p, rot }, vec3(0.036, r, 0.044), 0.016);
        if j % 2 == 1 {
            rivet(&mut ringed, c + u * 4.164 + W * 0.033, W, 0.081);
        }
    }
    cast(b, Mat::Gold, c, &ringed);
    let mut globe = Buf {
        tint: MINT,
        ..Default::default()
    };
    globe.tube(&[c, c + W * 0.715], 0.267, 0.279, 12);
    let p = c + W * 0.902;
    ball(&mut globe, p, 0.437);
    globe.tint = HONEY;
    for j in 0..3 {
        let r = Quat::from_rotation_z(j as f32 * PI / 3.);
        ring(&mut globe, p, r * Y, 0.472, 0.028, 20)
    }
    cast(b, Mat::Trim, c, &globe);
    for sign in [-1., 1.] {
        let col = vec3(11.981, 0., c.z + 4.877 * sign);
        block(
            b,
            Mat::Marble,
            col + Y * 5.191,
            vec3(0.414, 5.43, 0.449),
            IVORY,
        );
        for y in [0.252, 1.08, 5.329, 8.921, 9.674] {
            block(b, Mat::Tiles, col + Y * y, vec3(0.536, 0.252, 0.549), TEAL)
        }
        carver::sconce(b, col + Y * 3.752 + W * 0.408, W, 1.243);
        carver::planter(
            b,
            col + W * 1.598 - N * sign * 0.866,
            1.202,
            if sign > 0. { 5 } else { 2 },
        )
    }
    carver::arch(b, c + Y * 0.126, W, 4.503, 1.527, 0.392, IVORY);
    block(
        b,
        Mat::Tiles,
        c.with_y(10.468),
        vec3(0.876, 0.193, 5.265),
        TEAL,
    );
    for j in -2..=2 {
        carver::light(
            b,
            c.with_y(10.761) + E * 0.412 + N * j as f32 * 1.836,
            W,
            0.686,
            0.901,
            j != 0,
        )
    }
    for k in 0..2 {
        hand(b, k);
        crank(b, k);
    }
    lamp(b, c + W * 2.89, vec3(0.581, 0.465, 0.262), 7.77)
}

fn chain(b: &mut Builder) {
    let c = vec3(0., 2.882, 127.584);
    let mut m = Model::new();
    let links = part(&mut m, Mat::Trim, INK);
    for j in -5..=5 {
        let along = E * j as f32 * 0.614;
        for i in -6..=6 {
            let off = along + Y * (i as f32 * 0.457);
            let long = Y * 0.142;
            let width = if i % 2 == 0 { E } else { S } * 0.157;
            let path = [
                off + long + width,
                off + long + width * 0.706 + Y * 0.111,
                off + long + Y * 0.157,
                off + long - width * 0.706 + Y * 0.111,
                off + long - width,
                off - long - width,
                off - long - width * 0.706 - Y * 0.111,
                off - long - Y * 0.157,
                off - long + width * 0.706 - Y * 0.111,
                off - long + width,
                off + long + width,
            ];
            links.tint = if i == 0 || i % 6 == 0 { BRASS } else { INK };
            links.tube(&path, 0.069, 0.069, 6)
        }
    }
    for y in [-2.764, 2.74] {
        box_at(&mut m, Mat::Trim, Y * y, vec3(3.367, 0.113, 0.193), MINT);
    }
    let emblem = part(&mut m, Mat::Gold, BRASS);
    let a = S * 0.277;
    ring(emblem, a, N, 1.242, 0.113, 31);
    ring(emblem, a + Y * 0.717, N, 0.172, 0.088, 14);
    emblem.tube(&[a + Y * 0.566, a - Y * 0.89], 0.104, 0.097, 8);
    emblem.tube(
        &[a + Y * 0.312 - E * 0.404, a + Y * 0.312 + E * 0.404],
        0.076,
        0.079,
        8,
    );
    for sign in [-1., 1.] {
        let d = E * sign;
        let tip = a - Y * 0.177 + d * 0.796;
        emblem.tube(
            &[a - Y * 0.806, a - Y * 0.664 + d * 0.424, tip],
            0.084,
            0.116,
            8,
        );
        emblem.tube(&[tip - Y * 0.075, tip + Y * 0.207], 0.18, 0.027, 7);
    }
    district::lift(
        b,
        m,
        c,
        vec3(3.377, 2.911, 0.232),
        -Y * 6.048,
        ChainLowered,
        2.617,
    );
    for x in [-3.321, 3.321] {
        let at = c.with_x(x);
        block(b, Mat::Trim, at, vec3(0.107, 2.879, 0.412), TEAL);
        for j in -4..=4 {
            let s = at + S * 0.431 + Y * j as f32 * 0.653;
            let mut g = Buf {
                tint: BRASS,
                ..Default::default()
            };
            rivet(&mut g, s, S, 0.069);
            cast(b, Mat::Gold, s, &g)
        }
    }
    // The last section of cable crosses the tower coping in full view.
    let apex = c + Y * 3.956 + S * 1.443 + E * 3.624;
    let corner = vec3(10.788, 6.838, 126.141);
    for v in [apex, corner] {
        let mut g = Buf {
            tint: MINT,
            ..Default::default()
        };
        g.tube(&[v - S * 0.201, v + S * 0.199], 0.482, 0.489, 16);
        g.tint = BRASS;
        ring(&mut g, v + S * 0.165, N, 0.399, 0.091, 20);
        cast(b, Mat::Trim, v, &g)
    }
    bells::stripe(b, apex + Y * 0.423, corner + Y * 0.423, 0.077);
    bells::stripe(b, apex + W * 0.418, apex + W * 0.418 - Y * 1.169, 0.061);
    bells::stripe(
        b,
        corner + E * 0.393 + Y * 0.161,
        corner + E * 0.393 - Y * 2.383,
        0.061,
    );
}

pub(super) fn build(b: &mut Builder) {
    b.area = Area::Town;
    dial(b);
    chain(b);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_tide_can_be_corrected_without_resetting_the_gear() {
        let mut states = BTreeSet::new();
        let mut todo = std::collections::VecDeque::from([(REST, 0)]);
        let mut shortest = None;
        while let Some((w, n)) = todo.pop_front() {
            if !states.insert(w) {
                continue;
            }
            if w == MATCH {
                shortest.get_or_insert(n);
                continue;
            }
            todo.push_back((step(w, 0), n + 1));
            todo.push_back((step(w, 1), n + 1));
            let mut f = Flags::from([ArsenalOpen]);
            for i in 0..2 {
                save(&mut f, &KEYS[i], w[i] ^ REST[i])
            }
            assert_eq!(read(&f), w);
            let mut clock = Clock::default();
            clock.reset(&f);
            let mut ev = vec![];
            for k in 0..2 {
                for _ in 0..8 {
                    if read(&f)[k] == MATCH[k] {
                        break;
                    }
                    clock.pull(&mut f, k, CENTRE, &mut ev);
                    clock.tick(0.278)
                }
            }
            assert!(f.contains(&ChainLowered));
            clock.reset(&f);
            assert_eq!([clock.value(0), clock.value(1)], [0., 4.]);
        }
        assert_eq!(states.len(), 64);
        assert_eq!(shortest, Some(7));
    }
}
