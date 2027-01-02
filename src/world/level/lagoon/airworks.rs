//! The three reliefs in the bell are gauges. Their valves are in the
//! rooms they serve. Divert the market's air to lift the maintenance
//! bridge, or leave it alone and make the crossing on foot.
use super::*;
use stone::*;
const LOFT: f32 = 14.731;
const BED: f32 = 8.037;
const POST: f32 = -29.453;
const TEAL: Vec3 = vec3(0.046, 0.289, 0.303);
const ROSE: Vec3 = vec3(0.721, 0.248, 0.157);
const RIM: f32 = 111.842;
const OTHER: f32 = 115.258;
const XW: f32 = -15.621;
pub(super) const SALT: diving::Reach = diving::Reach {
    bank: vec3(XW, 8., 133.4),
    d: Vec3::NEG_Z,
    len: 28.8,
    w: 7.64,
    bed: 0.347,
};

pub(super) fn control(i: usize) -> (Vec3, Vec3) {
    match i {
        0 => (vec3(POST, LOFT, 100.83), -Z),
        1 => (tide::here(F, 1, 3), Z),
        _ => (vec3(-13.497, BED, 98.37), -Z),
    }
}

// Follow the pressure from the float to a copper riser. The union
// bands and direction of the bends can be read from both floors.
fn line(b: &mut Builder, path: &[Vec3], enamel: Vec3) {
    let mut duct = Buf {
        tint: COPPER,
        ..Default::default()
    };
    duct.tube(path, 0.199, 0.199, 14);
    b.mesh_hull(&duct, Surface::Stone);
    b.buf(Mat::Trim, path[0]).append(&duct, Mat4::IDENTITY);
    for pair in path.windows(2) {
        let (p, q) = (pair[0], pair[1]);
        let d = (q - p).normalize();
        let n = (p.distance(q) / 4.4).ceil() as usize;
        for j in 0..n {
            let a = p.lerp(q, (j as f32 + 0.5) / n as f32);
            rod(b, Mat::Marble, a - d * 0.116, a + d * 0.116, 0.244, enamel);
            for sign in [-1., 1.] {
                ring(
                    b.buf(Mat::Gold, a),
                    a + d * sign * 0.134,
                    d,
                    0.218,
                    0.049,
                    12,
                );
            }
        }
    }
}

fn bridge(b: &mut Builder) {
    let a = vec3(POST, LOFT, OTHER);
    let z = (RIM + OTHER) * 0.5;
    let h = (OTHER - RIM) * 0.5;
    let mut m = Model::new();
    // The scuffed boards have open seams. A single timber sole rides
    // under all eight, including the narrow strip outside the brass rails.
    let sole = buf(&mut m, Mat::Wood);
    sole.tint = vec3(0.283, 0.147, 0.081);
    sole.bevel_box(Frame3::at(-Y * 0.168), vec3(1.929, 0.067, h - 0.019), 0.013);
    for j in 0..8 {
        let t = (j as f32 - 3.5) * h * 0.25;
        let g = buf(&mut m, Mat::Wood);
        g.tint = if j == 0 || j == 7 { ROSE } else { TEAL };
        g.bevel_box(Frame3::at(Z * t), vec3(1.957, 0.176, h * 0.123), 0.033);
    }
    for k in [-1., 1.] {
        let foot = X * k * 1.756;
        buf(&mut m, Mat::Gold).bevel_box(Frame3::at(foot - Y * 0.151), vec3(0.073, 0.109, h), 0.03);
        for q in [RIM - 0.467, OTHER + 0.462] {
            let c = vec3(POST + k * 2.139, LOFT, q);
            beam(b, c.with_y(-10.54), c + Y * 5.781, 0.195, WHITE);
            for y in [0.113, 0.76, 4.77] {
                rod(b, Mat::Gold, c + Y * y, c + Y * (y + 0.198), 0.247, WHITE);
            }
            let p = c + Y * 4.353 + X * k * 0.261;
            ring(b.buf(Mat::Trim, p), p, X, 0.75, 0.089, 20);
            for i in 0..4 {
                let t = PI * i as f32 * 0.25;
                let v = (Z * t.cos() + Y * t.sin()) * 0.747;
                rod(b, Mat::Gold, p - v, p + v, 0.058, WHITE);
            }
            buoy(b, c + Y * 6.02, true);
        }
    }
    // Submerged carriage remains a catch deck. Its ladder only reaches
    // the plaza side, so the drawbridge still earns the easy crossing.
    let down = vec3(POST, LOFT - 4.441, z);
    heights::moving(
        b,
        m,
        down - Y * 0.178,
        vec3(1.908, 0.178, h - 0.011),
        Quat::IDENTITY,
        Y * 4.441,
        MarketClosed,
    );
    street::ladder(b, vec3(POST, LOFT, OTHER - 0.066), -Z, 4.433, 1.391);
    b.leg(Move::Jump, a + Z * 0.079, a.with_z(RIM - 0.083));
}

