//! The silk guild spans the two canals. When customs releases the
//! gold-eyed barge its suspended stretcher comes down beside the arch.
//! The high route shares the patrol's street, with shutters to break
//! the gunner's line of sight. The vat room is also open from the bank.
use super::super::{
    craft::{fixtures::*, slab},
    shapes::Buf,
};
use super::*;
use Flag::TowEye;
use bells::{BRASS, IVORY, TEAL};
use carver::{HONEY, INK, arch, light, sconce};
const Y: Vec3 = Vec3::Y;
const CENTER: f32 = -75.184;
const CLARET: Vec3 = vec3(0.613, 0.082, 0.162);
const INDIGO: Vec3 = vec3(0.094, 0.199, 0.529);
const SAFFRON: Vec3 = vec3(1., 0.598, 0.087);

// A blue edge shows which side is hemmed, even on a back-lit bolt.
fn panel(b: &mut Builder, p: Vec3, normal: Vec3, w: f32, h: f32, tint: Vec3) {
    let right = Y.cross(normal);
    let at = |u: f32, v: f32| {
        let across = (u * 2. - 1.) * w;
        let curl = 0.046 * (u * 18.931 + v * 0.824).sin() + v * v * 0.104;
        p + right * across + normal * curl - Y * h * v
    };
    let mut linen = Buf {
        tint,
        ..Default::default()
    };
    linen.surface(14, 7, at);
    b.buf(Mat::Cloth, p).append(&linen, Mat4::IDENTITY);
    let mut hem = Buf {
        tint: IVORY,
        ..Default::default()
    };
    for v in [0.827, 0.909] {
        let edge = (0..=17)
            .map(|i| at(i as f32 / 17., v) + normal * 0.024)
            .collect::<Vec<_>>();
        hem.tube(&edge, 0.034, 0.036, 5)
    }
    b.buf(Mat::Cloth, p).append(&hem, Mat4::IDENTITY);
    rod(
        b,
        Mat::Wood,
        p - right * (w + 0.032),
        p + right * (w + 0.032),
        0.081,
        IVORY,
    );
}
fn stretcher(b: &mut Builder) {
    let p = vec3(CENTER, 7., -11.96);
    // Descent is driven by the same saved catch as the stair shutter.
    let base = p - Y * 0.29;
    let mut raft = Model::new();
    box_at(
        &mut raft,
        Mat::Wood,
        Vec3::ZERO,
        vec3(1.656, 0.291, 4.56),
        IVORY,
    );
    for i in [-1., 1.] {
        let q = N * i * 4.341;
        box_at(
            &mut raft,
            Mat::Trim,
            q + Y * 0.215,
            vec3(1.688, 0.107, 0.127),
            BRASS,
        );
        for k in [-1., 1.] {
            let a = q + E * k * 1.377;
            box_at(&mut raft, Mat::Trim, a, vec3(0.096, 0.369, 0.164), TEAL);
        }
    }
    for j in -4..=4 {
        box_at(
            &mut raft,
            Mat::Wood,
            N * (j as f32 * 0.868) + Y * 0.293,
            vec3(1.614, 0.018, 0.404),
            if j % 2 == 0 { IVORY } else { HONEY },
        );
    }
    district::lift(
        b,
        raft,
        base + Y * 5.96,
        vec3(1.652, 0.309, 4.56),
        -Y * 5.96,
        TowEye,
        3.74,
    );
    let end = vec3(CENTER, 7., 0.488);
    slab(b, end, 2.057, 4.512, 0.601, Mat::Wood);
    for (from, to) in [(-20., -16.52), (-7.40, -4.024)] {
        b.leg(
            Move::Jump,
            vec3(CENTER, 7., from - 0.058),
            vec3(CENTER, 7., to + 0.058),
        );
    }
    for z in [-15.927, -8.167] {
        let bar = vec3(CENTER, 15.126, z);
        for s in [-1., 1.] {
            let arm = bar + E * s * 2.074;
            let eye = arm - Y * 0.191;
            let bottom = eye.with_y(6.522);
            tube(b, bottom, eye, 0.081, Mat::Wood, IVORY);
            let stop = bottom + Y * 0.217;
            girder(
                b,
                stop - E * 0.413 * s,
                stop + E * 0.145 * s,
                0.154,
                0.114,
                Mat::Trim,
                BRASS,
            );
            ring(b.buf(Mat::Gold, eye), eye, N, 0.347, 0.083, 13);
        }
        let splice = bar - W * 2.435;
        girder(b, bar + W * 4.329, splice, 0.216, 0.301, Mat::Wood, IVORY);
        girder(
            b,
            bar + W * 4.122 + Y * 2.405,
            bar + E * 0.626,
            0.128,
            0.186,
            Mat::Trim,
            TEAL,
        );
    }
    // A traveller who lands in the water can rejoin the high route
    // without solving the grid again, from the last pier or the bank.
    for s in [-1., 1.] {
        let x = CENTER + s * 1.751;
        for z in [-2.811, 3.587] {
            let a = vec3(x, 7., z);
            tube(b, a.with_y(-5.3), a + Y * 0.673, 0.219, Mat::Wood, IVORY);
            tube(b, a + Y * 0.557, a + Y * 0.813, 0.261, Mat::Trim, BRASS);
        }
        let line = vec3(x, 7.698, 0.403);
        girder(
            b,
            line - S * 3.197,
            line + S * 3.197,
            0.087,
            0.096,
            Mat::Wood,
            HONEY,
        );
    }
    let foot = vec3(CENTER, -4.8, -4.024);
    ladder(b, foot, S, 11.8);
    // The ladder is flush against the face of the dock. Cap both rails
    // with a last, broad tread so its entire lip supports a dismount.
    painted(
        b,
        Mat::Wood,
        foot + Y * 11.739 + S * 0.065,
        vec3(0.547, 0.069, 0.112),
        HONEY,
        0.013,
    );
    // Hardware behind the last rung, outside the four jumping lanes.
    solid(
        b,
        Mat::Wood,
        vec3(CENTER, 0.997, -3.777),
        vec3(0.806, 5.539, 0.189),
        INK,
    );
    b.inscription(vec3(-72.014, 7., -20.626), S, "reading.stretcher");
}

