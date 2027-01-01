//! The last ball bed is a lock. Each retained fruit takes the load
//! off a pin and frees a weight. A massive plug can then roll from
//! the headrace and feed the fountain at the end of the street.
use super::*;
use grove::{fallvine, spray};
use houses::{DEEP, HEAT, LIGHT, lantern};
use sculpture::{blade, oval};
use works::{Solid, solid_model};

const PLUG: Vec3 = vec3(-39., 81.835, 273.547);
const BAR: Vec3 = vec3(-18., 87.128, 272.826);
const R: f32 = 2.967;
const TRAVEL: f32 = 6.443;
const PATINA: Vec3 = vec3(0.138, 0.436, 0.399);
const RED: Vec3 = vec3(0.852, 0.298, 0.187);
const CREAM: Vec3 = vec3(0.934, 0.831, 0.578);
const DROP: f32 = 2.174;

#[derive(Default)]
pub(super) struct Balance {
    seal: Solid,
    weights: [Solid; 3],
    chain: usize,
    gleam: usize,
    stream: usize,
}

fn axis(i: usize) -> Vec3 {
    BAR + X * ((i as f32 - 1.) * 4.829)
}
fn counterweight(b: &mut Builder, i: usize) -> Solid {
    let mut m = Model::new();
    let color = [PATINA, RED, LIGHT][i];
    let shell = part(&mut m, Mat::Tiles, color);
    shell.lathe(
        Frame3::at(Vec3::ZERO),
        &[
            (0., -1.304),
            (0.53, -1.224),
            (1.064, -0.672),
            (1.257, -0.124),
            (1.193, 0.649),
            (1.068, 1.036),
            (0.411, 1.287),
            (0., 1.332),
        ],
        15,
        true,
    );
    let g = part(&mut m, Mat::Gold, BRASS);
    for k in 0..9 {
        let d = Quat::from_rotation_y(TAU * k as f32 / 9.) * X;
        g.tube(
            &[
                -Y * 1.271 + d * 0.396,
                -Y * 0.639 + d * 1.077,
                d * 1.276,
                d * 1.172 + Y * 0.769,
                Y * 1.293 + d * 0.476,
            ],
            0.069,
            0.092,
            7,
        )
    }
    for (y, r) in [
        (-1.23, 0.507),
        (-0.77, 1.028),
        (0.949, 1.107),
        (1.297, 0.422),
    ] {
        ring(g, Y * y, Y, r, 0.113, 16);
    }
    let notch = -Z * 1.224;
    oval(
        part(&mut m, Mat::Marble, INK),
        notch,
        vec3(0.714, 0.76, 0.185),
        Quat::IDENTITY,
        12,
    );
    let g = part(&mut m, Mat::Gold, LIME);
    ring(g, notch - Z * 0.109, Z, 0.717, 0.096, 13);
    for j in 0..=i {
        let p = notch - Z * 0.214 + X * (j as f32 - i as f32 * 0.5) * 0.283;
        g.tube(&[p - Y * 0.358, p + Y * 0.35], 0.081, 0.079, 7)
    }
    ring(g, Y * 1.561, Z, 0.294, 0.089, 12);
    solid_model(b, m)
}

