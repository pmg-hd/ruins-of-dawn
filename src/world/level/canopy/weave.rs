//! A rootstock carries a seat, a living rail and a hanging lantern.
//! Branches are solid. The woven ribs, planter beds and leaf ribs can
//! be seen from the floor below as well as from the walk.
use super::*;

pub(super) fn ring(b: &mut Builder, p: Vec3, normal: Vec3, r: f32, size: f32, mat: Mat) {
    let u = normal.any_orthonormal_vector();
    let v = normal.cross(u);
    let points: Vec<_> = (0..=36)
        .map(|j| {
            let a = TAU * j as f32 / 36.;
            p + r * (a.cos() * u + a.sin() * v)
        })
        .collect();
    b.buf(mat, p).tube(&points, size, size, 6);
}

pub(super) fn brace(b: &mut Builder, foot: Vec3, top: Vec3, w: f32) {
    let bend = (top - foot).with_y(0.) * 0.23;
    let knee = foot.lerp(top, 0.62) - bend;
    trunk(b, &[foot, knee, top], w, w * 0.6, BARK);
}

pub(super) fn bed(b: &mut Builder, p: Vec3, r: f32, flower: Vec3, seed: i32) {
    let mut vase = Buf::default();
    let f = Frame3::at(p);
    vase.lathe(
        f,
        &[
            (0.64 * r, -0.33),
            (0.67 * r, 0.18),
            (0.52 * r, 0.28),
            (r, 0.68),
            (r, 0.85),
            (0.83 * r, 0.89),
            (0., 0.84),
        ],
        16,
        false,
    );
    b.mesh_hull(&vase, Surface::Stone);
    b.buf(Mat::Tiles, p).append(&vase, Mat4::IDENTITY);
    ring(b, p + Y * 0.74, Y, r, 0.048, Mat::Gold);
    for i in 0..3 {
        let a = seed as f32 * 0.61 + TAU * i as f32 / 3.;
        let q = p + vec3(a.sin(), 0., a.cos()) * r * 0.43 + Y * 0.79;
        tuft(b, q, 1.56 * r, seed + i);
        orchid(b, q, (1.19 - 0.21 * i as f32) * r, flower, seed + i * 13);
    }
}

pub(super) fn balustrade(b: &mut Builder, a: Vec3, z: Vec3, seed: i32) {
    let u = (z - a).normalize();
    let lean = Y.cross(u);
    let n = (a.distance(z) / 3.19).ceil() as i32;
    let mut rails = Buf::default();
    let post = |k| a.lerp(z, k as f32 / n as f32);
    for i in 0..=n {
        let p = post(i);
        rails.lathe(
            Frame3::at(p),
            &[
                (0.19, -0.41),
                (0.21, 0.12),
                (0.1, 0.29),
                (0.129, 0.97),
                (0.18, 1.08),
                (0., 1.23),
            ],
            8,
            false,
        );
        if i < n {
            let q = post(i + 1);
            let end = q + Y * 1.06;
            let low = end - Y * 0.62;
            rails.tube(
                &[p + Y * 1.06, p.lerp(q, 0.52) + Y * 0.89, end],
                0.067,
                0.064,
                7,
            );
            rails.tube(
                &[p + Y * 0.44, p.lerp(q, 0.52) + Y * 0.25, low],
                0.047,
                0.047,
                6,
            );
            for k in 1..=3 {
                let d = p.lerp(q, k as f32 / 4.);
                rails.tube(&[d + Y * 0.29, d + Y * 0.91 + u * 0.19], 0.036, 0.036, 5);
            }
        }
    }
    b.mesh_hull(&rails, Surface::Wood);
    b.buf(Mat::Wood, a).append(&rails, Mat4::IDENTITY);
    terrain::hanging_vines(b, a - Y * 0.12, z - Y * 0.13, lean, 2.46, seed as u32);
}

/// A rolled roof curves down from a ridgepole. Separating the lower
/// courses makes a real light gap at the eaves.
pub(super) fn roof(b: &mut Builder, ridge: Vec3, side: Vec3, width: f32, span: f32, dye: Vec3) {
    let dir = side.cross(Y);
    for sign in [-1., 1.] {
        let panel = |x: f32, v: f32| {
            ridge
                + side * (x * width * (0.94 + 0.08 * v))
                + dir * (sign * v * span)
                + Y * (0.91 * x * x - 4.26 * v + 2.12 * v * v + 0.07 * (x * PI * 11.).sin())
        };
        for i in 0..6 {
            let t = i as f32 / 6.;
            let slice = |u: f32, v: f32| panel(2. * u - 1., t + v * 0.179) + Y * v * 0.11;
            let leaves = b.buf(Mat::Cloth, ridge);
            leaves.tint = dye * (0.79 + 0.27 * terrain::hash(i, 34, 3));
            leaves.surface(45, 4, slice);
            leaves.tint = Vec3::ONE;
            let seam: Vec<_> = (0..=24).map(|j| slice(j as f32 / 24., 1.)).collect();
            b.buf(Mat::Wood, ridge).tube(&seam, 0.067, 0.068, 6);
        }
        for k in -4..=4 {
            let rail: Vec<_> = (0..=10)
                .map(|j| panel(k as f32 / 4., j as f32 / 10.) + Y * 0.06)
                .collect();
            b.buf(if k % 4 == 0 { Mat::Gold } else { Mat::Wood }, ridge)
                .tube(&rail, 0.146, 0.078, 7);
        }
        let end = panel(sign, 0.);
        fig::pendant(b, end - Y * 0.22, 1.51, 0.58);
    }
    b.buf(Mat::Wood, ridge).tube(
        &[
            ridge - side * width + Y * 0.93,
            ridge + Y * 0.21,
            ridge + side * width + Y * 0.93,
        ],
        0.22,
        0.19,
        9,
    );
}