// The old silk storage now has a through-floor between its roofs.
// A low roller leaves just enough room to roll under the drying cloth.
fn lintel(b: &mut Builder) {
    let (left, right) = (CENTER - 3.26, CENTER + 3.26);
    house(b, (-124., left), (5., 14.), 13., 1, &[(N, Side::Canal)]);
    house(b, (right, -57.), (5., 14.), 13., 1, &[(N, Side::Canal)]);
    // The brass tread on the corner post used to be a step onto the
    // customs cornice. Full-height cheeks turn that cornice back into
    // the arch and keep both sides of the raised route off the eaves.
    for s in [-1., 1.] {
        let foot = vec3(CENTER + 4.661 * s, 0., 3.782);
        solid(
            b,
            Mat::StoneDeep,
            foot + Y * 4.178,
            vec3(2.503, 9.431, 1.616),
            IVORY,
        );
        let face = foot + S * 1.678;
        for y in [0.657, 12.087] {
            let q = face + Y * y;
            girder(
                b,
                q - E * 2.407,
                q + E * 2.412,
                0.169,
                0.238,
                Mat::Marble,
                HONEY,
            );
        }
        panel(
            b,
            face + Y * 11.986 + S * 0.103,
            S,
            1.577,
            9.339,
            if s > 0. { INDIGO } else { CLARET },
        );
        for j in [-1., 1.] {
            let center = face + E * j * 1.934;
            tube(
                b,
                center - Y * 0.311,
                center + Y * 13.614,
                0.199,
                Mat::Stone,
                IVORY,
            );
        }
    }
    // Only a released stretcher has a recovery ladder and an open loft.
    wooden_gate(
        b,
        vec3(CENTER, -4.94, -4.512),
        4.534,
        12.422,
        false,
        -Y * 13.819,
        TowEye,
    );
    wooden_gate(
        b,
        vec3(CENTER, 6.899, 26.368),
        3.616,
        4.974,
        false,
        Y * 5.652,
        TowEye,
    );
    let top = vec3(CENTER, 7., 9.5);
    solid(
        b,
        Mat::StoneDeep,
        top - Y * 6.04,
        vec3(3.26, 6.04, 4.5),
        IVORY,
    );
    roof(b, vec2(left, 5.), vec2(right, 14.), 13.49, 0.41, 0.575);
    solid(
        b,
        Mat::Wood,
        top + Y * 6.144,
        vec3(3.277, 0.375, 4.448),
        IVORY,
    );
    for (z, d) in [(5.41, S), (13.59, N)] {
        let root = vec3(CENTER, 7., z);
        arch(b, root + Y * 2.91, d, 2.604, 0.877, 0.47, IVORY);
        for k in [-1., 1.] {
            let pier = root + E * k * 2.892;
            tube(
                b,
                pier - Y * 0.082,
                pier + Y * 3.08,
                0.548,
                Mat::Stone,
                IVORY,
            );
            tube(
                b,
                pier + Y * 2.73,
                pier + Y * 3.164,
                0.617,
                Mat::Marble,
                HONEY,
            );
            sconce(b, pier + d * 0.572 + Y * 2.807, d, 0.817);
        }
    }
    let axle = top + Y * 1.596;
    for i in 0..3 {
        let p = axle + E * (i - 1) as f32 * 2.097;
        let roll = [CLARET, INDIGO, SAFFRON][i as usize];
        tube(b, p - W * 1.031, p + W * 1.031, 0.477, Mat::Cloth, roll);
        for s in [-1., 1.] {
            ring(b.buf(Mat::Gold, p), p + E * s * 0.832, E, 0.483, 0.041, 15);
        }
        let bolt = p + Y * 3.421;
        solid(
            b,
            Mat::Wood,
            p + Y * 1.711 + N * 0.167,
            vec3(1.019, 1.599, 0.191),
            INK,
        );
        panel(b, bolt + S * 0.114, S, 1.012, 3.24, roll);
        panel(b, bolt + N * 0.452, N, 1.011, 3.251, roll);
    }
    let axle = top + Y * 5.148;
    girder(
        b,
        axle + E * 3.22,
        axle - E * 3.22,
        0.228,
        0.196,
        Mat::Wood,
        IVORY,
    );
    lamp(
        b,
        axle - Y * 1.157 + S * 1.926,
        vec3(1.264, 0.841, 0.347),
        6.74,
    );
    // The drying rack passes directly over the night watch. Two large
    // shutters shade it from the gunner below, with a view between them.
    let pass = vec3(CENTER, 7., 20.);
    slab(b, pass, 1.844, 6., 0.431, Mat::Wood);
    for d in [E, W] {
        for (i, z) in [15.362, 19.971, 24.636].into_iter().enumerate() {
            let p = pass.with_z(z) + d * 1.873;
            let heel = p - Y * 0.421;
            let peak = p + Y * 4.081;
            if i != 1 {
                tube(b, heel, peak, 0.186, Mat::Wood, INK);
            }
            let foot = p.with_y(0.) + N * if i == 1 { 0. } else { 0.24 };
            if i == 1 {
                girder(
                    b,
                    p - Y * 0.911,
                    heel - E * 1.783 * d.x,
                    0.151,
                    0.191,
                    Mat::Wood,
                    IVORY,
                );
            } else {
                tube(
                    b,
                    foot - Y * 0.06,
                    heel + Y * 0.198,
                    0.218,
                    Mat::Wood,
                    IVORY,
                );
                for k in [-1., 1.] {
                    girder(
                        b,
                        foot + Y * 4.171,
                        heel + N * k * 1.322,
                        if k < 0. { 0.083 } else { 0.145 },
                        0.173,
                        Mat::Wood,
                        HONEY,
                    );
                }
            }
            if d == E {
                girder(
                    b,
                    peak + d * 0.174,
                    peak - d * 3.901,
                    0.131,
                    0.163,
                    Mat::Wood,
                    HONEY,
                );
            }
        }
        let edge = pass + d * 1.873;
        girder(
            b,
            edge + Y * 3.928 - S * 6.012,
            edge + Y * 3.928 + S * 6.012,
            0.218,
            0.207,
            Mat::Wood,
            IVORY,
        );
        solid(
            b,
            Mat::Wood,
            edge + Y * 0.576,
            vec3(0.118, 0.663, 5.99),
            INK,
        );
        for (z, tint) in [(17.14, CLARET), (22.94, INDIGO)] {
            let q = edge.with_z(z);
            solid(b, Mat::Wood, q + Y * 2.54, vec3(0.135, 1.339, 1.525), IVORY);
            panel(b, q + Y * 3.869 + d * 0.191, d, 1.368, 4.231, tint);
            panel(b, q + Y * 3.884 - d * 0.179, -d, 1.371, 2.704, tint);
        }
    }
}

