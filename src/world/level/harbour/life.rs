//! What makes the port look lived in: goods that break, and cloth, garlands and washing in the wind.
use super::*;
use crate::world::level::{
    cloth::{Dye, INDIGO, MADDER, SAFFRON, UNDYED, VERDIGRIS},
    wares::Ware,
};

/// Crates and barrels of the streets break. Larger ones, and furniture, are there to be climbed.
pub(super) fn goods(b: &mut Builder, name: &'static str, foot: Vec3, yaw: f32, s: f32) {
    let kind = (foot.x * 3.0 + foot.z * 7.0).abs() as u8;
    match name {
        "crate" | "box" if s <= 1.1 => b.breakable(Ware::Crate(kind), foot, yaw, if name == "box" { 1.14 } else { 1.0 } * s.max(0.95)),
        "barrel" => b.breakable(Ware::Barrel(kind), foot, yaw, 0.96 + s * 0.1),
        _ => return super::goods(b, name, foot, yaw, s),
    };
}

pub(super) fn build(b: &mut Builder) {
    b.area = Area::Town;
    canal(b);
    market(b);
    b.area = Area::Garden;
    for (k, (x, z)) in [(28.0, 65.1), (28.9, 65.3), (41.5, 65.2), (47.2, 58.9)].into_iter().enumerate() {
        b.breakable([Ware::Plant(0), Ware::Plant(1), Ware::Jar(2), Ware::Amphora(1)][k], vec3(x, 0.0, z), k as f32, 1.0);
    }
    b.area = Area::Wharf;
    wharf(b);
}

/// Heap of pots: each at `(x, z)` from `at`, turned and sized by its own chance.
fn heap(b: &mut Builder, at: Vec3, yaw: f32, list: &[(Ware, f32, f32)]) {
    let f = Frame3::yaw(at, yaw);
    for (k, (w, x, z)) in list.iter().enumerate() {
        let h = terrain::hash((at.x * 9.0) as i32 + k as i32, (at.z * 9.0) as i32, 611);
        b.breakable(*w, f.p(vec3(*x, 0.0, *z)), yaw + h * 6.0, 0.94 + 0.14 * h);
    }
}

/// Cloth sign that hangs across the street from an iron bracket on a wall.
fn sign(b: &mut Builder, wall: Vec3, out: Vec3, w: f32, h: f32, dye: Dye) {
    let top = wall + out * (w * 0.5 + 0.22);
    let g = b.buf(Mat::Cloth, wall);
    g.tint = IRON;
    g.tube(&[wall - out * 0.05 + Vec3::Y * 0.17, wall + out * (w + 0.5) + Vec3::Y * 0.17], 0.022, 0.022, 6);
    g.tube(&[wall + Vec3::Y * 0.62, wall + out * (w * 0.55) + Vec3::Y * 0.52, wall + out * (w + 0.25) + Vec3::Y * 0.18], 0.016, 0.016, 6);
    g.lathe(Frame3 { at: wall + out * (w + 0.5) + Vec3::Y * 0.17, rot: Quat::from_rotation_arc(Vec3::Y, out) }, &[(0.022, 0.0), (0.05, 0.03), (0.0, 0.11)], 8, true);
    g.tint = Vec3::ONE;
    b.scroll(top, Vec3::Y.cross(out), w, h, dye);
}

/// Painted board on two chains below an iron bracket. It swings when somebody shoots at it.
fn board(b: &mut Builder, wall: Vec3, out: Vec3, kind: u8) {
    let g = b.buf(Mat::Cloth, wall);
    g.tint = IRON;
    g.tube(&[wall - out * 0.05, wall + out * 0.98], 0.022, 0.018, 6);
    g.tube(&[wall - Vec3::Y * 0.42, wall + out * 0.34 - Vec3::Y * 0.2, wall + out * 0.66], 0.014, 0.014, 6);
    g.tint = Vec3::ONE;
    b.swing(Ware::Sign(kind), wall + out * 0.56, 0.16, dir_yaw(Vec3::Y.cross(out)), 1.0);
}

