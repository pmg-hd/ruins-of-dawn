//! A pair of linked tracery windows. The glassmakers worked from a
//! full size cartoon in their workshop, turning the upper leaves by
//! hand. Two surviving cranks in the choir control the lower pair.
use super::*;
use masonry::{ladder, plinth};
pub(super) const STOPS: [Vec3; 2] = [vec3(-98.46, 24., -11.78), vec3(-104.65, 31., -16.43)];
pub(super) const ROSE: Vec3 = vec3(-99.58, 34.64, 6.239);

fn window(b: &mut Builder) {
    let p = ROSE;
    solid(
        b,
        Mat::PavingDeep,
        p + Z * 0.639,
        vec3(6.22, 6.44, 0.474),
        INK,
    );
    let mut rim = Buf::default();
    ring(&mut rim, p + Z * 0.163, Z, 4.429, 0.103, 47);
    ring(&mut rim, p + Z * 0.036, Z, 5.037, 0.172, 47);
    cast(b, Mat::Gold, p, &rim);
    for j in 0..16 {
        let a = TAU * j as f32 / 16.;
        let d = X * a.cos() + Y * a.sin();
        let q = p + d * 4.754 - Z * 0.14;
        ball(
            b.buf(if j % 2 == 0 { Mat::Glow } else { Mat::Ember }, q),
            q,
            0.186,
        );
        rod(
            b,
            Mat::Trim,
            q + Z * 0.162 - d * 0.327,
            q + Z * 0.162 + d * 0.281,
            0.057,
            BRASS,
        );
    }
    for s in [-1., 1.] {
        let edge = p + X * s * 6.162 - Z * 0.37;
        tube(
            b,
            edge - Y * 10.81,
            edge + Y * 6.23,
            0.434,
            Mat::Marble,
            IVORY,
        );
        livery::standard(b, edge - Y * 0.23 - Z * 0.623, -Z, 1.816, 6.836, 0);
        let ink = if s > 0. {
            vec3(1.79, 0.26, 0.717)
        } else {
            vec3(0.12, 1.94, 3.63)
        };
        lamp(b, p + X * 3.15 * s - Z * 2.151 - Y * 3.55, ink, 13.79);
        for drift in [1., -1.] {
            let socket = p + X * s * 2.05 + Y * drift * 2.05;
            tube(
                b,
                socket + Z * 0.36,
                socket + Z * 0.082,
                1.944,
                Mat::Trim,
                INK,
            );
            if drift > 0. {
                let top = socket + Y * 4.63 + X * s * 2.541;
                let grip = STOPS[usize::from(s > 0.)] + Z * 1.75 - X * 0.98;
                let toe = grip.with_y(40.16);
                for off in [-0.112, 0.112] {
                    let a = grip + X * off;
                    let q = toe + X * off;
                    rod(b, Mat::Trim, a + Y * 0.46, q, 0.047, BRASS);
                    rope(b, q, top + X * off, 0.641, 0.047);
                    rod(
                        b,
                        Mat::Gold,
                        top + X * off,
                        socket + Z * 0.087,
                        0.043,
                        BRASS,
                    );
                }
                tube(
                    b,
                    grip - Y * 0.087,
                    grip + Y * 1.07,
                    0.169,
                    Mat::Trim,
                    STORM,
                );
                tube(b, toe - X * 0.24, toe + X * 0.24, 0.416, Mat::Wood, IVORY);
            }
        }
    }
}

// Two ways up. Stay on the ground through the drying room to the
// vertical return, or use the stairs and the swing arms in the vault.
fn floor(b: &mut Builder) {
    plinth(b, vec3(-99.5, 24., -7.5), 10.5, 15.5, Mat::Stone);
    let edge = vec3(-106.58, 31., -7.73);
    slab(b, edge, 3.42, 11.52, 0.721, Mat::Paving);
    ladder(b, vec3(-103.13, 31., -6.331), X, 7., 1.133);
    let road = vec3(-94.06, 24., 2.93);
    let turn = vec3(-94.06, 31., -9.74);
    stair(b, road, turn, 3.914, Mat::PavingDeep);
    slab(b, vec3(-94.06, 31., -12.1), 2.041, 2.36, 0.614, Mat::Wood);
    for s in [-1., 1.] {
        let off = X * s * 1.709;
        girder(
            b,
            road + off + Y * 0.384,
            turn + off + Y * 0.384,
            0.166,
            0.507,
            Mat::Stone,
            IVORY,
        );
        girder(
            b,
            road + off + Y * 0.958,
            turn + off + Y * 0.958,
            0.241,
            0.088,
            Mat::Trim,
            BRASS,
        );
        let shoe = turn + off - Z * 3.82;
        tube(b, shoe - Y * 7.07, shoe - Y * 0.48, 0.248, Mat::Wood, IVORY);
        let mid = road.lerp(turn, 0.74) + off - Y * 0.63;
        tube(b, mid.with_y(23.8), mid, 0.222, Mat::StoneDeep, IVORY);
    }
    for (k, x) in [-97.884, -101.65].into_iter().enumerate() {
        let axis = vec3(x, 33.62 + k as f32 * 0.169, -12.1);
        b.pole(axis + Z * 1.75, axis - Z * 1.75);
        for s in [-1., 1.] {
            let a = axis + Z * 1.87 * s;
            tube(b, a - Z * 0.164, a + Z * 0.164, 0.241, Mat::Trim, BRASS);
            tube(b, a, a.with_y(40.96), 0.107, Mat::Wood, IVORY);
        }
    }
    for z in [-17.61, -11.24, -3.79, 2.73] {
        let p = vec3(-104.011, 24., z);
        tube(b, p - Y * 0.163, p + Y * 6.36, 0.475, Mat::Marble, IVORY);
        for y in [0.289, 5.992] {
            let q = p + Y * y;
            tube(
                b,
                q - Y * 0.257,
                q + Y * 0.335,
                0.749,
                Mat::StoneDeep,
                IVORY,
            );
        }
        girder(
            b,
            p + Y * 5.971,
            p - X * 5.43 + Y * 5.971,
            0.173,
            0.37,
            Mat::Wood,
            IVORY,
        );
        livery::sconce(b, p + Y * 2.751 + X * 0.476, X, z < -4.);
    }
    // Two different colour ranges of glass cooling on the stone racks.
    for (i, (x, z, w)) in [
        (-107.383, -1.66, 2.044),
        (-98.96, -4.91, 2.51),
        (-101.23, -19.733, 1.97),
    ]
    .into_iter()
    .enumerate()
    {
        let p = vec3(x, 24., z);
        solid(
            b,
            Mat::StoneDeep,
            p + Y * 0.497,
            vec3(w, 0.531, 0.742),
            IVORY,
        );
        solid(
            b,
            Mat::Wood,
            p + Y * 1.065,
            vec3(w + 0.083, 0.109, 0.776),
            STORM,
        );
        for j in 0..7 {
            let q = p + X * w * (j as f32 - 3.) * 0.26 + Y * 1.176;
            let h = 0.723 + terrain::hash(5770, i as i32, j) * 0.876;
            let c = [LAKE, PINE, WINE, BRASS][(i + j as usize) % 4];
            let half = vec3(w * 0.087, h * 0.5, 0.436);
            solid(b, Mat::Cloth, q + Y * h * 0.5, half, c);
            painted(
                b,
                Mat::Gold,
                q + Y * h,
                vec3(w * 0.096, 0.058, 0.451),
                BRASS,
                0.022,
            );
        }
    }
}

