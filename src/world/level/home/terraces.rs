//! Places to sit between swims. Towels, a book under the trees and a basket
//! on the far bank are also landmarks for the little objects in the journal.
use super::*;
use orchard::flowers;
const WINE: Vec3 = vec3(0.724, 0.158, 0.184);
const CANVAS: Vec3 = vec3(0.987, 0.922, 0.798);

fn entrance(b: &mut Builder) {
    let p = vec3(0., 0., -35.442);
    // The green carriage door sits in a deep stone reveal. The swallow motif
    // takes the place of a coat of arms.
    let curve = p + Y * 2.69;
    let mut g = Buf {
        tint: WALL,
        ..Default::default()
    };
    g.arched_wall(Frame3::at(p), 8.376, 6.034, 0.782, 5.25, 0., 2.69);
    cast(b, Mat::Plaster, p, &g);
    stone_arch(b, curve, Z, 2.642, 1.146, 0.431, LIME);
    for j in -7..=7 {
        let x = j as f32 * 0.348;
        let h = 2.71 + (2.653f32 * 2.653 - x * x).sqrt();
        let a = p + X * x - Y * 0.122;
        block(
            b,
            Mat::Wood,
            a + Y * h * 0.5,
            vec3(0.176, h * 0.5 + 0.149, 0.207),
            PINE.lerp(SEA, 0.204 * terrain::hash(j, 9, 124)),
        );
        for y in [0.647, 2.461] {
            stud(b, a + Y * y + Z * 0.328, Z, 0.063)
        }
    }
    for s in [-1., 1.] {
        let cu = p + X * s * 2.839;
        block(
            b,
            Mat::Stone,
            cu + Y * 1.281,
            vec3(0.268, 1.438, 0.587),
            LIME,
        );
        trim(
            b,
            Mat::Marble,
            cu + Y * 2.56,
            vec3(0.37, 0.168, 0.694),
            CREAM,
        );
        for y in [0.524, 2.331] {
            trim(
                b,
                Mat::Wood,
                p + Y * y + Z * 0.253 + X * s * 1.358,
                vec3(1.226, 0.098, 0.065),
                BARK,
            );
        }
        let cap = p + X * s * 3.876;
        block(
            b,
            Mat::Stone,
            cap + Y * 2.737,
            vec3(0.538, 2.948, 0.771),
            LIME,
        );
        trim(
            b,
            Mat::Trim,
            cap + Y * 5.662,
            vec3(0.629, 0.198, 0.842),
            SEA,
        );
        let lamp_at = cap + Z * 1.094 + Y * 2.961;
        trim(
            b,
            Mat::Wood,
            lamp_at - Z * 0.203 + Y * 0.632,
            vec3(0.073, 0.091, 0.444),
            NUT,
        );
        hanging_lamp(b, lamp_at, 0.617, 0.4);
        let latch = p + Z * 0.315 + X * s * 0.321 + Y * 1.612;
        turn(
            b,
            Mat::Gold,
            BRASS,
            latch,
            &[(0., -0.173), (0.081, -0.124), (0.123, 0.134), (0., 0.183)],
            9,
        );
        hoop(
            b,
            latch - Y * 0.134 + Z * 0.106,
            Z,
            0.147,
            0.027,
            Mat::Gold,
            BRASS,
        );
        terrain::hanging_vines(
            b,
            cap - X * 0.588 + Z * 0.91 + Y * 5.617,
            cap + X * 0.446 + Z * 0.947 + Y * 5.641,
            Z,
            1.918,
            (5. + s * 3.) as u32,
        );
    }
    let at = p + Y * 3.836 + Z * 0.238;
    hoop(b, at, Z, 0.899, 0.037, Mat::Gold, BRASS);
    let bird = gym::bird(SAFFRON, CREAM, Mat::Gold);
    for (mat, g) in bird {
        let m = Mat4::from_scale_rotation_translation(
            Vec3::splat(1.236),
            Quat::from_rotation_x(-1.566),
            at + Z * 0.109,
        );
        b.buf(mat, at).append(&g, m)
    }
    trim(b, Mat::Wood, p + Y * 5.986, vec3(4.69, 0.163, 1.217), PINE);
    for s in [-1., 1.] {
        let q = Quat::from_rotation_x(s * 0.267);
        angled(
            b,
            Mat::Tiles,
            p + Z * 0.772 * s + Y * 6.326,
            vec3(4.761 + 0.031 * s, 0.126, 0.869),
            q,
            LIME,
            0.051,
        );
    }
    rod(
        b,
        Mat::Tiles,
        p - X * 4.793 + Y * 6.584,
        p + X * 4.793 + Y * 6.584,
        0.176,
        RED,
    );
    for x in [-7., 7.] {
        orchard::spire(
            b,
            vec3(x, -0.1, -32.929),
            8.073,
            1.188,
            521 + (x * 11.) as i32,
            true,
        );
        for j in -1..=1 {
            flowers(
                b,
                vec3(x + j as f32 * 1.026, 0., -31.426),
                1.014,
                WINE,
                (912. + x * 43. + j as f32) as u32,
            )
        }
    }
}