fn yoke(b: &mut Builder, w: &mut Balance) {
    let mut metal = Buf {
        tint: BRASS,
        ..Default::default()
    };
    let mut iron = Buf {
        tint: PATINA,
        ..Default::default()
    };
    for (i, h) in w.weights.iter_mut().enumerate() {
        *h = counterweight(b, i);
        let p = axis(i);
        let q = p + Z * 1.461;
        iron.tube(&[q + Z * 0.767, p - Z * 0.633], 1.116, 1.122, 14);
        ring(&mut metal, p - Z * 0.671, Z, 1.126, 0.123, 16);
        oval(
            &mut metal,
            p - Z * 0.667,
            vec3(0.364, 0.356, 0.379),
            Quat::IDENTITY,
            10,
        );
        for j in 0..6 {
            let d = Quat::from_rotation_z(j as f32 * TAU / 6.) * X;
            blade(
                &mut metal,
                p - Z * 0.646,
                p + d * 1.071 - Z * 0.695,
                -Z,
                0.183,
                0.191,
            );
        }
        let start = p - Z * 0.095 + X * 0.953;
        let end = start - Y * 5.949;
        metal.tube(&[start, end + Y * 1.13, p - Y * 5.76], 0.161, 0.125, 8);
    }
    let mut m = Model::new();
    let rope = part(&mut m, Mat::Trim, BRASS);
    rope.tube(&[Y * 1.624, Y * 4.674], 0.104, 0.103, 7);
    for j in 0..8 {
        let n = if j % 2 == 0 { Z } else { X };
        ring(rope, Y * (1.781 + j as f32 * 0.381), n, 0.219, 0.063, 8)
    }
    w.chain = b.model(m);
    let mut m = Model::new();
    ring(
        part(&mut m, Mat::Glow, MINT),
        -Z * 1.347,
        Z,
        0.719,
        0.081,
        16,
    );
    w.gleam = b.model(m);
    let beam = BAR + Z * 1.584;
    solid(b, Mat::Wood, beam, vec3(9.371, 0.738, 0.739), CREAM);
    for s in [-1., 1.] {
        let v = X * s;
        let p = beam + v * 8.139;
        let toe = p.with_y(O.y);
        tube(
            b,
            toe.with_y(-31.877),
            p + Y * 1.463,
            0.925,
            Mat::Stone,
            LIGHT,
        );
        tube(b, toe - Y * 1.734, toe + Y * 2.178, 1.269, Mat::Tiles, DEEP);
        for h in [2.28, 3.691, 10.817, 12.368, 14.137] {
            let q = toe + Y * h;
            ring(&mut metal, q, Y, 1.023, 0.157, 14)
        }
        let arm = p - Z * 6.617;
        girder(b, p + Z * 0.927, arm, 0.436, 0.384, Mat::Wood, LIME);
        girder(
            b,
            p - Y * 4.779,
            arm + Z * 1.471,
            0.223,
            0.379,
            Mat::Wood,
            CREAM,
        );
        lantern(b, arm + Z * 0.392 - Y * 4.681, 4.748, true);
        let board = arm + Z * 1.51;
        market::cloth(b, board, -Z, 2.174, 5.938, if s < 0. { 0 } else { 1 });
        fallvine(
            b,
            p + Y * 1.346 - Z * 1.227,
            5.441 + 0.863 * s,
            -Z,
            94 + s as i32,
        );
        spray(b, toe - Z * 2.831 + v * 0.221, 1.473, 81 + s as i32);
        let q = toe - Y * 0.13 - Z * 0.926;
        iron.strut(
            &[
                q,
                q - Z * 3.874,
                q - Z * 7.284 + Y * 3.028,
                q - Z * 7.33 + Y * 3.139 - v * 2.26,
            ],
            0.301,
            0.261,
            11,
        );
        for j in 0..4 {
            let at = q - Z * (1.447 + j as f32 * 0.653);
            ring(&mut metal, at, Z, 0.331, 0.089, 12)
        }
    }
    let crank = PLUG + Y * 5.238 + Z * 1.461;
    iron.tube(
        &[
            beam - X * 8.386,
            beam - X * 10.613,
            crank + X * 8.819,
            crank,
        ],
        0.436,
        0.383,
        12,
    );
    ring(&mut metal, crank + X * 8.956, X, 0.566, 0.173, 13);
    cast(b, Mat::Gold, BAR, &metal);
    cast(b, Mat::Trim, BAR, &iron);
    houses::roof(b, beam + Y * 1.152, -Z, 9.233, 3.387, DEEP)
}
fn stone(b: &mut Builder) -> Solid {
    let mut m = Model::new();
    let g = part(&mut m, Mat::Stone, CREAM);
    g.lathe(
        Frame3 {
            at: Vec3::ZERO,
            rot: Quat::from_rotation_x(FRAC_PI_2),
        },
        &[
            (0., -0.511),
            (2.073, -0.533),
            (2.184, -0.642),
            (2.627, -0.647),
            (R, -0.428),
            (R, 0.419),
            (2.667, 0.549),
            (0., 0.567),
        ],
        26,
        true,
    );
    let metal = part(&mut m, Mat::Gold, BRASS);
    for (r, z) in [(2.531, 0.691), (2.122, 0.617), (0.771, 0.817)] {
        ring(metal, -Z * z, Z, r, 0.121, 25)
    }
    for j in 0..18 {
        let d = Quat::from_rotation_z(TAU * j as f32 / 18.) * X;
        let v = d.cross(Z);
        blade(
            metal,
            d * 0.718 - Z * 0.749,
            d * 2.111 + v * 0.643 - Z * 0.776,
            -Z,
            0.249,
            0.167,
        );
        oval(
            metal,
            d * 2.731 - Z * 0.563,
            Vec3::splat(0.144),
            Quat::IDENTITY,
            7,
        )
    }
    let seal = part(&mut m, Mat::Tiles, RED);
    oval(
        seal,
        -Z * 0.596,
        vec3(0.871, 0.879, 0.577),
        Quat::IDENTITY,
        15,
    );
    for j in 0..9 {
        let d = Quat::from_rotation_z(TAU * j as f32 / 9.) * X;
        blade(
            seal,
            d * 0.933 - Z * 0.618,
            d * 1.994 - Z * 0.752 - d.cross(Z) * 0.179,
            -Z,
            0.224,
            0.347,
        );
    }
    solid_model(b, m)
}

