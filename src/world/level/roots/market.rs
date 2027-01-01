//! A dye street under the drying lines, two stone cisterns and the races
//! from the wheel house. Each strip is cut and folded over its own rail.
use super::*;
use grove::{fallvine, spray};
use houses::{DEEP, HEAT, LIGHT, WATER, lantern, urn};
use sculpture::{blade, oval};
const INDIGO: Vec3 = vec3(0.174, 0.352, 0.848);
const RUBY: Vec3 = vec3(0.786, 0.144, 0.167);
const CURRY: Vec3 = vec3(0.984, 0.573, 0.157);
const TONES: [Vec3; 6] = [RUBY, CURRY, MINT, INDIGO, HEAT, LIGHT];

/// Folded goods and a line of tassels. The pigment changes along the
/// weave, including the over-dyed hem. No sheets occupy the same plane.
pub(super) fn cloth(b: &mut Builder, p: Vec3, d: Vec3, w: f32, h: f32, k: usize) {
    let x = Y.cross(d);
    let phase = k as f32 * 1.127;
    let at = |u: f32, t: f32| {
        let fold = TAU * (u * 3. + 0.116 * t) + phase;
        let v = t * h;
        let s = 0.179 * (u * PI).sin() + 0.072 * fold.sin() * t;
        let f = (0.73 * fold.cos() + 0.198 * (2. * fold).sin()) * (0.112 + t * 0.113);
        let bend = (t * PI * 0.877).sin() * 0.288 * h.sqrt();
        p + x * ((u - 0.5) * w + t * t * 0.103) - Y * (v + s) + d * (bend + f + 0.09)
    };
    let g = b.buf(Mat::Cloth, p);
    let color = TONES[k % 6];
    let mut from = 0.;
    for (to, dye, n) in [
        (0.131, color * 0.723, 2),
        (0.169, LIME, 1),
        (0.671, color, 6),
        (0.749, color * 0.81, 1),
        (0.829, LIME, 1),
        (0.923, color, 2),
        (1., color * 0.659, 2),
    ] {
        g.tint = dye;
        g.surface(20, n, |u, v| at(1. - u, from + v * (to - from)));
        from = to;
    }
    g.tint = LIME;
    for u in [0.087, 0.296, 0.501, 0.736, 0.927] {
        let a = at(u, 1.);
        g.tube(
            &[a, a - Y * 0.213 + d * 0.013, a - Y * 0.349],
            0.03,
            0.069,
            6,
        );
        let top = at(u, 0.);
        g.tube(
            &[
                top,
                top + Y * 0.218 - d * 0.083,
                top - d * 0.219 - Y * 0.163,
            ],
            0.039,
            0.034,
            6,
        )
    }
    g.tint = Vec3::ONE;
}

fn line(b: &mut Builder, at: Vec3, d: Vec3, n: usize, w: f32, seed: i32) {
    let x = Y.cross(d);
    let length = w * n as f32 * 0.5;
    let p = at + Y * 8.243;
    let mut gold = Buf {
        tint: BRASS,
        ..Default::default()
    };
    for s in [-1., 1.] {
        let q = p + x * length * s;
        tube(b, q - Y * 8.664, q + Y * 0.898, 0.239, Mat::Wood, LIME);
        tube(b, q - Y * 8.731, q - Y * 6.943, 0.388, Mat::Tiles, DEEP);
        girder(
            b,
            q - Y * 1.657,
            q - x * 1.227 * s,
            0.118,
            0.163,
            Mat::Wood,
            MOSS,
        );
        let cap = q + Y * 0.796;
        oval(&mut gold, cap, vec3(0.367, 0.519, 0.364), Quat::IDENTITY, 9);
        for h in [-1.842, -0.593, 0.414] {
            ring(&mut gold, q + Y * h, Y, 0.279, 0.073, 10)
        }
    }
    cast(b, Mat::Gold, p, &gold);
    let end = x * (length + 0.459);
    tube(b, p - end, p + end, 0.146, Mat::Wood, MOSS);
    for i in 0..n {
        let v = terrain::hash(i as i32, 138, seed);
        let q = p + x * (w * (i as f32 + 0.5) - length);
        let k = i + seed as usize;
        if k % 6 == 2 {
            lantern(b, q - Y * 2.178, 2.217, true)
        } else {
            cloth(b, q, d, w * (0.827 + v * 0.139), 2.417 + 1.192 * v, k)
        }
    }
}