fn book(b: &mut Builder, p: Vec3) {
    for s in [-1., 1.] {
        let q = Quat::from_rotation_z(0.093 * s);
        let a = p + X * 0.293 * s;
        angled(b, Mat::Cloth, a, vec3(0.291, 0.046, 0.417), q, WINE, 0.026);
        angled(
            b,
            Mat::Cloth,
            a + Y * 0.051,
            vec3(0.28, 0.036, 0.405),
            q,
            CREAM,
            0.013,
        );
        for i in 0..7 {
            let v = a + Y * 0.096 + Z * (-0.295 + i as f32 * 0.075);
            angled(
                b,
                Mat::Cloth,
                v,
                vec3(0.191 - (i % 3) as f32 * 0.029, 0.007, 0.008),
                q,
                COVE,
                0.003,
            );
        }
    }
    trim(
        b,
        Mat::Cloth,
        p + Y * 0.081 - Z * 0.217,
        vec3(0.019, 0.011, 0.351),
        MINT,
    )
}

fn basket(b: &mut Builder, p: Vec3) {
    let w = vec3(0.446, 0.226, 0.297);
    block(b, Mat::Wood, p + Y * 0.214, w, NUT);
    trim(
        b,
        Mat::Cloth,
        p + Y * 0.456,
        vec3(0.512, 0.069, 0.374),
        CANVAS,
    );
    for j in 0..6 {
        trim(
            b,
            Mat::Wood,
            p + Y * (0.062 * j as f32 + 0.054),
            w.with_y(0.024) + vec3(0.024, 0., 0.022),
            if j % 2 == 0 { CLAY } else { NUT },
        );
    }
    let handle = (0..=16)
        .map(|j| {
            let a = j as f32 * PI / 16.;
            p + Y * 0.167 + vec3(0., a.sin() * 0.73, a.cos() * 0.387)
        })
        .collect::<Vec<_>>();
    let g = b.buf(Mat::Wood, p);
    g.tint = BARK;
    g.tube(&handle, 0.046, 0.043, 7);
    g.tint = Vec3::ONE;
    for j in 0..6 {
        let q = p + vec3(
            -0.251 + 0.253 * (j % 3) as f32,
            0.568,
            if j < 3 { -0.107 } else { 0.115 },
        );
        let g = b.buf(Mat::Trim, p);
        g.tint = [WINE, SAFFRON, RED][j % 3];
        ball(g, q, 0.138);
        g.tint = Vec3::ONE;
        rod(
            b,
            Mat::Wood,
            q + Y * 0.119,
            q + Y * 0.182 + Z * 0.024,
            0.012,
            BARK,
        );
    }
}