fn headrace(b: &mut Builder, w: &mut Balance) {
    let q = PLUG;
    let base = q.with_y(LID.y);
    let deck = base + X * 3.386;
    solid(
        b,
        Mat::StoneDeep,
        deck - Y * 54.49,
        vec3(9.116, 54.613, 1.716),
        DEEP,
    );
    solid(
        b,
        Mat::Stone,
        deck + Y * 0.29,
        vec3(9.373, 0.413, 1.889),
        CREAM,
    );
    solid(
        b,
        Mat::Trim,
        deck + Y * 0.682,
        vec3(9.287, 0.199, 0.779),
        BRASS,
    );
    // Leave room in front of the outlet for the rolling panel.
    let wall = deck + Y * 3.673 + Z * 2.236;
    solid(b, Mat::Tiles, wall, vec3(9.142, 4.404, 1.129), DEEP);
    solid(
        b,
        Mat::StoneDeep,
        wall + Y * 4.659,
        vec3(9.348, 0.511, 1.361),
        LIGHT,
    );
    let dark = q + Z * 0.948;
    let mut bowl = Buf {
        tint: INK,
        ..Default::default()
    };
    bowl.lathe(
        Frame3 {
            at: dark,
            rot: Quat::from_rotation_x(FRAC_PI_2),
        },
        &[
            (0., 0.08),
            (2.042, 0.065),
            (2.126, 0.01),
            (2.361, -0.171),
            (2.581, -0.182),
            (2.671, 0.169),
        ],
        23,
        false,
    );
    cast(b, Mat::Marble, q, &bowl);
    let mut edge = Buf {
        tint: BRASS,
        ..Default::default()
    };
    for radius in [2.184, 2.631] {
        ring(&mut edge, dark - Z * 0.134, Z, radius, 0.069, 25)
    }
    mechanisms::glyph(&mut edge, dark + Y * 0.244 - Z * 0.041, -Z, 0, 1.476);
    for k in 0..10 {
        let a = k as f32 * 0.3 + 0.15;
        let d = vec3(a.cos(), a.sin(), 0.);
        blade(
            &mut edge,
            dark + d * 2.627,
            dark + d * 3.784,
            -Z,
            0.244,
            0.169,
        )
    }
    for s in [-1., 1.] {
        let v = X * s;
        let toe = deck + v * 8.126;
        let top = toe + Y * 7.781;
        tube(b, toe - Y * 0.122, top + Y * 0.167, 0.787, Mat::Tiles, HEAT);
        tube(b, top - Y * 0.917, top + Y * 0.327, 0.991, Mat::Stone, LIME);
        for h in [1.216, 1.623, 6.676] {
            ring(&mut edge, toe + Y * h, Y, 0.792, 0.111, 15)
        }
        let arm = top - Z * 3.231;
        girder(
            b,
            top + Z * 1.872,
            arm - Z * 0.157,
            0.146,
            0.192,
            Mat::Wood,
            CREAM,
        );
        girder(
            b,
            top - Y * 2.636,
            arm + Z * 0.496,
            0.172,
            0.199,
            Mat::Wood,
            MOSS,
        );
        lantern(b, arm - Y * 2.117, 2.172, true);
        fallvine(b, top - Z * 1.287, 3.921 - 0.569 * s, -Z, 154 + s as i32);
    }
    let course = wall + Y * 4.734 - Z * 2.961;
    let crank = PLUG + Y * 5.237 + Z * 1.461;
    tube(
        b,
        crank + Z * 1.611,
        crank - Z * 2.489,
        0.837,
        Mat::Tiles,
        RED,
    );
    for j in 0..3 {
        let axle = course + X * ((j as f32 - 1.) * 3.296);
        tube(
            b,
            axle + Z * 1.712,
            axle - Z * 0.349,
            0.962,
            Mat::Trim,
            PATINA,
        );
        ring(&mut edge, axle - Z * 0.443, Z, 0.944, 0.134, 14);
        for k in 0..6 {
            let d = Quat::from_rotation_z(k as f32 * TAU / 6.) * X;
            blade(
                &mut edge,
                axle - Z * 0.449,
                axle + d * 0.996 - Z * 0.419,
                -Z,
                0.176,
                0.113,
            )
        }
    }
    cast(b, Mat::Gold, q, &edge);
    lamp(
        b,
        q + Y * 1.063 - Z * 4.977,
        vec3(1.314, 1.157, 0.963),
        8.574,
    );
    let mut m = Model::new();
    let g = part(&mut m, Mat::Glow, MINT);
    ring(g, Vec3::ZERO, Z, 2.045, 0.064, 23);
    mechanisms::glyph(g, -Z * 0.014, -Z, 0, 1.481);
    w.stream = b.model(m);
    let mut pipes = Buf {
        tint: PATINA,
        ..Default::default()
    };
    let mut strap = Buf {
        tint: BRASS,
        ..Default::default()
    };
    // The line runs around the cliff. Keep its crown below the lip of
    // the last jump, on the far side of the path.
    let elbow = PLUG + Z * 5.146 - Y * 1.427;
    let route = [
        PLUG + Z * 1.789,
        PLUG + Z * 4.126,
        elbow,
        vec3(-47.922, 78.571, 278.693),
        vec3(-58.672, 75.529, 277.173),
        vec3(-70.617, 74.437, 276.089),
        vec3(-78.711, 74.618, 272.811),
    ];
    pipes.tube(&route, 1.367, 1.051, 13);
    for j in 2..route.len() - 1 {
        let a = route[j];
        let e = route[j + 1];
        let face = (e - a).normalize();
        for u in [0.117, 0.261, 0.793] {
            ring(
                &mut strap,
                a.lerp(e, u),
                face,
                1.419 - j as f32 * 0.053,
                0.147,
                13,
            )
        }
        let stand = a.lerp(e, 0.397);
        let toe = stand.with_y(-31.83);
        tube(b, toe, stand - Y * 0.382, 1.147, Mat::Rock, MOSS);
        brace::course(
            b,
            Mat::Stone,
            stand - Y * 1.637,
            vec3(1.421, 0.417, 1.67),
            LIGHT,
        )
    }
    cast(b, Mat::Trim, elbow, &pipes);
    cast(b, Mat::Gold, elbow, &strap);
}
pub(super) fn build(b: &mut Builder, w: &mut Balance) {
    w.seal = stone(b);
    yoke(b, w);
    headrace(b, w);
}

