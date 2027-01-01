//! A casting hall under two uneven roofs. The ring on the yardarm
//! crosses the cooling bed. There is also a way up from its far end
//! for a missed swing and for players coming from the service lane.
use super::super::{
    craft::{fixtures::*, slab},
    shapes::Buf,
};
use super::*;
use Flag::*;
use bells::{BRASS, IVORY, Motion, TEAL, WINE, moving, stripe};
use carver::{INK, MINT, PINK, block};
use std::f32::consts::TAU;
const Y: Vec3 = Vec3::Y;
const LOW: f32 = 4.7;
const VERT: Vec3 = vec3(0.094, 0.344, 0.321);
const HALL: Vec3 = vec3(-74.911, 12.591, 99.141);

pub(super) fn view() -> (Vec3, Vec3, f32) {
    (
        vec3(-59.071, 8.113, 98.126),
        vec3(-79.871, 10.731, 99.171),
        0.879,
    )
}
fn casting(b: &mut Builder) {
    let mut bell = Model::new();
    let g = part(&mut bell, Mat::Trim, MINT);
    g.lathe(
        Frame3::at(Vec3::ZERO),
        &[
            (0., 0.656),
            (0.453, 0.612),
            (0.756, 0.524),
            (0.814, 0.21),
            (1.153, 0.114),
            (1.327, -0.174),
            (1.471, -0.777),
            (1.498, -1.462),
            (1.614, -1.992),
            (1.781, -2.427),
            (1.961, -2.721),
            (2.255, -2.981),
            (2.651, -3.201),
            (2.673, -3.399),
            (2.341, -3.455),
            (2.205, -3.226),
            (1.544, -2.654),
            (1.292, -1.664),
            (1.031, -0.547),
            (0., -0.457),
        ],
        32,
        true,
    );
    let g = part(&mut bell, Mat::Gold, BRASS);
    for (dy, r, w) in [
        (-0.301, 1.349, 0.077),
        (-1.968, 1.633, 0.078),
        (-2.191, 1.744, 0.044),
        (-3.223, 2.689, 0.104),
    ] {
        ring(g, Y * dy, Y, r, w, 32)
    }
    for i in 0..12 {
        let n = Quat::from_rotation_y(TAU * i as f32 / 12.) * N;
        let p = n * 1.474 - Y * 1.18;
        ring(g, p, n, 0.312, 0.046, 14);
        let tip = n * 1.672 - Y * 2.06;
        g.tube(&[p - Y * 0.301, tip], 0.047, 0.065, 7);
        rivet(g, p, n, 0.103);
    }
    g.tube(&[-Y * 0.33, -Y * 3.348], 0.139, 0.163, 9);
    ball(g, -Y * 3.433, 0.345);
    for side in [-1., 1.] {
        let r = E * side;
        ring(g, r * 0.69 + Y * 0.625, N, 0.383, 0.098, 16);
        g.tube(
            &[r * 0.683 + Y * 0.962, r * 0.683 + Y * 6.381],
            0.079,
            0.074,
            9,
        )
    }
    box_at(
        &mut bell,
        Mat::Wood,
        Y * 1.044,
        vec3(1.647, 0.204, 0.198),
        WINE,
    );
    moving(b, HALL, Motion::CastBell, bell);
    for side in [-1., 1.] {
        let z = HALL.z + side * 5.467;
        let post = HALL.with_z(z).with_y(LOW);
        block(
            b,
            Mat::Stone,
            post + Y * 1.192,
            vec3(0.883, 1.273, 0.681),
            IVORY,
        );
        block(
            b,
            Mat::Wood,
            post + Y * 8.486,
            vec3(0.498, 6.451, 0.494),
            INK,
        );
        for h in [0.37, 2.281, 7.461, 11.992, 13.858] {
            block(b, Mat::Trim, post + Y * h, vec3(0.772, 0.214, 0.736), MINT)
        }
        girder(
            b,
            post + Y * 10.584,
            post - N * side * 2.848 + Y * 14.021,
            0.183,
            0.253,
            Mat::Wood,
            WINE,
        );
        carver::sconce(b, post + Y * 4.508 + E * 0.487, E, 1.327);
    }
    let beam = HALL.with_y(19.006);
    block(b, Mat::Wood, beam, vec3(0.683, 0.389, 6.761), INK);
    for k in 0..2 {
        let axis = beam + E * (1.863 * k as f32 - 0.941);
        let mut wheel = Model::new();
        let g = part(&mut wheel, Mat::Trim, TEAL);
        ring(g, Vec3::ZERO, E, 1.154, 0.153, 24);
        g.tube(&[W * 0.408, E * 0.404], 0.361, 0.363, 10);
        let g = part(&mut wheel, Mat::Gold, BRASS);
        for j in 0..8 {
            let up = Quat::from_rotation_x(j as f32 * PI / 4.) * Y;
            g.tube(&[up * 0.173, up * 1.15], 0.078, 0.104, 8)
        }
        moving(b, axis, Motion::Pulley(k), wheel);
    }
}

