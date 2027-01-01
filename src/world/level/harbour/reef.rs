//! A three-part sail above the gondola. Each purchase pays out into
//! the next one and the last feeds back to the first. Total cloth
//! stays constant. The carp reads as a single fish only at level trim.
use super::super::{
    craft::{bits, fixtures::*, save},
    shapes::Buf,
};
use super::*;
use Flag::*;
use bells::{BRASS, IVORY, Motion, TEAL, moving};
use std::collections::BTreeSet;
type Flags = BTreeSet<Flag>;
const Y: Vec3 = Vec3::Y;
const REST: [u8; 3] = [0, 4, 5];
const TRIM: [u8; 3] = [3; 3];
const EDGE: [f32; 3] = [-36.693, -38., -39.307];
const KEYS: [[Flag; 3]; 3] = [
    [Reef0, Reef1, Reef2],
    [Reef3, Reef4, Reef5],
    [Reef6, Reef7, Reef8],
];
const DYE: Vec3 = vec3(0.043, 0.239, 0.354);

fn read(flags: &Flags) -> [u8; 3] {
    if flags.contains(&SailRaised) {
        return TRIM;
    }
    let mut heights = [0; 3];
    for i in 0..3 {
        heights[i] = bits(flags, &KEYS[i]) ^ REST[i]
    }
    if heights.iter().sum::<u8>() != 9 || heights.iter().any(|v| *v > 6) || heights == TRIM {
        REST
    } else {
        heights
    }
}
fn shift(mut values: [u8; 3], i: usize) -> Option<[u8; 3]> {
    let j = (i + 1) % 3;
    if values[i] == 6 || values[j] == 0 {
        return None;
    }
    values[i] += 1;
    values[j] -= 1;
    Some(values)
}
#[derive(Clone, Debug, Default)]
pub(super) struct Canvas {
    heights: [f32; 3],
    pull: [f32; 3],
    hoist: f32,
}
impl Canvas {
    pub fn reset(&mut self, flags: &Flags) {
        *self = Self {
            heights: read(flags).map(f32::from),
            hoist: flags.contains(&SailRaised) as u8 as f32,
            ..Default::default()
        }
    }
    pub fn pull(&mut self, f: &mut Flags, i: usize, p: Vec3, ev: &mut Vec<Event>) {
        self.pull[i] = 1.;
        if let Some(next) = shift(read(f), i) {
            for j in 0..3 {
                save(f, &KEYS[j], next[j] ^ REST[j])
            }
            if next == TRIM {
                f.insert(SailRaised);
                ev.push(Event::Sfx(Sfx::Bell, p));
            } else {
                ev.push(Event::Sfx(Sfx::Lever, p))
            }
        } else {
            ev.push(Event::Sfx(Sfx::BlockPush, p))
        }
    }
    pub fn tick(&mut self, flags: &Flags, dt: f32) {
        for (j, v) in read(flags).into_iter().enumerate() {
            self.heights[j] += (v as f32 - self.heights[j]).clamp(-dt * 3.476, dt * 3.476);
            self.pull[j] = (self.pull[j] - dt * 1.977).max(0.);
        }
        if flags.contains(&SailRaised) {
            self.hoist = (self.hoist + dt / 2.31).min(1.)
        }
    }
    pub fn altitude(&self, j: usize, handle: bool) -> f32 {
        let t = ((self.hoist - 0.526) / 0.474).clamp(0., 1.);
        let lift = t * t * (3. - 2. * t);
        if handle {
            -(self.pull[j] * PI).sin() * 0.416 + lift * 4.27
        } else {
            (self.heights[j] - 3.) * 0.409 + lift * 3.754
        }
    }
}

