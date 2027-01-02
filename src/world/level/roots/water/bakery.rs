//! The bakers' canal and the bakery below it. The canal stands full to the brim; its sluice hangs on the float. What runs out lets the float
//! sink, and its chain lifts the shutter in front of the drowned shop. Inside, the domes of the ovens have kept their air.
use super::*;

/// The canal before and after.
pub(super) const HIGH: f32 = 6.4;
const TOP: f32 = 8.4;
/// Floor of the shop and the ceiling above the water.
const FLOOR: f32 = -1.5;
const CEILING: f32 = 1.9;
const ROOF: f32 = 6.6;
/// Ovens: middles of their chambers, and the water in them.
const OVENS: [Vec2; 3] = [vec2(86.2, -1.), vec2(86.2, -5.2), vec2(86.2, -9.4)];
const OVEN: f32 = 1.6;
const BIN: f32 = 2.3;
/// Where air is caught: middle, half the side and the level of the water below it.
pub(super) const AIR: [(Vec2, f32, f32); 4] = [(OVENS[0], OVEN, 0.9), (OVENS[1], OVEN, 0.9), (OVENS[2], OVEN, 0.9), (vec2(SUN.x, SUN.z), BIN, -0.4)];
/// The rest of the house: x from and to, z from and to.
pub(super) const WET_ROOMS: [[f32; 4]; 10] = [
    [76., 77.7, -12., 12.8],
    [77.7, 82.3, -12., 3.7],
    [77.7, 82.3, 8.3, 12.8],
    [82.3, 84.6, -12., 12.8],
    [84.6, 87.8, 0.6, 12.8],
    [84.6, 87.8, -3.6, -2.6],
    [84.6, 87.8, -7.8, -6.8],
    [84.6, 87.8, -12., -11.],
    [87.8, 90., -12., 12.8],
    // The shaft up to the mill.
    [83., 88.4, -28.6, -24.],
];
pub(super) fn level(drain: f32) -> f32 {
    HIGH + (LAKE - HIGH) * (1. - (1. - drain).powf(1.6))
}

const FLOAT: Vec3 = vec3(72.8, HIGH, 7.6);
const DOOR: Vec3 = vec3(76., -1.45, 10.1);

#[derive(Default)]
pub(super) struct Works {
    pub canal: usize,
    sheet: Piece,
    float: Piece,
    leaf: Piece,
    shutter: Piece,
    links: Piece,
}
impl Works {
    pub(super) fn pose(&self, drain: f32, put: &mut dyn FnMut(Piece, Vec3, Quat)) {
        let y = level(drain);
        put(self.sheet, vec3(0., y, 0.), Quat::IDENTITY);
        put(self.float, FLOAT.with_y(y), Quat::from_rotation_z(0.25 * (1. - drain) * (drain * 9.).sin()));
        // The leaf drops into the sill at once, the shutter follows the float.
        put(self.leaf, vec3(73., (-5.9 * (drain * 3.).min(1.)) + 2.2, 12.5), Quat::IDENTITY);
        put(self.shutter, DOOR + Y * (1.82 + (HIGH - y) * 1.1), Quat::IDENTITY);
        for k in 0..12 {
            put(self.links, vec3(FLOAT.x, y + 0.75 + k as f32 * 0.42, FLOAT.z), Quat::from_rotation_y(k as f32 * FRAC_PI_2));
        }
    }
}
/// What shoots out of the sluice while the canal runs out.
pub(super) fn gush(drain: f32, out: &mut Option<Stream>) {
    if drain > 0.02 && drain < 0.97 {
        *out = Some(Stream { top: vec3(73., level(drain) - 0.3, 14.3), out: Z, width: 1.9, drop: (level(drain) - 0.3 - LAKE).max(0.3), reach: 2.4 * (1. - drain) + 0.3, flow: 1. - drain * 0.6 });
    }
}

pub(super) fn build(b: &mut Builder) -> Works {
    let mut w = canal(b);
    shell(b);
    rooms(b);
    ovens(b);
    bin(b);
    passage(b);
    dock(b);
    w.shutter = {
        let mut m = Model::new();
        for k in 0..5 {
            part(&mut m, Mat::Wood, vec3(0., 0., (k as f32 - 2.) * 0.5), vec3(0.13, 1.84, 0.235), OAK * 0.9);
        }
        for y in [-1., 1.] {
            part(&mut m, Mat::Trim, vec3(0., y, 0.), vec3(0.17, 0.09, 1.2), BRONZE);
        }
        Piece::solid(b, m, Surface::Wood)
    };
    w
}

