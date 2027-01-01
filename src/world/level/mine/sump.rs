//! Two submerged sills and an air pocket. Stair noses continue all the
//! way down to the rock bed, even after the second pump stroke.
use super::*;
use smith::*;
const BED: f32 = 5.071;
const HIGH: f32 = 13.48;
const POOL: Vec3 = vec3(-34., BED, 62.);
fn entry(b: &mut Builder, p: Vec3, d: Vec3) {
    stair(b, p, p.with_y(BED) + d * 11.17, 9.1, Mat::Stone);
    for k in [-1., 1.] {
        let a = p + Z * k * 10.11 - d * 0.74;
        let side = Z * 6.02 * k;
        solid(
            b,
            Mat::StoneDeep,
            a - Y * 3.672,
            vec3(0.86, 5.983, 5.64),
            WHITE,
        );
        solid(
            b,
            Mat::Trim,
            a + Y * 2.42,
            vec3(0.971, 0.174, 5.66),
            TARNISH,
        );
        let mut rail = Buf::default();
        rail.tube(
            &[p + side - Y * 0.83, p + side + Y * 3.07],
            0.426,
            0.342,
            10,
        );
        cast(b, Mat::Trim, p, &rail);
        lamp_housing(b, p + side + Y * 3.34, true);
        for i in 0..6 {
            let u = i as f32 / 6.;
            let head = p + d * (u * 11.17 + 0.855) + Z * 5.071 * k - Y * ((p.y - BED) * u - 0.269);
            let h = (head.y - BED + 0.13) * 0.5;
            solid(b, Mat::Stone, head - Y * h, vec3(0.947, h, 0.681), WHITE);
            painted(
                b,
                Mat::Gold,
                head - Y * 0.12,
                vec3(0.967, 0.149, 0.708),
                WHITE,
                0.057,
            );
        }
    }
}

