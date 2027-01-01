//! The flood took the street of ovens, not the alcoves above the flood line.
//! A pair of the same blue corn ears can be seen through both arches.
use super::*;
use grove::{fallvine, spray};
use houses::{DEEP, HEAT, LIGHT, WATER, lantern, urn};
use sculpture::{blade, oval};
const CLAY: Vec3 = vec3(0.962, 0.486, 0.219);
const DARK: Vec3 = vec3(0.296, 0.147, 0.098);
const BEAN: Vec3 = vec3(0.698, 0.198, 0.086);

fn ear(g: &mut Buf, p: Vec3, d: Vec3, scale: f32) {
    let x = Y.cross(d);
    for s in [-1., 1.] {
        let base = p - x * s * 0.107 * scale;
        let end = base + x * s * 0.473 * scale + Y * 2.214 * scale;
        let stem = base.lerp(end, 0.476) + d * 0.163 * scale;
        g.strut(&[base, stem, end], 0.068 * scale, 0.056 * scale, 7);
        for j in 0..4 {
            let q = stem.lerp(end, j as f32 * 0.248);
            for sign in [-1., 1.] {
                let v = ((s * 0.134 + sign * 0.242) * x + Y * 0.418) * scale;
                blade(g, q, q + v, d, 0.134 * scale, 0.137 * scale)
            }
        }
        blade(
            g,
            base,
            stem + x * s * 0.513 * scale - Y * 0.197 * scale,
            d,
            0.19 * scale,
            0.111 * scale,
        )
    }
}

fn loaves(b: &mut Builder, p: Vec3, d: Vec3, seed: i32) {
    let x = Y.cross(d);
    let mut g = Buf {
        tint: CLAY,
        ..Default::default()
    };
    for j in 0..5 {
        let a = p + x * (j as f32 - 2.) * 0.618;
        let yaw = 0.497 * terrain::hash(j, seed, 16) - 0.247;
        let r = Quat::from_rotation_y(dir_yaw(d) + yaw);
        g.tint = CLAY.lerp(LIME, 0.497 * terrain::hash(j, seed, 19));
        oval(&mut g, a + Y * 0.129, vec3(0.28, 0.228, 0.583), r, 9);
        g.tint = BEAN;
        for k in [-1., 0., 1.] {
            let mid = a + Y * (0.352 - 0.023 * k * k) + r * Z * 0.223 * k;
            let edge = r * (X * 0.164 - Z * 0.091);
            g.tube(
                &[
                    mid - edge - Y * 0.052,
                    mid + Y * 0.002,
                    mid + edge - Y * 0.047,
                ],
                0.027,
                0.011,
                6,
            )
        }
    }
    cast(b, Mat::Marble, p, &g)
}