// Each half of a stroke is cut to the edge of its own moving cloth.
fn carp(m: &mut Model, k: usize) {
    let gold = part(m, Mat::Cloth, BRASS);
    let left = k as f32 * 1.307 - 1.949;
    let right = left + 1.284;
    let p = |u: f32, v: f32| vec3(left + 0.642 - u, v, -0.071);
    let mut stroke = |a: (f32, f32), c: (f32, f32), r: f32| {
        let (a, c) = if a.0 > c.0 { (c, a) } else { (a, c) };
        if c.0 < left || a.0 > right {
            return;
        }
        let y = |x| a.1 + (c.1 - a.1) * (x - a.0) / (c.0 - a.0).max(0.001);
        let l = a.0.max(left);
        let h = c.0.min(right);
        let q = p(l, if c.0 == a.0 { a.1 } else { y(l) });
        let v = p(h, if c.0 == a.0 { c.1 } else { y(h) });
        if q.distance(v) > 0.013 {
            gold.tube(&[q, v], r, r, 8)
        }
    };
    for s in [-1., 1.] {
        stroke((-1.691, s * 0.654), (-0.893, 0.), 0.117);
        let path = [
            (-0.893, 0.),
            (-0.451, s * 0.442),
            (0.204, s * 0.667),
            (0.922, s * 0.603),
            (1.676, 0.),
        ];
        for w in path.windows(2) {
            stroke(w[0], w[1], 0.111)
        }
        stroke((-0.211, s * 0.628), (0.501, s * 0.952), 0.071);
        stroke((0.501, s * 0.952), (0.873, s * 0.608), 0.067);
        for x in [-0.308, 0.087, 0.482] {
            stroke((x - 0.193, s * 0.255), (x + 0.021, 0.), 0.051)
        }
        stroke((0.919, s * 0.562), (0.736, 0.), 0.069);
    }
    stroke((-1.691, -0.654), (-1.691, 0.654), 0.114);
    if k == 2 {
        ball(gold, p(1.151, 0.173), 0.167);
        ball(
            part(m, Mat::Trim, carver::INK),
            p(1.151, 0.173) + S * 0.13,
            0.089,
        )
    }
}
fn yardarm(b: &mut Builder, k: usize) {
    let x = EDGE[k];
    let mid = vec3(x, 6.922, 63.037);
    let mut m = Model::new();
    let panel = part(&mut m, Mat::Cloth, if k == 1 { DYE } else { TEAL * 0.654 });
    panel.surface(8, 8, |u, v| {
        vec3(
            (0.5 - u) * 1.29,
            (v - 0.5) * 2.72,
            0.056 * (u * PI).sin() * (v * PI).sin(),
        )
    });
    for s in [-1., 1.] {
        let at = Y * s * 1.327;
        part(&mut m, Mat::Wood, carver::INK).tube(
            &[at - E * 0.641, at + E * 0.641],
            0.064,
            0.064,
            8,
        );
        let v = at - Y * s * 0.127 + S * 0.038;
        part(&mut m, Mat::Cloth, IVORY).tube(&[v - E * 0.625, v + E * 0.625], 0.037, 0.037, 7);
    }
    let top = Y * 1.336;
    for s in [-1., 1.] {
        let p = top + E * s * 0.542;
        part(&mut m, Mat::Wood, IVORY).tube(&[p, p + Y * 3.214], 0.049, 0.048, 7);
    }
    carp(&mut m, k);
    moving(b, mid, Motion::Canvas(k), m);
    let anchor = vec3(x, 4.2, 62.339);
    let mut handle = Model::new();
    let dye = if k == 0 {
        BRASS
    } else if k == 1 {
        IVORY
    } else {
        TEAL
    };
    let r = part(&mut handle, Mat::Gold, dye);
    ring(r, Vec3::ZERO, N, 0.25, 0.056, 14);
    for j in 0..=k {
        let y = 0.377 + j as f32 * 0.129;
        r.cylinder(Frame3::at(Y * y), 0.116, 0.123, 0.078, 9)
    }
    let stop = vec3(0., 0.325, 0.);
    part(&mut handle, Mat::Wood, IVORY).tube(&[stop - Y * 0.103, stop + Y * 5.637], 0.05, 0.048, 7);
    moving(b, anchor + Y * 1.141, Motion::Halyard(k), handle);
    b.usable(UseKind::Port(Control::Reef(k)), anchor, S, true);
    let mut guide = Buf {
        tint: carver::INK,
        ..Default::default()
    };
    let sheave = mid + Y * 3.799 + S * 0.743;
    guide.cylinder(
        Frame3 {
            at: sheave + S * 0.148,
            rot: Quat::from_rotation_arc(Y, N),
        },
        0.338,
        0.349,
        0.302,
        12,
    );
    ring(&mut guide, sheave + S * 0.103, N, 0.402, 0.069, 16);
    cast(b, Mat::Trim, sheave, &guide);
    let end = vec3(EDGE[(k + 1) % 3], sheave.y, 62.325);
    let via = Y * (0.41 + 0.112 * k as f32) + S * 0.146;
    rod(b, Mat::Gold, sheave + Y * 0.311, sheave + via, 0.041, dye);
    rod(b, Mat::Gold, sheave + via, end + via, 0.043, dye);
    rod(b, Mat::Gold, end + via, end + Y * 0.281, 0.043, dye)
}
pub(super) fn build(b: &mut Builder) {
    b.area = Area::Store;
    let origin = vec3(-38., 4.2, 62.889);
    for s in [-1., 1.] {
        let p = origin + E * s * 2.183;
        carver::block(
            b,
            Mat::Wood,
            p + Y * 3.149,
            vec3(0.159, 3.269, 0.284),
            carver::INK,
        );
        carver::sconce(b, p + Y * 3.142 + S * 0.263, S, 0.714);
        for j in -3..=3 {
            let a = p + Y * (2.722 + j as f32 * 0.409) + S * 0.368;
            let r = if j == 0 { 0.156 } else { 0.059 };
            let m = if j == 0 { Mat::Glow } else { Mat::Trim };
            tube(b, a + E * 0.211, a - E * 0.207, r, m, IVORY)
        }
    }
    carver::block(
        b,
        Mat::Wood,
        origin + Y * 6.727,
        vec3(2.637, 0.232, 0.407),
        carver::INK,
    );
    for i in 0..3 {
        yardarm(b, i)
    }
    b.area = Area::Town
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;
    #[test]
    fn trim_stays_solvable_after_every_tug_and_reload() {
        let mut todo = VecDeque::from([(REST, 0)]);
        let mut seen = BTreeSet::new();
        let mut first = None;
        while let Some((v, d)) = todo.pop_front() {
            if !seen.insert(v) {
                continue;
            }
            if v == TRIM {
                first.get_or_insert(d);
                continue;
            }
            let mut f = Flags::new();
            for j in 0..3 {
                save(&mut f, &KEYS[j], v[j] ^ REST[j])
            }
            assert_eq!(read(&f), v);
            let mut cut = BTreeSet::new();
            let mut seek = vec![v];
            while let Some(w) = seek.pop() {
                if !cut.insert(w) {
                    continue;
                }
                for k in 0..3 {
                    if let Some(q) = shift(w, k) {
                        seek.push(q)
                    }
                }
            }
            assert!(cut.contains(&TRIM));
            for k in 0..3 {
                if let Some(q) = shift(v, k) {
                    todo.push_back((q, d + 1))
                }
            }
        }
        assert_eq!(first, Some(5));
        assert_eq!(seen.len(), 37);
    }
}