fn sill(b: &mut Builder, p: Vec3, lock: bool) {
    let top = if lock { 10.42 } else { 10.278 };
    let h = (top - BED + 0.173) * 0.5;
    let center = p.with_y(top - h);
    for side in [-1., 1.] {
        let end = 62. + 15.5 * side;
        let begin = p.z + side * 5.17;
        let pos = vec3(p.x, 14., (end + begin) * 0.5);
        solid(
            b,
            Mat::Stone,
            pos,
            vec3(2.52, 9.31, 0.5 * (begin - end).abs()),
            WHITE,
        );
        for s in [-1., 1.] {
            let q = p.with_y(BED) + Z * side * 5.796 + X * 2.543 * s;
            tube(b, q - Y * 0.436, q + Y * 14.471, 0.616, Mat::Trim, TARNISH);
            for y in [1.14, 5.52, 6.43, 10.19, 11.6] {
                let foot = q + Y * y;
                tube(b, foot, foot + Y * 0.2, 0.681, Mat::Gold, WHITE);
            }
            lamp_housing(b, q + Y * 3.14 + X * s * 0.67, true);
        }
    }
    solid(
        b,
        Mat::StoneDeep,
        p.with_y(top + 6.386),
        vec3(2.507, 6.386, 5.219),
        LODE,
    );
    for s in [-1., 1.] {
        let q = p.with_y(top + 0.641) + X * 2.611 * s;
        solid(b, Mat::Trim, q, vec3(0.217, 0.64, 5.24), RED);
        for i in -4..=4 {
            let a = q + Z * i as f32 * 0.94 + X * s * 0.183;
            rod(
                b,
                Mat::Gold,
                a - Z * 0.22 + Y * 0.278,
                a - Y * 0.14,
                0.09,
                WHITE,
            );
            rod(
                b,
                Mat::Gold,
                a + Z * 0.22 + Y * 0.278,
                a - Y * 0.14,
                0.09,
                WHITE,
            );
        }
    }
    if lock {
        let mut grid = Model::new();
        box_at(&mut grid, Mat::Trim, Vec3::ZERO, vec3(0.189, h, 5.29), IRON);
        for i in -5..=5 {
            box_at(
                &mut grid,
                Mat::Gold,
                Z * i as f32 * 0.93,
                vec3(0.294, h + 0.071, 0.108),
                WHITE,
            );
        }
        ring(
            part(&mut grid, Mat::Gold, WHITE),
            X * 0.307,
            X,
            1.284,
            0.136,
            22,
        );
        heights::moving(
            b,
            grid,
            center,
            vec3(0.216, h - 0.037, 5.19),
            Quat::IDENTITY,
            Y * (2. * h + 0.54),
            LampGrate,
        );
    }
    b.item(Pickup::Gem, center - Y * 0.53);
}
const LODE: Vec3 = vec3(0.62, 0.81, 0.8);
pub(super) fn build(b: &mut Builder) {
    let a = K - X * 13.;
    let c = C + X * 13.;
    let lo = vec3(c.x, BED - 0.1, 46.5);
    let hi = vec3(a.x, HIGH, 77.5);
    let mut volume = Model::new();
    let points = [
        vec3(lo.x, HIGH, hi.z),
        hi,
        vec3(hi.x, HIGH, lo.z),
        lo.with_y(HIGH),
    ];
    buf(&mut volume, Mat::Water).quad(points, Y, [[HIGH - BED, 0.]; 4], [1.; 4]);
    let level = b.model(volume);
    b.level.well = Some((b.level.pools.len(), level));
    b.level.pools.push(Aabb::new(lo, hi));
    slab(b, POOL, 21.17, 15.733, 1.277, Mat::StoneDeep);
    strata::bench(b, POOL, 21., 15.5);
    entry(b, a, -X);
    entry(b, c, X);
    for k in [-1., 1.] {
        let foot = POOL + Z * 16.71 * k;
        solid(
            b,
            Mat::Rock,
            foot + Y * 8.93,
            vec3(21.061, 10.43, 1.29),
            LODE,
        );
        for j in -3..=3 {
            let q = foot + X * (j as f32 * 5.294) - Z * 4.21 * k;
            strata::geode(
                b,
                q,
                0.91 + terrain::hash(j, 3, k as i32) * 2.05,
                105 + j,
                true,
            );
        }
        let q = foot - Z * k * 3.13 + Y * 14.63;
        pipe(
            b,
            &[
                q - X * 21.21,
                q - X * 16.37,
                q + X * 13.31,
                q + X * 16.6,
                q + X * 16.6 - Y * 12.18,
            ],
            0.697,
            TARNISH,
        );
        b.level
            .shafts
            .push((q - X * 6.43, POOL + Z * k * 5.16, 2.173));
    }
    sill(b, POOL + X * 7.84 - Z * 2.24, true);
    sill(b, POOL - X * 7.84 + Z * 2.83, false);
    // Sprung copper hood. Its underside is below high water, then leaves
    // headroom between the two cross-walls for the swim back.
    solid(
        b,
        Mat::Trim,
        POOL.with_y(13.46),
        vec3(5.35, 0.537, 10.12),
        TARNISH,
    );
    for k in [-1., 1.] {
        let q = POOL.with_y(12.74) + Z * k * 7.863;
        tube(b, q - Y * 8.11, q + Y * 4.76, 0.373, Mat::Wood, WHITE);
        lamp_housing(b, q - Y * 1.91 - X * 0.47, false);
        let lip = q + Z * k * 5.51 + Y * 6.24;
        tube(b, lip + Z * k * 4.62, lip, 0.91, Mat::Trim, IRON);
        terrain::waterfall(b, lip, -Z * k, 1.69, lip.y - HIGH, 1.69);
        strata::geode(b, POOL + Z * k * 5.94, 1.18, 761 + k as i32, true);
    }
    // White tide scales bracket the air pocket.
    for d in [-1., 1.] {
        let q = POOL + vec3(0., 0., 9.37 * d);
        for i in 0..19 {
            let p = q + Y * (1.419 + i as f32 * 0.54);
            painted(
                b,
                Mat::Marble,
                p,
                vec3(if i % 5 == 0 { 0.77 } else { 0.49 }, 0.114, 0.276),
                WHITE,
                0.043,
            );
        }
        solid(b, Mat::Wood, q + Y * 6., vec3(0.907, 6.17, 0.217), NIGHT);
    }
    let stand = C - X * 9.14;
    for k in [-1., 1.] {
        let x = stand + Z * 3.63 * k;
        let q = x + Y * 9.37;
        pipe(
            b,
            &[
                x - Y * 0.34,
                q - Y * 0.842,
                q + X * 1.24,
                q + X * 12.47,
                q + X * 26.1 + Z * k * 9.44,
            ],
            0.44,
            COPPER,
        );
        let p = x + Y * 1.21;
        let mut flange = Buf::default();
        ring(&mut flange, p, X, 1.349, 0.13, 22);
        cast(b, Mat::Trim, p, &flange);
    }
}
