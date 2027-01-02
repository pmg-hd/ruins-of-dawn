//! The old waterworks. A submerged service hatch ends behind the
//! gallery. The loft feeds a second way onto the high aqueduct, while
//! the water carriers' screens shelter the lower path from the watch.
use super::super::{craft::fixtures::*, heights, town};
use super::*;
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const WHITE: Vec3 = vec3(1., 0.929, 0.782);
const LAPIS: Vec3 = vec3(0.054, 0.381, 0.562);
const MINT: Vec3 = vec3(0.148, 0.691, 0.623);
const OXIDE: Vec3 = vec3(0.751, 0.222, 0.097);
const WALNUT: Vec3 = vec3(0.452, 0.247, 0.164);
const TIDE: f32 = -0.512;
const SILT: f32 = -1.797;
const HATCH: f32 = 103.481;
pub(super) const QUAY_LADDER: f32 = 95.385;

fn coffer(b: &mut Builder, p: Vec3, normal: Vec3, n: usize) {
    let side = Y.cross(normal);
    for i in 0..n {
        let q = p + side * (i as f32 - (n - 1) as f32 * 0.5) * 0.421;
        rod(
            b,
            Mat::Trim,
            q - normal * 0.143,
            q + normal * 0.073,
            0.186,
            WHITE,
        );
        rod(
            b,
            Mat::Ember,
            q + normal * 0.068,
            q + normal * 0.093,
            0.131,
            WHITE,
        );
        ring(
            b.buf(Mat::Gold, q),
            q + normal * 0.077,
            normal,
            0.154,
            0.028,
            12,
        );
    }
}

// The last marks above water are repeated in the flooded passage.
// The player can follow them in reverse to find daylight again.
pub(super) fn basin(b: &mut Builder) {
    let lo = vec3(22.924, PIT - 0.349, 88.989);
    let hi = vec3(44.013, TIDE, 109.016);
    b.level.pools.push(Aabb::new(lo, hi));
    b.water_rect(lo.xz(), hi.xz(), TIDE, TIDE - PIT);

    for (z, side) in [(89., Z), (109., -Z)] {
        for (i, (offset, h)) in [
            (-0.081, 0.272),
            (-0.567, 0.198),
            (-1.257, 0.105),
            (-3.447, 0.119),
        ]
        .into_iter()
        .enumerate()
        {
            let mid = vec3(29.67, offset, z) + side * 0.025;
            painted(
                b,
                if i == 2 { Mat::Gold } else { Mat::Tiles },
                mid,
                vec3(6.604, h, 0.081),
                if i == 0 { WHITE } else { LAPIS },
                0.025,
            );
        }
        for j in 0..9 {
            let p = vec3(23.883 + j as f32 * 1.433, -2.257, z) + side * 0.067;
            let v = if j % 3 == 0 { MINT } else { LAPIS };
            ring(b.buf(Mat::Gold, p), p, side, 0.533, 0.048, 16);
            for s in [-1., 1.] {
                let a = p + X * s * 0.407;
                for k in [-1., 1.] {
                    rod(b, Mat::Marble, a, p + Y * 0.417 * k, 0.097, v);
                }
            }
            rod(
                b,
                Mat::Trim,
                p - side * 0.106,
                p + side * 0.112,
                0.147,
                WHITE,
            );
        }
    }
    // Bands of hard glaze where the water once wore down the columns.
    for (x, z, r) in [
        (26., 99., 1.2),
        (29.4, 96.6, 1.2),
        (33.2, 95., 1.2),
        (31.4, 91.2, 1.1),
    ] {
        let p = vec3(x, TIDE, z);
        for (h, mat) in [(-0.449, Mat::Trim), (-0.842, Mat::Gold), (-4.93, Mat::Trim)] {
            let q = p + Y * h;
            ring(b.buf(mat, q), q, Y, r + 0.013, 0.077, 26);
        }
    }
    lamp(
        b,
        vec3(28.041, -2.913, 101.699),
        vec3(0.19, 1.573, 2.48),
        8.517,
    );
}

