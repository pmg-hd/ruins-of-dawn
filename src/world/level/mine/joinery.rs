//! Joinery in the booking hall, the branch platforms and the departure
//! station. The planks share a single unbroken floor for the controller.
use super::*;
use smith::*;
const PATINA: Vec3 = vec3(0.106, 0.351, 0.323);

pub(super) fn boards(b: &mut Builder, p: Vec3) {
    let h = vec3(12.991, 0.591, 12.991);
    b.show_at(Mat::Wood, Frame3::at(p - Y * 0.685), h, NIGHT);
    b.hull_at(
        Frame3::at(p - Y * 0.638),
        vec3(12.952, 0.638, 12.952),
        Surface::Wood,
    );
    let n = 41;
    let pitch = 26. / n as f32;
    let wood = b.buf(Mat::Wood, p);
    let scale = wood.uv_scale;
    wood.uv_scale = 1.73;
    for i in 0..n {
        let rng = |j| terrain::hash(i, j, p.z as i32 + 17);
        let at = p + Z * ((i as f32 + 0.5) * pitch - 13.) - Y * 0.056;
        let seam = -6.24 + rng(8) * 9.31;
        let ends = [-13., seam, seam + 7.89 + rng(4) * 0.98, 13.];
        for (j, w) in ends.windows(2).enumerate() {
            let q = at + X * (w[0] + w[1]) * 0.5;
            let size = vec3((w[1] - w[0]) * 0.5 - 0.009, 0.056, pitch * 0.5 - 0.012);
            wood.tint = vec3(1., 0.956, 0.825) * (0.674 + rng(j as i32) * 0.354);
            wood.bevel_box(Frame3::at(q), size, 0.013);
        }
    }
    wood.tint = Vec3::ONE;
    wood.uv_scale = scale;
    // At the washery the two straps flank the carriage, clear of
    // both the socket and the studs on the back of the weight.
    let inner = if p == D { 5.612 } else { 4.77 };
    for s in [-1., 1.] {
        for (n, r) in [(inner, 0.147), (10.317, 0.223)] {
            let a = p + X * n * s;
            b.show_at(
                Mat::Trim,
                Frame3::at(a + Y * 0.019),
                vec3(r, 0.027, 12.924),
                IRON,
            );
            let g = b.buf(Mat::Gold, p);
            for i in 0..21 {
                let q = a + Z * ((i as f32 - 10.) * pitch * 2.) + Y * 0.036;
                rivet(g, q, Y, 0.056);
            }
        }
    }
}

// Enamel service mark with two crossed picks, toothed rim and inlaid rays.
// The same silhouette is struck into the stamp at the last stop.
fn seal(b: &mut Builder, p: Vec3) {
    let enamel = b.buf(Mat::Trim, p);
    enamel.tint = PATINA;
    enamel.tube(&[p - Y * 0.047, p + Y * 0.031], 3.451, 3.407, 48);
    enamel.tint = NIGHT;
    enamel.tube(&[p - Y * 0.093, p + Y * 0.052], 2.486, 2.534, 48);
    enamel.tint = Vec3::ONE;
    let g = b.buf(Mat::Gold, p);
    for (r, w) in [(2.517, 0.055), (3.36, 0.071), (3.63, 0.027)] {
        ring(g, p + Y * 0.044, Y, r, w, 56);
    }
    for i in 0..28 {
        let a = i as f32 * TAU / 28.;
        let v = X * a.sin() + Z * a.cos();
        let q = p + v * 2.937;
        g.tint = if i % 7 == 0 { WHITE } else { COPPER };
        g.bevel_box(
            Frame3::yaw(q + Y * 0.031, a),
            vec3(0.12, 0.023, if i % 7 == 0 { 0.331 } else { 0.223 }),
            0.011,
        );
        if i % 2 == 1 {
            rivet(g, p + v * 3.608 + Y * 0.039, Y, 0.089);
        }
    }
    g.tint = WHITE;
    for s in [-1., 1.] {
        let stem = (Z + X * s * 0.783).normalize();
        let side = Y.cross(stem);
        let q = p + Y * (0.074 + s * 0.012);
        let head = q + stem * 1.293;
        let f = Frame3::yaw(q, dir_yaw(stem));
        g.bevel_box(f, vec3(0.097, 0.022, 1.819), 0.013);
        g.bevel_box(
            Frame3 {
                at: head,
                rot: f.rot,
            },
            vec3(0.178, 0.041, 0.263),
            0.019,
        );
        for j in [-1., 1.] {
            let x = side * j;
            let o = head + x * 0.691 - stem * 0.084;
            g.tube(&[head, o, o + x * 0.539 - stem * 0.491], 0.099, 0.024, 7);
        }
    }
    g.tint = Vec3::ONE;
}

fn drum(b: &mut Builder, p: Vec3, d: Vec3) {
    let axis = Y.cross(d);
    let hub = p + Y * 1.427;
    tube(b, hub - d * 1.17, hub + d * 1.17, 0.854, Mat::Wood, WHITE);
    let mut rope = Buf {
        tint: IRON,
        ..Default::default()
    };
    let helix: Vec<_> = (0..=336)
        .map(|i| {
            let t = i as f32 / 336.;
            let a = t * TAU * 16.;
            hub + d * (t - 0.5) * 1.936 + (axis * a.sin() + Y * a.cos()) * 0.948
        })
        .collect();
    rope.tube(&helix, 0.061, 0.061, 6);
    cast(b, Mat::Trim, p, &rope);
    for t in [-1., 1.] {
        let q = hub + d * t * 1.159;
        tube(b, q - d * 0.134, q + d * 0.134, 1.398, Mat::Wood, WHITE);
        tube(
            b,
            q + d * t * 0.125,
            q + d * t * 0.31,
            0.376,
            Mat::Trim,
            IRON,
        );
        let g = b.buf(Mat::Gold, q);
        ring(g, q + d * t * 0.144, d, 1.286, 0.081, 28);
        ring(g, q + d * t * 0.229, d, 0.494, 0.048, 20);
        for i in 0..8 {
            let u = i as f32 * TAU / 8.;
            let v = axis * u.cos() + Y * u.sin();
            let a = q + d * t * 0.166;
            g.tube(&[a + v * 0.439, a + v * 1.242], 0.085, 0.057, 7);
            rivet(g, a + v * 1.123, d * t, 0.096);
        }
    }
    for sign in [-1., 1.] {
        let q = p + axis * sign * 0.961;
        girder(b, q - d * 1.36, q + d * 1.36, 0.246, 0.351, Mat::Trim, RED);
    }
}
pub(super) fn build(b: &mut Builder) {
    seal(b, A + Z * 1.4);
    for s in [1., -1.] {
        drum(
            b,
            A + X * s * 6.247 + Z * 7.61,
            (X * (-s * 0.35) - Z).normalize(),
        );
        let post = A + X * s * 4.19 + Z * 11.34;
        tube(
            b,
            post - Y * 0.294,
            post + Y * 2.681,
            0.163,
            Mat::Trim,
            PATINA,
        );
        lamp_housing(b, post + Y * 3.092, false);
        for y in [0.94, 1.61] {
            let mut g = Buf {
                tint: COPPER,
                ..Default::default()
            };
            let c = post + Y * y;
            let v: Vec<_> = (0..=14)
                .map(|i| {
                    let t = i as f32 / 14.;
                    c + (A + X * 8.961 * s + Z * 10.46 - post) * t - Y * (1.19 * t * (1. - t))
                })
                .collect();
            g.tube(&v, 0.067, 0.067, 6);
            cast(b, Mat::Trim, c, &g);
        }
    }
}
