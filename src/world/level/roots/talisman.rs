//! A clue in repoussé on one side of each die. Reading the matching
//! word on the brake lets the player turn it over to reveal the seal.
use super::*;
use grove::{fallvine, spray};
use houses::{DEEP, HEAT, LIGHT, lantern};
use sculpture::{blade, oval};
use works::{Solid, solid_model};
const PELT: Vec3 = vec3(0.949, 0.739, 0.381);
const TEAL: Vec3 = vec3(0.111, 0.429, 0.443);
const GOLD: Vec3 = vec3(0.988, 0.683, 0.222);

fn koi(g: &mut Buf, p: Vec3, s: f32) {
    let x = X * s;
    let y = Y * s;
    let head = p - x * 0.57;
    oval(g, head, vec3(0.489, 0.514, 0.094), Quat::IDENTITY, 12);
    let spine = p + x * 0.472;
    let tail = p + x * 1.137 - y * 0.191;
    blade(g, p - x * 0.512, tail, -Z, 0.427, 0.191);
    blade(
        g,
        p - x * 0.499 + y * 0.287,
        spine + y * 0.729,
        -Z,
        0.184,
        0.093,
    );
    for k in [-1., 1.] {
        blade(
            g,
            tail - x * 0.182,
            tail + x * 0.524 + y * k * 0.494,
            -Z,
            0.203,
            0.134,
        );
    }
    let eye = head - x * 0.177 + y * 0.106 - Z * 0.108;
    g.tint = INK;
    oval(g, eye, Vec3::splat(0.079), Quat::IDENTITY, 7);
    g.tint = LIME;
    for j in 0..3 {
        let a = spine - x * (j as f32 * 0.23) - Z * 0.207;
        g.tube(
            &[a - y * 0.186, a + x * 0.128, a + y * 0.227],
            0.032,
            0.039,
            6,
        )
    }
    g.tint = PELT
}
fn orchard(g: &mut Buf, p: Vec3) {
    for j in 0..6 {
        let d = Quat::from_rotation_z(TAU * j as f32 / 6.) * X;
        let a = p + Y * 0.404 + d * 0.537;
        blade(
            g,
            a - d * 0.339,
            p + Y * 0.404 + d * 1.347,
            -Z,
            0.359,
            0.163,
        )
    }
    g.tint = LIME;
    let q = p + Y * 0.371;
    oval(g, q, vec3(0.473, 0.429, 0.194), Quat::IDENTITY, 11);
    let foot = p - Y * 1.837;
    g.tube(&[q, foot + Y * 0.747 + X * 0.323, foot], 0.111, 0.093, 8);
    for s in [-1., 1.] {
        blade(
            g,
            foot + Y * 0.115,
            foot + X * 1.163 * s + Y * 0.758,
            -Z,
            0.216,
            0.104,
        )
    }
}
fn swift(g: &mut Buf, p: Vec3) {
    let head = p + Y * 0.443;
    oval(g, head, vec3(0.336, 0.349, 0.169), Quat::IDENTITY, 11);
    g.tube(
        &[head + X * 0.241, head + X * 0.853 + Y * 0.142],
        0.196,
        0.012,
        6,
    );
    oval(g, p, vec3(0.412, 0.783, 0.217), Quat::IDENTITY, 12);
    for s in [-1., 1.] {
        let x = X * s;
        let elbow = p + x * 0.744 + Y * 0.339;
        g.tube(&[p, elbow, p + x * 1.438 + Y * 1.217], 0.261, 0.123, 8);
        for j in 0..5 {
            let u = j as f32 * 0.221;
            let root = elbow.lerp(p + x * 1.437 + Y * 1.327, u);
            let tip = p + x * (0.804 + u * 1.077) + Y * (u * 1.436 - 0.774);
            blade(g, root, tip, -Z, 0.161, 0.096)
        }
        blade(
            g,
            p - Y * 0.318,
            p + x * 0.498 - Y * 1.733,
            -Z,
            0.214,
            0.131,
        )
    }
    g.tint = INK;
    oval(
        g,
        head + X * 0.171 + Y * 0.109 - Z * 0.151,
        Vec3::splat(0.063),
        Quat::IDENTITY,
        7,
    )
}
pub(super) fn die(b: &mut Builder, i: usize) -> Solid {
    let mut m = Model::new();
    let shell = part(
        &mut m,
        Mat::Trim,
        [vec3(0.086, 0.293, 0.402), DEEP, vec3(0.584, 0.21, 0.134)][i],
    );
    shell.lathe(
        Frame3 {
            at: Vec3::ZERO,
            rot: Quat::from_rotation_x(FRAC_PI_2),
        },
        &[
            (0., -0.08),
            (1.972, -0.113),
            (2.166, -0.178),
            (2.201, 0.),
            (2.158, 0.17),
            (2.049, 0.137),
            (0., 0.087),
        ],
        24,
        true,
    );
    let face = part(&mut m, Mat::Gold, PELT);
    ring(face, -Z * 0.157, Z, 2.048, 0.056, 24);
    let p = -Z * 0.194;
    match i {
        0 => {
            for s in [-1., 1.] {
                koi(face, p + Y * s * 0.59, s)
            }
        }
        1 => orchard(face, p),
        _ => swift(face, p),
    }
    let g = part(&mut m, Mat::Glow, MINT);
    mechanisms::glyph(g, Z * 0.293, Z, i, 1.681);
    ring(g, Z * 0.173, Z, 2.106, 0.079, 24);
    solid_model(b, m)
}