fn hearth(b: &mut Builder, p: Vec3, d: Vec3, i: i32) {
    let x = Y.cross(d);
    let mut g = Buf {
        tint: CLAY,
        ..Default::default()
    };
    // Two layers of baked brick. A few missing teeth expose the hot edge.
    for j in 0..11 {
        let a = PI * (j as f32 + 0.5) / 11.;
        let u = x * a.cos() + Y * a.sin();
        let rot = Quat::from_mat3(&Mat3::from_cols(u, d.cross(u), d));
        g.tint = CLAY.lerp(BEAN, terrain::hash(j, i, 25) * 0.802);
        let q = p + u * 2.321;
        g.bevel_box(
            Frame3 { at: q, rot },
            vec3(0.479, 0.296, 0.453 + terrain::hash(j, i, 27) * 0.097),
            0.056,
        );
    }
    for s in [-1., 1.] {
        for j in 0..3 {
            let q = p + x * s * 2.342 - Y * (0.226 + j as f32 * 0.474);
            g.tint = if j == 1 { LIME } else { BEAN };
            g.bevel_box(Frame3::yaw(q, dir_yaw(d)), vec3(0.456, 0.219, 0.514), 0.045);
        }
    }
    cast(b, Mat::Stone, p, &g);
    let mut edge = Buf {
        tint: INK,
        ..Default::default()
    };
    edge.arch(
        Frame3::yaw(p - d * 0.169, dir_yaw(d)),
        3.669,
        0.319,
        0.936,
        0.,
        PI,
    );
    cast(b, Mat::Trim, p, &edge);
    let mut soot = Buf {
        tint: DARK,
        ..Default::default()
    };
    soot.arch(
        Frame3::yaw(p - d * 0.217, dir_yaw(d)),
        0.14,
        1.698,
        0.292,
        0.,
        PI,
    );
    cast(b, Mat::Rock, p, &soot);
    solid(
        b,
        Mat::Wood,
        p - d * 0.186 - Y * 0.682,
        vec3(1.917, 0.721, 0.168),
        DARK,
    );
    let board = p - Y * 1.274 + d * 0.354;
    solid(b, Mat::StoneDeep, board, vec3(2.941, 0.216, 1.051), MOSS);
    for sign in [-1., 1.] {
        let q = board + x * sign * 2.428;
        girder(
            b,
            q - Y * 0.893 - d * 0.896,
            q + d * 0.499 - Y * 0.171,
            0.172,
            0.179,
            Mat::Wood,
            LIME,
        )
    }
    let mut g = Buf {
        tint: BRASS,
        ..Default::default()
    };
    let lip = p + Y * 2.246 + d * 0.743;
    ring(&mut g, lip, d, 0.623, 0.091, 13);
    tube(b, lip - d * 0.742, lip, 0.601, Mat::Tiles, WATER);
    ear(&mut g, lip + d * 0.051 - Y * 0.493, d, 0.393);
    for j in -4..=4 {
        let a = p + x * (j as f32 * 0.351) + d * 0.254;
        let h = (2.956 - (j as f32 * 0.351).powi(2)).sqrt();
        g.tube(&[a - Y * 1.228, a + Y * h], 0.071, 0.069, 6);
    }
    cast(b, Mat::Gold, p, &g);
    loaves(b, board + d * 0.359 + Y * 0.208, d, i);
    let mut fire = Buf {
        tint: COPPER,
        ..Default::default()
    };
    for j in -3..=3 {
        let a = p + x * (j as f32 * 0.372) - Y * 0.919 + d * 0.128;
        let h = 0.978 + terrain::hash(j + 7, i, 9) * 1.146;
        blade(
            &mut fire,
            a,
            a + Y * h + x * (j as f32 * 0.117),
            d,
            0.242,
            0.063,
        )
    }
    cast(b, Mat::Ember, p, &fire);
    lamp(b, p + d * 0.981, vec3(4.24, 1.071, 0.27), 5.961)
}

fn flue(b: &mut Builder, p: Vec3, h: f32) {
    let mut g = Buf {
        tint: BEAN,
        ..Default::default()
    };
    let top = p + Y * h;
    g.lathe(
        Frame3::at(p),
        &[
            (2.14, -0.658),
            (2.097, 2.011),
            (1.127, 4.626),
            (1.083, h - 1.729),
            (1.472, h - 1.484),
            (1.396, h - 0.449),
            (1.647, h - 0.373),
            (1.577, h),
            (1.037, h - 0.041),
            (0.831, h - 0.21),
            (0., h - 1.546),
        ],
        11,
        false,
    );
    cast(b, Mat::Stone, p, &g);
    for (at, r) in [
        (p + Y * 4.623, 1.318),
        (top - Y * 1.47, 1.659),
        (top - Y * 0.543, 1.423),
    ] {
        tube(b, at - Y * 0.123, at + Y * 0.174, r, Mat::Tiles, DEEP)
    }
    let mut basket = Buf {
        tint: BRASS,
        ..Default::default()
    };
    for j in 0..8 {
        let a = TAU * j as f32 / 8.;
        let v = vec3(a.sin(), 0., a.cos());
        let q = top + v * 1.281;
        basket.tube(
            &[q - Y * 0.291, q + Y * 0.744, top + Y * 1.959],
            0.086,
            0.079,
            7,
        );
    }
    ring(&mut basket, top + Y * 0.849, Y, 1.26, 0.074, 14);
    cast(b, Mat::Gold, top, &basket)
}

