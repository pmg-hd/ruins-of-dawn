//! First sight of the civic semaphore. The pressure board winds the
//! mechanism over the breach. A traveller coming the other way can
//! unlatch it from the quay. The fish survives a reload and a missed jump.
use super::super::{craft::fixtures::*, shapes::Buf};
use super::*;
use Flag::*;
use bells::{BRASS, IVORY, Motion, TEAL, WINE, moving};
use std::f32::consts::TAU;
const Y: Vec3 = Vec3::Y;
const AZURE: Vec3 = vec3(0.088, 0.321, 0.497);
const SEAL: Vec3 = vec3(0.086, 0.131, 0.196);

fn egret(b: &mut Builder, at: Vec3) {
    let mut m = Model::new();
    let g = part(&mut m, Mat::Marble, IVORY);
    g.tube(
        &[
            W * 0.821 - Y * 0.082,
            W * 0.386,
            Vec3::ZERO,
            E * 0.287,
            E * 0.45 + Y * 0.181,
            E * 0.339 + Y * 0.461,
            E * 0.341 + Y * 0.696,
            E * 0.473 + Y * 0.928,
            E * 0.662 + Y * 0.976,
        ],
        0.252,
        0.103,
        12,
    );
    ball(g, E * 0.622 + Y * 0.978, 0.221);
    ball(g, Vec3::ZERO, 0.309);
    let head = E * 0.622 + Y * 0.978;
    let c = part(&mut m, Mat::Trim, BRASS);
    c.tube(
        &[head + E * 0.133, head + E * 0.853 - Y * 0.036],
        0.123,
        0.009,
        8,
    );
    c.tube(&[Y * 0.048, Y * (-0.375)], 0.093, 0.056, 8);
    for s in [-1., 1.] {
        let root = head + N * s * 0.199 + E * 0.056;
        ball(part(&mut m, Mat::Cloth, SEAL), root, 0.055);
        ball(
            part(&mut m, Mat::Glow, BRASS),
            root + N * s * 0.041 + Y * 0.016,
            0.022,
        );
        let c = part(&mut m, Mat::Cloth, AZURE);
        c.tube(
            &[
                head + Y * 0.087 + N * s * 0.103,
                head + W * 0.481 + Y * 0.058 + N * s * 0.166,
                head + W * 0.72 - Y * 0.101 + N * s * 0.154,
            ],
            0.073,
            0.006,
            7,
        );
        c.tube(
            &[
                W * 0.112 + N * s * 0.095,
                W * 0.794 + N * s * 0.129,
                W * 1.224 - Y * 0.174 + N * s * 0.267,
            ],
            0.148,
            0.015,
            8,
        );
    }
    moving(b, at, Motion::Heron(0), m);
    for j in [-1, 1] {
        let mut wing = Model::new();
        let d = N * j as f32;
        let root = d * 0.181 + Y * 0.033;
        let high = E * 0.158 + Y * 0.314 + d * 0.646;
        for k in 0..8 {
            let u = k as f32 / 7.;
            let start = root.lerp(high, u);
            let end = high
                + d * (0.87 - 0.32 * (1. - u).powi(2))
                + W * (1.126 - u * 1.064)
                + Y * (0.193 + 0.43 * u);
            let c = part(&mut wing, Mat::Cloth, if k % 2 == 0 { AZURE } else { TEAL });
            c.tube(
                &[start, start.lerp(end, 0.491) + Y * 0.095, end],
                0.157,
                0.019,
                8,
            );
            let g = part(&mut wing, Mat::Gold, BRASS);
            g.tube(
                &[end.lerp(start, 0.126) + Y * 0.043, end + d * 0.044],
                0.049,
                0.009,
                6,
            )
        }
        part(&mut wing, Mat::Trim, BRASS).tube(
            &[root, high, high + d * 0.74 + Y * 0.534],
            0.121,
            0.031,
            8,
        );
        moving(b, at, Motion::Heron(-j), wing)
    }
}

