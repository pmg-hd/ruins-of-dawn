//! There are three trades and two dancers at the well. A carved frieze
//! at the broken stair lets the player try this reading before a choice.
use super::*;
use grove::{fallvine, spray};
use houses::{DEEP, HEAT, LIGHT, WATER, lantern, urn};
use sculpture::{blade, oval};
const DYES: [Vec3; 3] = [WATER, vec3(0.227, 0.613, 0.176), HEAT];

// The fallen cup is a foothold. Keep a standing player on its high
// lip clear of the underside of either full bowl, even during a step.
const HEADER_RISE: f32 = 1.173;

fn spout(b: &mut Builder, p: Vec3, i: usize) {
    let pour = i != 1;
    let mut bronze = Buf {
        tint: BRASS,
        ..Default::default()
    };
    let mut cup = Buf {
        tint: DYES[i],
        ..Default::default()
    };
    // A dropped basin no longer reaches the feed pipe in the frieze.
    let rise = if pour { 0.887 + HEADER_RISE } else { 0. };
    let bowl = if pour {
        p + Y * (2.49 + rise) + Z * 0.169
    } else {
        // Cast to the side, still dangling from its bent feed pipe.
        p + vec3(-1.993, 1.017, 0.057)
    };
    let q = Quat::from_rotation_x(if pour { -0.147 } else { 0.471 });
    cup.lathe(
        Frame3 { at: bowl, rot: q },
        &[
            (0., -0.73),
            (0.272, -0.634),
            (0.596, -0.548),
            (0.949, -0.281),
            (1.043, 0.192),
            (0.919, 0.153),
            (0.762, -0.136),
            (0.441, -0.328),
            (0., -0.412),
        ],
        20,
        true,
    );
    ring(&mut bronze, bowl + q * Y * 0.184, q * Y, 1.037, 0.067, 19);
    let back = p + Z * 0.517 + Y * (3.413 + HEADER_RISE + if pour { 0.887 } else { 0. });
    bronze.tube(
        &[
            back + Z * 1.747,
            back + Y * 0.333 + Z * 0.514,
            back,
            -Z * 0.247 + back - Y * 0.411,
        ],
        0.297,
        0.229,
        11,
    );
    if pour {
        bronze.tube(
            &[bowl - Z * 0.648 - Y * 0.357, bowl - Z * 1.643 - Y * 0.384],
            0.223,
            0.141,
            8,
        );
        terrain::waterfall(
            b,
            bowl - Z * 1.515 - Y * 0.298,
            -Z,
            0.403,
            1.846 + rise,
            0.946,
        );
        let g = b.buf(Mat::Glow, bowl);
        g.tube(&[back - Z * 0.221 - Y * 0.38, bowl], 0.094, 0.088, 8);
        oval(g, bowl - Y * 0.039, vec3(0.875, 0.051, 0.861), q, 12);
    }
    let end = bowl + Z * 0.645;
    if pour {
        bronze.tube(&[end, back + Z * 0.846], 0.132, 0.139, 8);
    } else {
        bronze.tube(
            &[end, end + Y * 1.432, back, back + Z * 0.846],
            0.132,
            0.139,
            8,
        );
    }
    let face = p + Y * (4.717 + HEADER_RISE) + Z * 0.628;
    tube(b, face + Z * 0.691, face, 0.843, Mat::Trim, DEEP);
    ring(&mut bronze, face, Z, 0.849, 0.108, 14);
    mechanisms::glyph(&mut bronze, face - Z * 0.112, -Z, i, 0.586);
    cast(b, Mat::Gold, p, &bronze);
    cast(b, Mat::Marble, p, &cup)
}
fn parable(b: &mut Builder) {
    let p = A + vec3(-8.057, 0., 10.458);
    // The broken cup has left its channel dry. The two surviving
    // channels flank a waist-high gallery under the frieze. Drop
    // below the copper lintel to pass behind the archer's line.
    let q = p + Z * 1.919;
    let lip = p - Z * 1.784;
    let lintel = q + Y * 1.523;
    solid(
        b,
        Mat::StoneDeep,
        q + Y * (3.842 + HEADER_RISE * 0.5),
        vec3(4.721, 2.197 + HEADER_RISE * 0.5, 0.847),
        DEEP,
    );
    solid(b, Mat::Trim, lintel, vec3(1.431, 0.187, 0.941), MOSS);
    for s in [-1., 1.] {
        let pier = q + X * s * 2.887;
        solid(
            b,
            Mat::StoneDeep,
            pier + Y * 0.769,
            vec3(1.827, 1.013, 0.851),
            DEEP,
        );
        let at = p + X * s * 4.478;
        tube(
            b,
            at - Y * 0.247,
            at + Y * (6.848 + HEADER_RISE),
            0.603,
            Mat::Stone,
            LIME,
        );
        tube(
            b,
            at + Y * (5.845 + HEADER_RISE),
            at + Y * (6.748 + HEADER_RISE),
            0.799,
            Mat::Trim,
            BRASS,
        );
        tube(b, at - Y * 0.246, at + Y * 1.334, 0.751, Mat::Trim, MOSS);
        let cistern = lip + X * s * 2.893;
        // Stop the tile bed inside the stone coping on both sides.
        solid(
            b,
            Mat::Tiles,
            cistern + Y * 0.107,
            vec3(1.752, 0.247, 1.467),
            MINT,
        );
        for dx in [1.156, 4.627] {
            let x = lip + X * s * dx;
            solid(
                b,
                Mat::Stone,
                x + Y * 0.447,
                vec3(0.213, 0.444, 1.667),
                LIME,
            );
            rod(
                b,
                Mat::Gold,
                x + Y * 0.876 - Z * 1.573,
                x + Y * 0.876 + Z * 1.573,
                0.067,
                BRASS,
            );
        }
        for v in [-1., 1.] {
            solid(
                b,
                Mat::Trim,
                cistern + Z * v * 1.414 + Y * 0.367,
                vec3(1.606, 0.353, 0.144),
                MOSS,
            );
        }
        b.water_rect(
            vec2(cistern.x - 1.574, lip.z - 1.289),
            vec2(cistern.x + 1.574, lip.z + 1.291),
            lip.y + 0.561,
            0.267,
        );
        // The backs of the two water pipes are visible on the return.
        let back = pier + Z * 0.949;
        tube(
            b,
            back + Y * 0.671,
            back + Y * 4.354,
            0.246,
            Mat::Trim,
            MOSS,
        );
        for h in [0.84, 2.613, 4.157] {
            tube(
                b,
                back + Y * h,
                back + Y * (h + 0.197),
                0.289,
                Mat::Gold,
                BRASS,
            );
        }
        let nose = q + X * s * 1.126;
        beam(
            b,
            nose - Y * 0.131 - Z * 0.859,
            nose + Y * 1.579 - Z * 0.859,
            0.171,
            DEEP,
        );
        let band = q + X * s * 0.687;
        rod(
            b,
            Mat::Trim,
            band - Z * 5.395 + Y * 0.014,
            band + Z * 2.712 + Y * 0.014,
            0.043,
            BRASS,
        );
    }
    for v in [-1., 1.] {
        let edge = lintel + Z * 0.966 * v;
        for i in -2..=2 {
            let heart = edge + X * (i as f32 * 0.468);
            tube(
                b,
                heart - Z * 0.093 * v,
                heart + Z * 0.033 * v,
                0.13,
                if i == 0 { Mat::Glow } else { Mat::Gold },
                BRASS,
            );
        }
    }
    lamp(b, q + Y * 0.89, vec3(1.84, 0.92, 0.318), 2.887);
    for j in 0..3 {
        spout(b, p + X * (1. - j as f32) * 2.749, j)
    }
    houses::roof(b, q + Y * (6.227 + HEADER_RISE), -Z, 5.751, 3.971, WATER);
    for x in [2.196, -2.187] {
        lamp(
            b,
            p + vec3(x, 3.43, -2.277),
            vec3(0.437, 2.431, 2.526),
            6.647,
        )
    }
}