fn canal(b: &mut Builder) -> Works {
    let stone = vec3(0.93, 0.93, 0.88);
    block(b, Mat::Stone, vec3(69.2, -6., -9.), vec3(70.4, TOP - 0.3, 14.2), stone);
    block(b, Mat::Stone, vec3(70.4, -6., -9.), vec3(75.5, TOP - 0.3, -8.), stone);
    block(b, Mat::Stone, vec3(70.4, -6., -8.), vec3(75.5, -1.4, 12.), WET);
    // The sluice at its southern end, with a slot for the leaf.
    for (x0, x1) in [(70.4, 72.), (74., 76.4)] {
        block(b, Mat::Stone, vec3(x0, -6., 12.), vec3(x1, TOP - 0.3, 14.2), stone);
    }
    block(b, Mat::Stone, vec3(72., -6., 12.), vec3(74., -1., 14.2), WET);
    block(b, Mat::Stone, vec3(72., 5.3, 12.), vec3(74., TOP - 0.3, 14.2), stone);
    // Coping all around.
    for (lo, hi) in [(vec2(69.06, -9.14), vec2(70.5, 14.34)), (vec2(70.5, -9.14), vec2(75.5, -7.9)), (vec2(70.5, 11.9), vec2(76.5, 14.34))] {
        block(b, Mat::Plaster, vec3(lo.x, TOP - 0.3, lo.y), vec3(hi.x, TOP, hi.y), vec3(0.97, 0.95, 0.88));
    }
    b.show_tinted(Mat::Tiles, vec3(69.15, TOP - 0.95, -8.9), vec3(69.3, TOP - 0.55, 14.1), vec3(0.8, 0.95, 0.95));
    b.show_tinted(Mat::Tiles, vec3(69.3, TOP - 0.95, 14.1), vec3(76.3, TOP - 0.55, 14.25), vec3(0.8, 0.95, 0.95));
    // Gallows over the float: a roller that its chain runs over, with the line to the shutter.
    for z in [FLOAT.z - 1.1, FLOAT.z + 1.1] {
        bar(b, Mat::Wood, vec3(75.3, 11.6, z), vec3(72.1, 11.6, z), 0.24, 0.28, OAK, false);
        bar(b, Mat::Wood, vec3(75.6, 8.9, z), vec3(73.3, 11.5, z), 0.18, 0.2, OAK, false);
        bar(b, Mat::Wood, vec3(75.9, 6.6, z), vec3(75.9, 12.3, z), 0.3, 0.3, OAK, true);
    }
    b.buf(Mat::Gold, FLOAT).tube(&[vec3(FLOAT.x, 11.9, FLOAT.z - 1.2), vec3(FLOAT.x, 11.9, FLOAT.z + 1.2)], 0.2, 0.2, 14);
    b.buf(Mat::Gold, FLOAT).tube(&[vec3(FLOAT.x, 12.1, FLOAT.z), vec3(75.9, 12.3, FLOAT.z + 1.2), vec3(75.95, 12., DOOR.z), vec3(75.95, 6.6, DOOR.z)], 0.035, 0.035, 6);

    let mut m = Model::new();
    surface(&mut m, vec2(70.4, -8.), vec2(75.5, 12.), 4.);
    let sheet = Piece::shown(b, m);
    let mut m = Model::new();
    buf(&mut m, Mat::Gold).lathe(Frame3::at(Y * -0.35), &[(0., -0.2), (0.5, -0.1), (0.78, 0.2), (0.84, 0.42), (0.78, 0.6), (0.46, 0.84), (0.16, 0.92), (0.12, 1.05), (0., 1.06)], 20, true);
    buf(&mut m, Mat::Tiles).lathe(Frame3::at(Y * -0.02), &[(0.84, 0.), (0.89, 0.04), (0.89, 0.16), (0.84, 0.2)], 20, true);
    let ring: Vec<Vec3> = (0..=14).map(|k| k as f32 / 14. * TAU).map(|a| vec3(0., 0.95 + 0.3 * a.cos(), 0.3 * a.sin())).collect();
    buf(&mut m, Mat::Gold).tube(&ring, 0.06, 0.06, 8);
    let float = Piece::solid(b, m, Surface::Stone);
    mark(b, FLOAT + Y * 0.55, 0.6, How::Hook, None, CanalPaddle, Vec3::NEG_X);

    let mut m = Model::new();
    for k in 0..6 {
        part(&mut m, Mat::Wood, vec3(0., (k as f32 - 2.5) * 1.06, 0.), vec3(1.08, 0.51, 0.14), OAK * 0.85);
    }
    for x in [-0.7, 0.7] {
        part(&mut m, Mat::Trim, vec3(x, 0., 0.), vec3(0.09, 3.1, 0.18), BRONZE);
    }
    let leaf = Piece::solid(b, m, Surface::Wood);
    let mut m = Model::new();
    let link: Vec<Vec3> = (0..=8).map(|k| k as f32 / 8. * TAU).map(|a| vec3(0.1 * a.sin(), 0.24 * a.cos(), 0.)).collect();
    buf(&mut m, Mat::Gold).tube(&link, 0.03, 0.03, 4);
    let links = Piece::shown(b, m);
    b.level.pools.push(Aabb::new(vec3(69.2, -9., -8.8), vec3(76., HIGH, 12.8)));
    Works { canal: b.level.pools.len() - 1, sheet, float, leaf, links, ..Default::default() }
}