fn heraldry(b: &mut Builder, q: Vec3) {
    let mut dark = Buf {
        tint: AZURE,
        ..Default::default()
    };
    let mut edge = Buf {
        tint: BRASS,
        ..Default::default()
    };
    dark.tube(&[q + N * 0.27, q], 1.357, 1.426, 30);
    ring(&mut edge, q + S * 0.066, S, 1.301, 0.114, 32);
    ring(&mut edge, q + S * 0.142, S, 1.592, 0.038, 28);
    for j in 0..22 {
        let a = j as f32 * TAU / 22.;
        let d = E * a.sin() + Y * a.cos();
        let p = q + S * 0.158 + d * 1.483;
        edge.tube(
            &[p, p + d * (if j % 2 == 0 { 0.412 } else { 0.236 })],
            0.117,
            0.026,
            7,
        )
    }
    cast(b, Mat::Tiles, q, &dark);
    cast(b, Mat::Gold, q, &edge);
    bells::emblem(b, q + S * 0.263, 0, 1.566)
}

// The second grille reaches the canal bed. Diving under the bridge
// is another valid exit once the board has raised both leaves.
fn water_gate(b: &mut Builder, quay: Vec3) {
    let p = quay + W * 6.053;
    let mut grille = Model::new();
    for k in -8..=8 {
        let axis = E * k as f32 * 0.346;
        box_at(
            &mut grille,
            Mat::Trim,
            axis,
            vec3(0.044, 2.975, 0.081),
            SEAL,
        );
        if k % 2 == 0 {
            part(&mut grille, Mat::Gold, BRASS).tube(
                &[axis - Y * 2.696, axis - Y * 2.96],
                0.112,
                0.014,
                7,
            )
        }
    }
    for y in [-2.719, -0.543, 2.692] {
        box_at(
            &mut grille,
            Mat::Wood,
            Y * y,
            vec3(2.936, 0.126, 0.119),
            TEAL,
        )
    }
    district::lift(
        b,
        grille,
        p + Y * 0.607,
        vec3(2.918, 2.983, 0.127),
        Y * 5.641,
        QuayBird,
        1.668,
    );
    for x in [2.132, 7.855] {
        let pillar = p.with_x(x);
        carver::block(
            b,
            Mat::Stone,
            pillar + Y * 1.689,
            vec3(0.253, 4.208, 0.325),
            IVORY,
        );
        for y in [-0.331, 1.922, 5.893] {
            carver::block(
                b,
                Mat::Tiles,
                pillar + Y * y,
                vec3(0.318, 0.174, 0.519),
                TEAL,
            );
        }
    }
    let o = p + Y * 2.087;
    carver::arch(b, o, S, 2.687, 0.792, 0.364, IVORY);
    carver::block(b, Mat::Trim, p + Y * 5.576, vec3(3.057, 0.579, 0.361), TEAL);
    carver::block(
        b,
        Mat::Stone,
        p + Y * 6.234,
        vec3(3.184, 0.124, 0.544),
        IVORY,
    );
    for y in [4.294, 4.8] {
        for a in [-1., 1.] {
            let c = p + E * a * (if y > 4.5 { 1.88 } else { 2.342 }) + Y * y;
            carver::block(
                b,
                Mat::Wood,
                c,
                vec3(if y > 4.5 { 0.881 } else { 0.486 }, 0.382, 0.198),
                TEAL,
            );
        }
    }
    for j in -3..=3 {
        let at = p + Y * 5.537 + E * j as f32 * 0.771 + S * 0.382;
        let mut stars = Buf {
            tint: BRASS,
            ..Default::default()
        };
        ring(&mut stars, at, N, 0.199, 0.046, 10);
        cast(b, Mat::Gold, at, &stars)
    }
}