fn vat(b: &mut Builder, p: Vec3, k: usize) {
    let mut tub = Buf {
        tint: LIGHT,
        ..Default::default()
    };
    let mut metal = Buf {
        tint: BRASS,
        ..Default::default()
    };
    let mut dye = Buf {
        tint: TONES[k % 6],
        ..Default::default()
    };
    tub.lathe(
        Frame3::at(p),
        &[
            (0., -0.147),
            (1.079, -0.154),
            (1.333, 0.362),
            (1.519, 1.393),
            (1.36, 1.451),
            (1.28, 1.391),
            (0.98, 0.224),
            (0., 0.187),
        ],
        15,
        false,
    );
    for (h, r) in [(0.362, 1.329), (1.211, 1.51)] {
        ring(&mut metal, p + Y * h, Y, r, 0.084, 15)
    }
    oval(
        &mut dye,
        p + Y * 1.176,
        vec3(1.284, 0.039, 1.282),
        Quat::IDENTITY,
        16,
    );
    let stick = p + X * 0.336 + Y * 0.674;
    let end = stick + vec3(-1.491, 2.561, 0.793);
    tub.tube(&[stick, end], 0.083, 0.088, 8);
    let cloth = p + Y * 1.317;
    dye.surface(14, 14, |u, v| {
        let a = PI * (2. * u - 1.);
        let outer = v * 1.747;
        cloth
            + X * (u - 0.5) * 1.163
            + Z * (0.23 + outer.min(1.352))
            + Y * (0.262 * (v * 3.11).sin() + 0.072 * (3. * a).sin() - (v - 0.821).max(0.) * 4.496)
    });
    for j in 0..4 {
        let a = j as f32 * 2.418;
        let q = p + vec3(a.sin(), 1.236, a.cos()) * vec3(0.832, 1., 0.872);
        ring(&mut metal, q, Y, 0.061 + j as f32 * 0.047, 0.022, 11)
    }
    cast(b, Mat::Wood, p, &tub);
    cast(b, Mat::Gold, p, &metal);
    cast(b, Mat::Cloth, p, &dye);
}

fn dyers(b: &mut Builder) {
    line(b, vec3(43.679, 11., -21.648), Z, 3, 2.469, 31);
    line(b, vec3(43.733, 11., -34.271), -Z, 3, 2.447, 19);
    // No rail crosses the higher jumping line. The lower path looks
    // back through the wet goods to the alternate stairs at the turning.
    line(b, vec3(55.69, 11., -42.721), -X, 4, 2.413, 29);
    line(b, vec3(78.325, 11., -33.069), X, 3, 2.268, 45);
    for (j, q) in [
        vec3(45.989, 11., -15.36),
        vec3(41.173, 11., -23.944),
        vec3(45.824, 11., -30.716),
        vec3(58.133, 11., -34.518),
        vec3(74.238, 11., -48.981),
        vec3(77.713, 11., -52.613),
    ]
    .into_iter()
    .enumerate()
    {
        vat(b, q, j)
    }
    steps::plot(b, [48.34, 55.112], [-27.137, -6.384], 11., Mat::PavingDeep);
    // Bolts of cloth stand ready under the shop window.
    for i in 0..7 {
        let u = i as f32;
        let p = vec3(50.614 - u.sin() * 0.117, 11.586, -11.47 - u * 1.26);
        tube(
            b,
            p - Z * 0.469,
            p + Z * 0.483,
            0.603,
            Mat::Cloth,
            TONES[(i + 2) % 6],
        );
        tube(b, p - Z * 0.567, p + Z * 0.57, 0.126, Mat::Wood, BRASS);
        let q = p + Z * 0.476;
        let mut edge = Buf {
            tint: LIME,
            ..Default::default()
        };
        let path = (0..37)
            .map(|j| {
                let a = j as f32 * 0.486;
                q + (Y * a.cos() + X * a.sin()) * (0.153 + 0.02 * a) + Z * 0.037
            })
            .collect::<Vec<_>>();
        edge.tube(&path, 0.034, 0.029, 6);
        cast(b, Mat::Cloth, q, &edge)
    }
}

