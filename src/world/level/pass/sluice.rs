//! Paired cascade mouths pour into the hot spring. The sunken bronze
//! flukes bend below the waterline where the ice is thin enough to dive.
use super::*;
use craftwork::{beam, circle, gold, icicle, lamp, lantern, rod};
use terrain::hash;

const BED: f32 = 12.94;
const TIDE: f32 = 20.55;

fn shell(b: &mut Builder, mouth: Vec3, out: Vec3, k: f32) {
    let foot = mouth + Z * k * 4.69 + out * 0.17;
    let peak = foot + Y * 11.43;
    let mut col = Buf {
        tint: TEAL,
        ..Default::default()
    };
    col.lathe(
        Frame3::at(foot),
        &[
            (0.74, -0.61),
            (0.98, 0.11),
            (0.79, 0.72),
            (0.67, 1.1),
            (0.51, 1.4),
            (0.53, 9.52),
            (0.76, 9.87),
            (0.88, 10.62),
            (0.48, 12.08),
            (0.69, 13.79),
        ],
        10,
        true,
    );
    b.mesh_hull(&col, Surface::Stone);
    b.buf(Mat::StoneDeep, foot).append(&col, Mat4::IDENTITY);
    for h in [1.18, 4.66, 6.91, 9.42, 11.37, 12.96] {
        let at = foot + Y * h;
        gold(b, at, at + Y * 0.21, 0.716);
    }
    let jaw = peak + out * 1.18 - Y * 0.73 + Z * k * 0.58;
    let top = jaw + out * 1.17;
    let g = b.buf(Mat::Tiles, foot);
    g.tint = BLUE;
    g.tube(
        &[
            peak - Y * 1.99,
            peak - Y * 0.61,
            jaw + Y * 0.37,
            top + Y * 0.16,
        ],
        1.08,
        0.737,
        12,
    );
    g.tint = Vec3::ONE;
    for s in [-1., 1.] {
        let brow = jaw + Z * 0.67 * s + Y * 0.91;
        let horn = [
            brow,
            brow - out * 0.43 + Y * 0.88,
            brow - out * 1.39 + Y * 1.57 + Z * s * 0.68,
        ];
        b.buf(Mat::Gold, jaw).tube(&horn, 0.32, 0.059, 9);
        let eye = brow + out * 0.75 - Y * 0.16;
        let g = b.buf(Mat::Ember, jaw);
        g.tint = vec3(0.64, 1., 0.94);
        g.tube(&[eye - out * 0.31, eye + out * 0.28], 0.226, 0.12, 9);
        g.tint = Vec3::ONE;
        let tooth = top + Z * 0.64 * s + Y * 0.044;
        icicle(b, tooth, 0.84, 0.123);
        let p = jaw + Z * 0.89 * s;
        b.buf(Mat::Gold, p).tube(
            &[peak + Z * s, p, p + out * 1.07 - Y * 0.21],
            0.12,
            0.053,
            7,
        );
    }
    circle(
        b.buf(Mat::Trim, top),
        top + out * 0.12,
        out,
        0.69,
        0.123,
        25,
    );
    let spill = top + out * 0.12 - Y * 0.094;
    terrain::waterfall(b, spill, out, 0.88, spill.y - TIDE, 1.33);
    lamp(b, top + out * 1.08 - Y * 1.76, vec3(0.11, 1.47, 1.32), 6.61);
    let corner = foot + Y * 11.68 + Z * k * 3.47;
    beam(b, foot + Y * 12.6, corner + Y * 0.98, 0.32, RED);
    rod(
        b,
        corner + Y * 0.83,
        corner - Y * 1.63,
        0.05,
        Mat::Wood,
        CEDAR,
    );
    lantern(b, corner - Y * 1.69, 0.83, true);
    for j in 0..6 {
        let pin = mouth + Z * k * (6.61 + j as f32 * 1.86) + out * 0.13;
        let a = pin + Y * 13.31;
        let bottom = a - Y * (4.13 + hash(j, 201, k as i32) * 2.43);
        let g = b.buf(Mat::Marble, a);
        g.tint = vec3(0.82, 1., 1.04);
        g.tube(&[a + Y * 0.52, a - Y * 1.76, bottom], 0.79, 0.19, 7);
        g.tint = Vec3::ONE;
        icicle(b, bottom + Y * 0.6, 2.22, 0.28);
    }
}
pub(super) fn curtain(b: &mut Builder, floor: Vec3) {
    for out in [-X, X] {
        let mouth = floor + out * 1.91;
        for k in [-1., 1.] {
            shell(b, mouth, out, k);
        }
        let halo = mouth + Y * 10.29 + out * 0.39;
        let v = Z;
        // A bronze sun and two snow lines converge at the one opening.
        circle(b.buf(Mat::Gold, halo), halo, out, 1.83, 0.189, 41);
        circle(b.buf(Mat::Trim, halo), halo, out, 2.265, 0.093, 39);
        for i in 0..12 {
            let a = TAU * i as f32 / 12.;
            let d = Y * a.cos() + v * a.sin();
            let g = b.buf(Mat::Gold, halo);
            g.tube(
                &[
                    halo + d * 2.21,
                    halo + d * (2.51 + if i % 3 == 0 { 0.29 } else { 0. }),
                ],
                0.193,
                0.021,
                6,
            );
        }
        for j in 0..3 {
            let q = halo + Y * (0.34 - j as f32 * 0.71) + out * 0.17;
            let g = b.buf(Mat::Glow, q);
            g.tube(
                &[q - v * 0.81 + Y * 0.44, q, q + v * 0.81 + Y * 0.44],
                0.104,
                0.089,
                7,
            );
        }
        for offset in [0., 0.39] {
            let support: Vec<_> = (0..=26)
                .map(|i| {
                    let a = i as f32 / 26. * PI;
                    mouth
                        + out * (0.19 + 0.35 * offset)
                        + v * (a.cos() * (4.63 + offset))
                        + Y * (4.11 + (2.74 + offset) * a.sin())
                })
                .collect();
            b.buf(if offset == 0. { Mat::Gold } else { Mat::Wood }, mouth)
                .tube(&support, 0.194, 0.194, 8);
        }
        for k in [-1., 1.] {
            let rim = mouth + v * k * 4.39 + out * 0.34 + Y * 4.46;
            let end = halo + out * 0.014 + v * 3.91 * k - Y * 0.87;
            rod(b, rim, end, 0.16, Mat::Wood, RED);
            for j in 1..10 {
                let q = rim.lerp(end, j as f32 / 10.) + out * 0.13;
                gold(b, q - Y * 0.046, q + Y * 0.097, 0.245);
            }
        }
        // A chain of bubbles can be read from the surface and from below.
        let p = mouth + out * 0.31 + Y * 5.76;
        lamp(b, p + out * 0.62, vec3(0.027, 1.06, 1.51), 4.63);
    }
}
pub(super) fn build(b: &mut Builder) {
    // Meltwater has picked out the sides of both landings in the rock.
    for (bank, out) in [(C - X * 12., -X), (baths::WEST + X * 5., X)] {
        for k in [-1., 1.] {
            let lip = bank + Z * k * 4.94 - out * 1.41;
            lantern(b, lip + Y * 4.01, 0.73, true);
            let loom = lip + Y * 3.35;
            gold(b, loom - out * 1.47, loom + out * 1.73, 0.143);
            let foot = lip + Z * k * 2.03 + out * 1.44;
            beam(b, foot - Y * 8.61, foot + Y * 5.82, 0.41, RED);
            gold(b, foot + Y * 5.31, foot + Y * 5.59, 0.53);
            let tail = foot + out * 2.1 + Y * 5.61;
            beam(b, tail, foot + Y * 5.23, 0.24, CEDAR);
            icicle(b, tail, 2.86, 0.22);
            let q = foot + out * 0.84;
            for j in 0..6 {
                let g = q + out * (j as f32 * 1.33) - Y * (1.64 + j as f32 * 0.86);
                let g2 = g + Z * k * 0.76;
                let mut ice = Buf::default();
                ice.tube(
                    &[g2 - Y * 4.42, g, g + Y * (2.43 + hash(j, 91, 44))],
                    0.71,
                    0.034,
                    6,
                );
                b.mesh_hull(&ice, Surface::Stone);
                b.buf(Mat::Marble, q).append(&ice, Mat4::IDENTITY);
            }
        }
    }
    for i in 0..96 {
        let k = if i % 2 == 0 { -1. } else { 1. };
        let t = hash(435, i, 318);
        let p = vec3(
            -78.5 - hash(i, 121, 71) * 36.,
            BED,
            58. + k * (9.66 + t * 6.14),
        );
        let r = 0.58 + 1.76 * hash(18, i, 221);
        let mut rock = Buf {
            tint: vec3(0.49, 0.71, 0.81) * (1. - 0.43 * t),
            ..Default::default()
        };
        rock.lathe(
            Frame3::at(p),
            &[
                (r * 0.85, -1.7),
                (r, 0.22),
                (r * 0.74, 0.39 + 1.86 * t),
                (r * 0.39, 0.56 + 2.62 * t),
                (0., 0.71 + 3.3 * t),
            ],
            7,
            false,
        );
        b.mesh_hull(&rock, Surface::Stone);
        b.buf(Mat::Rock, p).append(&rock, Mat4::IDENTITY);
    }
}
pub(super) fn vapour(f: &mut Frame) {
    let eye = f.camera.eye;
    let time = f.time;
    if eye.distance_squared(vec3(-98., 23., 58.)) > 66. * 66. {
        return;
    }
    for j in 0..135 {
        let wave = |k| hash(j, k, 187);
        let t = (time * (0.14 + wave(4) * 0.072) + wave(45)).fract();
        let alpha = (t * PI).sin();
        let a = vec3(-80. - wave(2) * 34., TIDE + 0.063, 44. + wave(7) * 28.);
        let p = a + vec3(
            0.42 + 1.83 * wave(84),
            1.42 + t * 0.76,
            0.57 * (t + wave(89) * 9.).cos(),
        ) * t;
        if eye.distance_squared(p) < 6. {
            continue;
        }
        f.particles.push(Particle {
            pos: p,
            rot: wave(46) * TAU + time * 0.093,
            size: 1.83 + 1.97 * t,
            color: vec4(0.86, 0.93, 1., alpha * 0.18),
            sprite: Sprite::Soft,
            additive: false,
            stretch: Y * 0.47,
        });
    }
}