/// Walls, ceiling and roof of the house.
fn shell(b: &mut Builder) {
    let lime = vec3(0.95, 0.9, 0.8);
    // West, along the canal, with the door.
    for (lo, hi) in [
        (vec3(75.5, -6., -12.), vec3(76.5, 6.1, DOOR.z - 1.2)),
        (vec3(75.5, -6., DOOR.z + 1.2), vec3(76.5, 6.1, 12.8)),
        (vec3(75.5, -6., DOOR.z - 1.2), vec3(76.5, DOOR.y, DOOR.z + 1.2)),
        (vec3(75.5, 2.2, DOOR.z - 1.2), vec3(76.5, 6.1, DOOR.z + 1.2)),
        // East, south, and north with the broken back of the last oven.
        (vec3(89.2, -6., -12.), vec3(90., 6.1, 12.8)),
        (vec3(76.5, -6., 12.), vec3(89.2, 6.1, 12.8)),
        (vec3(76.5, -6., -12.), vec3(85.2, 6.1, -11.2)),
        (vec3(87.2, -6., -12.), vec3(89.2, 6.1, -11.2)),
        (vec3(85.2, -6., -12.), vec3(87.2, FLOOR - 0.3, -11.2)),
        (vec3(85.2, 0.5, -12.), vec3(87.2, 6.1, -11.2)),
    ] {
        block(b, Mat::Plaster, lo, hi, lime);
    }
    // Frame of the door.
    for (lo, hi) in [(vec3(75.36, -1.4, DOOR.z - 1.55), vec3(75.5, 2.6, DOOR.z - 1.2)), (vec3(75.36, -1.4, DOOR.z + 1.2), vec3(75.5, 2.6, DOOR.z + 1.55)), (vec3(75.3, 2.2, DOOR.z - 1.7), vec3(75.5, 2.75, DOOR.z + 1.7))] {
        b.show_tinted(Mat::Plaster, lo, hi, TERRACOTTA);
    }
    let holes: Vec<[f32; 4]> = OVENS.iter().map(|c| [c.x - OVEN, c.x + OVEN, c.y - OVEN, c.y + OVEN]).chain([[SUN.x - BIN, SUN.x + BIN, SUN.z - BIN, SUN.z + BIN]]).collect();
    slab(b, Mat::Wood, vec3(76.5, CEILING, -11.2), vec3(89.2, CEILING + 0.4, 12.), &holes, vec3(0.56, 0.5, 0.44));
    // Roof terrace with its low parapet.
    block(b, Mat::Paving, vec3(75.9, 6.1, -11.9), vec3(89.9, ROOF, 12.7), Vec3::ONE);
}

