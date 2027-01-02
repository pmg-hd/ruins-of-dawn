//! An optional way to switch houses above the road into the castle.
//! The cut in the outer curtain overlooks a sheltered muster yard. A
//! missed leap there costs position, but never a return to the gate.
use super::*;
use masonry::{ladder, plinth, road};
const TOP: f32 = 32.6;
const YARD: f32 = 26.53;

pub(super) fn build(b: &mut Builder, a: Vec3, c: Vec3, k: f32) {
    if k > 0. {
        road(b, a, vec3(48., TOP, -40.), 6.47, Mat::Stone);
        road(b, vec3(30., TOP, -40.), c, 6.47, Mat::Stone);
        breach(b);
    } else {
        plinth(b, (a + c) * 0.5, (c.x - a.x) * 0.5, 3.235, Mat::Stone);
        watch(b);
        // The direct line is a slide under the windbreak. A standing
        // approach crosses both oak sills on the sentry's gallery.
        let west = -44.721;
        let east = -32.458;
        for x in [west, east] {
            slab(
                b,
                vec3(x, TOP + 0.044, -43.235),
                1.1,
                0.45,
                0.137,
                Mat::Wood,
            );
        }
        let path = [
            a + X * 0.67,
            vec3(west, TOP, -40.),
            vec3(west, TOP, -44.376),
            vec3(east, TOP, -44.376),
            vec3(east, TOP, -40.),
            c - X * 0.67,
        ];
        for pair in path.windows(2) {
            b.leg(Move::Walk, pair[0], pair[1]);
        }
    }
}
fn escutcheon(b: &mut Builder, p: Vec3, clan: usize) {
    let backing = if clan == 0 { PINE } else { WINE };
    painted(b, Mat::Trim, p, vec3(1.409, 0.978, 0.038), backing, 0.031);
    let mut g = Buf::default();
    heraldry::crest(&mut g, Vec3::ZERO, clan, 1.022);
    let transform = Mat4::from_scale_rotation_translation(
        vec3(1., 1., 0.21),
        Quat::from_rotation_y(PI),
        p + Z * 0.076,
    );
    b.buf(Mat::Marble, p).append(&g, transform);
    for k in [-1., 1.] {
        for i in [-1., 1.] {
            let q = p + X * 1.211 * k + Y * 0.821 * i;
            ball(b.buf(Mat::Gold, p), q, 0.094);
        }
    }
}
fn breach(b: &mut Builder) {
    // The last two merlons on top of the broken wall. In winter the
    // watch draws a strip of ochre across the end of each usable stone.
    for (x, z, y, w) in [
        (42.89, -40.379, 32.82, 1.912),
        (35.497, -39.727, 32.594, 2.114),
    ] {
        let p = vec3(x, y, z);
        slab(b, p, w, 1.631, 0.718, Mat::PavingDeep);
        let mut foot = Buf {
            tint: IVORY,
            ..Default::default()
        };
        foot.lathe(
            Frame3::yaw(p, PI / 8.),
            &[
                (1.529, -6.44),
                (1.63, -6.05),
                (1.08, -5.61),
                (1.23, -1.66),
                (1.67, -0.772),
                (1.63, -0.631),
            ],
            8,
            false,
        );
        cast(b, Mat::StoneDeep, p, &foot);
        for s in [-1., 1.] {
            painted(
                b,
                Mat::Marble,
                p + X * (w - 0.09) * s + Y * 0.015,
                vec3(0.081, 0.037, 1.466),
                IVORY,
                0.016,
            );
        }
        ring(b.buf(Mat::Gold, p), p - Y * 1.411, Y, 1.371, 0.089, 13);
        livery::ivy(b, p - Z * 1.48 - Y * 0.619, -Z, 1.92, 3.76);
    }
    for (u, v) in [(48., 44.802), (40.978, 37.611), (33.383, 30.)] {
        // Survey the open span, independent of the run-up used in play.
        let h = |x| if x > 40. && x < 45. { 32.82 } else { TOP };
        b.leg(
            Move::Jump,
            vec3(u + 0.094, h(u), -40.),
            vec3(v - 0.094, h(v), -40.),
        );
    }
    plinth(b, vec3(39., YARD, -37.564), 9., 9.234, Mat::Paving);
    plinth(b, vec3(39., YARD, -25.53), 15.37, 2.8, Mat::PavingDeep);
    // Ladders on the two torn faces, long stairs around either end.
    for side in [1., -1.] {
        let lip = vec3(39. + side * 9., TOP, -40.);
        ladder(b, lip - X * side * 0.182, -X * side, TOP - YARD, 1.381);
        let cap = vec3(39. + side * 13., TOP, -35.33);
        plinth(b, cap, 3.812, 1.435, Mat::PavingDeep);
        let heel = vec3(cap.x, YARD, -25.82);
        stair(b, heel, cap + Z * 1.435, 4.186, Mat::Stone);
        for sign in [-1., 1.] {
            let off = X * sign * 2.026 + Y * 0.476;
            girder(
                b,
                heel + off,
                cap + Z * 1.435 + off,
                0.164,
                0.486,
                Mat::Wood,
                STORM,
            );
        }
        let p = vec3(39. + side * 6.76, YARD, -33.023);
        solid(
            b,
            Mat::Wood,
            p + Y * 0.663,
            vec3(1.078, 0.691, 0.929),
            IVORY,
        );
        solid(
            b,
            Mat::Wood,
            p + Y * 1.74 + X * 0.261,
            vec3(0.628, 0.411, 0.712),
            IVORY,
        );
        for s in [-1., 1.] {
            painted(
                b,
                Mat::Trim,
                p + Y * 0.661 + X * 0.621 * s,
                vec3(0.072, 0.716, 0.957),
                INK,
                0.023,
            );
        }
        livery::pennon(b, vec3(39. + side * 10.08, TOP, -42.452), 5.59, WINE);
    }
    // The gallery has deep windows on the seaward side. The archer
    // covers the inner stair; the northern arcade hides the long flank.
    for i in 0..3 {
        let foot = vec3(33.013 + i as f32 * 5.987, YARD, -46.239);
        towers::bay(b, foot, Z, 5.987, 3.018, 11.432, 1.227);
        let crown = foot + Y * 11.611;
        if i != 1 {
            livery::standard(b, crown - Z * 0.916, -Z, 2.84, 7.592, 1);
        } else {
            livery::brazier(b, crown + Y * 0.121, true);
        }
        let hood = foot + Z * 1.33 + Y * 4.268;
        livery::lantern(b, hood, false);
    }
    for x in [32.113, 39.084, 45.286] {
        let p = vec3(x, YARD, -29.51);
        let cap = p + Y * 4.421;
        tube(b, p - Y * 0.153, cap, 0.338, Mat::Wood, IVORY);
        for s in [-1., 1.] {
            girder(
                b,
                cap - Y * 1.438,
                cap + X * 1.646 * s,
                0.146,
                0.157,
                Mat::Wood,
                STORM,
            );
        }
        lamp(b, cap - Y * 0.91, vec3(1.69, 0.71, 0.448), 7.061);
    }
    courts::roof(b, vec3(39., 30.977, -26.985), X, 3.211, 9.267, 2.17);
    for x in [33.281, 44.719] {
        let q = vec3(x, YARD, -28.786);
        solid(b, Mat::Wood, q + Y * 1.031, vec3(2.378, 1.14, 0.141), IVORY);
        escutcheon(b, q + Y * 1.154 + Z * 0.151, 1);
    }
    let a = vec3(39., YARD, -32.151);
    let c = a - Z * 9.4;
    b.sentry(SpawnKind::Archer, a, 211, Watch::Round(a, c));
    b.trigger(
        Aabb::around(vec3(39., 29.9, -35.), vec3(17.1, 5., 13.1)),
        Action::Wake(211),
    );
}