/// The two quays where she arrives.
fn canal(b: &mut Builder) {
    // From house to house over the water.
    b.bunting(vec3(-4.95, 7.4, -4.6), vec3(13.95, 8.1, -7.2), 1.7, 3);
    b.bunting(vec3(-4.95, 7.9, 4.2), vec3(13.95, 7.0, 1.6), 1.6, 8);
    b.laundry(vec3(2.05, 6.9, 17.4), vec3(13.95, 7.2, 16.4), 0.55, 21);
    b.laundry(vec3(2.05, 7.2, 25.6), vec3(13.95, 6.8, 26.8), 0.6, 27);
    sign(b, vec3(-4.95, 4.05, -8.6), E, 0.7, 1.25, Dye::Sun(INDIGO, SAFFRON));
    sign(b, vec3(13.95, 4.05, 11.4), W, 0.7, 1.25, Dye::Sun(MADDER, UNDYED));
    sign(b, vec3(13.95, 4.05, 27.8), W, 0.62, 1.2, Dye::Bands(VERDIGRIS, UNDYED));
    heap(b, vec3(-4.35, 0.0, -8.0), E.x.atan2(0.0), &[(Ware::Jar(0), 0.0, 0.0), (Ware::Jar(1), 0.62, 0.12), (Ware::Jar(2), -0.72, 0.1)]);
    heap(b, vec3(-4.3, 0.0, 3.4), 0.0, &[(Ware::Plant(1), 0.0, 0.0), (Ware::Amphora(0), 0.0, 1.0), (Ware::Jar(3), 0.5, 0.45)]);
    heap(b, vec3(13.3, 0.0, 14.6), 0.0, &[(Ware::Amphora(1), 0.0, 0.0), (Ware::Basket(0), -0.35, 0.8), (Ware::Jar(1), 0.1, 1.3)]);
    heap(b, vec3(13.3, 0.0, 31.4), 0.0, &[(Ware::Jar(2), 0.0, 0.0), (Ware::Plant(0), 0.1, -0.8)]);
    b.urn_shelf(vec3(-4.97, 1.7, -8.7), E, 1.8, 61);
    for (x, y, z, k) in [(-4.3, 3.35, -2.2, 0), (13.3, 3.4, 7.95, 1)] {
        let out = if x < 0.0 { E } else { W };
        let wall = vec3(if x < 0.0 { -4.95 } else { 13.95 }, y + 0.35, z);
        let g = b.buf(Mat::Cloth, wall);
        g.tint = IRON;
        g.tube(&[wall, wall + out * 0.7 + Vec3::Y * 0.02], 0.02, 0.016, 6);
        g.tint = Vec3::ONE;
        b.hang(Ware::Lantern(k), vec3(x, y + 0.36, z), 0.28, 1.0);
    }
    // Left where somebody worked or played last.
    b.lean(Ware::Plank(2), vec3(-4.95, 0.0, -0.48), E, 1.0);
    b.lean(Ware::Plank(2), vec3(-4.95, 0.0, -0.12), E, 0.96);
    b.loose(Ware::Bucket(0), vec3(-4.2, 0.0, 0.2), 0.7, 1.0);
    b.loose(Ware::Stool(0), vec3(-4.3, 0.0, 6.2), 0.4, 1.0);
    b.loose(Ware::Melon(0), vec3(-4.4, 0.0, 5.55), 0.4, 1.0);
    b.loose(Ware::Ball(0), vec3(-4.45, 0.0, 10.9), 0.9, 1.0);
    b.loose(Ware::Chair(1), vec3(13.35, 0.0, 4.6), -PI * 0.5, 1.0);
    b.loose(Ware::Box(0), vec3(13.4, 0.0, 5.5), PI * 0.5, 1.0);
    b.loose(Ware::Calabash, vec3(13.4, 0.32, 5.5), 0.3, 1.0);
    b.loose(Ware::Bucket(1), vec3(13.45, 0.0, 17.6), 0.3, 1.0);
    b.lean(Ware::Plank(0), vec3(13.95, 0.0, 24.9), W, 1.0);
    b.lean(Ware::Plank(1), vec3(13.95, 0.0, 25.25), W, 1.0);
    board(b, vec3(13.95, 3.5, -4.2), W, 0);
    b.litter(vec3(-2.6, 0.02, -7.0), 1.6, 2, 3, 41);
    b.litter(vec3(11.2, 0.02, 15.6), 1.8, 2, 4, 42);
}