/// Shop, bakehouse and cellar.
fn rooms(b: &mut Builder) {
    // Floor, with the hatch to the cellar.
    slab(b, Mat::Paving, vec3(76.5, FLOOR - 0.5, -11.2), vec3(89.2, FLOOR, 12.), &[[82.9, 84.4, 9.9, 11.5], [SUN.x - BIN, SUN.x + BIN, SUN.z - BIN, SUN.z + BIN]], vec3(0.8, 0.86, 0.84));
    block(b, Mat::Stone, vec3(76.5, -5.8, -11.2), vec3(89.2, -5., 12.), WET);
    for (lo, hi) in [
        (vec3(76.5, -5., 2.8), vec3(85.2, -2., 3.6)),
        (vec3(76.5, -5., 3.6), vec3(77.5, -2., 12.)),
        (vec3(84.6, -5., 3.6), vec3(85.4, -2., 12.)),
    ] {
        block(b, Mat::Stone, lo, hi, WET);
    }
    // Wall between shop and bakehouse, with a round door.
    let mut g = Buf { uv_scale: 4., ..Default::default() };
    g.arched_wall(Frame3::at(vec3(82.85, FLOOR, 2.9)), 12.7, CEILING - FLOOR, 0.6, 1.9, 0., 1.9);
    b.mesh_hull(&g, Surface::Stone);
    b.buf(Mat::Plaster, vec3(83., 0., 3.)).append(&g, Mat4::IDENTITY);
    // Counters, tables and shelves. Everything that could float has left long ago.
    for (lo, hi) in [(vec3(84.8, FLOOR, 7.), vec3(85.8, FLOOR + 1., 11.9)), (vec3(78.4, FLOOR, -6.8), vec3(80.4, FLOOR + 0.95, -1.4))] {
        block(b, Mat::Stone, lo, hi - Y * 0.12, vec3(0.85, 0.82, 0.74));
        block(b, Mat::Plaster, vec3(lo.x - 0.1, hi.y - 0.12, lo.z - 0.1), vec3(hi.x + 0.1, hi.y, hi.z + 0.1), vec3(0.9, 0.88, 0.8));
    }
    for z in [-9., -4.6, 0.] {
        b.column(vec3(82.2, FLOOR, z), CEILING - FLOOR, 0.28);
    }
}

fn ovens(b: &mut Builder) {
    let brick = vec3(0.86, 0.6, 0.46);
    for (k, c) in OVENS.into_iter().enumerate() {
        let (x0, x1, z0, z1) = (c.x - OVEN, c.x + OVEN, c.y - OVEN, c.y + OVEN);
        // Front with a mouth that ends below the water inside: the air cannot leave.
        for (za, zb, ya, yb) in [(z0 - 0.5, c.y - 0.8, FLOOR, 3.4), (c.y + 0.8, z1 + 0.5, FLOOR, 3.4), (c.y - 0.8, c.y + 0.8, 0.45, 3.4)] {
            block(b, Mat::Plaster, vec3(x0 - 0.5, ya, za), vec3(x0, yb, zb), brick);
        }
        ring(b, Mat::Plaster, Frame3::yaw(vec3(x0 - 0.3, -0.35, c.y), FRAC_PI_2), 1.6, 0.24, 0.46, TERRACOTTA);
        block(b, Mat::Plaster, vec3(x1, FLOOR, z0 - 0.5), vec3(x1 + 0.5, 3.4, z1 + 0.5), brick);
        block(b, Mat::Plaster, vec3(x0, FLOOR, z1), vec3(x1, 3.4, z1 + 0.5), brick);
        if k < 2 {
            block(b, Mat::Plaster, vec3(x0, FLOOR, z0 - 0.5), vec3(x1, 3.4, z0), brick);
        } else {
            // The last one has burst.
            for (lo, hi) in [(vec3(x0, FLOOR, z0 - 0.2), vec3(85.2, 3.4, z0)), (vec3(87.2, FLOOR, z0 - 0.2), vec3(x1, 3.4, z0)), (vec3(85.2, 0.5, z0 - 0.2), vec3(87.2, 3.4, z0))] {
                block(b, Mat::Plaster, lo, hi, brick);
            }
            for (x, s, h) in [(85.1, 0.3, 0.2), (87.2, 0.34, 0.5), (86.9, 0.22, -0.2)] {
                b.show_at(Mat::Plaster, Frame3 { at: vec3(x, FLOOR + 0.2 + h * 0.5, z0 - 0.6), rot: Quat::from_euler(glam::EulerRot::XYZ, h, h * 3., s) }, vec3(s, s * 0.6, s * 0.8), brick);
            }
        }
        // Vault, seen from inside, and the vent that is long choked.
        b.hull(vec3(x0, 3.35, z0), vec3(x1, 3.6, z1), Surface::Stone);
        let g = b.buf(Mat::Plaster, vec3(c.x, 2., c.y));
        g.tint = vec3(0.6, 0.42, 0.34);
        let dome: Vec<(f32, f32)> = (0..=8).map(|i| i as f32 / 8. * FRAC_PI_2).map(|a| (OVEN * 1.42 * a.sin(), 1.75 + 1.6 * a.cos())).collect();
        g.lathe(Frame3::at(vec3(c.x, 0., c.y)), &dome, 24, true);
        g.tint = Vec3::ONE;
        b.water_rect(vec2(x0, z0), vec2(x1, z1), 0.9, 2.4);
        // Hump over the roof.
        let g = b.buf(Mat::Plaster, vec3(c.x, 7., c.y));
        g.tint = vec3(0.94, 0.86, 0.74);
        let hump = [(1.9, 0.), (1.84, 0.25), (1.6, 0.62), (1.15, 0.95), (0.62, 1.12), (0.42, 1.16), (0.4, 1.9), (0.5, 1.95), (0.5, 2.08), (0., 2.08)];
        let mut hull = Buf::default();
        hull.lathe(Frame3::at(vec3(c.x, ROOF - 0.05, c.y)), &hump, 20, true);
        g.append(&hull, Mat4::IDENTITY);
        g.tint = Vec3::ONE;
        b.mesh_hull(&hull, Surface::Stone);
    }
}