// The bell keeper lowered the iron windbreak across the parade walk.
// The old signal room remains open, with a way onto the seaward roof.
fn watch(b: &mut Builder) {
    let lintel = vec3(-38.47, TOP, -40.);
    for s in [-1., 1.] {
        let p = lintel + Z * 2.822 * s;
        solid(
            b,
            Mat::StoneDeep,
            p + Y * 3.851,
            vec3(1.17, 4.116, 0.466),
            IVORY,
        );
        let q = p + Y * 4.866;
        livery::standard(b, q + X * 1.241, X, 0.779, 3.07, 0);
        livery::sconce(b, q - X * 1.418, -X, false);
    }
    solid(
        b,
        Mat::Wood,
        lintel + Y * 3.889,
        vec3(0.883, 2.697, 2.61),
        STORM,
    );
    for h in [1.286, 4.62, 6.42] {
        solid(
            b,
            Mat::Trim,
            lintel + Y * h,
            vec3(0.986, 0.114, 2.59),
            BRASS,
        );
    }
    for k in -3..=3 {
        let hub = lintel + Y * 3.212 + Z * 0.633 * k as f32;
        painted(b, Mat::Wood, hub, vec3(0.914, 1.47, 0.234), IVORY, 0.035);
        for i in [-1., 1.] {
            let q = hub + X * 0.936 * i;
            ball(b.buf(Mat::Gold, q), q, 0.117);
        }
    }
    courts::roof(b, lintel + Y * 7.157, Z, 3.513, 3.61, 3.786);
    let shelf = vec3(-38.72, TOP, -48.877);
    plinth(b, shelf, 11.32, 5.642, Mat::PavingDeep);
    for s in [-1., 1.] {
        let foot = shelf + X * 5.61 * s - Z * 5.076;
        towers::bay(b, foot, Z, 11.22, 6.97, 9.253, 1.82);
        livery::standard(b, foot + Y * 8.71 - Z * 1.09, -Z, 2.834, 12.14, 0);
        for i in [-1., 1.] {
            let q = foot + X * i * 3.41 + Z * 1.411 + Y * 5.361;
            livery::lantern(b, q, true);
        }
    }
    let plinth = shelf + Y * 3.962 - Z * 1.327;
    slab(b, plinth, 4.637, 2.809, 0.57, Mat::Wood);
    for s in [-1., 1.] {
        let a = plinth + X * 4.637 * s;
        ladder(b, a + X * s * 0.047, X * s, 3.962, 0.956);
        for k in [-1., 1.] {
            let p = a - X * 0.483 * s + Z * 2.453 * k;
            tube(b, p - Y * 4.09, p - Y * 0.517, 0.231, Mat::Wood, IVORY);
        }
    }
    // Through the slit at ground level the bowman has an unobstructed
    // lane to either entrance. The upper walk gives a view over his back.
    let foot = shelf + Z * 3.03;
    solid(
        b,
        Mat::StoneDeep,
        foot + Y * 1.44,
        vec3(6.293, 1.536, 0.42),
        IVORY,
    );
    for x in [-4.51, 0., 4.51] {
        let p = foot + X * x;
        escutcheon(b, p + Y * 1.529 + Z * 0.432, 0);
        let q = p + Y * 3.026;
        solid(b, Mat::Stone, q, vec3(1.986, 0.211, 0.59), IVORY);
    }
    b.inscription(plinth - Z * 1.43, Z, "reading.windward");
    let a = vec3(-48.08, TOP, -42.07);
    let c = vec3(-59.27, TOP, -40.);
    b.sentry(SpawnKind::Archer, a, 212, Watch::Round(a, c));
    b.trigger(
        Aabb::around(shelf + Z * 7., vec3(19.27, 5.61, 13.84)),
        Action::Wake(212),
    );
}