pub(super) fn turn(c: &City, f: &Keys, i: usize) -> (Vec3, Quat) {
    let key = puzzle::NAMES[i];
    let at = DIALS[i] + vec3(0., 3.648, 9.916);
    let u = if !f.contains(&key) {
        0.
    } else if let Some((k, _, v)) = c.start
        && k == key
    {
        city::ease(v / 1.236)
    } else {
        1.
    };
    (at, Quat::from_rotation_y(PI * u))
}

fn scallop(b: &mut Builder) {
    let p = DIALS[0] + vec3(0., 3.719, 13.432);
    let mut ribs = Buf {
        tint: PELT,
        ..Default::default()
    };
    let mut shell = Buf::default();
    // Each rib grows out of the whorl behind the water die.
    for j in 0..17 {
        let a = PI * j as f32 / 16.;
        let d = vec3(a.cos(), a.sin(), 0.);
        let ridge = p + d * 7.193 - Y * 0.629;
        let far = p + d * 7.981 - Z * 0.781;
        let start = p + d * 2.873 - Z * 0.163;
        shell.tint = if j % 2 == 0 { TEAL } else { DEEP };
        blade(&mut shell, start, far, -Z, 0.926, 0.748);
        let v = p + d * 5.336 - Z * 0.851;
        ribs.tube(&[start - Z * 0.174, v, far - Z * 0.258], 0.091, 0.173, 7);
        oval(
            &mut ribs,
            ridge - Z * 0.584,
            Vec3::splat(0.216),
            Quat::IDENTITY,
            9,
        )
    }
    let root = p.with_y(DIALS[0].y);
    solid(
        b,
        Mat::Tiles,
        p + Z * 0.616,
        vec3(7.148, 4.167, 0.437),
        TEAL,
    );
    let mut body = Buf {
        tint: DEEP,
        ..Default::default()
    };
    body.arch(Frame3::at(p + Z * 0.693), 7.623, 3.937, 0.961, 0., PI);
    cast(b, Mat::Stone, p, &body);
    for s in [-1., 1.] {
        let q = root + X * s * 6.519 - Z * 0.733;
        let hook = q + Y * 11.934;
        tube(b, q - Y * 0.553, hook, 0.87, Mat::Stone, LIGHT);
        tube(b, q - Y * 0.31, q + Y * 2.489, 1.128, Mat::Tiles, TEAL);
        for h in [2.516, 3.096, 9.843, 11.672] {
            let a = q + Y * h;
            tube(b, a - Y * 0.179, a + Y * 0.163, 1.033, Mat::Tiles, DEEP);
            ring(&mut ribs, a - Y * 0.139, Y, 1.064, 0.071, 13);
        }
        let arm = hook - Z * 3.611 - Y * 1.263;
        girder(
            b,
            arm + Z * 3.901,
            arm - Z * 0.697,
            0.227,
            0.21,
            Mat::Wood,
            LIME,
        );
        girder(
            b,
            q + Y * 7.649,
            arm + Z * 0.497,
            0.177,
            0.167,
            Mat::Wood,
            MOSS,
        );
        lantern(b, arm - Y * 3.363, 3.423, true);
        fallvine(b, hook - Z * 0.991, 4.373 + 1.261 * s, -Z, 185);
        spray(
            b,
            q - Z * 2.35 + X * 0.39 * s + Y * 0.163,
            1.184,
            151 + s as i32,
        );
        spray(b, q - Z * 1.738 - X * 0.911 * s, 0.671, 324 + s as i32)
    }
    // Head room above the climbable tips of the scallop.
    let q = p + Y * 9.169;
    let lip = q + Z * 0.274;
    brace::course(b, Mat::StoneDeep, lip, vec3(7.219, 0.42, 1.119), LIME);
    for j in -4..=4 {
        let at = lip + X * (1.477 * j as f32);
        let k = j as f32;
        let end = at + Y * (3.678 - k.abs() * 0.491);
        let s = vec3(0.329, 0.281, 0.441);
        oval(&mut shell, end, s, Quat::IDENTITY, 9);
        ribs.tube(&[at, end], 0.273, 0.157, 9);
        if j % 2 == 0 {
            // Hang the vine from the finial. Its woody stem used to
            // pass through a climber standing on the scallop below.
            let reach = (end.y - lip.y - 0.418).max(0.72);
            fallvine(b, end - Z * 0.283, reach, -Z, 123 + j);
        }
    }
    cast(b, Mat::Gold, p, &ribs);
    cast(b, Mat::Tiles, p, &shell);
    // Carved face under the abutment of the counterweight stairs.
    let face = DIALS[0] + vec3(-7.569, 0., 7.936);
    for j in 0..4 {
        let n = j as f32;
        let foot = face + Z * 1.867 * n;
        let h = 13.881 + 3.713 * (n * 1.243).sin();
        solid(
            b,
            Mat::Tiles,
            foot + Y * (h * 0.5),
            vec3(0.377, h * 0.5, 0.866),
            if j % 2 == 0 { TEAL } else { DEEP },
        );
        let edge = foot + X * 0.38;
        for k in 0..4 {
            let p = edge + Y * ((k as f32 + 0.5) * h / 4.);
            let mut mark = Buf {
                tint: PELT,
                ..Default::default()
            };
            for s in [-1., 1.] {
                let tip = p + Z * s * 0.779 + Y * 0.363;
                blade(&mut mark, p - Y * 0.66, tip, X, 0.191, 0.146)
            }
            cast(b, Mat::Gold, p, &mark)
        }
    }
}