// Clear the width of each takeoff. The stone stays solid all the way
// down, including the lip of the cool chimney and the shelf of the die.
fn kiln(b: &mut Builder, p: Vec3, x: f32, z: f32, dir: Vec3, dyed: Vec3) {
    let h = p.y - LOW;
    let rock = p - Y * h * 0.5;
    block(
        b,
        Mat::StoneDeep,
        rock,
        vec3(x - 0.233, 0.19 + h * 0.5 - 0.263, z - 0.228),
        IVORY,
    );
    block(
        b,
        Mat::Tiles,
        p - Y * 0.317,
        vec3(x - 0.093, 0.131, z - 0.127),
        dyed,
    );
    block(b, Mat::Stone, p - Y * 0.092, vec3(x, 0.109, z), IVORY);
    block(
        b,
        Mat::Trim,
        p.with_y(LOW + 0.061),
        vec3(x - 0.095, 0.102, z + 0.017),
        dyed,
    );
    let rim = p.with_y(LOW) + dir * (z - 0.215);
    let w = (x * 0.478).min(1.139);
    let mid = rim + Y * (h * 0.407);
    carver::arch(b, mid, dir, w, 0.507, 0.166, IVORY);
    for s in [-1., 1.] {
        let c = mid + E * (w + 0.076) * s - Y * (h * 0.197);
        block(b, Mat::Stone, c, vec3(0.101, h * 0.223, 0.172), IVORY);
    }
    let face = mid + dir * 0.082;
    painted(
        b,
        Mat::Ember,
        face - Y * (h * 0.123),
        vec3(w - 0.036, 0.221 * h, 0.021),
        PINK,
        0.018,
    );
    for j in -3..=3 {
        let c = face + dir * 0.056 + E * j as f32 * (w * 0.274);
        rod(
            b,
            Mat::Trim,
            c - Y * (h * 0.347),
            c + Y * (h * 0.101),
            0.052,
            INK,
        )
    }
    lamp(
        b,
        rim + dir * 1.014 + Y * 0.869,
        vec3(2.927, 0.811, 0.32),
        5.76,
    )
}
fn scaffold(b: &mut Builder, p: Vec3, x: f32, z: f32, silk: Option<Vec3>) {
    let half = vec3(x, 0., z);
    if let Some(t) = silk {
        district::cloth_floor(b, p - half - Y * 0.446, p + half, t);
    } else {
        slab(b, p, x, z, 0.387, Mat::Wood)
    }
    for i in [-1., 1.] {
        let a = p + E * (x - 0.323) * i;
        for j in [-1., 1.] {
            let pin = a + N * (z - 0.341) * j;
            post(b, pin.with_y(LOW), p.y - 0.335);
            if p.y > 8.1 {
                let c = pin - Y * 2.301;
                girder(
                    b,
                    c,
                    pin - Y * 0.498 - N * j * (z - 0.491),
                    0.096,
                    0.132,
                    Mat::Wood,
                    IVORY,
                );
                tube(b, c - Y * 0.136, c + Y * 0.149, 0.233, Mat::Trim, BRASS)
            }
        }
        let line = p + N * (z - 0.143) * i - Y * 0.527;
        girder(
            b,
            line + E * (x - 0.029),
            line - E * (x - 0.029),
            0.074,
            0.134,
            Mat::Trim,
            VERT,
        );
    }
}