/// The grain bin in the middle of the shop. Its panes show what lies inside; the way in leads through the cellar.
fn bin(b: &mut Builder) {
    let (c, r, t) = (vec2(SUN.x, SUN.z), BIN, 0.3);
    for side in 0..4 {
        let q = Quat::from_rotation_y(side as f32 * FRAC_PI_2);
        let at = |x: f32, y: f32| vec3(c.x, y, c.y) + q * vec3(x, 0., r + t * 0.5);
        let mut put = |x0: f32, x1: f32, y0: f32, y1: f32| {
            b.solid_at(Mat::Stone, Frame3 { at: at((x0 + x1) * 0.5, (y0 + y1) * 0.5), rot: q }, vec3((x1 - x0) * 0.5, (y1 - y0) * 0.5, t * 0.5));
        };
        let w = r + t;
        // Two tall panes on each side.
        put(-w, -1.35, -5., 6.1);
        put(-0.55, 0.55, -5., 6.1);
        put(1.35, w, -5., 6.1);
        for x in [-0.95, 0.95] {
            put(x - 0.4, x + 0.4, -5., -0.2);
            put(x - 0.4, x + 0.4, 1.5, 6.1);
        }
        for x in [-0.95, 0.95] {
            let f = Frame3 { at: at(x, 0.65), rot: q };
            b.hull_at(f, vec3(0.4, 0.85, 0.04), Surface::Stone);
            b.show_at(Mat::Trim, f, vec3(0.025, 0.85, 0.05), BRONZE);
            b.show_at(Mat::Trim, f, vec3(0.4, 0.025, 0.05), BRONZE);
        }
    }
    // Floor with the opening she comes up through.
    slab(b, Mat::Wood, vec3(c.x - r, -2., c.y - r), vec3(c.x + r, 0., c.y + r), &[[77.9, 79.3, 3.9, 5.5]], vec3(0.8, 0.7, 0.58));
    b.water_rect(vec2(77.9, 3.9), vec2(79.3, 5.5), -0.4, 2.);
    // A last heap of grain.
    let g = b.buf(Mat::Ground, vec3(c.x, 0., c.y));
    g.tint = vec3(1., 0.82, 0.42);
    g.lathe(Frame3::at(vec3(c.x + 0.5, -0.02, c.y + 0.5)), &[(1.7, 0.), (1.2, 0.1), (0.6, 0.24), (0., 0.3)], 20, true);
    g.tint = Vec3::ONE;
}

/// Vaulted conduit from the broken oven below the lake to the shaft of the mill.
fn passage(b: &mut Builder) {
    let (x0, x1, z0, z1) = (84.4, 87.4, -24.4, -12.);
    for (lo, hi) in [
        (vec3(x0 - 0.5, -3., z0), vec3(x1 + 0.5, -2.2, z1)),
        (vec3(x0 - 0.5, -2.2, z0), vec3(x0, 1.3, z1)),
        (vec3(x1, -2.2, z0), vec3(x1 + 0.5, 1.3, z1)),
        (vec3(x0 - 0.5, 1.3, z0), vec3(x1 + 0.5, 1.8, z1)),
    ] {
        block(b, Mat::Stone, lo, hi, WET);
    }
    for k in 0..4 {
        let z = z1 - 1.6 - k as f32 * 3.;
        ring(b, Mat::Plaster, Frame3::at(vec3(85.9, 0., z)), 2.5, 0.24, 0.4, WET);
        for x in [x0 + 0.13, x1 - 0.13] {
            b.show_tinted(Mat::Plaster, vec3(x - 0.14, -2.2, z - 0.25), vec3(x + 0.14, 0.02, z + 0.25), WET);
        }
    }
}