pub(super) fn cache(b: &mut Builder, p: Vec3) {
    let toe = p.with_y(PIT - 0.237);
    let mut plinth = Buf::default();
    plinth.tint = LAPIS;
    plinth.lathe(
        Frame3::at(toe),
        &[(1.016, -0.251), (0.917, 0.063), (0.78, 0.298), (0., 0.314)],
        18,
        false,
    );
    // A shallow inlay in the pool floor, flush with the swimming path.
    b.buf(Mat::Stone, p).append(&plinth, Mat4::IDENTITY);
    ring(b.buf(Mat::Gold, p), toe + Y * 0.282, Y, 0.836, 0.055, 18);
    for s in [-1., 1.] {
        let at = vec3(34.829, -3.052, 91.283) + Z * s * 1.639;
        beam(b, at.with_x(36.286), at.with_x(33.799), 0.225, WHITE);
        let rib = at.with_x(33.997);
        beam(b, rib.with_y(PIT - 0.22), rib, 0.171, WHITE);
    }
    super::super::craft::slab(
        b,
        vec3(35.166, -2.758, 91.31),
        1.236,
        1.872,
        0.374,
        Mat::StoneDeep,
    );
    lamp(
        b,
        p + Y * 0.695 - X * 0.569,
        vec3(0.364, 1.552, 1.968),
        4.385,
    );
}

pub(super) fn gallery(b: &mut Builder, west: f32, top: f32) {
    // Two turns in section: dip under the arch, turn into the lamp
    // shaft and climb back up. A second, shorter exit is the old quay.
    b.floor(vec3(west, SILT, 97.), vec3(44., top, HATCH));
    b.floor(vec3(west, PIT - 0.517, HATCH), vec3(38.653, top, 109.));
    b.floor(vec3(43.24, PIT - 0.492, HATCH), vec3(44., top, 109.));
    // Swim under the short ladder to reach the hatch. Only the quay
    // ladder can extend to the bed without closing the return passage.
    let threshold = PIT + 1.926;
    town::ladder(b, vec3(40.843, threshold, HATCH + 0.03), Z, top - threshold);
    let foot = PIT + 0.17;
    town::ladder(b, vec3(23.042, foot, QUAY_LADDER), X, -foot);
    // The ladder collision reaches the tops of the rails. Cap both
    // rails with an actual tread where Kaia steps off onto each quay.
    for (at, width) in [
        (
            vec3(40.843, top - 0.065, HATCH + 0.121),
            vec3(0.562, 0.063, 0.108),
        ),
        (vec3(23.136, -0.065, QUAY_LADDER), vec3(0.119, 0.063, 0.562)),
    ] {
        painted(b, Mat::Wood, at, width, WALNUT, 0.018);
    }
    for x in [36.538, 39.372] {
        let p = vec3(x, SILT, 100.189);
        for s in [-1., 1.] {
            let f = p + Z * s * 2.879;
            beam(b, f.with_y(PIT - 0.341), f + Y * 0.224, 0.336, WALNUT);
            girder(
                b,
                f - Y * 1.328,
                f - Z * s * 1.283 + Y * 0.09,
                0.196,
                0.154,
                Mat::Trim,
                MINT,
            );
            let at = f - Y * 1.819;
            rod(b, Mat::Gold, at, at + Y * 0.252, 0.404, WHITE);
        }
        beam(b, p - Z * 2.893, p + Z * 2.898, 0.234, WHITE);
    }
    // A rack for drying the filter mats separates the ladder well from
    // the sentry. The route to the bars stays open on the west.
    let shade = vec3(41.471, top + 0.849, 101.074);
    solid(b, Mat::Wood, shade, vec3(1.803, 0.844, 0.103), WALNUT);
    for i in 0..3 {
        let center = shade + X * (i as f32 - 1.) * 1.176;
        for k in [-1., 1.] {
            let q = center + Z * k * 0.13;
            painted(
                b,
                Mat::Cloth,
                q,
                vec3(0.551, 0.716, 0.047),
                if i == 1 { MINT } else { LAPIS },
                0.033,
            );
            for h in [-0.522, -0.411, 0.411, 0.522] {
                let v = q + Y * h + Z * k * 0.054;
                rod(b, Mat::Trim, v - X * 0.541, v + X * 0.541, 0.029, WHITE);
            }
        }
    }
    for k in [-1., 1.] {
        let q = shade + X * 1.854 * k;
        beam(b, q - Y, q + Y * 1.038, 0.133, WALNUT);
        rod(b, Mat::Gold, q + Y * 0.825, q + Y * 0.956, 0.164, WHITE);
    }
    coffer(b, vec3(west - 0.04, 1.677, 100.189), -X, 3);
    coffer(b, vec3(west - 0.04, -1.053, 100.189), -X, 3);
    coffer(b, vec3(43.96, -3.605, 100.624), -X, 3);
    coffer(b, vec3(40.843, -3.553, 108.935), -Z, 3);
    lamp(
        b,
        vec3(41.268, -3.873, 100.746),
        vec3(2.114, 1.224, 0.417),
        6.717,
    );
    lamp(
        b,
        vec3(41.007, 0.917, 106.288),
        vec3(0.381, 1.526, 2.583),
        6.416,
    );
    b.light_shaft(
        vec3(40.931, 12.961, 106.378),
        vec3(40.62, -4.207, 105.667),
        1.852,
    );
    for at in [
        vec3(35.707, -3.241, 100.253),
        vec3(40.506, -3.392, 100.271),
        vec3(40.712, -1.93, 106.45),
    ] {
        b.item(Pickup::Gem, at);
    }
}