fn spool(b: &mut Builder, c: Vec3, dir: Vec3, flag: Flag, eye: Vec3) {
    winch(b, c, dir, flag, Some(StoreChain));
    let guide = c - dir * 1.25 + Y * 4.4;
    for side in [-1., 1.] {
        let f = guide.with_y(c.y) + N * side * 1.771;
        post(b, f, guide.y + 0.246);
        tube(b, f + Y * 3.928, f + Y * 4.601, 0.279, Mat::Trim, BRASS)
    }
    block(b, Mat::Wood, guide, vec3(0.144, 0.137, 1.927), INK);
    stripe(b, guide, guide.with_y(c.y + 0.9), 0.062);
    b.hull(
        guide.with_y(c.y + 1.24) - vec3(0.071, 0., 0.071),
        guide + vec3(0.071, 0., 0.071),
        Surface::Wood,
    );
    // First run goes to a sheave on the beam above the big bell.
    let high = HALL + Y * 6.499 - dir * 0.926;
    stripe(b, guide, high, 0.069);
    stripe(b, high, eye, 0.075);
    stripe(b, eye, eye.with_y(11.18), 0.071);
    let mut g = Buf {
        tint: VERT,
        ..Default::default()
    };
    for j in [eye, guide] {
        g.tube(&[j - E * 0.217, j + E * 0.229], 0.441, 0.444, 14);
        ring(&mut g, j + dir * 0.177, E, 0.416, 0.089, 14)
    }
    cast(b, Mat::Trim, guide, &g)
}