fn bath(b: &mut Builder, foot: Vec3, tint: Vec3) {
    let mut vat = Buf {
        tint: HONEY,
        ..Default::default()
    };
    vat.lathe(
        Frame3::yaw(foot, PI / 12.),
        &[
            (1.417, -0.183),
            (1.569, 0.171),
            (1.637, 1.434),
            (1.706, 1.489),
            (1.712, 1.658),
            (1.489, 1.69),
            (1.427, 1.494),
            (0., 1.476),
        ],
        16,
        false,
    );
    cast(b, Mat::Wood, foot, &vat);
    for (r, h) in [(1.578, 0.211), (1.628, 1.281), (1.69, 1.618)] {
        ring(b.buf(Mat::Gold, foot), foot + Y * h, Y, r, 0.071, 19);
    }
    let mut dye = Buf {
        tint,
        ..Default::default()
    };
    dye.lathe(
        Frame3::at(foot),
        &[
            (1.448, 1.429),
            (1.43, 1.516),
            (0.987, 1.538),
            (0.843, 1.518),
            (0., 1.517),
        ],
        24,
        true,
    );
    cast(b, Mat::Cloth, foot, &dye);
    let rim = foot + Y * 1.514 + S * 0.421;
    for k in 0..3 {
        let a = rim + W * (k as f32 - 1.) * 0.589;
        tube(b, a - S * 0.851, a + S * 0.718, 0.251, Mat::Cloth, tint);
        ring(b.buf(Mat::Trim, a), a + N * 0.623, N, 0.254, 0.05, 15);
    }
}