// The deep seal opens the transom over the old entrance. Jump to it
// from the pole loft. The gate cannot be reached from the floor.
fn shutter(b: &mut Builder) {
    let y = 4.47;
    b.in_area(Area::Cistern, |b| {
        super::super::court::landing(b, vec3(18.67, 4.036, 97.633), vec3(22.976, y, 100.039));
        for x in [19.308, 22.509] {
            let at = vec3(x, 4.002, 98.121);
            girder(b, at, at + Z * 1.426, 0.169, 0.163, Mat::Wood, WALNUT);
            beam(b, at - X * (x - 18.732) - Y * 2.019, at, 0.17, WHITE);
        }
        coffer(b, vec3(21.443, 4.255, 100.097), Z, 2);
    });
    b.floor(vec3(13.417, 4.091, 97.65), vec3(18.67, y, 100.053));
    let p = vec3(17.267, 5.864, 99.);
    let mut m = Model::new();
    for j in -4..=4 {
        let at = Z * j as f32 * 0.396;
        let rail = buf(&mut m, Mat::Trim);
        rail.tint = LAPIS;
        rail.bevel_box(Frame3::at(at), vec3(0.099, 1.416, 0.077), 0.028);
        let tip = at + X * 0.109;
        buf(&mut m, Mat::Gold).tube(&[tip - Y * 1.33, tip - Y * 1.216], 0.112, 0.133, 8);
    }
    for k in [-1., 1.] {
        let at = Y * k * 1.128;
        buf(&mut m, Mat::Wood).bevel_box(Frame3::at(at), vec3(0.127, 0.126, 1.796), 0.041);
        ring(buf(&mut m, Mat::Gold), X * k * 0.136, X, 0.773, 0.11, 20);
        ring(buf(&mut m, Mat::Trim), X * k * 0.148, X, 0.392, 0.088, 20);
    }
    heights::moving(
        b,
        m,
        p,
        vec3(0.134, 1.387, 1.798),
        Quat::IDENTITY,
        Y * 3.01,
        Flag::DeepFlow,
    );
    lamp(b, p + X * 2.179, vec3(1.782, 0.986, 0.432), 5.012);
}