fn gallery(b: &mut Builder) {
    // On this side take off from the firebox, then the inspection catwalk.
    kiln(b, vec3(-59.98, 6.906, 87.148), 2.956, 2.293, N, TEAL);
    scaffold(b, vec3(-66.544, 9.18, 87.037), 3.464, 2.077, None);
    kiln(b, vec3(-75.944, 8.83, 87.263), 2.921, 1.83, N, TEAL);
    scaffold(b, vec3(-86.98, 9.2, 87.112), 5.004, 2.038, None);
    scaffold(b, vec3(-86.49, 9.205, 91.697), 2.523, 2.434, Some(TEAL));
    spool(
        b,
        vec3(-89., 9.2, 87.),
        E,
        CraneEast,
        vec3(-99.35, 13.6, 96.),
    );
    let hook = vec3(-86.49, 16.551, 99.166);
    let top = hook + Y * 1.647;
    b.grapple_facing(hook, 5.5, top, N);
    b.level.camera_hints.push(crate::world::CameraHint {
        min: vec3(-88.81, 9.04, 90.089),
        max: vec3(-84.497, 9.967, 94.318),
        dir: vec3(0., 0.156, 1.),
        dist: 6.024,
        fov: 1.257,
    });
    for side in [-1., 1.] {
        let c = top + E * side * if side < 0. { 6.482 } else { 5.711 };
        let a = c.with_z(93.69);
        let d = c.with_z(104.977);
        for q in [a, d] {
            let p = q.with_y(LOW);
            block(
                b,
                Mat::Stone,
                p + Y * 0.894,
                vec3(0.487, 0.982, 0.491),
                IVORY,
            );
            tube(b, p + Y * 1.653, q, 0.276, Mat::Trim, VERT);
            for h in [1.929, 5.29, 11.71, 13.391] {
                tube(b, p + Y * h, p + Y * (h + 0.277), 0.369, Mat::Trim, BRASS)
            }
        }
        girder(
            b,
            a + S * 0.544,
            d + N * 0.534,
            0.381,
            0.283,
            Mat::Wood,
            WINE,
        );
        girder(
            b,
            a - Y * 2.985,
            c + S * 2.536,
            0.171,
            0.172,
            Mat::Trim,
            VERT,
        );
        girder(
            b,
            d - Y * 2.792,
            c + N * 2.552,
            0.171,
            0.172,
            Mat::Trim,
            VERT,
        )
    }
    block(
        b,
        Mat::Wood,
        top + Y * 0.134,
        vec3(7.193, 0.278, 0.446),
        IVORY,
    );
    block(
        b,
        Mat::Trim,
        top + Y * 0.533,
        vec3(7.331, 0.144, 0.523),
        VERT,
    );
    // Lower cooling bed. Both steps fit below the east edge of the far
    // landing, so missing the swing costs a climb, never a second circuit.
    kiln(b, vec3(-91.692, 6.937, 108.239), 1.566, 1.878, S, WINE);
    scaffold(b, vec3(-86.869, 9.244, 108.376), 3.172, 3.094, Some(WINE));
    // A diagonal crossing to a broken flue and the long back of a furnace.
    scaffold(b, vec3(-79.553, 9.934, 110.936), 1.578, 1.778, None);
    kiln(b, vec3(-73.855, 9.457, 108.184), 1.738, 1.866, S, WINE);
    scaffold(b, vec3(-68.307, 9.169, 109.847), 1.792, 1.809, None);
    scaffold(b, vec3(-60.748, 9.2, 110.147), 3.648, 2.232, None);
    spool(
        b,
        vec3(-60., 9.2, 110.),
        W,
        CraneWest,
        vec3(-99.35, 13.6, 103.),
    );

    b.start_route(vec3(-58., 6.906, 87.));
    b.go(Move::Walk, vec3(-61.58, 6.906, 87.));
    b.leg(
        Move::Jump,
        vec3(-69.761, 9.18, 87.),
        vec3(-73.223, 8.83, 87.),
    );
    b.leg(
        Move::Jump,
        vec3(-78.641, 8.83, 87.),
        vec3(-82.184, 9.2, 87.),
    );
    b.start_route(vec3(-86.49, 9.205, 93.3));
    b.go(Move::Swing, hook);
    b.go(Move::Swing, vec3(-86.469, 9.244, 106.539));
    b.leg(
        Move::Jump,
        vec3(-84.106, 9.244, 110.094),
        vec3(-80.856, 9.934, 110.577),
    );
    b.leg(
        Move::Jump,
        vec3(-66.929, 9.169, 109.847),
        vec3(-64.013, 9.2, 110.),
    );
}

