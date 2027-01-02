//! Rain-fed plant house between the listening drum and the sluice.
//! A split fig grows through the floor. Its two boughs meet at the
//! bridge. From there the lookout commands the open seed beds. The
//! trough below them comes up at the back wall of the other greenhouse.
use super::super::craft::fixtures::*;
use super::*;
const BRONZE: Vec3 = vec3(0.765, 0.481, 0.236);
const PETAL: Vec3 = vec3(1., 0.374, 0.436);
const JADE: Vec3 = vec3(0.218, 0.571, 0.435);
const SHADE: Vec3 = vec3(0.137, 0.319, 0.321);
const CHALK: Vec3 = vec3(0.971, 0.902, 0.635);
const GAP: Vec3 = vec3(10.47, 39., 286.826);
const LEFT: Vec3 = vec3(21., 41., 290.);
const RIGHT: Vec3 = vec3(31., 41., 290.);

// A bulb made of overlapping rose sepals in a copper cage.
// The ribs close round the stem and spring apart around the lamp.
fn bulb(b: &mut Builder, at: Vec3, r: f32, id: i32) {
    let mut g = Buf::default();
    let roll = terrain::hash(312, id, 49);
    let lobes = 7;
    for i in 0..lobes {
        let phi = (i as f32 + roll) * TAU / lobes as f32;
        let n = vec3(phi.cos(), 0., phi.sin());
        let d = Y.cross(n);
        let mut leaf = Buf {
            tint: if i % 2 == 0 {
                PETAL
            } else {
                PETAL.lerp(CHALK, 0.314)
            },
            ..Default::default()
        };
        let side = |u: f32, v: f32| {
            let turn = PI * (v * 0.92 + 0.04);
            let h = 3.36 * v - 1.53;
            let a = 2. * u - 1.;
            let width = 0.662 * turn.sin().powf(0.781);
            let swell = (turn.sin() * 0.84 + 0.138) * (1. - 0.313 * a * a) + v.powi(4) * 0.515;
            at + (Y * (h - 0.228 * v * a * a) + d * (width * a + 0.296 * v * v) + n * swell) * r
        };
        leaf.surface(6, 11, side);
        let midrib = (0..=12)
            .map(|j| {
                let t = j as f32 / 12.;
                side(0.5, t) + n * 0.033 * r
            })
            .collect::<Vec<_>>();
        g.tint = BRONZE;
        g.tube(&midrib, 0.087 * r, 0.034 * r, 7);
        let tip = side(0.5, 1.);
        g.tint = CHALK;
        ball(&mut g, tip, 0.104 * r);
        b.buf(Mat::Cloth, at).append(&leaf, Mat4::IDENTITY);
    }
    b.buf(Mat::Trim, at).append(&g, Mat4::IDENTITY);
    ball(b.buf(Mat::Ember, at), at + Y * r * 0.884, 0.671 * r);
    ring(
        b.buf(Mat::Gold, at),
        at - Y * r * 1.254,
        Y,
        0.455 * r,
        0.102 * r,
        18,
    );
    lamp(b, at - Y * r * 1.537, vec3(1.364, 0.602, 0.386), 5.471 * r);
}

