//! Canvas ring under the fig trees and a row of five hinged enamel targets.
//! Moving collision boxes and their paint share their pivot in Visit.
use super::*;
const WINE: Vec3 = vec3(0.601, 0.144, 0.112);
const TAN: Vec3 = vec3(0.953, 0.592, 0.318);

fn bag(b: &mut Builder, h: &mut House) {
    let center = BAG.with_y(0.);
    floor(
        b,
        center - vec3(3.034, 0.345, 3.262),
        center + vec3(3.034, 0.048, 3.262),
        Mat::Wood,
        NUT,
    );
    let p = center + Y * 0.083;
    let g = b.buf(Mat::Cloth, p);
    g.tint = COVE;
    g.lathe(
        Frame3::at(p),
        &[(2.811, -0.026), (2.772, 0.), (0., 0.)],
        36,
        false,
    );
    g.tint = Vec3::ONE;
    for r in [1.103, 1.954, 2.652] {
        hoop(
            b,
            p,
            Y,
            r,
            0.029,
            Mat::Cloth,
            if r < 1.9 { WINE } else { LIME },
        );
    }
    for s in [-1., 1.] {
        let a = center + X * 2.788 * s;
        block(b, Mat::Wood, a + Y * 2.296, vec3(0.162, 2.348, 0.221), NUT);
        block(
            b,
            Mat::Marble,
            a + Y * 0.206,
            vec3(0.29, 0.348, 0.337),
            WALL,
        );
        for sign in [-1., 1.] {
            let q = a + Z * sign * 1.341;
            girder(b, q, a + Y * 1.838, 0.112, 0.126, Mat::Wood, PINE);
        }
        girder(
            b,
            a + Y * 3.143,
            a + Y * 4.395 - X * 1.237 * s,
            0.087,
            0.116,
            Mat::Wood,
            PINE,
        );
        for y in [0.581, 3.771, 4.374] {
            trim(b, Mat::Trim, a + Y * y, vec3(0.211, 0.073, 0.253), BRASS);
        }
    }
    block(
        b,
        Mat::Wood,
        center + Y * 4.43,
        vec3(3.161, 0.188, 0.307),
        SEA,
    );
    rod(b, Mat::Trim, BAG, BAG + Y * 0.631, 0.072, INK);
    hoop(b, BAG + Y * 0.055, Z, 0.107, 0.039, Mat::Gold, BRASS);
    let mut m = Model::new();
    let at = -Y * 2.524;
    let f = Frame3::at(at);
    let skin = part(&mut m, Mat::Cloth, WINE);
    skin.lathe(
        f,
        &[
            (0., -0.872),
            (0.296, -0.846),
            (0.411, -0.751),
            (0.432, -0.558),
            (0.438, 0.544),
            (0.395, 0.718),
            (0.351, 0.789),
            (0., 0.817),
        ],
        20,
        true,
    );
    for j in 0..4 {
        let d = yaw_dir(j as f32 * FRAC_PI_2 + PI * 0.25);
        let top = at + Y * 0.716 + d * 0.303;
        part(&mut m, Mat::Wood, BARK).tube(&[-Y * 0.039, top], 0.029, 0.045, 8);
        ring(
            part(&mut m, Mat::Trim, BRASS),
            top + Y * 0.064,
            d,
            0.083,
            0.02,
            10,
        );
        let mid = at + d * 0.438;
        ring(part(&mut m, Mat::Cloth, CREAM), mid, d, 0.216, 0.022, 21);
        rivet(part(&mut m, Mat::Cloth, TAN), mid, d, 0.088);
    }
    for y in [-0.685, 0.638] {
        part(&mut m, Mat::Cloth, INK).lathe(
            f,
            &[
                (0.41, y - 0.095),
                (0.448, y - 0.063),
                (0.448, y + 0.068),
                (0.411, y + 0.104),
            ],
            24,
            true,
        );
        for j in 0..12 {
            let d = yaw_dir(j as f32 * TAU / 12.);
            rivet(
                part(&mut m, Mat::Gold, BRASS),
                at + Y * y + d * 0.447,
                d,
                0.033,
            );
        }
    }
    h.bag = Some(b.hull_at(
        Frame3::at(BAG + at),
        vec3(0.342, 0.743, 0.342),
        Surface::Wood,
    ));
    h.put(b, m, BAG, Motion::Bag)
}
fn board(b: &mut Builder, h: &mut House, k: usize) {
    let p = RANGE[k];
    let leg = p - Y * 0.69;
    let a = leg.with_y(0.);
    block(b, Mat::Stone, a + Y * 0.121, vec3(0.538, 0.247, 0.46), WALL);
    block(
        b,
        Mat::Wood,
        leg * 0.5 + a * 0.5,
        vec3(0.097, leg.y * 0.5, 0.109),
        NUT,
    );
    tube(b, leg - X * 0.708, leg + X * 0.708, 0.079, Mat::Trim, BRASS);
    let mut m = Model::new();
    box_at(
        &mut m,
        Mat::Wood,
        Vec3::ZERO,
        vec3(0.713, 0.703, 0.101),
        BARK,
    );
    for (j, (r, tone)) in [
        (0.682, COVE),
        (0.592, LIME),
        (0.464, SEA),
        (0.339, CREAM),
        (0.247, WINE),
        (0.136, SAFFRON),
    ]
    .into_iter()
    .enumerate()
    {
        let f = Frame3 {
            at: Z * (0.09 + 0.024 * j as f32),
            rot: Quat::from_rotation_x(FRAC_PI_2),
        };
        part(&mut m, Mat::Cloth, tone).cylinder(f, r, r, 0.031, 32);
    }
    for s in [-1., 1.] {
        for v in [-1., 1.] {
            rivet(
                part(&mut m, Mat::Gold, BRASS),
                vec3(s * 0.615, v * 0.607, 0.101),
                Z,
                0.044,
            );
        }
    }
    h.targets[k] = Some(b.hull_at(Frame3::at(p), vec3(0.697, 0.682, 0.112), Surface::Wood));
    h.put(b, m, p, Motion::Target(k));
}
pub(super) fn build(b: &mut Builder, h: &mut House) {
    bag(b, h);
    let p = vec3(16.8, 0., -18.587);
    floor(
        b,
        p - vec3(6.26, 0.277, 2.1),
        p + vec3(6.26, 0.056, 2.1),
        Mat::Wood,
        LIME,
    );
    trim(
        b,
        Mat::Cloth,
        p - Z * 1.41 + Y * 0.079,
        vec3(6.238, 0.015, 0.091),
        WINE,
    );
    for (k, v) in RANGE.into_iter().enumerate() {
        board(b, h, k);
        let at = vec3(v.x, 0.067, -19.);
        hoop(b, at, Y, 0.646, 0.029, Mat::Trim, PINE);
        for s in [-1., 1.] {
            angled(
                b,
                Mat::Trim,
                at + X * 0.132 * s,
                vec3(0.042, 0.017, 0.21),
                Quat::from_rotation_y(0.687 * s),
                SEA,
                0.011,
            );
        }
        let c = vec3(v.x, 0., -33.662);
        block(b, Mat::Wood, c + Y * 2.176, vec3(1.2, 2.369, 0.354), NUT);
        trim(
            b,
            Mat::Wood,
            c + Y * 3.34 + Z * 0.342,
            vec3(1.177, 0.144, 0.157),
            PINE,
        );
        let q = c + Z * 0.406 + Y * 2.053;
        let g = b.buf(Mat::Cloth, c);
        g.tint = if k % 2 == 0 { SEA } else { WINE };
        g.surface(14, 10, |u, v| {
            q + X * (u - 0.5) * 1.373
                + Z * (0.091 + 0.064 * (u * 13. + 0.72 * v).sin())
                + Y * (1.239 * v - 0.487 * (u - 0.5).abs())
        });
        g.tint = Vec3::ONE;
        hoop(
            b,
            q + Y * 0.444 + Z * 0.181,
            Z,
            0.353,
            0.043,
            Mat::Gold,
            BRASS,
        );
    }
    for sign in [-1., 1.] {
        let a = vec3(16.8 + sign * 6.303, 0., -27.469);
        for v in 0..4 {
            block(
                b,
                Mat::Wood,
                a + Z * ((v as f32 - 1.5) * 3.88) + Y * 1.551,
                vec3(0.192, 1.678, 0.176),
                SEA,
            );
        }
        for y in [0.491, 1.433, 2.831] {
            block(b, Mat::Wood, a + Y * y, vec3(0.134, 0.117, 6.217), NUT);
        }
        for j in -1..=1 {
            terrain::bush(
                b,
                a + X * sign * 1.114 + Z * (j as f32 * 3.556),
                1.41,
                0.45,
                (1277 + j) as u32,
            );
        }
    }
}