fn market(b: &mut Builder) {
    // The old customs tower stands in the middle and carries the garlands of the feast.
    for (k, (from, to)) in [
        (vec3(0.95, 8.3, 53.5), vec3(-3.0, 7.6, 34.1)),
        (vec3(6.85, 8.3, 53.5), vec3(25.95, 7.6, 37.6)),
        (vec3(6.95, 8.1, 62.0), vec3(25.95, 8.0, 69.4)),
        (vec3(0.85, 8.1, 57.0), vec3(-25.95, 7.8, 46.0)),
    ].into_iter().enumerate() {
        b.bunting(from, to, 0.06 * from.distance(to), 5 * k as i32 + 1);
    }
    b.flag_pole(vec3(4.4, 0.0, 35.3), 8.4, vec2(2.1, 1.15), Dye::Sun(MADDER, SAFFRON));
    b.flag_pole(vec3(9.6, 0.0, 72.8), 7.4, vec2(1.8, 1.0), Dye::Bands(INDIGO, UNDYED));

    // Before the gate of the pavilion.
    b.bead_curtain(vec3(42.33, 3.36, 53.0), W, 2.74, 2.35, 13);

    // Around the stalls. Their fronts stay free.
    for (at, yaw, k) in [(vec3(-15.0, 0.0, 45.0), PI * 0.5, 0), (vec3(-15.0, 0.0, 61.6), PI * 0.5, 1), (vec3(12.6, 0.0, 62.0), 0.0, 2), (vec3(-2.0, 0.0, 43.4), 0.0, 3u8)] {
        let f = Frame3::yaw(at, yaw);
        b.breakable(Ware::Basket(k), f.p(vec3(1.78, 0.0, 0.35)), 0.4, 1.0);
        b.breakable(Ware::Jar(k), f.p(vec3(1.85, 0.0, -0.45)), 1.4, 1.0);
        b.breakable(if k % 2 == 0 { Ware::Amphora(k) } else { Ware::Jar(k + 1) }, f.p(vec3(-1.95, 0.0, -0.2)), 2.4, 1.0);
        for (x, y, w) in [(-1.25, 0.42, Ware::Urn(k)), (-0.95, 0.46, Ware::Urn(k + 1)), (1.24, 0.44, Ware::Urn(k + 2))] {
            b.breakable(w, f.p(vec3(x, 1.02, y)), x * 3.0, 1.0);
        }
        b.hang(if k % 2 == 0 { Ware::Lantern(k) } else { Ware::Gourd }, f.p(vec3(1.5, 2.98, 0.0)) - Vec3::Y * 0.4, 0.3, 0.86);
        b.litter(f.p(vec3(0.2, 0.02, 1.9)), 1.3, 2, 2, 50 + k as i32);
    }
    // Boxes and fruit that fell off the tables, and where the dealers sat.
    for (at, yaw, k) in [(vec3(-15.0, 0.0, 45.0), PI * 0.5, 0), (vec3(-15.0, 0.0, 61.6), PI * 0.5, 1), (vec3(12.6, 0.0, 62.0), 0.0, 2), (vec3(-2.0, 0.0, 43.4), 0.0, 3u8)] {
        let f = Frame3::yaw(at, yaw);
        b.loose(Ware::Box(k), f.p(vec3(-2.3, 0.0, 0.5)), yaw + 0.3, 1.0);
        b.loose(Ware::Melon(k), f.p(vec3(2.25, 0.0, -0.1)), 0.7 * k as f32, 1.0);
        b.loose(Ware::Melon(k), f.p(vec3(2.3, 0.0, 0.85)), 1.9 * k as f32, 0.9);
        b.loose(Ware::Stool(k), f.p(vec3(0.5 - 0.3 * k as f32, 0.0, -1.15)), yaw + k as f32, 1.0);
    }
    // Two sat and ate at a box.
    b.loose(Ware::Chair(0), vec3(13.9, 0.0, 34.8), PI * 0.5, 1.0);
    b.loose(Ware::Chair(2), vec3(15.3, 0.0, 34.85), -PI * 0.46, 1.0);
    b.loose(Ware::Box(1), vec3(14.6, 0.0, 34.8), 0.1, 1.0);
    b.loose(Ware::Pan, vec3(14.6, 0.382, 34.8), 0.3, 1.0);
    b.loose(Ware::Ball(1), vec3(1.5, 0.0, 52.9), 0.3, 1.0);
    for (x, z, k) in [(-25.3, 46.4, 0), (-25.25, 47.1, 1), (-24.7, 46.8, 2)] {
        b.loose(Ware::Sack(k), vec3(x, 0.0, z), k as f32 * 1.3, 1.0);
    }
    b.lean(Ware::Plank(0), vec3(-25.95, 0.0, 48.2), E, 1.0);
    b.lean(Ware::Plank(1), vec3(-25.95, 0.0, 48.55), E, 1.0);
    b.loose(Ware::Bucket(1), vec3(-25.3, 0.0, 49.3), 0.0, 1.0);
    board(b, vec3(25.95, 3.5, 45.6), W, 1);
    board(b, vec3(4.6, 3.5, 34.05), N, 2);
    // Along the walls.
    heap(b, vec3(-25.2, 0.0, 42.4), 0.0, &[(Ware::Amphora(0), 0.0, 0.0), (Ware::Amphora(1), 0.1, 1.0), (Ware::Jar(0), 0.85, 0.5)]);
    heap(b, vec3(8.8, 0.0, 34.75), 0.0, &[(Ware::Jar(3), 0.0, 0.0)]);
    heap(b, vec3(-1.6, 0.0, 34.75), 0.0, &[(Ware::Plant(0), 0.0, 0.0), (Ware::Jar(1), 0.7, 0.0), (Ware::Jar(0), -0.75, 0.05), (Ware::Basket(1), -1.5, 0.05)]);
    heap(b, vec3(25.2, 0.0, 43.0), 0.0, &[(Ware::Barrel(0), 0.0, 0.0), (Ware::Jar(1), -0.1, -0.85)]);
    heap(b, vec3(24.9, 0.0, 65.9), 0.0, &[(Ware::Tiles, 0.0, 0.0), (Ware::Tiles, 0.1, 0.7), (Ware::Crate(0), 0.0, -1.1), (Ware::Basket(2), -0.95, -0.9)]);
    heap(b, vec3(-16.4, 0.0, 34.75), 0.0, &[(Ware::Crate(1), 0.0, 0.0), (Ware::Barrel(1), 1.0, 0.0), (Ware::Jar(2), 1.7, 0.1)]);
    sign(b, vec3(-12.9, 4.0, 34.05), N, 0.8, 1.5, Dye::Sun(VERDIGRIS, UNDYED));
    sign(b, vec3(20.4, 4.0, 34.05), N, 0.8, 1.5, Dye::Sun(INDIGO, SAFFRON));
    sign(b, vec3(25.95, 4.0, 72.9), W, 0.8, 1.4, Dye::Bands(MADDER, SAFFRON));
    b.litter(vec3(-7.6, 0.02, 50.2), 2.2, 2, 4, 44);
    b.litter(vec3(9.0, 0.02, 44.6), 2.4, 3, 3, 45);
    b.litter(vec3(10.4, 0.02, 57.6), 2.2, 3, 3, 46);
}