fn fig(b: &mut Builder) {
    let heart = O + X * 15.367;
    let seat = heart.with_y(-16.56);
    let first = heart + Y * 10.43;
    trunk(
        b,
        &[
            seat,
            heart - Y * 13.71 - X * 2.176,
            heart - Y * 5.87,
            heart,
            first,
        ],
        3.736,
        1.894,
        BARK,
    );
    let crown = first + Y * 9.285;
    for k in [-1., 1.] {
        let q = first + Z * k * 5.192 + Y * 4.35;
        let end = crown + X * 2.284 + Z * k * 9.632;
        trunk(b, &[heart + Y * 4.616, first, q, end], 1.543, 0.494, BARK);
        terrain::tree(
            b,
            end,
            10.74,
            9.617,
            0.324,
            if k > 0. { 3511 } else { 3521 },
        );
        let bud = q - Y * 4.237;
        rod(b, Mat::Wood, q, bud, 0.171, BARK);
        bulb(b, bud, 1.487, 4141 + k as i32);
        terrain::hanging_vines(
            b,
            first + Y * 0.486,
            q,
            Z * k,
            3.128,
            4173 + (k > 0.) as u32,
        );
        let a = heart + X * 4.817 + Z * 6.27 * k;
        let top = a + Y * 7.36;
        let foot = a.with_y(-16.43) + X * 2.891;
        trunk(
            b,
            &[foot, a - Y * 6.06 - X * 1.862, a, top, first],
            1.185,
            0.383,
            BARK,
        );
        weave::brace(b, top - Y * 0.763, first - X * 4.723 + Y * 0.716, 0.44);
        weave::brace(b, a - Y * 4.391, a - X * 4.663 - Y * 0.974, 0.456);
        tuft(b, top, 2.634, 4281 + k as i32);
    }
    terrain::tree(b, crown - Y * 4.917, 14.6, 11.961, 0.18, 4207);
    // The sheltered side winds down past fresh water and a healing kit.
    // The brighter side is a running leap to a cut branch.
    let near = vec3(11.692, 38.913, 294.381);
    slab(b, near, 1.32, 2.159, 1.112, Mat::Wood);
    let river = vec3(15.021, 38.837, 295.096);
    slab(b, river, 2.019, 1.937, 1.224, Mat::StoneDeep);
    let lip = vec3(18.985, 41., 294.194);
    stair(
        b,
        vec3(17.04, 38.837, 295.06),
        vec3(19.132, 41., 295.06),
        3.131,
        Mat::Wood,
    );
    let stool = vec3(20.064, 41., 293.469);
    slab(b, stool - X * 0.093, 1.014, 3.301, 4.538, Mat::Wood);
    b.item(Pickup::Medkit, river + Y * 0.714 + Z * 1.094);
    weave::bed(b, lip - Z * 1.167 - Y * 0.097, 0.67, PETAL, 4279);
    let spit = GAP + X * 3.46;
    slab(
        b,
        spit + X * 1.529 - Z * 1.014,
        1.529,
        1.729,
        1.297,
        Mat::Wood,
    );
    let head = vec3(18.963, 41., 287.028);
    slab(b, head + Z * 0.073, 2.037, 3.046, 1.919, Mat::Wood);
    let face = vec3(16.982, 40., 285.887);
    b.vines(face - X * 0.162, -X, 1.231, 1., true);
    // A miss drops onto the packing sling underneath. Both sides of
    // the sling hold a ladder. Neither ladder can cross the central gap.
    let basket = GAP + X * 1.762 - Y * 5.692;
    slab(b, basket, 1.871, 2.172, 0.694, Mat::Wood);
    for (q, d) in [(GAP, X), (spit, -X)] {
        // The coping sits flush against the square return of the sling.
        let face = q - d * 0.312 - Y * 2.799;
        let extent = vec3(0.392, 2.638, 1.473);
        painted(b, Mat::Wood, face, extent, BARK, 0.019);
        b.hull_at(Frame3::at(face), extent - Vec3::splat(0.024), Surface::Wood);
        b.vines(q + 0.087 * d - Y * 2.846, d, 1.258, 2.846, true);
        let tip = q - d * 0.389 - Z * 1.792;
        tube(b, tip - Y * 0.973, tip + Y * 0.736, 0.219, Mat::Wood, BARK);
        ring(b.buf(Mat::Gold, tip), tip + Y * 0.442, Y, 0.232, 0.053, 13);
    }
    b.leg(Move::Jump, GAP - X * 0.038, spit + X * 0.038);
    b.leg(Move::Walk, basket - X * 0.881, basket + X * 0.882);
    b.leg(Move::Walk, head + X * 0.169, LEFT - X * 0.346);
    pier(b, LEFT, RIGHT, 4.51, Some(Beat));
}
fn gallery(b: &mut Builder) {
    let wall = vec3(33.94, 43.468, 289.305);
    slab(
        b,
        vec3(32.346, 41., 286.884),
        1.346,
        6.711,
        0.687,
        Mat::Wood,
    );
    slab(
        b,
        vec3(32.289, 41., 295.037),
        1.292,
        1.473,
        1.122,
        Mat::Wood,
    );
    slab(
        b,
        vec3(36.784, 41., 290.343),
        3.281,
        6.236,
        0.793,
        Mat::PavingDeep,
    );
    // Angled slats over a seed cabinet. The archer cannot see the
    // narrow side of this wall until the player rounds the end.
    solid(b, Mat::StoneDeep, wall, vec3(0.456, 3.014, 4.21), SHADE);
    for i in -4..=4 {
        let p = wall + Z * i as f32 * 0.924;
        for k in [-1., 1.] {
            let side = p + X * k * 0.499;
            rod(
                b,
                Mat::Wood,
                side - Y * 2.546,
                side + Y * 2.824,
                0.083,
                BARK,
            );
            let a = side + Y * ((i % 3) as f32 * 0.35);
            let g = b.buf(Mat::Trim, a);
            g.tint = BRONZE;
            ring(g, a + X * k * 0.062, X, 0.308, 0.048, 12);
            g.tint = Vec3::ONE;
        }
        let c = p + Y * 3.07;
        tuft(b, c, 1.143, 1935 + i);
        if i % 3 == 0 {
            orchid(b, c + Y * 0.08, 1.241, PETAL, 1945 + i)
        }
    }
    // Ground approach around the deep end of the cabinet.
    let screen = vec3(39.512, 43.017, 290.694);
    solid(b, Mat::Stone, screen, vec3(0.572, 2.017, 5.552), JADE);
    b.vines(screen - X * 0.641, -X, 1.646, 1.978, true);
    for z in [285.64, 288.483, 292.963, 295.853] {
        let p = screen.with_z(z) - X * 0.592;
        tube(b, p - Y * 2.351, p + Y * 2.416, 0.212, Mat::Wood, BARK);
        tube(b, p + Y * 2.247, p + Y * 2.477, 0.25, Mat::Trim, BRONZE);
    }
    // Seed trays along the lip hide a crouched player. Stand up
    // early and the archer can still spot movement between the shoots.
    let tray = vec3(33.718, 41.389, 282.607);
    solid(b, Mat::Wood, tray, vec3(0.502, 0.947, 2.567), BARK);
    for i in 0..5 {
        let p = tray + Y * 0.966 + Z * ((i - 2) as f32 * 0.931);
        tuft(b, p, 1.097, 2519 + i);
        if i % 2 == 1 {
            orchid(b, p, 0.819, PETAL, 2531 + i);
        }
    }
    let endwall = vec3(36.977, 43.233, 284.392);
    solid(b, Mat::StoneDeep, endwall, vec3(2.857, 3.171, 0.382), JADE);
    for j in -2..=2 {
        let p = endwall + X * j as f32 * 1.097;
        let g = b.buf(Mat::Gold, p);
        ring(g, p + Z * 0.379, Z, 0.408, 0.065, 16);
        let r = p + Y * 3.217;
        tuft(b, r, 1.941, 2651 + j);
    }
    // The outside of this wall leads under the vaulted growth beds.
    // The high exit opens behind the archer facing the other way.
    let watch = vec3(36.395, 41., 286.648);
    b.sentry(
        SpawnKind::Archer,
        watch,
        135,
        Watch::Round(watch, watch + Z * 6.663),
    );
    b.trigger(
        Aabb::around(vec3(36.752, 41.599, 288.372), vec3(9.362, 8.54, 11.381)),
        Action::Wake(135),
    );
    b.leg(Move::Walk, RIGHT + X * 0.281, RIGHT + X * 1.248);
    b.leg(Move::Walk, watch, watch + Z * 8.61);
    b.leg(
        Move::Walk,
        vec3(32.111, 41., 295.107),
        vec3(36.711, 41., 295.107),
    );
    let foot = vec3(32.192, 35.617, 279.387);
    let pit = vec3(34.449, 35.617, 278.772);
    slab(b, pit, 6.727, 2.658, 1.341, Mat::StoneDeep);
    let door = foot.with_z(280.148);
    let rise = 41. - foot.y;
    solid(
        b,
        Mat::Wood,
        door + Y * (rise * 0.5) + Z * 0.676,
        vec3(1.167, rise * 0.5 - 0.163, 0.793),
        BARK,
    );
    b.vines(
        door + Y * (rise * 0.5) - Z * 0.075,
        -Z,
        1.073,
        rise * 0.5,
        true,
    );
    let dry = vec3(38.732, 35.617, 279.423);
    let height = G.y - dry.y;
    let toe = dry + Y * (height * 0.5);
    solid(
        b,
        Mat::StoneDeep,
        toe + Z * 0.612,
        vec3(1.737, height * 0.5 - 0.129, 0.616),
        SHADE,
    );
    b.vines(toe - Z * 0.089, -Z, 1.373, height * 0.5, true);
    let cap = vec3(38.19, 45.092, 281.445);
    slab(b, cap, 1.778, 1.989, 0.687, Mat::Wood);
    // The stone drainage tunnel is crossed in shadow. A slotted grille
    // makes the patrol visible above without exposing the traveller.
    let tunnel = vec3(34.628, 35.617, 278.619);
    for s in [-1., 1.] {
        let p = tunnel + Z * 2.364 * s;
        if s < 0. {
            solid(
                b,
                Mat::Stone,
                p + Y * 2.812,
                vec3(6.883, 3.541, 0.354),
                JADE,
            );
        } else {
            solid(
                b,
                Mat::Stone,
                p + Y * 2.228 + X * 0.381,
                vec3(1.104, 2.814, 0.354),
                JADE,
            );
        }
        for i in 0..3 {
            let q = p + X * (i as f32 * 1.229 - 0.952);
            tube(
                b,
                q - Y * 0.179,
                q + Y * 5.086,
                0.471,
                Mat::StoneDeep,
                SHADE,
            );
            for h in [0.286, 3.217, 4.173] {
                let a = q + Y * h;
                tube(b, a - Y * 0.135, a + Y * 0.137, 0.521, Mat::Trim, BRONZE);
            }
        }
    }
    for j in -2..=2 {
        let center = tunnel + Y * 4.569 + X * (j as f32 * 0.567 + 0.27);
        girder(
            b,
            center - Z * 2.664,
            center + Z * 2.677,
            0.152,
            0.211,
            Mat::Wood,
            BARK,
        );
    }
    let lintel = tunnel + X * 0.207 + Y * 2.539;
    solid(b, Mat::StoneDeep, lintel, vec3(0.526, 1.349, 2.264), SHADE);
    for i in [-1., 1.] {
        let c = lintel + X * i * 1.509 + Z * 1.444;
        super::fig::pendant(b, c + Y * 1.657, 0.781, 0.372);
    }
    b.leg(Move::Walk, foot, foot - Z * 0.81);
    b.item(Pickup::Medkit, pit - X * 5.242 + Y * 0.62);
    let lamprey = vec3(29.071, 41.137, 277.683);
    terrain::waterfall(b, lamprey, X, 0.736, lamprey.y - 35.52, 0.537);
    terrain::rock(
        b,
        lamprey - Y * 1.473 - X * 1.023,
        vec3(1.49, 3.247, 1.962),
        3855,
    );
    tuft(b, lamprey, 2.971, 3872);
    orchid(b, lamprey + Y * 0.215, 1.781, PETAL, 3879);
}