pub(super) fn build(b: &mut Builder) {
    let c = vec3(11., 0., 28.433);
    let top = vec3(12.37, 3.802, 16.75);
    water_gate(b, c);
    // House for the two rising grilles. The solid continuous drum
    // encloses the counterweights even when the sluice is shut.
    let house = c + W * 2.957;
    carver::block(
        b,
        Mat::Plaster,
        house + Y * 9.593,
        vec3(6.119, 3.535, 0.887),
        WINE,
    );
    carver::block(
        b,
        Mat::Stone,
        house + Y * 12.957,
        vec3(6.257, 0.226, 1.042),
        IVORY,
    );
    roof(
        b,
        vec2(1.94, 27.543),
        vec2(14.138, 29.326),
        13.129,
        0.389,
        0.781,
    );
    for side in [N, S] {
        for x in [4.713, 8.219, 11.841] {
            carver::light(
                b,
                house.with_x(x) + Y * 8.952 + side * 0.894,
                side,
                1.019,
                1.753,
                true,
            )
        }
    }
    egret(b, top);
    tube(b, top - Y * 0.42, top - Y * 0.31, 0.391, Mat::Trim, BRASS);
    let mut rim = Buf {
        tint: BRASS,
        ..Default::default()
    };
    for p in [top + E * 1.254 + Y * 1.441, c + E * 2.625 + Y * 6.327] {
        rim.tube(&[p - W * 0.279, p + W * 0.163], 0.557, 0.511, 18);
        ring(&mut rim, p - E * 0.174, E, 0.461, 0.086, 20);
    }
    cast(b, Mat::Gold, top, &rim);
    let a = top + E * 1.249 + Y * 1.984;
    let end = c + E * 2.626 + Y * 6.861;
    bells::stripe(b, top + E * 1.274 - Y * 0.218, a - Y * 0.188, 0.063);
    bells::stripe(b, a, end, 0.072);
    for s in [-1., 1.] {
        let p = c + E * 2.673 * s;
        solid(
            b,
            Mat::Marble,
            p + Y * 3.691,
            vec3(0.317, 3.827, 0.364),
            IVORY,
        );
        for (h, r) in [
            (0.11, 0.529),
            (0.437, 0.418),
            (3.638, 0.371),
            (4.124, 0.446),
            (6.436, 0.499),
        ] {
            solid(b, Mat::Tiles, p + Y * h, vec3(r, 0.121, r + 0.091), TEAL);
        }
        tube(
            b,
            p + Y * 1.184 + S * 0.439,
            p + Y * 3.644 + S * 0.439,
            0.182,
            Mat::Trim,
            BRASS,
        );
        let q = p + S * 0.544;
        wall_lamp(b, q + Y * 2.184, S);
        lamp(
            b,
            q + Y * 2.561 + S * 1.066,
            vec3(2.586, 1.282, 0.394),
            5.83,
        );
    }
    solid(b, Mat::Wood, c + Y * 5.289, vec3(3.279, 1.342, 0.407), WINE);
    solid(
        b,
        Mat::Tiles,
        c + Y * 6.806,
        vec3(3.302, 0.127, 0.644),
        TEAL,
    );
    let q = c + Y * 4.886 + S * 0.633;
    heraldry(b, q);
    let mut bars = Model::new();
    for j in -7..=7 {
        let at = E * j as f32 * 0.319;
        box_at(&mut bars, Mat::Trim, at, vec3(0.042, 1.986, 0.061), SEAL);
        part(&mut bars, Mat::Cloth, WINE).tube(&[at - Y * 1.789, at - Y * 1.982], 0.136, 0.023, 6);
    }
    for y in [-1.684, 0.46, 1.791] {
        box_at(&mut bars, Mat::Wood, Y * y, vec3(2.454, 0.105, 0.099), TEAL);
        for j in -3..=3 {
            rivet(
                part(&mut bars, Mat::Gold, BRASS),
                E * j as f32 * 0.638 + Y * y + S * 0.115,
                S,
                0.073,
            )
        }
    }
    district::lift(
        b,
        bars,
        c + Y * 1.979,
        vec3(2.485, 1.991, 0.114),
        Y * 4.32,
        QuayBird,
        1.51,
    );
    // One pull on each side. The far cord also serves old expeditions.
    for d in [N, S] {
        let start = c + E * 2.056 + d * 1.137;
        let ring_at = start + Y * 1.444;
        bells::stripe(b, ring_at + Y * 0.285, start + Y * 4.61, 0.054);
        b.hull(
            start + vec3(-0.05, 1.689, -0.05),
            start + vec3(0.05, 4.612, 0.05),
            Surface::Wood,
        );
        let mut handle = Buf {
            tint: BRASS,
            ..Default::default()
        };
        ring(&mut handle, ring_at, N, 0.287, 0.065, 14);
        cast(b, Mat::Gold, ring_at, &handle);
        b.usable(UseKind::Port(Control::CallBird), start, d, true);
    }
    b.level.camera_hints.push(crate::world::CameraHint {
        min: vec3(8.01, -0.19, 10.053),
        max: vec3(13.94, 1.54, 19.764),
        dir: vec3(0., 0.147, 1.),
        dist: 6.89,
        fov: 1.226,
    });
}