// Sunlit teeth of the roof alternate with dark timber and glazed cheeks.
// Keep the roof nearest the grapple open throughout its entire arc.
fn works(b: &mut Builder) {
    // Set the clerestory above the highest working scaffold. Its little
    // sills once formed a staircase from the furnace to the town roofs.
    for (z, s) in [(81.446, 1.), (116.562, -1.)] {
        block(
            b,
            Mat::Plaster,
            vec3(-73.61, 18.802, z),
            vec3(26.693, 6.067, 0.412),
            BRICK,
        );
        block(
            b,
            Mat::Stone,
            vec3(-73.628, 24.947, z),
            vec3(26.789, 0.167, 0.596),
            IVORY,
        );
        block(
            b,
            Mat::Tiles,
            vec3(-73.622, 25.154, z + s * 0.048),
            vec3(26.824, 0.137, 0.77),
            TEAL,
        );
    }
    for (j, x) in [-91.6, -75.3, -58.55].into_iter().enumerate() {
        let span = if j == 1 { 7.348 } else { 6.943 };
        for (s, z) in [(1., 82.103), (-1., 115.927)] {
            let n = N * s;
            let wall = vec3(x, 11.347, z);
            let lamp = wall + Y * 8.847 + n * 0.411;
            block(
                b,
                Mat::Wood,
                lamp + Y * 1.098,
                vec3(span, 0.217, 0.427),
                INK,
            );
            for side in [-1., 1.] {
                let head = lamp + E * side * (span - 0.411);
                let foot = head.with_y(LOW);
                block(
                    b,
                    Mat::Stone,
                    foot + Y * 8.141,
                    vec3(0.415, 8.264, 0.373),
                    IVORY,
                );
                block(
                    b,
                    Mat::Tiles,
                    foot + Y * 15.296,
                    vec3(0.493, 0.319, 0.544),
                    MINT,
                );
                girder(
                    b,
                    head - Y * 0.362,
                    head + n * 3.141 + Y * 2.871,
                    0.132,
                    0.178,
                    Mat::Wood,
                    WINE,
                )
            }
            let r = if s > 0. { 1. } else { 0.539 };
            for k in -1..=1 {
                let q = wall + E * 4.035 * k as f32 + Y * (5.044 - r);
                carver::light(b, q, n, 1.381, 2.682, k != 0 || j == 1)
            }
            let base = lamp + Y * 1.36;
            let tip = base + n * 4.277 + Y * 1.848;
            let middle = (tip + base) * 0.5;
            let rot = Quat::from_rotation_x(-s * 0.4076);
            let f = Frame3 { at: middle, rot };
            let half = vec3(span + 0.054, 0.145, 2.382);
            b.show_at(Mat::Tiles, f, half, VERT);
            b.hull_at(f, half - Vec3::splat(0.018), Surface::Stone);
            block(b, Mat::Trim, tip, vec3(span + 0.097, 0.272, 0.123), TEAL);
            for t in -2..=2 {
                let d = E * t as f32 * (span - 0.113) * 0.499;
                girder(
                    b,
                    base + d - Y * 0.107,
                    tip + d - Y * 0.107,
                    0.108,
                    0.197,
                    Mat::Wood,
                    IVORY,
                )
            }
        }
    }
    for p in [
        vec3(-63.671, 4.7, 93.481),
        vec3(-81.244, 4.7, 104.842),
        vec3(-58.301, 4.7, 104.931),
    ] {
        let mut metal = Buf {
            tint: VERT,
            ..Default::default()
        };
        metal.lathe(
            Frame3::at(p),
            &[
                (0., -0.151),
                (1.307, -0.064),
                (1.376, 0.256),
                (1.159, 0.343),
                (1.026, 0.771),
                (0.896, 1.19),
                (0.726, 1.341),
                (0.318, 1.395),
                (0., 1.512),
            ],
            18,
            true,
        );
        for y in [0.23, 0.47, 1.139] {
            metal.tint = BRASS;
            ring(&mut metal, p + Y * y, Y, 1.376 - y * 0.383, 0.058, 18);
        }
        cast(b, Mat::Trim, p, &metal)
    }
    for z in [89.372, 110.029] {
        let p = vec3(-97.85, 4.7, z);
        block(
            b,
            Mat::StoneDeep,
            p + Y * 0.195,
            vec3(1.927, 0.253, 1.875),
            IVORY,
        );
        let mut bronze = Buf {
            tint: if z < 99. { TEAL } else { PINK },
            ..Default::default()
        };
        bronze.lathe(
            Frame3::at(p),
            &[
                (1.617, 0.376),
                (1.473, 0.653),
                (1.126, 1.487),
                (0.882, 3.428),
                (1.117, 3.634),
                (1.302, 4.891),
                (1.503, 5.108),
                (1.537, 5.423),
                (1.337, 5.718),
                (0.828, 6.118),
                (0.669, 6.249),
                (0.611, 12.399),
                (1.038, 12.762),
                (0.831, 13.462),
                (0., 13.466),
            ],
            16,
            true,
        );
        bronze.tint = BRASS;
        for y in [3.941, 4.361, 4.743] {
            ring(&mut bronze, p + Y * y, Y, 1.243, 0.089, 20)
        }
        cast(b, Mat::Trim, p, &bronze);
        carver::sconce(b, p + E * 1.501 + Y * 2.714, E, 1.236)
    }
}
pub(super) fn build(b: &mut Builder) {
    gallery(b);
    works(b);
    casting(b);
}