// The guild marks vats with a brass shuttle on dyed canvas. The
// short feed pipes also carry the colours right down to street level.
fn marque(b: &mut Builder, p: Vec3, tint: Vec3, side: Vec3) {
    let front = -side;
    let badge = p + Y * 0.807 + front * 1.612;
    tube(
        b,
        badge - front * 0.093,
        badge + front * 0.037,
        0.446,
        Mat::Cloth,
        tint,
    );
    ring(
        b.buf(Mat::Gold, badge),
        badge + front * 0.042,
        front,
        0.433,
        0.048,
        19,
    );
    let crown = badge + front * 0.1;
    for k in [-1., 1.] {
        let far = crown + E * k * 0.308;
        for j in [-1., 1.] {
            rod(b, Mat::Trim, far, crown + Y * j * 0.181, 0.042, IVORY);
        }
    }
    for i in 0..13 {
        let angle = 2. * PI * (i as f32 + 0.13) / 13.;
        let d = vec3(angle.sin(), 0., angle.cos());
        let a = p + Y * 0.191 + d * 1.522;
        let c = p + Y * 1.541 + d * 1.609;
        rod(b, Mat::Wood, a, c, 0.063, INK);
        tube(b, c - d * 0.123, c + d * 0.113, 0.066, Mat::Trim, BRASS);
    }
    let stem = p + side * 1.954;
    for h in [0.154, 1.943, 3.677, 4.198] {
        let q = stem + Y * h;
        tube(b, q - Y * 0.086, q + Y * 0.084, 0.221, Mat::Trim, TEAL);
    }
    let handle = stem + Y * 1.11;
    let end = handle - side * 0.323;
    tube(b, handle + side * 0.183, end, 0.095, Mat::Trim, INK);
    ring(b.buf(Mat::Gold, end), end, side, 0.353, 0.059, 17);
    for i in 0..3 {
        let v = PI * i as f32 / 3.;
        let r = E * (v.cos() * 0.339) + Y * (v.sin() * 0.339);
        rod(b, Mat::Trim, end - r, end + r, 0.041, BRASS);
    }
    // Bleeding silk hangs from the reel above the bath.
    let reel = p + Y * 6.312 + side * 0.432;
    solid(
        b,
        Mat::Wood,
        reel - Y * 1.834 + side * 0.268,
        vec3(1.209, 1.881, 0.204),
        HONEY,
    );
    panel(b, reel, -side, 1.121, 3.682, tint);
    lamp(
        b,
        p - side * 1.252 + Y * 2.215,
        vec3(0.913, 0.567, 0.274),
        4.59,
    );
}