fn canopy(b: &mut Builder) {
    let e = vec3(11.727, 9.267, 103.448);
    for k in [-1., 1.] {
        let a = e + X * 1.441 * k;
        for d in [-1., 1.] {
            let p = a + Z * 5.311 * d;
            beam(b, p.with_y(-3.18), p + Y * 0.326, 0.242, WHITE);
            girder(
                b,
                p - Y * 1.652,
                p - Z * 1.689 * d,
                0.116,
                0.129,
                Mat::Trim,
                OXIDE,
            );
            for h in [0.132, 3.983, 5.821] {
                let q = p - Y * h;
                rod(b, Mat::Gold, q, q + Y * 0.178, 0.299, WHITE);
            }
        }
        beam(b, a - Z * 5.639, a + Z * 5.641, 0.184, WALNUT);
    }
    for j in 0..7 {
        if j == 4 {
            continue;
        }
        let p = e - Z * 5.247 + Z * j as f32 * 1.493;
        let g = b.buf(Mat::Cloth, p);
        g.tint = if j % 3 == 1 { OXIDE } else { WHITE };
        g.surface(10, 5, |u, v| {
            p + X * ((u - 0.5) * 3.102)
                + Z * (1.414 * v)
                + Y * (0.117 - (PI * u).sin() * (0.551 + 0.194 * v))
        });
        g.tint = Vec3::ONE;
    }
    // Drying trough below the awning, cut short by a rockfall.
    super::super::court::landing(b, vec3(10.042, 3.929, 97.604), vec3(13.417, 4.47, 109.319));
    super::super::court::landing(b, vec3(9.277, 4.173, 112.478), vec3(13.112, 4.86, 116.833));
    for z in [99.838, 106.392, 113.253, 116.197] {
        let h = if z < 110. { 4.027 } else { 4.276 };
        let at = vec3(11.782, h, z);
        girder(
            b,
            at - X * 1.531,
            at + X * 1.533,
            0.173,
            0.188,
            Mat::Wood,
            WALNUT,
        );
        for s in [-1., 1.] {
            let top = at + X * 1.113 * s;
            let foot = top.with_y(-1.181);
            beam(b, foot, top, 0.266, WHITE);
        }
    }
}

fn crossing(b: &mut Builder) {
    let z = 115.397;
    let walk = vec3(0.639, 4.832, z);
    super::super::court::landing(b, vec3(-8.036, 4.323, 114.096), vec3(9.334, walk.y, 116.704));
    let next = vec3(-7.119, 5.455, 121.672);
    super::super::court::landing(b, vec3(-8.507, 4.654, 119.77), vec3(-5.551, next.y, 123.768));
    for x in [-7.278, -4.72, 4.574, 8.779] {
        let p = vec3(x, 4.406, z);
        for s in [-1., 1.] {
            let post = p + Z * s * 1.086;
            girder(b, post.with_y(-2.227), post, 0.218, 0.24, Mat::Trim, OXIDE);
            rod(
                b,
                Mat::Gold,
                post - Y * 0.519,
                post - Y * 0.33,
                0.363,
                WHITE,
            );
        }
        girder(
            b,
            p - Z * 1.377,
            p + Z * 1.38,
            0.276,
            0.249,
            Mat::Wood,
            WHITE,
        );
        let c = p + Z * 1.337;
        rod(b, Mat::Gold, c - Y * 0.079, c + Y * 0.169, 0.201, WHITE);
    }
    // A very shallow stone arch leaves the ditch open beneath.
    let mut arch = Buf {
        tint: WHITE,
        ..Default::default()
    };
    for j in 0..15 {
        let a = j as f32 / 15.;
        let d = |u: f32| vec3((u - 0.5) * 9.476, 1.901 + 1.854 * (u * PI).sin(), z);
        let (p, q) = (d(a), d(a + 1. / 15.));
        let center = (p + q) * 0.5;
        let rot = Quat::from_rotation_arc(X, (q - p).normalize());
        arch.tint = if j == 7 {
            OXIDE
        } else if j % 2 == 0 {
            WHITE
        } else {
            vec3(0.918, 0.632, 0.369)
        };
        arch.bevel_box(
            Frame3 { at: center, rot },
            vec3(p.distance(q) * 0.495, 0.418, 1.176),
            0.026,
        );
    }
    cast(b, Mat::Marble, walk, &arch);
    for x in [-8.847, -0.612, 7.61] {
        let p = vec3(x, 4.104, z);
        girder(
            b,
            p - X * 1.205,
            p + X * 1.247,
            0.227,
            0.218,
            Mat::Wood,
            WALNUT,
        );
    }
    for s in [-1., 1.] {
        let top = next + X * 1.057 * s;
        beam(b, top.with_y(-2.83), top - Y * 0.438, 0.323, WHITE);
        girder(
            b,
            top - Y * 2.149,
            top - Z * 1.533 - Y * 0.707,
            0.146,
            0.14,
            Mat::Trim,
            OXIDE,
        );
    }
    for at in [
        vec3(11.484, 5.041, 101.6),
        vec3(11.521, 5.747, 113.337),
        walk + Y * 0.714,
        next + Y * 0.681,
    ] {
        b.item(Pickup::Gem, at);
    }
}

