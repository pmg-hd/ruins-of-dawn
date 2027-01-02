//! Three deliberate leaps across cut culms. The far drain floats up
//! the maintenance walk beside them. Missing a jump means climbing
//! from the harvesting net back to the first lip.
use super::*;

pub(super) const PLUG: Vec3 = vec3(52., 45., 318.41);

pub(super) fn build(b: &mut Builder) {
    let lip = G + Z * 10.39;
    let near = vec3(53.02, 45.23, 304.82);
    let far = vec3(50.87, 44.86, 310.83);
    let ledge = vec3(53.4, 45., 317.77);
    slab(b, ledge, 5.44, 2.74, 1.16, Mat::Wood);
    let back = G + X * 5. + Z * 10.39;
    pier(b, back, back + Z * 14.64, 3.26, Some(FarDrain));
    b.leg(Move::Jump, lip - Z * 0.29 + X * 0.63, near - Z * 1.36);
    b.leg(
        Move::Jump,
        near + Z * 1.37 - X * 0.59,
        far - Z * 1.38 + X * 0.6,
    );
    b.leg(Move::Jump, far + Z * 1.4, ledge - Z * 2.42 - X * 2.1);
    let low = lip - Y * 5.87;
    net(b, low);
    for (i, p) in [near, far].into_iter().enumerate() {
        let mut culm = Buf::default();
        culm.tint = if i == 0 {
            vec3(0.66, 0.93, 0.29)
        } else {
            vec3(0.43, 0.78, 0.38)
        };
        culm.lathe(
            Frame3::at(p),
            &[
                (1.22, -62.),
                (1.45, -5.),
                (1.54, -1.),
                (1.76, -0.24),
                (1.74, -0.05),
                (1.64, 0.),
                (0., 0.),
            ],
            16,
            false,
        );
        b.mesh_hull(&culm, Surface::Wood);
        b.buf(Mat::Wood, p).append(&culm, Mat4::IDENTITY);
        for k in 0..7 {
            let at = p - Y * (0.31 + 3.92 * k as f32);
            let r = if k == 0 { 1.74 } else { 1.47 };
            b.buf(Mat::Trim, at).lathe(
                Frame3::at(at),
                &[
                    (r - 0.13, -0.22),
                    (r + 0.06, -0.13),
                    (r + 0.07, 0.),
                    (r - 0.14, 0.074),
                ],
                16,
                false,
            );
        }
        let rim = b.buf(Mat::Gold, p);
        rim.lathe(
            Frame3::at(p),
            &[(1.65, -0.028), (1.62, 0.034), (1.39, 0.039), (1.32, -0.07)],
            24,
            false,
        );
        for k in 1..=3 {
            let r = k as f32 * 0.33;
            b.buf(Mat::Trim, p).lathe(
                Frame3::at(p),
                &[
                    (r + 0.11, -0.06),
                    (r, 0.018),
                    (r - 0.044, 0.021),
                    (r - 0.09, -0.05),
                ],
                16,
                false,
            );
        }
    }
    for s in [-1., 1.] {
        let heel = ledge + X * 4.33 * s;
        trunk(
            b,
            &[
                heel.with_y(-14.) - X * 2.27 * s,
                heel - Y * 11.91 - X * s,
                heel + Y * 5.1,
                heel + Y * 12.6 + X * s * 3.9,
            ],
            1.1,
            0.46,
            BARK,
        );
        let q = heel + Z * 2.36;
        trunk(
            b,
            &[q - Y * 7.2, q + Y * 1.4, PLUG + Y * 4.23 + Z * 1.86],
            0.72,
            0.44,
            BARK,
        );
    }
    let mouth = PLUG + Z * 1.94 + Y * 4.;
    terrain::waterfall(b, mouth, Z, 1.67, 62., 3.78);
    b.buf(Mat::Trim, mouth)
        .tube(&[mouth + Y * 2.1, mouth, mouth + Z * 1.27], 0.97, 0.84, 11);
}

fn net(b: &mut Builder, low: Vec3) {
    slab(b, low + Z * 7.31, 3.88, 7.43, 0.206, Mat::Wood);
    let mid = low + Y * 2.935;
    let back = Frame3::at(mid - Z * 0.52);
    b.show_at(
        Mat::Wood,
        back,
        vec3(3.97, 2.82, 0.56),
        vec3(0.65, 0.73, 0.57),
    );
    b.hull_at(back, vec3(3.93, 2.82, 0.54), Surface::Wood);
    b.vines(mid + Z * 0.048, Z, 2.01, 2.935, true);
    for k in 0..=35 {
        let y = low + Z * (0.17 + k as f32 * 0.41);
        b.buf(Mat::Wood, low)
            .tube(&[y - X * 3.96, y + X * 3.96], 0.04, 0.039, 5);
    }
    for k in [-1., 1.] {
        let start = low + X * 3.88 * k;
        let c = start + Z * 14.71;
        let strand = &mut Buf::default();
        strand.tube(
            &[start + Y * 5.53 - Z * 0.2, start, c, c + Y * 5.5],
            0.13,
            0.137,
            6,
        );
        strand.tube(
            &[start + Y * 2.96, start + Z * 7.4, c + Y * 2.96],
            0.062,
            0.077,
            6,
        );
        b.mesh_hull(strand, Surface::Wood);
        b.buf(Mat::Wood, start).append(strand, Mat4::IDENTITY);
    }
}