fn spools(b: &mut Builder) {
    let foot = vec3(-83.031, 7., 28.718);
    solid(
        b,
        Mat::Wood,
        foot + Y * 1.567,
        vec3(0.32, 1.573, 1.812),
        INK,
    );
    for i in 0..4 {
        let rack = foot + Y * (0.303 + i as f32 * 0.82) + E * 0.587;
        girder(
            b,
            rack + N * 1.813,
            rack + S * 1.82,
            0.359,
            0.078,
            Mat::Wood,
            HONEY,
        );
        for k in 0..5 {
            let q = rack + N * ((k - 2) as f32 * 0.643) + Y * 0.366;
            let hue = [SAFFRON, INDIGO, CLARET, TEAL, IVORY][(k + i * 2) as usize % 5];
            tube(b, q - E * 0.417, q + E * 0.36, 0.231, Mat::Cloth, hue);
            tube(b, q + E * 0.314, q + E * 0.412, 0.091, Mat::Wood, IVORY);
            ring(b.buf(Mat::Gold, q), q + E * 0.316, E, 0.231, 0.026, 12);
        }
    }
    sconce(b, foot + Y * 3.771 + E * 0.092, E, 1.12);
    for (x, d) in [
        (-69.823, S),
        (-65.11, S),
        (-61.13, S),
        (-62.134, N),
        (-71.331, N),
        (-75.17, N),
    ] {
        let root = vec3(x, 0.736, if d == S { 38.201 } else { 26.837 });
        light(b, root, d, 1.099, 2.673, true);
        if d == S && x > -67. || d == N && x < -64. {
            sconce(b, root + Y * 1.931 + E * 1.765, d, 0.89);
        }
    }
    sconce(b, vec3(-83.218, 1.955, 32.32), E, 0.79);
    sconce(b, vec3(-76.84, 2.12, 38.162), S, 0.86);
    for z in [31.979, 35.932] {
        let root = vec3(-83.267, 4.32, z);
        light(b, root, E, 1.311, 3.171, true);
    }
}

