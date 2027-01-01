//! A siphon takes all that will fit. The bigger vessel must hold
//! exactly four measures for its float to enter the brass collar.
use super::*;

pub(super) const PROMPTS: [&str; 3] = ["prompt.rain_fill", "prompt.rain_pour", "prompt.rain_empty"];
const STEP: f32 = 0.93;
pub(super) fn valve(volumes: &mut [u8; 2], hand: usize) {
    match hand {
        0 => volumes[0] = 5,
        1 => {
            let flow = volumes[0].min(3 - volumes[1]);
            volumes[0] -= flow;
            volumes[1] += flow;
        }
        2 => volumes[1] = 0,
        _ => unreachable!(),
    }
}

fn well(i: usize) -> Vec3 {
    M + X * 8.44 + Y * 0.89 + Z * if i == 0 { -2.14 } else { 2.14 }
}
pub(super) struct Siphon {
    surface: usize,
    water: usize,
}
impl Siphon {
    pub(super) fn build(b: &mut Builder) -> Self {
        let mut cap = Model::new();
        let mut layer = Model::new();
        let f = Frame3::at(Vec3::ZERO);
        buf(&mut cap, Mat::Glow).lathe(
            f,
            &[(0., -0.052), (1.31, -0.032), (1.34, 0.027), (0., 0.04)],
            18,
            false,
        );
        let water = buf(&mut layer, Mat::Cloth);
        water.tint = vec3(0.1, 0.91, 0.97);
        water.lathe(
            f,
            &[(1.27, -STEP), (1.31, -0.64), (1.31, -0.11), (1.29, 0.)],
            18,
            true,
        );
        for (i, n) in [5, 3].into_iter().enumerate() {
            let p = well(i);
            let shade = if i == 0 { Mat::Tiles } else { Mat::PavingDeep };
            let top = p + Y * (n as f32 * STEP + 0.47);
            // The convex back and four staves close the volume.
            let mut jar = Buf::default();
            jar.lathe(
                Frame3::at(p),
                &[
                    (1.7, -1.),
                    (1.78, -0.56),
                    (1.61, -0.28),
                    (1.57, 0.),
                    (0., 0.),
                ],
                18,
                false,
            );
            jar.lathe(
                Frame3::at(top),
                &[
                    (0., -0.09),
                    (1.63, -0.06),
                    (1.84, 0.23),
                    (1.72, 0.64),
                    (1.16, 0.74),
                    (0., 0.71),
                ],
                18,
                false,
            );
            jar.lathe_arc(
                Frame3::at(p),
                &[(1.51, -0.21), (1.5, top.y - p.y + 0.33)],
                10,
                false,
                0.,
                PI,
            );
            for j in 0..8 {
                let a = (j as f32 + 0.5) * TAU / 8.;
                let d = vec3(a.sin(), 0., a.cos()) * 1.46;
                jar.tube(&[p + d - Y * 0.37, top + d + Y * 0.14], 0.107, 0.088, 7);
            }
            b.buf(shade, p).append(&jar, Mat4::IDENTITY);
            b.mesh_hull(&jar, Surface::Stone);
            for k in 0..=n {
                let pos = p + Y * (STEP * k as f32);
                let latch = i == 0 && k == 4;
                let mat = if latch { Mat::Trim } else { Mat::Gold };
                let mut ring = Buf::default();
                ring.lathe(
                    Frame3::at(pos),
                    &[(1.4, -0.035), (1.56, -0.027), (1.56, 0.023), (1.43, 0.032)],
                    18,
                    false,
                );
                let peg = pos - X * 1.52;
                if latch {
                    for side in [-1., 1.] {
                        let a = peg + Z * side * 0.74 + X * 0.05;
                        ring.tube(&[a, a + Z * side * 0.77], 0.054, 0.19, 7);
                    }
                }
                b.mesh_hull(&ring, Surface::Stone);
                b.buf(mat, pos).append(&ring, Mat4::IDENTITY);
            }
            for j in 0..3 {
                let a = TAU / 3. * j as f32;
                tuft(
                    b,
                    top + Y * 0.57 + vec3(a.sin(), 0., a.cos()) * 1.1,
                    1.21,
                    12 * i as i32 + j,
                );
            }
            let foot = top + Y * 0.43;
            let head = foot + X * 2.24 + Y * 3.28;
            let mut neck = Buf::default();
            neck.tube(&[foot, foot + Y * 1.58, head], 0.43, 0.4, 10);
            b.mesh_hull(&neck, Surface::Stone);
            b.buf(Mat::Gold, top).append(&neck, Mat4::IDENTITY);
            let anchor = head + Y * 3.6;
            trunk(
                b,
                &[
                    head.with_y(-15.),
                    head - Y * 5.,
                    anchor,
                    anchor + X * 3.6 + Z * 3.1,
                ],
                1.,
                0.51,
                BARK,
            );
            terrain::tree(b, anchor - Y * 0.3, 6.14, 5.19, 0.12, 351 + i as u32);
        }
        // A siphon follows the outside of the rims, above the crosspiece.
        let p = well(0) + Y * 5.63;
        let q = well(1) + Y * 3.82;
        let mut pipe = Buf::default();
        pipe.tube(
            &[p, p + Y * 1.41, p + Y * 1.76 + Z * 2.3, q + Y * 3.16, q],
            0.17,
            0.18,
            11,
        );
        b.mesh_hull(&pipe, Surface::Stone);
        b.buf(Mat::Trim, p).append(&pipe, Mat4::IDENTITY);
        b.level.lamps.push(PointLight {
            pos: M + X * 5.28 + Y * 3.23,
            color: vec3(0.26, 0.79, 0.89),
            radius: 7.4,
        });
        Self {
            surface: b.model(cap),
            water: b.model(layer),
        }
    }
    pub(super) fn draw(&self, r: &Rain, put: &mut impl FnMut(usize, Vec3, Quat)) {
        for (i, depth) in r.depth.into_iter().enumerate() {
            let surface = well(i) + Y * (0.062 + depth * STEP);
            put(self.surface, surface, Quat::IDENTITY);
            for j in 0..(depth.ceil() as usize) {
                put(self.water, surface - Y * j as f32 * STEP, Quat::IDENTITY);
            }
        }
    }
}