fn gallery(b: &mut Builder) {
    // Two routes round the same tiled cistern, read from its exposed
    // section at the mouth. The high road is reversible after a miss.
    let lip = vec3(POST, LOFT, 122.073);
    slab(
        b,
        vec3(-29.413, LOFT, 118.704),
        2.793,
        3.457,
        25.367,
        Mat::Marble,
    );
    street::ladder(b, lip + Z * 0.188, Z, LOFT - 8., 1.29);
    slab(
        b,
        vec3(-27.827, LOFT, 103.026),
        5.041,
        8.818,
        23.09,
        Mat::PavingDeep,
    );
    let shore = vec3(-22.684, LOFT, 100.663);
    street::ladder(b, shore, X, LOFT - BED, 1.347);
    slab(
        b,
        vec3(-15.713, BED, 99.064),
        7.149,
        5.642,
        16.811,
        Mat::Paving,
    );
    let back = vec3(-20.673, BED, 94.196);
    solid(
        b,
        Mat::StoneDeep,
        back + Y * 4.33,
        vec3(11.873, 4.64, 0.896),
        TEAL,
    );
    let top = vec3(-20.622, 24.547, 99.877);
    skyline::roof(b, top, Z, 7.452, 13.729, 4.663, ROSE, true);
    // The arch in the rear wall is a cutaway of the actual flooded
    // throat. Repeat its three studs on the dry valve and the gauge.
    let wall = vec3(-13.497, BED + 2.764, 95.143);
    // The heavy relief projects past the base course. Match the
    // surface Kaia leans against, including the open centre.
    let mut rim = Buf::default();
    ring(&mut rim, wall, Z, 2.316, 0.248, 24);
    b.mesh_hull(&rim, Surface::Stone);
    b.buf(Mat::Marble, wall).append(&rim, Mat4::IDENTITY);
    for i in -5..=5 {
        let t = PI * i as f32 / 10.;
        let d = X * t.sin() + Y * t.cos();
        let q = wall + d * 2.76;
        rod(b, Mat::Gold, q, q + d * 0.511, 0.116, WHITE);
    }
    let mask = market::fish(1.386, SEA, true);
    let fish = wall + Z * 0.394;
    market::motif(b, &mask, fish, 0., true);
    let mut relief = Buf::default();
    let place = Mat4::from_rotation_translation(Quat::from_rotation_y(PI), fish);
    for (_, part) in &mask {
        relief.append(part, place);
    }
    b.mesh_hull(&relief, Surface::Stone);
    for x in [-32.323, -23.673, -9.271] {
        let p = vec3(x, if x < -22. { LOFT } else { BED }, 95.325);
        for q in [p, p.with_z(104.103)] {
            beam(b, q - Y * 1.046, q.with_y(top.y + 0.159), 0.377, WHITE);
            let head = q.with_y(top.y);
            let cap = head - Y * 2.652;
            let d = if x < -30. { X } else { -X };
            beam(b, cap, head + d * 2.724, 0.249, TEAL);
            for v in [q + Y * 0.76, cap, head - Y * 0.638] {
                rod(b, Mat::Gold, v, v + Y * 0.309, 0.453, WHITE);
            }
            if q.z > 100. {
                let l = head + d * 1.814 - Y * 2.343;
                chain(b, head + d * 1.814, l);
                buoy(b, l - Y * 0.451, true);
            }
        }
    }
    for i in -2..=2 {
        let q = vec3(POST + 1.27 * i as f32, 18.496, 94.948);
        let n = if i == 0 { 0.977 } else { 1. };
        solid(
            b,
            Mat::Marble,
            q,
            vec3(0.513, 3.323 * n, 0.219),
            if i % 2 == 0 { BLUE } else { TEAL },
        );
        ring(b.buf(Mat::Gold, q), q + Z * 0.251, Z, 0.332, 0.06, 12);
    }
    let center = vec3(POST, LOFT + 4.829, 96.313);
    let wheel = center + Y * 0.175;
    ring(b.buf(Mat::Trim, wheel), wheel, Z, 2.689, 0.238, 32);
    ring(b.buf(Mat::Gold, wheel), wheel, Z, 2.142, 0.108, 32);
    for i in 0..12 {
        let d = vec3((i as f32 * PI / 6.).cos(), (i as f32 * PI / 6.).sin(), 0.);
        rod(
            b,
            Mat::Gold,
            wheel + d * 0.349,
            wheel + d * 2.169,
            0.132,
            WHITE,
        );
    }
    ball(b.buf(Mat::Ember, wheel), wheel, 0.52);
    lamp(b, wheel + Z * 1.537, vec3(2.747, 1.397, 0.549), 7.73);
    lamp(b, wall + Z * 2.17, vec3(0.473, 1.829, 2.96), 6.38);
    let ledge = vec3(-24.19, LOFT, 99.783);
    b.leg(Move::Walk, ledge - Z * 2., ledge + Z * 1.71);
    bridge(b);
}