fn compass(b: &mut Builder) {
    // Tenons and flower heads inlaid in the paving describe three
    // branches. The streams meet in pairs, just as they do on the wheel.
    let mut dark = Buf {
        tint: DEEP,
        ..Default::default()
    };
    let mut brass = Buf {
        tint: LIME,
        ..Default::default()
    };
    for (j, r) in [1.847, 2.437, 6.712, 7.114].into_iter().enumerate() {
        ring(
            if j % 2 == 0 { &mut dark } else { &mut brass },
            B + Y * 0.032,
            Y,
            r,
            0.059,
            36,
        );
    }
    for j in 0..21 {
        let v = Quat::from_rotation_y(j as f32 * TAU / 21.) * X;
        let start = B + v * 2.338 + Y * 0.029;
        let end = B + v * 6.743 + Y * 0.024;
        let l = Y.cross(v) * 0.426;
        let mid = start.lerp(end, 0.41);
        let g = b.buf(Mat::Marble, B);
        g.tint = if j % 7 == 0 {
            DYES[(j / 7) % 3]
        } else if j % 2 == 0 {
            vec3(0.309, 0.497, 0.433)
        } else {
            vec3(0.151, 0.299, 0.337)
        };
        g.quad(
            [start, mid + l, end, mid - l],
            Y,
            [[0., 0.]; 4],
            [0.851, 0.94, 1., 0.821],
        );
        g.tint = Vec3::ONE;
        brass.tube(
            &[
                start.lerp(mid + l, 0.064),
                mid + l,
                end.lerp(mid + l, 0.093),
            ],
            0.043,
            0.034,
            5,
        );
        brass.tube(
            &[
                start.lerp(mid - l, 0.064),
                mid - l,
                end.lerp(mid - l, 0.093),
            ],
            0.042,
            0.036,
            5,
        );
    }
    b.buf(Mat::Gold, B).append(&brass, Mat4::IDENTITY);
    b.buf(Mat::Trim, B).append(&dark, Mat4::IDENTITY);
}
fn lintel(b: &mut Builder, p: Vec3, d: Vec3, i: usize, w: f32) {
    let x = Y.cross(d);
    let spring = p + Y * 6.861;
    let medallion = spring + Y * (w + 0.651);
    let mut shell = Buf {
        tint: LIME,
        ..Default::default()
    };
    let mut brass = Buf {
        tint: BRASS,
        ..Default::default()
    };
    let mut green = Buf {
        tint: DYES[i],
        ..Default::default()
    };
    for s in [-1., 1.] {
        let toe = p + x * s * (w + 0.642);
        shell.lathe(
            Frame3::yaw(toe, 0.114),
            &[
                (1.041, -1.133),
                (1.081, 0.427),
                (0.854, 0.687),
                (0.638, 0.757),
                (0.478, 4.812),
                (0.674, 5.816),
                (0.514, 6.214),
                (0.793, 6.417),
                (0.93, 6.878),
                (0., 6.876),
            ],
            10,
            false,
        );
        for (r, h) in [
            (1.023, 0.536),
            (0.66, 1.439),
            (0.581, 4.929),
            (0.876, 6.429),
        ] {
            ring(&mut brass, toe + Y * h, Y, r, 0.117, 12)
        }
        let a = toe + Y * 4.744;
        let arm = a - d * 1.954;
        brass.tube(
            &[a - Y * 0.658, a - d * 0.946, arm + Y * 0.691],
            0.184,
            0.112,
            9,
        );
        lantern(b, arm - Y * 0.737, 1.397, true);
        let end = spring + x * s * w;
        for j in 0..6 {
            let u = j as f32 / 5.;
            let tip = end + x * s * (1.714 + u * 1.687) + Y * (6.397 - u * 3.853);
            blade(
                if j % 2 == 0 { &mut green } else { &mut shell },
                end + Y * (1.193 - u),
                tip,
                d,
                0.647,
                0.288,
            );
        }
        let lead = medallion + d * s * 0.911;
        tube(b, medallion, lead, 1.485, Mat::Cloth, DYES[i]);
        ring(&mut brass, lead, d, 1.411, 0.167, 20);
        mechanisms::glyph(&mut brass, lead + d * s * 0.137, d * s, i, 1.127);
    }
    shell.arch(
        Frame3::yaw(spring, dir_yaw(d)),
        w * 2.,
        1.192,
        1.328,
        0.,
        PI,
    );
    green.arch(
        Frame3::yaw(spring - d * 0.602, dir_yaw(d)),
        w * 2. + 0.181,
        0.62,
        0.557,
        0.,
        PI,
    );
    cast(b, Mat::Marble, p, &shell);
    cast(b, Mat::Cloth, p, &green);
    cast(b, Mat::Gold, p, &brass)
}
pub(super) fn build(b: &mut Builder) {
    parable(b);
    compass(b);
    lintel(b, B + vec3(20.961, 0., -10.), X, 0, 4.157);
    lintel(b, B + vec3(-20.923, 0., -10.), -X, 2, 4.361);
    for (k, x) in [14.443, -14.531].into_iter().enumerate() {
        let p = B + X * x + Z * 18.964;
        lintel(b, p, Z, 1, 3.826);
        let q = p - X * x.signum() * 6.821 - Z * 1.112;
        urn(b, q, 1.168, LIGHT, 4 + k as i32);
        urn(b, q - X * x.signum() * 1.368, 0.547, WATER, 0)
    }
    for (j, (x, z)) in [
        (-14.411, -13.62),
        (-12.791, -14.481),
        (12.778, -14.198),
        (14.172, -14.874),
        (-12.611, 12.536),
        (12.344, 11.062),
    ]
    .into_iter()
    .enumerate()
    {
        let p = B + vec3(x, 0., z);
        let mut m = Buf {
            tint: vec3(0.217, 0.373, 0.237),
            ..Default::default()
        };
        oval(
            &mut m,
            p + Y * 0.137,
            vec3(1.173, 0.498, 1.028),
            Quat::IDENTITY,
            8,
        );
        cast(b, Mat::Rock, p, &m);
        spray(b, p + Y * 0.31, 0.876 + j as f32 * 0.093, j as i32 + 14)
    }
    for s in [-1., 1.] {
        let p = A + X * s * if s > 0. { 8.731 } else { 11.478 } + Z * 15.249;
        urn(b, p, 0.786, HEAT, 57);
        fallvine(b, p + Y * 0.883 + Z * 0.614, 6.316, Z, (317. * s) as i32)
    }
}