fn wharf(b: &mut Builder) {
    // Cover that gives way.
    for (w, x, z, yaw) in [
        (Ware::Crate(0), -12.6, 139.4, 0.2),
        (Ware::Crate(1), -11.5, 139.7, 0.1),
        (Ware::Barrel(0), 3.4, 142.2, 0.0),
        (Ware::Crate(1), 4.4, 142.0, 0.3),
        (Ware::Amphora(0), 12.6, 138.6, 0.0),
        (Ware::Barrel(1), 13.4, 138.9, 0.0),
        (Ware::Crate(0), 21.4, 143.4, 0.5),
        (Ware::Jar(1), -21.8, 141.4, 0.0),
        (Ware::Jar(0), -21.2, 142.1, 0.0),
        (Ware::Basket(1), 22.9, 135.0, 0.0),
    ] {
        b.breakable(w, vec3(x, 0.0, z), yaw, 1.0);
    }
    drill(b);
    for (w, x, z, yaw) in [
        (Ware::Bucket(0), 22.9, 136.0, 0.4),
        (Ware::Sack(0), -19.9, 141.3, 0.2),
        (Ware::Sack(1), -19.8, 142.0, 1.4),
        (Ware::Sack(2), -19.4, 141.6, 2.2),
        (Ware::Box(2), -10.6, 139.3, 0.7),
        (Ware::Stool(0), 14.3, 138.2, 0.0),
    ] {
        b.loose(w, vec3(x, 0.0, z), yaw, 1.0);
    }
    for (x, z, n, w) in [(-24.0, 138.6, E, Ware::Plank(2)), (-24.0, 139.1, E, Ware::Plank(2)), (24.0, 137.2, W, Ware::Plank(0)), (24.0, 137.6, W, Ware::Plank(1))] {
        b.lean(w, vec3(x, 0.0, z), n, 1.0);
    }
    for s in [-1.0, 1.0] {
        b.flag_pole(vec3(s * 20.6, 0.0, 131.6), 7.4, vec2(1.9, 1.05), if s < 0.0 { Dye::Sun(INDIGO, SAFFRON) } else { Dye::Sun(MADDER, UNDYED) });
    }
    b.bunting(vec3(-23.9, 7.2, 134.4), vec3(-7.9, 8.6, 130.1), 1.0, 2);
    b.bunting(vec3(23.9, 7.2, 134.4), vec3(7.9, 8.6, 130.1), 1.0, 7);
    b.litter(vec3(-4.0, 0.02, 135.4), 2.4, 2, 3, 47);
    b.litter(vec3(7.0, 0.02, 137.8), 2.4, 3, 2, 48);
}