fn pressure(b: &mut Builder) {
    let (head, _) = control(0);
    let (arch, _) = control(2);
    let top = head - Z * 1.27 + Y * 1.423;
    let foot = arch - Z * 1.281 + Y * 1.53;
    let float = |i| glass::vent(i) + Z * 0.393 + Y * 3.74;
    let p = top.with_y(21.354);
    let q = vec3(-34.519, p.y, p.z);
    let r = q.with_z(130.316);
    let t = r.with_y(13.546);
    let h = vec3(float(0).x, t.y, t.z);
    line(b, &[top, p, q, r, t, h, float(0)], BLUE);
    // A second feed crosses the drowned lintel. Two curved couplings
    // are open to the air under the shell, visible from the ramp.
    let a = foot.with_y(16.457);
    let c = vec3(-20.797, a.y, a.z);
    let d = c.with_z(145.727);
    line(
        b,
        &[foot, a, c, d, vec3(float(2).x, d.y, d.z), float(2)],
        SEA,
    );
    let pin = vec3(POST, LOFT + 4.391, (RIM + OTHER) * 0.5);
    let j = pin - X * 2.495;
    line(
        b,
        &[
            float(1),
            float(1).with_y(17.695),
            vec3(j.x, 17.695, float(1).z),
            j.with_y(17.695),
            j,
            pin + X * 2.535,
        ],
        ROSE,
    );
    for k in [-1., 1.] {
        let u = pin + X * k * 2.401;
        ring(b.buf(Mat::Gold, u), u, X, 0.436, 0.086, 16);
        rod(b, Mat::Gold, u - Z * 1.547, u + Z * 1.547, 0.118, WHITE);
    }
    for i in 0..3 {
        let q = glass::vent(i) - Z * 0.641 + Y * 1.347;
        for j in 0..=i {
            let n = q + X * (j as f32 - i as f32 * 0.5) * 0.26;
            ball(b.buf(Mat::Ember, n), n, 0.087);
        }
    }
}

pub(super) fn quay(b: &mut Builder) {
    // This landing replaces the middle of the enclosed causeway at F.
    // Leave both edges open so the player can see the flooded levels.
    let p = vec3(XW, 8.006, 137.294);
    slab(b, p, 10.652, 3.999, 22.274, Mat::Stone);
    for x in [p.x - 8.421, p.x + 8.421] {
        let a = vec3(x, 8., 140.441);
        beam(b, a - Y * 0.74, a + Y * 6.12, 0.229, WHITE);
        for h in [0.86, 4.891, 5.788] {
            let q = a + Y * h;
            rod(b, Mat::Gold, q, q + Y * 0.241, 0.354, WHITE);
        }
        buoy(b, a + Y * 6.501, true);
    }
    let mast = p + Z * 3.122 + Y * 5.843;
    rope(b, mast - X * 8.421, mast + X * 8.421, 1.34, 0.073);
    // A diver can identify the same three lights on the submerged arch.
    for j in 0..3 {
        let at = vec3(XW + (j as f32 - 1.) * 1.11, 7.018, 121.221);
        ring(b.buf(Mat::Trim, at), at, Z, 0.36, 0.092, 18);
        ball(b.buf(Mat::Glow, at), at, 0.211);
    }
    b.inscription(vec3(XW, 8., 139.671), -Z, "reading.sea_glass");
    b.level
        .shafts
        .push((vec3(-13.121, 20., 115.), vec3(-16.782, 1.7, 111.82), 2.859));
    b.leg(Move::Walk, p + X * 5., p - X * 5.);
}

pub(super) fn build(b: &mut Builder) {
    gallery(b);
    pressure(b);
}
