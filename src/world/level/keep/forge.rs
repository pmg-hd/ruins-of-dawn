//! Behind the boar. The flue and the arched furnace line up with
//! the approach. The red tongs and the anvil read above the racks.
use super::*;
use livery::*;
use towers::*;

fn hearth(b: &mut Builder, p: Vec3) {
    // Firebox, splayed chimney and pierced cap.
    let mut chimney = Buf {
        tint: vec3(0.81, 0.736, 0.651),
        ..Default::default()
    };
    chimney.lathe(
        Frame3::yaw(p + X * 1.89, PI / 8.),
        &[
            (3.32, -1.627),
            (3.15, 4.436),
            (3.365, 4.81),
            (3.213, 5.413),
            (2.163, 7.29),
            (1.643, 8.349),
            (1.583, 13.45),
            (1.262, 16.98),
            (1.433, 17.178),
            (1.423, 17.713),
            (0.829, 17.79),
            (0.718, 15.),
        ],
        8,
        false,
    );
    cast(b, Mat::StoneDeep, p, &chimney);
    for i in 0..8 {
        let a = TAU * i as f32 / 8.;
        let base = p + X * 1.89 + vec3(a.cos(), 0., a.sin()) * 1.102;
        rod(
            b,
            Mat::Trim,
            base + Y * 17.61,
            base + Y * 18.933,
            0.139,
            INK,
        );
    }
    let q = p + X * 1.89 + Y * 18.91;
    let mut roof = Buf::default();
    roof.lathe(
        Frame3::yaw(q, PI / 8.),
        &[
            (0., -0.036),
            (1.937, 0.),
            (1.924, 0.267),
            (0.246, 1.943),
            (0., 2.),
        ],
        8,
        false,
    );
    b.buf(Mat::Tiles, q).append(&roof, Mat4::IDENTITY);
    let q = p - X * 1.392;
    solid(
        b,
        Mat::StoneDeep,
        q + Y * 1.657,
        vec3(0.392, 1.795, 2.3),
        INK,
    );
    for k in [-1., 1.] {
        let d = Z * k;
        let a = q + d * 2.112 - X * 0.38;
        solid(
            b,
            Mat::Stone,
            a + Y * 1.374,
            vec3(0.789, 1.474, 0.529),
            STORM,
        );
        let u = a + Y * 2.589;
        solid(b, Mat::Trim, u, vec3(0.877, 0.172, 0.637), BRASS);
    }
    let lip = q - X * 0.694;
    let mut arch = Buf::default();
    arch.arch(
        Frame3::yaw(lip + Y * 2.342, FRAC_PI_2),
        3.369,
        0.781,
        1.432,
        0.,
        PI,
    );
    solid(
        b,
        Mat::StoneDeep,
        lip + Y * 0.442,
        vec3(1.293, 0.536, 2.675),
        STORM,
    );
    cast(b, Mat::StoneDeep, lip, &arch);
    let heat = lip + Y * 1.024;
    solid(b, Mat::Ember, heat, vec3(0.672, 0.108, 1.477), WINE);
    for i in 0..22 {
        let a = heat
            + vec3(
                hashf(i, 1) - 0.5,
                0.102 + hashf(i, 9) * 0.198,
                (hashf(i, 2) - 0.5) * 2.733,
            );
        let g = b.buf(if i % 2 == 0 { Mat::Ember } else { Mat::Rock }, a);
        let r = 0.187 + hashf(i, 4) * 0.217;
        g.tint = if i % 2 == 0 {
            vec3(1., 0.467, 0.102)
        } else {
            INK
        };
        g.lathe(
            Frame3::yaw(a, i as f32),
            &[(r, -0.239), (r * 0.83, 0.089), (0., 0.266)],
            5,
            false,
        );
        g.tint = Vec3::ONE;
    }
    for i in -3..=3 {
        let q = heat - X * 0.843 + Z * (i as f32 * 0.451);
        rod(b, Mat::Trim, q - Y * 0.151, q + Y * 0.624, 0.067, INK);
    }
    rod(
        b,
        Mat::Trim,
        heat - X * 0.843 - Z * 1.462 + Y * 0.47,
        heat - X * 0.843 + Z * 1.462 + Y * 0.47,
        0.076,
        STORM,
    );
    lamp(
        b,
        heat - X * 1.63 + Y * 0.787,
        vec3(9.474, 2.732, 0.503),
        8.713,
    );
}
fn hashf(i: i32, j: i32) -> f32 {
    terrain::hash(i, j, 27)
}