/// Where the guards train: one dummy on a gallows, one that has had enough, and what they practise with.
fn drill(b: &mut Builder) {
    let foot = vec3(-17.0, 0.0, 131.0);
    let arm = foot + Vec3::Y * 2.75;
    let g = b.buf(Mat::Wood, foot);
    g.tint = vec3(0.86, 0.70, 0.56);
    g.tube(&[foot - Vec3::Y * 0.1, arm + Vec3::Y * 0.16], 0.075, 0.065, 10);
    g.tube(&[arm - N * 0.14, arm + N * 1.24], 0.055, 0.05, 9);
    g.tube(&[foot + Vec3::Y * 2.1, arm + N * 0.62], 0.04, 0.04, 8);
    let bar = arm + N * 1.05 - Vec3::Y * 0.075;
    g.tube(&[bar - E * 0.34, bar + E * 0.34], 0.032, 0.032, 8);
    g.tint = Vec3::ONE;
    b.hull(foot - vec3(0.06, 0.0, 0.06), foot + vec3(0.06, 2.9, 0.06), Surface::Wood);
    b.dummy(bar, 0.98, 0.0);
    b.dummy_at_rest(vec3(-14.6, 0.0, 130.17), 0.0);
    b.lean(Ware::Shield(0), vec3(-18.4, 0.0, 130.02), N, 1.0);
    b.lean(Ware::Shield(1), vec3(-19.2, 0.0, 130.02), N, 1.0);
    b.loose(Ware::Helmet(0), vec3(-18.7, 0.0, 130.9), 0.5, 1.0);
    b.loose(Ware::Bucket(1), vec3(-15.5, 0.0, 130.4), 0.5, 1.0);
}