fn passage(b: &mut Builder, p: Vec3, d: Vec3, kind: i32) {
    let mut shell = Buf {
        tint: CLAY,
        ..Default::default()
    };
    let mut edge = Buf {
        tint: BRASS,
        ..Default::default()
    };
    let mut paint = Buf {
        tint: DEEP,
        ..Default::default()
    };
    let x = Y.cross(d);
    let yaw = dir_yaw(d);
    // A continuous masonry band spans the two ovens. The figures in the
    // centre turn back down into the water in the direction of travel.
    solid(
        b,
        Mat::Plaster,
        p - d * 0.487 + Y * 0.53,
        vec3(15.275, 3.849, 0.722),
        CLAY,
    );
    solid(
        b,
        Mat::Tiles,
        p + Y * 4.037,
        vec3(15.893, 0.213, 0.873),
        INK,
    );
    solid(
        b,
        Mat::Trim,
        p + Y * 3.658,
        vec3(15.482, 0.127, 0.713),
        MINT,
    );
    for (j, s) in [-1., 1.].into_iter().enumerate() {
        hearth(
            b,
            p + x * s * 8.029 + d * 0.358 - Y * 0.672,
            d,
            j as i32 + kind * 5,
        );
        let foot = p + x * s * 12.672 + d * 0.238;
        tube(
            b,
            foot - Y * 7.121,
            foot + Y * 4.961,
            0.991,
            Mat::Rock,
            LIME,
        );
        for h in [-4.52, -2.117, 1.923, 3.041] {
            ring(&mut edge, foot + Y * h, Y, 1.042, 0.11, 13)
        }
        let chain = p + x * s * 4.748 + d * 1.411 + Y * 0.617;
        girder(
            b,
            chain - d * 1.937 + Y * 2.918,
            chain + d * 0.469 + Y * 2.918,
            0.124,
            0.194,
            Mat::Wood,
            DARK,
        );
        lantern(b, chain, 2.943, true);
        fallvine(
            b,
            p + x * s * 13.328 + Y * 4.717 + d * 0.931,
            4.997 + 1.717 * s,
            d,
            kind * 11 + j as i32,
        );
        fallvine(
            b,
            p + x * s * 11.831 + Y * 4.211 + d * 1.088,
            3.697 - 1.017 * s,
            d,
            kind * 17 + j as i32,
        );
        let tile = p + x * s * 3.392;
        tube(
            b,
            tile - Y * 6.602,
            tile - Y * 0.064,
            0.498,
            Mat::Tiles,
            WATER,
        );
        // Under the arch the same short bars catch light even in
        // silhouette against the opposite flight.
        for h in [-5.178, -4.719, -4.321] {
            ring(&mut edge, tile + Y * h, Y, 0.493, 0.082, 13)
        }
    }
    let vault = p + d * 0.293 - Y * 0.876;
    shell.arch(Frame3::yaw(vault, yaw), 6.726, 0.74, 1.011, 0., PI);
    edge.arch(
        Frame3::yaw(vault + d * 0.427, yaw),
        6.936,
        0.316,
        0.294,
        0.,
        PI,
    );
    paint.arch(
        Frame3::yaw(vault - d * 0.424, yaw),
        0.07,
        3.373,
        0.998,
        0.,
        PI,
    );
    solid(
        b,
        Mat::Tiles,
        vault - d * 0.243 - Y * 1.673,
        vec3(3.327, 1.873, 0.524),
        DEEP,
    );
    let shield = vault + d * 0.622 + Y * 0.37;
    ring(&mut edge, shield, d, 1.427, 0.148, 23);
    ear(&mut edge, shield - Y * 0.966, d, 0.819);
    let plate = shield - d * 0.223 - Y * 2.463;
    let mut crest = Buf {
        tint: BRASS,
        ..Default::default()
    };
    for sign in [-1., 1.] {
        let start = plate + x * 1.626 * sign;
        let toward = x * sign;
        crest.tube(
            &[
                start + toward * 0.671 + Y * 0.721,
                start + toward * 0.479,
                start - Y * 0.77,
                start - toward * 0.657 - Y * 1.2,
            ],
            0.114,
            0.077,
            7,
        );
        for j in 0..4 {
            let base = start + toward * (0.554 - j as f32 * 0.284) + Y * (0.119 - j as f32 * 0.386);
            blade(
                &mut crest,
                base,
                base + toward * 0.559 - Y * 0.458,
                d,
                0.157,
                0.089,
            )
        }
    }
    if d.z < 0. {
        for j in 0..3 {
            let at = plate - Y * (j as f32 * 0.502);
            let tip = at - Y * 0.248;
            crest.tube(&[at - x * 0.519, tip, at + x * 0.521], 0.096, 0.079, 7);
            ball(b.buf(Mat::Glow, p), tip + d * 0.096, 0.077)
        }
    } else {
        mechanisms::glyph(&mut crest, plate - Y * 0.536, d, 0, 0.664)
    }
    cast(b, Mat::Gold, p, &crest);
    for i in -8..=8 {
        let tile = p + x * (i as f32 * 1.724) + Y * 3.061 + d * 0.362;
        let f = Frame3 {
            at: tile,
            rot: Quat::from_rotation_y(yaw) * Quat::from_rotation_z(PI * 0.25),
        };
        if i % 2 == 0 {
            paint.bevel_box(f, vec3(0.307, 0.311, 0.124), 0.037)
        } else {
            edge.bevel_box(f, vec3(0.347, 0.345, 0.127), 0.053)
        }
    }
    cast(b, Mat::Stone, p, &shell);
    cast(b, Mat::Gold, p, &edge);
    cast(b, Mat::Tiles, p, &paint);
    lamp(b, p + d * 1.761 - Y * 2.764, vec3(0.116, 2.619, 3.17), 6.91)
}