// The same double conduit serves three troughs at the yard and four at
// the head race. Its overflow is visible behind the two stone lips.
fn head(b: &mut Builder, p: Vec3, high: bool) {
    let q = p + Z * 10.507;
    let r = if high { 10.884 } else { 9.991 };
    let t = q + Y * r;
    let mut gold = Buf {
        tint: BRASS,
        ..Default::default()
    };
    let mut green = Buf {
        tint: DEEP,
        ..Default::default()
    };
    let mut wing = Buf {
        tint: if high { HEAT } else { WATER },
        ..Default::default()
    };
    for s in [-1., 1.] {
        let flank = q + X * 7.982 * s + Z * 1.74;
        let hi = flank + Y * (r + 0.424);
        let base = flank.with_y(-32.913);
        solid(
            b,
            Mat::Rock,
            (flank + base) * 0.5,
            vec3(1.247, (flank.y - base.y) * 0.5 - 0.077, 1.87),
            MOSS,
        );
        solid(
            b,
            Mat::Stone,
            flank + Y * (r / 2.),
            vec3(1.044, r / 2. + 0.318, 1.289),
            LIME,
        );
        for v in [0.297, 1.128, r - 2.147, r - 0.871] {
            solid(
                b,
                Mat::Tiles,
                flank + Y * v,
                vec3(1.339, 0.253, 1.488),
                MOSS,
            );
        }
        let snake = flank - Z * 1.756;
        let bend = snake + Y * r;
        let end = t + X * s * 2.442 + Y * 0.151 - Z * 0.603;
        let path = [
            snake - Y * 0.134,
            snake + Y * 2.91 + X * s * 0.649,
            bend - Y * 2.31 - X * s * 0.317,
            bend - X * s * 0.194,
            bend - X * s * 1.131 + Y * 0.459,
            end,
        ];
        green.tube(&path, 0.743, 0.263, 10);
        gold.tube(&path.map(|a| a - Z * 0.36 - X * s * 0.246), 0.301, 0.073, 8);
        let g = hi - Z * 2.793;
        girder(
            b,
            hi + Z * 0.541,
            g - Z * 0.421,
            0.226,
            0.291,
            Mat::Wood,
            LIME,
        );
        lantern(b, g - Y * 2.257, 2.296, true);
        fallvine(b, hi - Z * 1.59, 2.904 + 0.742 * s, -Z, 732 + s as i32);
        for j in 0..6 {
            let u = j as f32 / 5.;
            let root = bend - Y * (0.271 + u * 1.357) + Z * 0.147;
            let tip = root + Y * (2.841 - 1.642 * u) + X * s * (0.337 + 2.298 * u);
            blade(&mut wing, root, tip, -Z, 0.491, 0.341)
        }
        let basin = q + X * s * 1.824 + Y * 0.209;
        let stroke = basin - X * s * 1.309 - Z * 0.781;
        // The two streams join in a carved spill channel on the paving.
        let take = basin.with_y(p.y + 0.133);
        let mut path = [
            take,
            take - Z * 1.721,
            stroke - Z * 1.96,
            stroke - X * s * 0.543 - Z * 1.987,
        ];
        for pt in &mut path {
            pt.y = p.y + 0.051;
        }
        green.tube(&path, 0.119, 0.094, 7);
    }
    let box_y = t + Z * 3.862;
    let base = box_y.with_y(-32.5);
    solid(
        b,
        Mat::StoneDeep,
        (base + box_y) * 0.5,
        vec3(5.631, (r + p.y - base.y) * 0.5 + 0.731, 1.439),
        DEEP,
    );
    solid(
        b,
        Mat::Rock,
        box_y + Z * 0.348 + Y * 1.457,
        vec3(5.918, 0.831, 1.613),
        LIME,
    );
    solid(
        b,
        Mat::Tiles,
        box_y + Z * 0.469 + Y * 2.48,
        vec3(6.418, 0.267, 2.134),
        MINT,
    );
    let crest = t + Y * 1.489 + Z * 1.141;
    ring(&mut gold, crest, Z, 1.116, 0.18, 17);
    tube(
        b,
        crest + Z * 1.66,
        crest + Z * 0.006,
        1.136,
        Mat::Cloth,
        WATER,
    );
    mechanisms::glyph(&mut gold, crest - Z * 0.194, -Z, 0, 0.843);
    for s in [-1., 1.] {
        let lip = crest + X * s * 3.383;
        spray(b, lip + Y * 1.261 + Z * 1.168, 1.24, 134 + s as i32);
        let bead = lip + X * s * 2.186;
        ring(&mut gold, bead, Z, 0.58, 0.097, 14);
        oval(
            &mut wing,
            bead,
            vec3(0.583, 0.594, 0.411),
            Quat::IDENTITY,
            9,
        );
        gold.tube(
            &[bead, lip + Y * 0.374, crest + X * s * 0.817],
            0.164,
            0.128,
            7,
        )
    }
    cast(b, Mat::Gold, p, &gold);
    cast(b, Mat::Tiles, p, &green);
    cast(b, Mat::Cloth, p, &wing);
    let toe = q - Y * 0.137;
    solid(b, Mat::Stone, toe, vec3(4.517, 0.223, 1.688), MOSS)
}

pub(super) fn build(b: &mut Builder) {
    dyers(b);
    head(b, J, false);
    head(b, M, true);
    // The upper vats are being rinsed out beside the return path.
    for (i, q) in [vec3(118.266, 26., 62.145), vec3(132.948, 26., 61.37)]
        .into_iter()
        .enumerate()
    {
        urn(
            b,
            q,
            1.096,
            if i == 0 { WATER } else { HEAT },
            68 + i as i32,
        );
        vat(b, q + X * 2.673 + Z * 0.367, 2 + i)
    }
}