// The noria is coupled to both sluices. The lower screen runs along
// the sentry's beat. Stay inside it until his back is turned.
fn wheel(b: &mut Builder) {
    let hub = vec3(-3.641, 3.163, 96.487);
    heights::wheel(b, hub, X, 3.531, Flag::Flow, false);
    for s in [-1., 1.] {
        let p = hub + X * 1.339 * s;
        let foot = p.with_y(-1.927);
        girder(b, foot, p + Y * 0.54, 0.224, 0.246, Mat::Wood, WALNUT);
        for k in [-1., 1.] {
            girder(
                b,
                foot + Z * 2.861 * k,
                p - Y * 0.173,
                0.173,
                0.173,
                Mat::Trim,
                MINT,
            );
        }
        ring(b.buf(Mat::Gold, p), p + X * 0.341 * s, X, 0.524, 0.144, 20);
        tube(
            b,
            p - X * 0.253 * s,
            p + X * 0.474 * s,
            0.384,
            Mat::Trim,
            OXIDE,
        );
    }
    let mut axle = Buf::default();
    axle.tube(&[hub - X * 1.364, hub + X * 1.367], 0.158, 0.158, 12);
    cast(b, Mat::Gold, hub, &axle);
    for (i, (x, z, len)) in [
        (-4.413, 111.447, 2.235),
        (-4.539, 119.475, 2.47),
        (8.771, 135.72, 2.149),
    ]
    .into_iter()
    .enumerate()
    {
        let p = vec3(x, 0.859, z);
        solid(b, Mat::StoneDeep, p, vec3(0.281, 1.284, len), MINT);
        for s in [-1., 1.] {
            let top = p + Z * s * len + Y * 1.725;
            beam(b, top.with_y(-2.163), top, 0.221, WHITE);
            rod(b, Mat::Gold, top - Y * 0.34, top - Y * 0.141, 0.28, WHITE);
        }
        for j in 0..9 {
            let c = p + Z * ((j as f32 - 4.) * len * 0.214);
            let tone = if (i + j) % 3 == 0 { OXIDE } else { WHITE };
            rod(
                b,
                Mat::Wood,
                c - Y * 1.031,
                c + Y * (1.362 + 0.287 * hash(i as i32, j as i32, 80)),
                0.192,
                tone,
            );
        }
        for h in [0.241, 1.014] {
            rod(
                b,
                Mat::Trim,
                p + Y * h - Z * len,
                p + Y * h + Z * len,
                0.325,
                WHITE,
            );
        }
    }
}

pub(super) fn canal(b: &mut Builder) {
    shutter(b);
    canopy(b);
    crossing(b);
    wheel(b);
}