fn arbor(b: &mut Builder) {
    let at = DIALS[1] + Z * 12.576;
    let mut bark = Buf {
        tint: LIGHT,
        ..Default::default()
    };
    let mut leaf = Buf {
        tint: TEAL,
        ..Default::default()
    };
    // The west side of this tree has been cut back for the lift.
    // Keep the entire prism above the quay clear as the cage rises.
    {
        let s = 1.;
        let v = X;
        let foot = at + v * 5.299;
        let node = foot - v * 0.583 + Y * 6.836;
        let crown = at + v * 1.663 + Y * (10.485 + s * 0.351);
        bark.tube(
            &[
                foot - Y * 0.317,
                foot - v * 0.418 + Y * 1.36,
                foot + v * 0.681 + Y * 4.118,
                node,
                crown,
                crown - v * 3.297 + Y * 0.243,
            ],
            0.748,
            0.254,
            10,
        );
        let arm = node + v * 2.943 + Y * 2.416;
        bark.tube(&[node - Y * 0.299, node + Y * 1.793, arm], 0.344, 0.19, 9);
        for j in 0..4 {
            let k = j as f32;
            let q = node.lerp(crown, k / 4.);
            let d = Y * (2.377 + 0.291 * k) + v * (2.183 - 0.712 * k);
            blade(&mut leaf, q, q + d, -Z, 0.659, 0.439);
            if j % 2 == 0 {
                fallvine(b, q - Z * 0.224, 2.061 + k * 0.76, -Z, 311 + j)
            }
        }
        let hook = arm - Z * 0.109;
        lantern(b, hook - Y * 3.119, 3.177, true);
        spray(b, foot - Z * 1.267, 0.919, 174 + s as i32);
        spray(b, arm, 1.319, 742 + s as i32);
        fallvine(b, arm, 3.791, -Z, 227 + s as i32);
    }
    cast(b, Mat::Wood, at, &bark);
    cast(b, Mat::Tiles, at, &leaf);
}

fn perch(b: &mut Builder) {
    let q = G + Z * 12.636;
    let ledge = q + Y * 8.729;
    for s in [-1., 1.] {
        let p = q + X * s * 5.661;
        tube(b, p - Y * 0.326, p + Y * 9.673, 0.736, Mat::Stone, LIME);
        tube(b, p + Y * 6.669, p + Y * 8.969, 0.941, Mat::Tiles, HEAT);
        for j in 0..4 {
            let a = p + Y * (1.368 + j as f32 * 1.316);
            let mut stripe = Buf {
                tint: GOLD,
                ..Default::default()
            };
            ring(&mut stripe, a, Y, 0.71, 0.134, 10);
            cast(b, Mat::Gold, a, &stripe)
        }
        spray(b, p - Z * 1.453 + X * s * 0.496, 1.614, 261 + s as i32);
        let end = ledge + X * s * 7.11;
        lantern(b, end - Y * 3.676, 3.779, true);
        fallvine(b, end - Z * 0.793, 3.114 - 0.711 * s, -Z, 135 + s as i32)
    }
    solid(b, Mat::Wood, ledge, vec3(7.571, 0.521, 0.966), LIGHT);
    solid(
        b,
        Mat::Trim,
        ledge + Y * 0.512,
        vec3(7.338, 0.144, 1.071),
        GOLD,
    );
    song::kingfisher(b, ledge + Y * 3.171 - Z * 0.511, -Z, 1.146);
    lamp(
        b,
        ledge + Y * 3.177 - Z * 4.925,
        vec3(3.671, 2.911, 1.533),
        9.418,
    )
}
pub(super) fn build(b: &mut Builder) {
    scallop(b);
    arbor(b);
    perch(b)
}