fn street(b: &mut Builder) {
    let centre = vec3(126., 9.488, -24.15);
    for (i, d) in [Z, -Z].into_iter().enumerate() {
        passage(b, centre + d * 5.849, d, i as i32);
        flue(
            b,
            centre + X * d.z * 9.46 + Y * 4.387 - Z * 0.589,
            if i == 0 { 10.131 } else { 13.893 },
        );
        let side = Y.cross(d);
        for s in [-1., 1.] {
            let q = vec3(126., 5.01, -24.) + side * s * 9.79 + d * 14.794;
            urn(
                b,
                q,
                1.48,
                if s > 0. { HEAT } else { WATER },
                769 + i as i32,
            );
            if s > 0. {
                let at = q + side * 1.437 + d * 0.422;
                urn(b, at, 0.684, LIGHT, 0);
                spray(b, at + Y * 0.662, 0.618, 39);
            }
        }
    }
    houses::roof(b, centre + Y * 4.679, Z, 15.378, 6.948, DEEP);
    for s in [-1., 1.] {
        let origin = vec3(126., -3.666, -24.15 + s * 7.126);
        let mut trim = Buf {
            tint: BRASS,
            ..Default::default()
        };
        for i in 0..15 {
            let angle = PI * (i as f32 + 0.5) / 15.;
            let out = X * angle.cos() + Y * angle.sin();
            let line = Y * angle.cos() - X * angle.sin();
            let gem = origin + out * 5.879;
            let a = gem + Z * 0.053 * s;
            trim.tube(&[a - Z * s * 0.721, a + Z * s * 0.178], 0.112, 0.091, 7);
            blade(
                &mut trim,
                a - line * 0.449,
                a + line * 0.448,
                Z * s,
                0.281,
                0.134,
            );
            if i % 2 == 1 {
                let eye = a + Z * 0.173 * s;
                oval(&mut trim, eye, vec3(0.191, 0.192, 0.143), Quat::IDENTITY, 8);
                ball(b.buf(Mat::Glow, a), eye + Z * s * 0.127, 0.084)
            }
        }
        for x in [-1., 1.] {
            let plinth = origin + X * 6.278 * x + Z * s * 0.36;
            tube(
                b,
                plinth - Y * 4.656,
                plinth + Y * 2.446,
                0.681,
                Mat::Tiles,
                MINT,
            );
            for y in [-3.773, -3.329, -0.19, 0.141, 1.917] {
                ring(&mut trim, plinth + Y * y, Y, 0.748, 0.113, 12)
            }
            let bunch = plinth + X * 1.089 * x + Z * 0.881 * s - Y * 4.497;
            spray(b, bunch, 2.26, 83 + (s * 4. + x) as i32);
            let step = plinth + Z * s * 1.737 - Y * 2.373 - X * x;
            ear(&mut trim, step, Z * s, 0.987);
            let stem = step + Y * 0.042;
            trim.tube(&[stem, stem - Z * s * 1.87], 0.113, 0.107, 7);
            lamp(
                b,
                step + X * 1.294 * x + Z * s * 0.571,
                vec3(2.883, 1.847, 0.51),
                6.224,
            )
        }
        cast(b, Mat::Gold, origin, &trim)
    }
    // Recesses in the drowned wall hold old water jars. The central
    // lane between them is wide enough to turn round in the current.
    for i in 0..6 {
        let x = if i % 2 == 0 { -7.364 } else { 8.209 };
        let at = vec3(126. + x, -8.21, -32.763 + 3.721 * i as f32);
        urn(b, at, 1.238 + 0.19 * (i % 3) as f32, WATER, i + 9);
        urn(b, at + X * 1.464 + Z * 0.673, 0.778, HEAT, 0);
        let mut chain = Buf {
            tint: BRASS,
            ..Default::default()
        };
        for j in 0..4 {
            let pos = at
                .with_y(1.571 - 0.362 * j as f32)
                .with_z(-28.879 + 1.781 * i as f32);
            ring(
                &mut chain,
                pos,
                if j % 2 == 0 { X } else { Z },
                0.233,
                0.062,
                9,
            );
        }
        cast(b, Mat::Gold, at, &chain)
    }
}

pub(super) fn build(b: &mut Builder) {
    street(b)
}
