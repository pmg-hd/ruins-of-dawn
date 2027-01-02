//! The spillway is twenty metres below the sheltered shelf on the north
//! wall. Two submerged ice curtains open towards opposite sides of it.
use super::*;
use craftwork::{gold, icicle, lamp, roof};
pub(super) const WEST: Vec3 = vec3(-123., 21., 58.);
const TIDE: f32 = 20.55;
const BED: f32 = 12.94;
pub(super) fn build(b: &mut Builder) {
    let lo = vec3(-118., BED, 41.);
    let hi = vec3(-76., TIDE, 75.);
    b.water_rect(vec2(lo.x, lo.z), vec2(hi.x, hi.z), TIDE, TIDE - BED);
    b.level.pools.push(Aabb::new(lo - Y * 0.23, hi));
    slab(b, vec3(-97., BED, 58.), 21.24, 17.37, 2.31, Mat::Rock);
    slab(b, WEST, 5.08, 9.25, 8.32, Mat::PavingDeep);
    for (x, d) in [(-76., -X), (-118., X)] {
        let bank = vec3(x, 21., 58.);
        let to = bank + d * 11.14 - Y * 7.93;
        stair(b, bank, to, 8.32, Mat::StoneDeep);
        for k in [-1., 1.] {
            let mouth = bank + Z * k * 9.48 - d * 1.47;
            // On the hoist side the frozen abutment continues above the
            // ice dam. A low cornice here would work as a ski jump over
            // the entire span even before the grille has thawed.
            let head = if x == -118. && k > 0. { 9.26 } else { 3.42 };
            slab(b, mouth + Y * head, 1.5, 5.34, 8.68 + head, Mat::Rock);
            if head > 4. {
                let cap = mouth + Y * head;
                let mut ice = Buf::default();
                for i in 0..7 {
                    let p = cap + Z * (i as f32 - 3.) * 1.48;
                    let h = terrain::hash(i, 84, 17);
                    ice.tint = vec3(0.79 + h * 0.15, 0.94, 1.);
                    ice.lathe(
                        Frame3::at(p),
                        &[(1.48, -1.46 - h * 3.41), (1.724, -0.36), (1.468, 0.74),
                            (0.78, 1.4 + 1.85 * h), (0., 2.81 + h * 2.01)],
                        8,
                        false,
                    );
                }
                b.mesh_hull(&ice, Surface::Stone);
                b.buf(Mat::Marble, cap).append(&ice, Mat4::IDENTITY);
            }
            for j in 0..4 {
                let q = mouth + Z * (j as f32 - 1.5) * 1.48 + Y * (head - 3.42);
                icicle(
                    b,
                    q + Y * 3.54 + d * 1.61,
                    1.23 + terrain::hash(j, x as i32, 89) * 1.56,
                    0.23,
                );
            }
        }
    }
    for k in [-1., 1.] {
        let rim = vec3(-97., 25.46, 58. + 18.04 * k);
        slab(b, rim, 23., 1.08, 13.56, Mat::StoneDeep);
        for i in 0..16 {
            let h = terrain::hash(i, k as i32, 71);
            let at = rim + X * (i as f32 - 7.5) * 2.73;
            let mut ice = Buf::default();
            ice.lathe(
                Frame3::at(at),
                &[
                    (2.41, -7.),
                    (2.24, -1.),
                    (1.51, 3.41 * h),
                    (0.94, 1.3 + 7.9 * h),
                    (0., 2.6 + 7.91 * h),
                ],
                7,
                false,
            );
            b.mesh_hull(&ice, Surface::Stone);
            b.buf(Mat::Marble, at).append(&ice, Mat4::IDENTITY);
        }
    }
    for (x, z) in [(-91., 55.), (-104., 61.)] {
        let foot = vec3(x, BED, z);
        b.solid(
            Mat::Marble,
            vec3(x - 1.76, BED - 0.13, 40.92),
            vec3(x + 1.76, 26.11, z - 4.51),
        );
        b.solid(
            Mat::Marble,
            vec3(x - 1.68, BED - 0.15, z + 4.51),
            vec3(x + 1.68, 26.02, 75.16),
        );
        b.solid(
            Mat::StoneDeep,
            vec3(x - 1.91, 17.86, z - 4.59),
            vec3(x + 1.91, 26.32, z + 4.61),
        );
        for k in [-1., 1.] {
            let p = foot + X * k * 2.042 + Y * 4.94;
            gold(b, p - Z * 4.71, p + Z * 4.71, 0.138);
            lamp(b, p - Y * 1.53, vec3(0.23, 1.67, 2.38), 8.79);
            for j in -3i32..=3 {
                let a = p + Z * j as f32 * 1.24;
                let n = 0.96 + 0.4 * (j % 3) as f32;
                if j.abs() > 1 {
                    icicle(b, a, n, 0.147);
                }
            }
        }
        sluice::curtain(b, foot);
        b.item(Pickup::Gem, foot + Y * 2.68);
        roof(b, foot + Y * 14., 4.2, 17.42, 2.56, TEAL);
    }
    // The shaft is visible in either direction between the two dives.
    b.level
        .shafts
        .push((vec3(-98., 34., 60.), vec3(-96., 13., 58.), 3.71));
    b.leg(Move::Walk, WEST + Z * 3., WEST);
    let top = WEST - X * 11.52;
    let mut pot = Buf::default();
    pot.lathe(
        Frame3::at(top),
        &[
            (4.45, -13.),
            (4.32, 2.),
            (3.37, 5.),
            (2.44, 8.),
            (1.46, 17.),
            (2.03, 18.),
            (2.42, 18.3),
            (2.17, 19.4),
            (1., 19.34),
            (1., 13.),
        ],
        21,
        false,
    );
    b.mesh_hull(&pot, Surface::Stone);
    b.buf(Mat::StoneDeep, top).append(&pot, Mat4::IDENTITY);
    for (h, r) in [(5., 3.43), (8., 2.54), (17., 1.61), (18.39, 2.41)] {
        craftwork::circle(b.buf(Mat::Gold, top), top + Y * h, Y, r, 0.24, 21);
    }
    b.level.fires.push(Fire {
        pos: top + Y * 18.64,
        size: 2.1,
        color: vec3(1., 0.52, 0.19),
        light: 2.4,
    });
}