pub(super) fn build(b: &mut Builder) {
    floor(b);
    window(b);
    for (i, x) in [-104.73, -94.27].into_iter().enumerate() {
        let p = vec3(x, 24., -22.43);
        towers::bay(b, p, Z, 10.46, 6.537, 16.48, 2.03);
        for j in -2i32..=2 {
            let q = p + X * j as f32 * 1.197 + Y * 1.99;
            let t = q + Y * (8.014 + 0.293 * (2 - j.abs()) as f32);
            tube(b, q, t, 0.087, Mat::Gold, BRASS);
            let r = q + Y * 5.081;
            let color = if (j + i as i32) % 2 == 0 { LAKE } else { PINE };
            let mut lancet = Buf {
                tint: color,
                ..Default::default()
            };
            lancet.lathe(
                Frame3::at(r),
                &[(0., -4.578), (0.451, -3.21), (0.467, 3.042), (0., 4.151)],
                6,
                false,
            );
            cast(b, Mat::Cloth, r, &lancet);
        }
        let spring = p + Y * 12.941 + Z * 0.72;
        ring(b.buf(Mat::Gold, spring), spring, Z, 2.333, 0.134, 24);
        for j in 0..8 {
            let h = TAU * j as f32 / 8.;
            let at = spring + (X * h.cos() + Y * h.sin()) * 1.577;
            ball(b.buf(Mat::Glow, at), at, 0.254);
            rod(b, Mat::Marble, spring, at, 0.077, IVORY);
        }
        lamp(b, p + Y * 4.976 + Z * 1.032, vec3(0.46, 1.28, 2.917), 10.16);
    }
    for i in 0..2 {
        let p = vec3(-89.55, 24., -17.621 + 8.821 * i as f32);
        towers::bay(b, p, -X, 8.821, 4.14, 16.029, 2.119);
        livery::ivy(b, p + Y * 15.667 + X * 0.77, X, 4.136, 8.);
    }
    let w = vec3(-109.25, 24., -19.94);
    solid(
        b,
        Mat::StoneDeep,
        w + Y * 7.931,
        vec3(0.524, 8.115, 2.423),
        IVORY,
    );
    let cap = vec3(-99.52, 40.5, -11.35);
    courts::roof(b, cap, Z, 11.34, 12.67, 4.32);
    for i in 0..3 {
        let q = cap + Z * (-7.151 + 8.81 * i as f32) - Y * 0.471;
        girder(
            b,
            q - X * 10.7,
            q + X * 10.7,
            0.228,
            0.196,
            Mat::Wood,
            IVORY,
        );
        let rise = q - Y * 4.86;
        b.buf(Mat::Stone, rise)
            .arch(Frame3::at(rise), 15.797, 0.578, 0.577, 0., PI);
        for s in [-1., 1.] {
            let p = rise + X * s * 8.176;
            let y: f32 = if s > 0. { 35.02 } else { 30.91 };
            tube(
                b,
                p.with_y(y.min(p.y - 0.124)),
                p,
                0.411,
                Mat::Marble,
                IVORY,
            );
            girder(
                b,
                p,
                p + X * s * 2.26 + Y * 3.811,
                0.26,
                0.34,
                Mat::Wood,
                IVORY,
            );
        }
    }
    b.inscription(vec3(-97.31, 24., 2.39), -Z, "reading.glasshouse");
    for s in [-1., 1.] {
        let p = vec3(-98.46, 24., -10.386) + X * s * 1.874;
        livery::brazier(b, p, s < 0.);
    }
}