fn beds(b: &mut Builder) {
    let ridge = vec3(34.478, 55.473, 289.77);
    // A bentwood roof like the inside of a seed hull. An open spine
    // throws narrow bars of sunlight across the beds and the walkway.
    for sign in [-1., 1.] {
        let mut ribs = Buf {
            tint: SHADE,
            ..Default::default()
        };
        let profile = |u: f32, v: f32| {
            let bow = 0.88 + 0.139 * (v * PI).sin();
            ridge
                + X * sign * bow * (1.076 + u * 5.561)
                + Z * (v - 0.5) * 22.78
                + Y * (0.882 * (v * PI).sin() - u * u * 5.163)
        };
        for j in 0..11 {
            let path = (0..=12)
                .map(|i| profile(i as f32 / 12., j as f32 * 0.1))
                .collect::<Vec<_>>();
            ribs.tube(&path, 0.154, 0.241, 9);
        }
        for i in 0..6 {
            let pts = (0..=17)
                .map(|j| profile(i as f32 * 0.2, j as f32 / 17.))
                .collect::<Vec<_>>();
            ribs.tube(&pts, 0.096, 0.084, 7);
        }
        b.buf(Mat::Wood, ridge).append(&ribs, Mat4::IDENTITY);
        let mut tiles = Buf {
            tint: JADE,
            ..Default::default()
        };
        for i in 0..10 {
            if (i + if sign > 0. { 1 } else { 0 }) % 3 == 0 {
                continue;
            }
            let v = i as f32 * 0.1;
            tiles.surface(13, 4, |a, c| profile(a, v + c * 0.098) + Y * 0.061);
        }
        b.buf(Mat::Trim, ridge).append(&tiles, Mat4::IDENTITY);
        for i in [0, 5, 10] {
            // Keep the middle bay open above the drum-driven bridge.
            if i == 5 && sign < 0. {
                continue;
            }
            let shoulder = profile(1., i as f32 * 0.1);
            let elbow = shoulder - Y * 4.053 - X * sign * 0.479;
            let root = elbow.with_y(27.8) + X * sign * 1.345;
            trunk(
                b,
                &[root.with_y(-15.), root, elbow, shoulder],
                1.283,
                0.426,
                BARK,
            );
            let inset = shoulder - X * sign * 0.72 + Z * (if i == 10 { -0.742 } else { 0.742 });
            terrain::hanging_vines(
                b,
                inset,
                inset + Z * 1.627,
                -X * sign,
                2.594,
                4482 + i as u32,
            );
            let bed = elbow + X * sign * 1.268;
            tuft(b, bed, 3.799, i + 4370);
            orchid(b, bed + Y * 0.253, 2.814, PETAL, i + 4339);
        }
    }
    for (i, z) in [281.023, 289.821, 297.826].into_iter().enumerate() {
        let q = ridge.with_z(z);
        girder(
            b,
            q - X * 1.486,
            q + X * 1.482,
            0.192,
            0.27,
            Mat::Wood,
            BARK,
        );
        let at = q - Y * (5.417 - i as f32 * 1.086);
        rod(b, Mat::Wood, q, at, 0.089, BARK);
        bulb(b, at, 1.272, 4254 + i as i32);
    }
    let altar = vec3(35.263, 41., 296.451);
    for x in [-1.779, 0., 1.867] {
        let p = altar + X * x;
        weave::bed(b, p, 0.751, PETAL, 4413 + x as i32);
    }
    // An opening at each end frames the drum and the organ.
    for q in [vec3(34.742, 52.574, 287.818), vec3(34.742, 52.574, 293.627)] {
        let p = q - X * 1.49 - Y * 3.135;
        rod(b, Mat::Wood, q, q + Y * 3.753, 0.137, BARK);
        rod(b, Mat::Trim, p, q, 0.119, BRONZE);
        rod(b, Mat::Trim, p + X * 2.897, q, 0.118, BRONZE);
        super::fig::pendant(b, p + X * 1.241 + Y * 1.907, 1.612, 0.544);
    }
}
pub(super) fn build(b: &mut Builder) {
    fig(b);
    gallery(b);
    beds(b);
}
