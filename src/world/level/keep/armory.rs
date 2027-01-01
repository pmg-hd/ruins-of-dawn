//! Three counterweighted spear chests form the missing flight. Raised
//! brass studs on the jambs give the desired height of each tread.
use super::*;
use masonry::*;
pub(super) struct Rack {
    pub model: usize,
    pub lit: usize,
    pub col: usize,
    pub rail: usize,
}
const HALF: Vec3 = vec3(3.71, 0.54, 1.978);
pub(super) fn pose(i: usize, n: f32) -> Vec3 {
    E + vec3(0., (n + 1.) * 0.875 - HALF.y, 16. + 4. * i as f32)
}
pub(super) fn rack(b: &mut Builder, i: usize) -> Rack {
    let mut m = Model::new();
    box_at(&mut m, Mat::Wood, Vec3::ZERO, HALF, IVORY);
    for k in [-1., 1.] {
        let p = X * k * 3.46;
        box_at(
            &mut m,
            Mat::Trim,
            p + Y * 0.64,
            vec3(0.233, 0.823, 1.962),
            INK,
        );
        for j in -2..=2 {
            let a = p + Z * j as f32 * 0.754;
            part(&mut m, Mat::Wood, BRASS).tube(&[a + Y * 1.29, a + Y * 2.24], 0.089, 0.07, 7);
            part(&mut m, Mat::Marble, IVORY).tube(&[a + Y * 2.19, a + Y * 2.86], 0.168, 0.012, 5);
        }
        for j in -3..=3 {
            rivet(
                part(&mut m, Mat::Gold, IVORY),
                X * j as f32 * 0.944 + Y * 0.543 + Z * k * 1.746,
                Y,
                0.074,
            );
        }
    }
    // Two matching inlays meet at the right height. The straps stay
    // attached to the chest, even when a neighbouring gear drops it.
    let mut lit = Model::new();
    for sign in [-1., 1.] {
        let a = X * 3.722 * sign + Y * 0.191;
        box_at(&mut m, Mat::Marble, a, vec3(0.064, 0.108, 1.814), IVORY);
        let p = X * 3.82 * sign + Y * 0.191;
        for j in 0..=i {
            let q = p + Z * (j as f32 - i as f32 * 0.5) * 0.456;
            box_at(&mut m, Mat::Trim, q, vec3(0.066, 0.536, 0.14), INK);
            box_at(
                &mut m,
                Mat::Gold,
                q + X * sign * 0.071,
                vec3(0.017, 0.352, 0.075),
                BRASS,
            );
        }
        box_at(
            &mut lit,
            Mat::Glow,
            p + X * sign * 0.222,
            vec3(0.057, 0.061, 1.789),
            IVORY,
        );
    }
    let mut side = Buf::default();
    for k in [-1., 1.] {
        side.bevel_box(
            Frame3::at(X * k * 3.46 + Y * 1.224),
            vec3(0.199, 1.532, 1.923),
            0.,
        );
    }
    Rack {
        model: b.model(m),
        lit: b.model(lit),
        col: b.hull_at(
            Frame3::at(pose(i, 0.)),
            HALF - vec3(0.032, 0., 0.029),
            Surface::Wood,
        ),
        rail: b.mesh_hull(&side, Surface::Stone),
    }
}
pub(super) fn build(b: &mut Builder) {
    grille(b, E + Z * 10.71, Z, 10.34, SpearRack, WINE);
    plinth(b, E + vec3(0., -1.76, 20.), 4., 5.93, Mat::StoneDeep);
    for k in [-1., 1.] {
        let q = E + X * k * 9.86 + Z * 11.;
        solid(b, Mat::Stone, q + Y * 5.67, vec3(4.156, 6.431, 1.83), IVORY);
        let foot = E + X * k * 4.22 + Z * 20.;
        solid(
            b,
            Mat::StoneDeep,
            foot - Y * 1.846,
            vec3(0.51, 1.478, 5.99),
            STORM,
        );
        for i in 0..=3 {
            let q = foot + Z * (i as f32 * 4. - 6.) + X * k * 0.108;
            solid(
                b,
                Mat::StoneDeep,
                q + Y * 1.78,
                vec3(0.364, 3.126, 0.301),
                STORM,
            );
            let g = q + Y * 4.692;
            solid(b, Mat::Marble, g, vec3(0.456, 0.161, 0.387), IVORY);
            ball(b.buf(Mat::Gold, g), g + Y * 0.221, 0.276);
            for (index, sign) in [(i - 1_isize, -1.), (i, 1.)] {
                if !(0..3).contains(&index) {
                    continue;
                }
                let top = pose(index as usize, index as f32).y;
                let t = q.with_y(top + 0.191) + Z * sign * 0.241;
                solid(b, Mat::Gold, t, vec3(0.449, 0.113, 0.26), BRASS);
                ball(b.buf(Mat::Ember, t), t + X * k * 0.458, 0.116);
            }
        }
        for i in 0..3 {
            let q = foot + Z * (i as f32 - 1.) * 4. + X * k * 0.91;
            // A backboard connects the pulley to the retaining wall.
            let u = q - X * k * 0.82 + Y * 5.426;
            solid(b, Mat::Wood, u, vec3(0.339, 0.424, 2.006), STORM);
            for sign in [-1., 1.] {
                tube(
                    b,
                    q + Z * 0.474 * sign - Y * 1.31,
                    q + Z * 0.474 * sign + Y * 5.42,
                    0.079,
                    Mat::Trim,
                    IVORY,
                );
            }
            let g = q + Y * 5.43;
            tube(
                b,
                g - X * k * 1.03,
                g + X * k * 0.17,
                0.197,
                Mat::Gold,
                IVORY,
            );
            for s in 0..4 {
                let v = Z * (s as f32 * PI * 0.25).cos() + Y * (s as f32 * PI * 0.25).sin();
                rod(b, Mat::Trim, g - v * 0.451, g + v * 0.451, 0.066, STORM);
            }
            ring(b.buf(Mat::Gold, q), g, X, 0.489, 0.095, 15);
        }
    }
    let y = 22.625;
    let pivot = E.with_y(y) + Z * 36.2;
    let a = pivot - Z * 5.2;
    let c = pivot + Z * 5.2;
    road(b, E.with_y(y) + Z * 26., a, 7.64, Mat::PavingDeep);
    plinth(b, pivot - Y * 6.63, 5.8, 5.2, Mat::Stone);
    ladder(b, a + Z * 0.23, Z, 6.63, 1.77);
    ladder(b, c - Z * 0.23, -Z, 6.63, 1.77);
    let top = pivot + Y * 9.34;
    b.grapple_facing(pivot + Y * 7.7, 5.5, top, Z);
    b.leg(Move::Swing, a - Z * 0.34, c + Z * 0.34);
    for k in [-1., 1.] {
        let p = top + X * k * 5.39;
        tube(b, p.with_y(-15.), p + Y * 3.4, 0.663, Mat::StoneDeep, IVORY);
        girder(
            b,
            p - Y * 4.,
            top + X * k * 1.66,
            0.26,
            0.241,
            Mat::Wood,
            BRASS,
        );
        for z in [-1., 1.] {
            girder(
                b,
                p - Y * 1.57,
                pivot + X * k * 5.3 + Z * z * 6.41 - Y * 0.21,
                0.29,
                0.21,
                Mat::Trim,
                STORM,
            );
        }
        let sail = p + Z * k * 0.13 - X * k * 1.22;
        solid(
            b,
            Mat::Cloth,
            sail - Y * 2.31,
            vec3(0.719, 2.32, 0.071),
            WINE,
        );
        ball(b.buf(Mat::Gold, p), p + Y * 3.41, 0.257);
    }
    girder(
        b,
        top - X * 6.72,
        top + X * 6.72,
        0.395,
        0.389,
        Mat::Wood,
        IVORY,
    );
    ring(b.buf(Mat::Gold, top), top, Z, 1.23, 0.17, 21);
    road(b, c, c + Z * 1.99, 7.64, Mat::PavingDeep);
    flight(b, c + Z * 1.99, N - Z * 6., 7.64);
}