fn sunshade(b: &mut Builder, p: Vec3, tone: Vec3) {
    let base = p.with_y(-0.072);
    turn(
        b,
        Mat::Stone,
        LIME,
        base,
        &[
            (0., -0.156),
            (0.427, -0.136),
            (0.411, 0.135),
            (0.263, 0.192),
            (0., 0.217),
        ],
        12,
    );
    let tip = base + Y * 3.814;
    tube(b, base, tip, 0.086, Mat::Wood, NUT);
    let shoulder = tip - Y * 0.348;
    let center = tip - Y * 0.095;
    const N: usize = 12;
    let mut parasol = Buf::default();
    for j in 0..N {
        let d = |u: f32| yaw_dir((j as f32 + u) * TAU / N as f32);
        let drape = |u: f32, v: f32| {
            let edge = (PI * u).sin();
            let y =
                v * v * 0.418 + v * (0.472 - 0.111 * edge) + v.powi(11) * (0.093 + 0.211 * edge);
            center + d(u) * 2.516 * v - Y * y
        };
        let spoke = drape(0., 0.951);
        rod(b, Mat::Wood, shoulder, spoke - Y * 0.019, 0.028, BARK);
        let c = if j % 2 == 0 { CANVAS } else { tone };
        parasol.tint = c;
        parasol.surface(6, 8, |u, v| drape(1. - u, v));
        parasol.tint = c.lerp(LIME, 0.43);
        parasol.surface(6, 2, |u, v| {
            drape(1. - u, 1.) - Y * v * (0.154 + 0.092 * (u * PI).sin())
        });
    }
    cast(b, Mat::Cloth, center, &parasol);
    turn(
        b,
        Mat::Gold,
        BRASS,
        tip,
        &[
            (0.086, -0.193),
            (0.149, -0.044),
            (0.071, 0.087),
            (0., 0.126),
        ],
        9,
    );
}

fn lounge(b: &mut Builder, p: Vec3, angle: f32, tone: Vec3) {
    let turn = Quat::from_rotation_y(angle);
    let at = |x: f32, y: f32, z: f32| p + turn * vec3(x, y, z);
    let mut rail = |c: Vec3, w: Vec3, r: f32, mat: Mat, color: Vec3| {
        let q = turn * Quat::from_rotation_x(r);
        angled(b, mat, c, w, q, color, 0.024f32.min(w.min_element() * 0.3));
        b.hull_at(
            Frame3 { at: c, rot: q },
            w - Vec3::splat(0.012),
            Surface::Wood,
        );
    };
    for x in [-0.474, 0.474] {
        for s in [-1., 1.] {
            rail(
                at(x, 0.129, s * 0.705),
                vec3(0.061, 0.312, 0.081),
                s * 0.212,
                Mat::Wood,
                BARK,
            )
        }
        rail(
            at(x, 0.282, 0.034),
            vec3(0.082, 0.067, 1.183),
            0.,
            Mat::Wood,
            NUT,
        );
        rail(
            at(x, 0.739, -0.823),
            vec3(0.077, 0.056, 0.682),
            0.674,
            Mat::Wood,
            NUT,
        );
    }
    rail(
        at(0., 0.309, 0.347),
        vec3(0.451, 0.068, 0.871),
        0.,
        Mat::Cloth,
        tone,
    );
    rail(
        at(0., 0.717, -0.842),
        vec3(0.457, 0.069, 0.657),
        0.674,
        Mat::Cloth,
        tone,
    );
    rail(
        at(0., 1.086, -1.112),
        vec3(0.404, 0.116, 0.18),
        0.674,
        Mat::Cloth,
        CREAM,
    );
    for k in 0..4 {
        angled(
            b,
            Mat::Cloth,
            at(0., 0.393, 0.578 + 0.169 * k as f32),
            vec3(0.438, 0.013, 0.053),
            turn,
            CANVAS,
            0.006,
        )
    }
}