fn stroke(c: &City, f: &Keys) -> f32 {
    if !f.contains(&WellCap) {
        0.
    } else if let Some((WellCap, _, u)) = c.start {
        city::ease((u - 0.148) / 1.433)
    } else {
        1.
    }
}
fn held(c: &City, f: &Keys, i: usize) -> f32 {
    if let Some((1, prev, next, u)) = c.roll {
        let from = usize::from(i < prev.passed as usize) as f32;
        let to = usize::from(i < next.passed as usize) as f32;
        return from + (to - from) * city::ease((u - 0.886) / 0.323);
    }
    usize::from(i < (puzzle::BEDS[1].read(f).passed as usize)) as f32
}
fn at(c: &City, f: &Keys, i: usize) -> Vec3 {
    axis(i) - Y * (3.317 + DROP * held(c, f, i))
}
impl Balance {
    pub fn physical(&self, c: &City, _t: f32, f: &Keys, put: &mut impl FnMut(Solid, Vec3, Quat)) {
        let travel = TRAVEL * stroke(c, f);
        put(
            self.seal,
            PLUG + X * travel,
            Quat::from_rotation_z(-travel / R),
        );
        for i in 0..3 {
            put(self.weights[i], at(c, f, i), Quat::IDENTITY)
        }
    }
    pub fn draw(&self, c: &City, _t: f32, f: &Keys, put: &mut impl FnMut(usize, Vec3, Quat)) {
        for i in 0..3 {
            let q = at(c, f, i);
            put(self.chain, q, Quat::IDENTITY);
            if held(c, f, i) > 0.91 {
                put(self.gleam, q, Quat::IDENTITY)
            }
        }
        if stroke(c, f) > 0.837 {
            put(self.stream, PLUG + Z * 0.771 + Y * 0.241, Quat::IDENTITY)
        }
    }
}