/// Where flour was hauled up to the mill: a shaft with water, a landing above it, and the wheel of the flour gate.
fn dock(b: &mut Builder) {
    let lime = vec3(0.95, 0.9, 0.8);
    let (x0, x1, z0, z1) = (79.5, 88.9, -31.4, -23.7);
    slab(b, Mat::Paving, vec3(x0, QUAY - 0.5, z0), vec3(x1, QUAY, z1), &[[83.4, 88., -28.5, -24.4]], Vec3::ONE);
    // The shaft.
    for (lo, hi) in [
        (vec3(82.9, -3., -29.), vec3(88.5, -2.2, -24.)),
        (vec3(82.9, -2.2, -29.), vec3(83.4, QUAY - 0.5, -24.)),
        (vec3(88., -2.2, -29.), vec3(88.5, QUAY - 0.5, -24.)),
        (vec3(83.4, -2.2, -29.), vec3(88., QUAY - 0.5, -28.5)),
        (vec3(83.4, 1.3, -24.4), vec3(88., QUAY - 0.5, -24.)),
        (vec3(83.4, -2.2, -24.4), vec3(84.4, 1.3, -24.)),
        (vec3(87.4, -2.2, -24.4), vec3(88., 1.3, -24.)),
        // Landing.
        (vec3(83.4, 3.1, -28.5), vec3(84.9, 4., -24.4)),
    ] {
        block(b, Mat::Stone, lo, hi, vec3(0.84, 0.86, 0.8));
    }
    b.water_rect(vec2(83.4, -28.5), vec2(88., -24.4), LAKE, 5.);
    // Walls of the house, with the gate to the yard.
    for (lo, hi) in [
        (vec3(x0, 1., z1 - 0.7), vec3(x1, 11., z1)),
        (vec3(x0, 1., z0), vec3(x0 + 0.6, 9.8, z1 - 0.7)),
        (vec3(x1 - 0.6, 1., z0), vec3(x1, 9.8, z1 - 0.7)),
        (vec3(x0 + 0.6, 1., z0), vec3(83., 9.8, z0 + 0.6)),
        (vec3(85., 1., z0), vec3(x1 - 0.6, 9.8, z0 + 0.6)),
        (vec3(83., 1., z0), vec3(85., QUAY - 0.5, z0 + 0.6)),
        (vec3(83., 8.3, z0), vec3(85., 9.8, z0 + 0.6)),
        (vec3(x0 - 0.2, 9.8, z0 - 0.2), vec3(x1 + 0.2, 10.3, z1 - 0.7)),
    ] {
        block(b, Mat::Plaster, lo, hi, lime);
    }
    // A rail keeps whoever comes in from the yard out of the shaft.
    balustrade(b, vec3(83.15, QUAY, -28.75), vec3(88.2, QUAY, -28.75), 71);
    balustrade(b, vec3(83.15, QUAY, -28.5), vec3(83.15, QUAY, -27.3), 72);
    heights::device(b, vec3(81.7, QUAY, -26.4), Vec3::NEG_X, "prompt.flour", None, FlourGate);
    let mut m = Model::new();
    grille(&mut m, 2., 2.8);
    heights::moving(b, m, vec3(84., QUAY + 1.4, z0 + 0.3), vec3(1., 1.4, 0.08), Quat::IDENTITY, Y * 2.75, FlourGate);
}
/// Bars of bronze in a frame, around the origin.
pub(super) fn grille(m: &mut Model, wide: f32, high: f32) {
    let g = buf(m, Mat::Trim);
    g.tint = BRONZE;
    let n = (wide / 0.24).round() as i32;
    for k in 0..=n {
        let x = (k as f32 / n as f32 - 0.5) * (wide - 0.1);
        g.tube(&[vec3(x, -high * 0.5, 0.), vec3(x, high * 0.5, 0.)], 0.036, 0.036, 6);
    }
    for y in [-0.46, -0.1, 0.27, 0.46] {
        g.bevel_box(Frame3::at(vec3(0., y * high, 0.)), vec3(wide * 0.5, 0.05, 0.05), 0.012);
    }
}