fn anvil(b: &mut Builder, foot: Vec3) {
    let mut g = Buf::default();
    g.lathe(
        Frame3::at(foot),
        &[(1., -0.28), (1.046, 0.25), (0.923, 0.942), (0., 0.949)],
        10,
        false,
    );
    cast(b, Mat::Wood, foot, &g);
    for y in [0.274, 0.731] {
        ring(
            b.buf(Mat::Trim, foot),
            foot + Y * y,
            Y,
            1.036 - y * 0.12,
            0.079,
            12,
        );
    }
    let top = foot + Y * 1.596;
    for (h, x, z, r) in [
        (0.989, 0.548, 0.639, 0.128),
        (1.268, 0.331, 0.423, 0.285),
        (1.582, 0.445, 0.78, 0.178),
    ] {
        solid(b, Mat::Trim, foot + Y * h, vec3(x, r, z), STORM);
    }
    let mut nose = Buf {
        tint: STORM,
        ..Default::default()
    };
    nose.tube(
        &[top - Z * 0.698, top - Z * 1.623 + Y * 0.119],
        0.237,
        0.037,
        9,
    );
    cast(b, Mat::Trim, top, &nose);
    let handle = top + X * 0.171 + Y * 0.234;
    rod(
        b,
        Mat::Wood,
        handle - X * 0.65,
        handle + X * 0.37,
        0.061,
        BRASS,
    );
    painted(
        b,
        Mat::Trim,
        handle + X * 0.269,
        vec3(0.113, 0.127, 0.273),
        INK,
        0.057,
    );
}
fn armstand(b: &mut Builder, p: Vec3) {
    for k in [-1., 1.] {
        let a = p + X * k * 2.669;
        solid(
            b,
            Mat::Wood,
            a + Y * 1.039,
            vec3(0.168, 1.244, 0.191),
            STORM,
        );
        solid(
            b,
            Mat::Wood,
            a + Y * 0.146,
            vec3(0.312, 0.194, 0.871),
            IVORY,
        );
    }
    for y in [0.32, 1.913] {
        solid(b, Mat::Wood, p + Y * y, vec3(2.76, 0.194, 0.164), IVORY);
    }
    for i in -3..=3 {
        let a = p + X * i as f32 * 0.779;
        let peak = a + Y * (3.833 + hashf(i, 34) * 0.727) - Z * 0.234;
        tube(b, a + Z * 0.656, peak - Y * 0.24, 0.086, Mat::Wood, BRASS);
        for half in [-1., 1.] {
            let edge = peak + X * 0.335 * half;
            let mut g = Buf {
                tint: STORM,
                ..Default::default()
            };
            g.quad(
                [
                    peak - Y * 0.421,
                    edge - Y * 0.133,
                    peak + Y * 0.87,
                    peak + Z * 0.117,
                ],
                Z,
                [[0., 0.]; 4],
                [0.714, 0.98, 1., 0.791],
            );
            g.quad(
                [
                    peak - Y * 0.421,
                    edge - Y * 0.133,
                    peak + Y * 0.87,
                    peak - Z * 0.117,
                ],
                -Z,
                [[0., 0.]; 4],
                [0.435, 0.872, 1., 0.518],
            );
            b.buf(Mat::Marble, a).append(&g, Mat4::IDENTITY);
        }
        tube(
            b,
            peak - Y * 0.307,
            peak + Y * 0.414,
            0.136,
            Mat::Trim,
            BRASS,
        );
    }
}
pub(super) fn build(b: &mut Builder) {
    hearth(b, E + vec3(10.761, 0., -0.183));
    anvil(b, E + vec3(6.792, 0., 4.294));
    armstand(b, E + vec3(-6.479, 0., -10.473));
    armstand(b, E + vec3(4.081, 0., -10.473));
    let p = E - Z * 13.156;
    bay(b, p, -Z, 25.86, 13.479, 13.473, 1.541);
    crenels(b, p + Z * 0.319, Z, 14.35);
    courts::roof(b, p + Y * 10.624 + Z * 4.426, X, 5.685, 13.74, 5.674);
    for k in [-1., 1.] {
        let a = E + X * k * 10.785 - Z * 4.36;
        tube(b, a - Y * 0.56, a + Y * 11.634, 0.416, Mat::Wood, STORM);
        tube(
            b,
            a + Y * 8.261,
            a - X * k * 3.576 + Y * 10.417,
            0.274,
            Mat::Wood,
            IVORY,
        );
        tube(
            b,
            a + Y * 8.282,
            a - Z * 3.719 + Y * 11.484,
            0.287,
            Mat::Wood,
            IVORY,
        );
        for h in [0.61, 8.49, 10.09] {
            tube(b, a + Y * h, a + Y * (h + 0.356), 0.492, Mat::Trim, BRASS);
        }
        let q = p + X * k * 9.452 + Z * 1.158 + Y * 9.791;
        standard(b, q, Z, 1.644, 6.477, 1);
        let u = E + vec3(k * 9.719, 8.858, 8.741);
        standard(b, u, -Z, 1.559, 6.315, 1);
        sconce(b, u - X * k * 2.518 - Y * 5.229, -Z, true);
        let a = E + X * k * 13.784 + Z * 11.672;
        tower(b, a, 3.676, 17.139, k > 0., 1);
        let edge = E + X * k * 12.45;
        if k < 0. {
            bay(b, edge, X, 11.52, 7.473, 9.67, 0.);
            bed(b, edge + X * 3.48 + Z * 6.146, 1.681, 513);
        } else {
            solid(
                b,
                Mat::Stone,
                edge + Y * 4.174 - Z * 1.471,
                vec3(1.382, 4.432, 11.73),
                IVORY,
            );
            for s in [-1., 1.] {
                let q = edge + Z * s * 5.949;
                loophole(b, q - X * 1.46 + Y * 5.478, -X, 0.821, 1.582, true);
                ivy(b, q - X * 1.513 + Y * 8.387, -X, 1.914, 3.948);
            }
            tower(b, p + X * 13.731, 3.697, 14.053, false, 1);
        }
    }
    girder(
        b,
        E + vec3(-11.78, 10.37, -4.36),
        E + vec3(11.78, 10.37, -4.36),
        0.369,
        0.351,
        Mat::Wood,
        IVORY,
    );
    let q = E + vec3(0., 10.491, -4.36);
    for s in [-1., 1.] {
        let x = q + X * s * 4.643;
        tube(b, x, x - Y * 3.276, 0.047, Mat::Trim, BRASS);
        lantern(b, x - Y * 4.768, true);
    }
}