fn picnic(b: &mut Builder) {
    let p = vec3(46.683, -0.054, 13.228);
    trim(b, Mat::Cloth, p, vec3(1.818, 0.019, 1.917), WINE);
    for j in -4..=4 {
        trim(
            b,
            Mat::Cloth,
            p + Y * 0.021 + X * (j as f32 * 0.417),
            vec3(0.118, 0.016, 1.91),
            LIME,
        );
        trim(
            b,
            Mat::Cloth,
            p + Y * 0.043 + Z * (j as f32 * 0.431),
            vec3(1.81, 0.015, 0.153),
            RED,
        );
        for i in -4..=4 {
            trim(
                b,
                Mat::Cloth,
                p + Y * 0.074 + X * (j as f32 * 0.417) + Z * (i as f32 * 0.431),
                vec3(0.106, 0.009, 0.14),
                CANVAS,
            )
        }
    }
    for s in [-1., 1.] {
        for j in -10..=10 {
            let a = p + X * (j as f32 * 0.171) + Z * 1.916 * s;
            rod(b, Mat::Cloth, a, a + Z * s * 0.154, 0.018, CREAM)
        }
    }
    basket(b, p + vec3(0.786, 0.108, 0.442));
    sunshade(b, p + vec3(1.672, 0., -0.671), WINE);
    lounge(b, p + vec3(-0.472, 0., 2.517), -2.127, BLUE);
    for j in 0..3 {
        let a = 0.781 + j as f32 * 0.326;
        let q = p + X * (0.58 - a) + Y * 0.117 + Z * 1.241;
        turn(
            b,
            Mat::Marble,
            LIME,
            q,
            &[
                (0., -0.042),
                (0.091, -0.041),
                (0.113, 0.163),
                (0.087, 0.153),
                (0.048, -0.022),
            ],
            9,
        );
        hoop(
            b,
            q + Y * 0.072 + Z * 0.116,
            X,
            0.047,
            0.015,
            Mat::Trim,
            SEA,
        )
    }
    for j in 0..7 {
        let a = j as f32 * 0.64;
        let p = p + vec3(2.47, -0.012, a - 2.);
        flowers(
            b,
            p,
            0.873,
            if j % 2 == 1 { WINE } else { SAFFRON },
            542 + j,
        );
    }
}

fn orchard_seat(b: &mut Builder) {
    let q = vec3(-13.066, 0., -25.492);
    block(b, Mat::Wood, q + Y * 0.253, vec3(1.948, 0.118, 0.549), NUT);
    for s in [-1., 1.] {
        block(
            b,
            Mat::Stone,
            q + X * s * 1.463 + Y * 0.051,
            vec3(0.229, 0.19, 0.397),
            LIME,
        );
        let p = q + X * s * 1.834 - Z * 0.484;
        block(b, Mat::Wood, p + Y * 0.578, vec3(0.092, 0.781, 0.112), PINE);
        stud(b, p + Y * 0.929 + Z * 0.113, Z, 0.071)
    }
    for j in 0..3 {
        block(
            b,
            Mat::Wood,
            q + Y * (0.572 + j as f32 * 0.284) - Z * 0.603,
            vec3(1.885, 0.112, 0.062),
            SEA,
        );
    }
    basket(b, q + vec3(-1.01, 0.386, 0.116));
    book(b, q + vec3(0.39, 0.409, 0.092));
    for j in 0..11 {
        let d = yaw_dir(PI * (0.5 + (j as f32 * 0.1)));
        flowers(
            b,
            q + d * vec3(2.826, 0., 1.371),
            1.108,
            if j % 2 == 1 { WINE } else { CREAM },
            281 + j,
        )
    }
}

pub(super) fn arrange(b: &mut Builder) {
    entrance(b);
    orchard_seat(b);
    picnic(b);
    let deck = vec3(-18.453, 0., 21.778);
    sunshade(b, deck, SEA);
    lounge(b, deck + vec3(0.543, 0., -1.232), 1.413, BLUE);
    lounge(b, deck + vec3(1.122, 0., 0.815), 1.831, SEA);
    let calm = vec3(13.487, 0., 26.917);
    lounge(b, calm, -1.836, WINE);
    for z in [18.8, 23.35] {
        let p = vec3(13.514, 0., z);
        for j in 0..4 {
            flowers(
                b,
                p + Z * (j as f32 * 0.672 - 0.953),
                1.29,
                vec3(0.556, 0.383, 0.854),
                541 + j,
            )
        }
    }
}