fn atelier(b: &mut Builder) {
    let hue = PAINT[0];
    wall(
        b,
        Mat::Plaster,
        hue,
        vec3(-84., DEEP, 26.),
        vec3(-56., 12.611, 26.756),
        &[(CENTER - 1.761, CENTER + 1.761, 7., 11.721)],
    );
    wall(
        b,
        Mat::Plaster,
        hue,
        vec3(-84., DEEP, 38.294),
        vec3(-56., 12.611, 39.),
        &[(-81.843, -77.461, 0., 4.691)],
    );
    wall(
        b,
        Mat::Plaster,
        hue,
        vec3(-84., DEEP, 26.756),
        vec3(-83.373, 12.611, 38.294),
        &[],
    );
    wall(
        b,
        Mat::Plaster,
        hue,
        vec3(-56.686, DEEP, 26.756),
        vec3(-56., 12.611, 38.294),
        &[(30.639, 34.184, 0., 4.271)],
    );
    wooden_gate(
        b,
        vec3(-56.33, 0., 32.411),
        3.67,
        4.291,
        true,
        Y * 4.49,
        TowEye,
    );
    // The high shutter runs up behind a deep tie beam. Cover the
    // clerestory from below so that a handhold on the workshop ladder
    // cannot reach through the moving shutter to the eaves.
    solid(
        b,
        Mat::Wood,
        vec3(-77.381, 11.771, 27.461),
        vec3(6.186, 0.669, 1.541),
        HONEY,
    );
    solid(
        b,
        Mat::Wood,
        vec3(-77.478, 12.013, 30.568),
        vec3(6.114, 0.639, 1.647),
        INK,
    );
    for s in [-1., 1.] {
        let q = vec3(CENTER + s * 1.907, 11.564, 28.93);
        tube(b, q - Y * 0.8, q + Y * 0.524, 0.211, Mat::Wood, IVORY);
        let drop = q - Y * 0.897;
        tube(
            b,
            drop - Y * 0.19,
            drop + Y * 0.124,
            0.248,
            Mat::Trim,
            BRASS,
        );
    }
    // Sawtooth skylights and the upper lintel over the silk gangway.
    roof(b, vec2(-84., 26.), vec2(-56., 39.), 12.647, 0.433, 0.367);
    b.hull(
        vec3(-83.986, 12.567, 26.05),
        vec3(-56.013, 12.819, 38.963),
        Surface::Wood,
    );
    for (i, x) in [-80.536, -75.591, -70.73, -65.513, -59.381]
        .into_iter()
        .enumerate()
    {
        let top = vec3(x, 12.227, 32.484);
        girder(
            b,
            top - N * 6.,
            top + N * 6.,
            0.162,
            0.242,
            Mat::Wood,
            HONEY,
        );
        for d in [N, S] {
            let foot = top + d * 5.737;
            girder(
                b,
                foot - Y * 2.391,
                foot - d * 2.253,
                0.133,
                0.178,
                Mat::Wood,
                INK,
            );
            if i != 1 || d != S {
                let q = foot - Y * 5.293;
                light(b, q, -d, 1.096, 2.669, i % 2 == 1);
            }
        }
        if i % 2 == 0 {
            let pulley = top - Y * 1.54;
            tube(b, top, pulley, 0.096, Mat::Trim, BRASS);
            ring(b.buf(Mat::Gold, pulley), pulley, N, 0.691, 0.108, 19);
            lamp(b, pulley - Y * 1.67, vec3(0.763, 0.495, 0.263), 7.38);
        }
    }
    for x in [-81.017, -68.436, -60.328] {
        let a = vec3(x, 2.23, 25.984);
        light(b, a, S, 1.221, 3.316, true);
        sconce(b, a + E * 2.169 + Y * 2.183, S, 0.913);
    }
    for (x, k) in [(-73.912, 0), (-66.886, 1), (-61.117, 2)] {
        let a = vec3(x, 5.792, 39.05);
        light(b, a, N, 1.571, 3.247, k % 2 == 1);
        panel(
            b,
            a - Y * 0.49 + N * 0.297,
            N,
            1.547,
            3.13,
            [INDIGO, CLARET, SAFFRON][k],
        );
    }
    // A return along the loom walk looks down onto each dye bath and
    // its thread. The three cloth colours reappear on the sail ropes.
    let balcony = vec3(-77.5, 7., 28.904);
    slab(b, balcony, 5.874, 2.148, 0.512, Mat::Wood);
    let mezz = vec3(-80.285, 3.56, 35.191);
    slab(b, mezz, 3.061, 3.087, 0.473, Mat::Wood);
    ladder(b, vec3(-80.286, 3.563, 31.052), N, 3.437);
    ladder(b, vec3(-77.224, 0., 35.685), E, 3.56);
    // A strip of planks over the void backs the short return ladder.
    solid(
        b,
        Mat::Wood,
        vec3(-80.28, 3.381, 31.584),
        vec3(1.091, 0.181, 0.534),
        IVORY,
    );
    for (x, z, h) in [
        (-82.441, 30.483, 6.55),
        (-72.831, 30.536, 6.6),
        (-77.822, 37.669, 3.101),
        (-82.753, 34.47, 3.211),
    ] {
        let foot = vec3(x, 0., z);
        tube(b, foot - Y * 0.31, foot + Y * h, 0.249, Mat::Wood, IVORY);
        for level in [0.25, h - 0.189] {
            let q = foot + Y * level;
            tube(b, q, q + Y * 0.133, 0.299, Mat::Trim, BRASS)
        }
    }
    for x in [-76.003, -73.09] {
        let p = vec3(x, 7., 30.913);
        solid(b, Mat::Wood, p + Y * 0.487, vec3(1.387, 0.604, 0.084), INK);
        panel(b, p + Y * 1.081 + N * 0.208, N, 1.25, 2.66, CLARET);
    }
    for (x, z, tint, side) in [
        (-61.678, 29.463, SAFFRON, S),
        (-66.917, 35.162, CLARET, N),
        (-71.122, 29.013, INDIGO, S),
    ] {
        let p = vec3(x, 0., z);
        bath(b, p, tint);
        marque(b, p, tint, side);
        let drain = p + side * 1.954;
        let end = drain + Y * 4.237;
        tube(b, drain, end, 0.154, Mat::Trim, BRASS);
        let spout = end - side * 1.329;
        tube(b, end + side * 0.123, spout, 0.172, Mat::Trim, BRASS);
        tube(
            b,
            spout + Y * 0.148,
            spout - Y * 0.521,
            0.207,
            Mat::Trim,
            BRASS,
        );
        let reel = p + Y * 6.43;
        tube(
            b,
            reel - E * 1.742,
            reel + E * 1.742,
            0.457,
            Mat::Cloth,
            tint,
        );
        for i in [-1., 1.] {
            let a = reel + E * i * 1.572;
            tube(b, a, a.with_y(12.668), 0.083, Mat::Wood, IVORY);
            ring(b.buf(Mat::Gold, a), a, E, 0.519, 0.085, 18);
        }
    }
    spools(b);
    let back = vec3(-68., 0., 38.04);
    b.inscription(back, S, "reading.dyer");
    for (x, z) in [(-73.779, 35.672), (-58.623, 36.771), (-76.3, 28.217)] {
        let a = vec3(x, 0., z);
        goods(b, "barrel", a, 0., 0.863);
        goods(b, "barrel", a + E * 1.317, 0., 0.779);
    }
    let chair = vec3(-79.664, 0., 39.013);
    arch(b, chair + Y * 4.538, N, 2.327, 0.703, 0.416, HONEY);
    sconce(b, chair + W * 2.792 + Y * 2.724, N, 1.083);
    arch(
        b,
        vec3(-56.059, 4.163, 32.411),
        E,
        1.84,
        0.802,
        0.317,
        HONEY,
    );
    light(b, vec3(-55.953, 1.614, 28.234), E, 0.922, 2.921, false);
}
pub(super) fn build(b: &mut Builder) {
    stretcher(b);
    lintel(b);
    atelier(b);
}
