//! D has two snow sluices. A counterweight drops the drawbridge across
//! the ravine. On the far side the second stone backs up to the wall,
//! so the narrow end can only be cleared by pulling it out.
//! The return is the straight descent under the line of the high cable.
use super::*;
use craftwork::{beam, circle, gold, icicle, lamp, lantern, rod, roof};
const BOTTOM: f32 = 24.058;
const TOP: f32 = 30.633;
const FIRST: Vec3 = vec3(83.364, BOTTOM, 54.624);
const PAN: Vec3 = vec3(83.364, BOTTOM, 62.174);
const HIGH: Vec3 = vec3(119.529, TOP, 70.64);
const SEAT: Vec3 = vec3(109.932, TOP, 70.64);
const TEETH: Vec3 = vec3(0.368, 0.537, 0.611);

fn truck(b: &mut Builder, start: Vec3, end: Vec3, key: Flag) {
    let half = super::super::temple::BLOCK_HALF;
    let home = start + Y * half.y;
    let col = b.hull(home - half, home + half, Surface::Stone);
    b.footprints.pop();
    b.level.blocks.push(BlockDef { home, half, col });
    b.level.plates.push(PlateDef {
        pos: end,
        half: 0.894,
    });
    b.level.block_pawls.push(key);
    b.level.block_zones.push(Aabb::new(start, end));
    let d = (end - start).normalize();
    let side = Y.cross(d);
    for k in [-1., 1.] {
        let step = side * k * 0.599;
        let v = step + Y * 0.065;
        gold(b, start + v - d * 0.652, end + v + d * 0.746, 0.056);
        for t in 0..10 {
            let p = start.lerp(end, t as f32 / 10.) + step;
            rod(
                b,
                p + Y * 0.064 - side * 0.12,
                p + Y * 0.064 + side * 0.12,
                0.077,
                Mat::Trim,
                TEETH,
            );
        }
        let c = end + side * k * 1.588;
        let p = c + Y * 5.23;
        beam(b, c - Y * 0.607, p + Y * 0.535, 0.193, RED);
        for h in [0.24, 1.123, 4.859, 5.511] {
            let q = c + Y * h;
            gold(b, q, q + Y * 0.142, 0.237);
        }
        let a = p - d * 0.25;
        circle(b.buf(Mat::Trim, a), a, side, 0.668, 0.155, 20);
        for i in 0..4 {
            let t = PI * i as f32 * 0.25;
            let spoke = (d * t.cos() + Y * t.sin()) * 0.611;
            gold(b, a - spoke, a + spoke, 0.086);
        }
        beam(b, c - d * 0.821 + Y * 0.182, a - d * 0.617, 0.074, CEDAR);
        rig::dot(
            b,
            p - Y * 0.92 - d * 0.232,
            if key == SnowShoe { 1 } else { 2 },
        );
    }
    let crown = end + Y * 5.17;
    beam(b, crown - side * 2.112, crown + side * 2.112, 0.218, TEAL);
    let mut m = Model::new();
    let g = buf(&mut m, Mat::Wood);
    g.tint = RED;
    g.bevel_box(Frame3::at(Vec3::ZERO), vec3(0.947, 0.116, 0.946), 0.057);
    let g = buf(&mut m, Mat::Gold);
    circle(g, Y * 0.124, Y, 0.686, 0.056, 18);
    heights::moving(
        b,
        m,
        // A heel crosses the upper pan before its stone. Keep it
        // within the player's 5 cm tolerance for a backwards step.
        end - Y * 0.079,
        vec3(0.937, 0.111, 0.938),
        Quat::IDENTITY,
        -Y * 0.115,
        key,
    );
    // A window opens over the seated stone, showing a bronze sun
    // through the crossbars. Its rope continues to the flue itself.
    let p = end + d * 1.563 + Y * 2.982;
    let face = Frame3::yaw(p, dir_yaw(d));
    let mut part = Model::new();
    let panel = buf(&mut part, Mat::Cloth);
    panel.tint = BLUE;
    panel.bevel_box(Frame3::at(Vec3::ZERO), vec3(1.091, 0.916, 0.123), 0.051);
    circle(buf(&mut part, Mat::Gold), -Z * 0.128, Z, 0.519, 0.064, 16);
    heights::moving(
        b,
        part,
        p + Y * 0.71,
        vec3(1.09, 0.91, 0.122),
        face.rot,
        Y * 2.18,
        key,
    );
    let drum = p + d * 0.32 + Y * 0.638;
    circle(b.buf(Mat::Gold, drum), drum, d, 0.633, 0.101, 21);
    b.buf(Mat::Ember, drum)
        .tube(&[drum, drum - d * 0.106], 0.541, 0.566, 16);
    for s in [-1., 1.] {
        let top = p + side * s * 1.189;
        beam(b, top - Y * 3.113, top + Y * 4.021, 0.098, TEAL);
        beam(b, top + Y * 2.623, crown + side * s * 1.556, 0.074, CEDAR);
    }
    beam(
        b,
        p + Y * 4.07 + side * 1.48,
        p + Y * 4.07 - side * 1.48,
        0.161,
        RED,
    );
}

fn bridge(b: &mut Builder) {
    let a = vec3(89.75, BOTTOM, 58.);
    let c = vec3(101.75, BOTTOM, 58.);
    pier(b, a, c, 5.476, Some(SnowShoe));
    for k in [-1., 1.] {
        let q = a - X * 0.69 + Z * 3.409 * k;
        let r = c + X * 0.68 + Z * 3.409 * k;
        for p in [q, r] {
            beam(b, p.with_y(-27.), p + Y * 7.571, 0.403, RED);
            beam(
                b,
                p - Y * 3.55,
                p - X * (p.x - 95.75) * 0.541 - Y * 13.842,
                0.366,
                CEDAR,
            );
            for h in [0.763, 5.113, 6.664] {
                let l = p + Y * h;
                gold(b, l, l + Y * 0.231, 0.483);
            }
            lantern(b, p + Y * 5.919 - Z * k * 0.69, 0.761, true);
        }
        let center = q.lerp(r, 0.5) + Y * 5.28;
        rod(b, q + Y * 6.613, center, 0.104, Mat::Wood, CEDAR);
        rod(b, r + Y * 6.613, center, 0.104, Mat::Wood, CEDAR);
        for j in 1..=7 {
            let t = j as f32 / 8.;
            let top = q.lerp(r, t) + Y * (5.28 + (t - 0.5).abs() * 2.666);
            let tip = top - Y * (0.814 + terrain::hash(83, j, 71));
            let g = b.buf(Mat::Cloth, tip);
            g.tint = [TEAL, RED, BLUE][j as usize % 3];
            g.tube(&[top, tip], 0.189, 0.043, 5);
            g.tint = Vec3::ONE;
            gold(b, tip, tip - Y * 0.183, 0.146);
        }
    }
}

fn gatehouse(b: &mut Builder) {
    // The sloping run lets a traveller descend without reversing the climb.
    let corner = vec3(112.249, BOTTOM, 55.975);
    slab(b, corner, 10.502, 9.562, 42.163, Mat::PavingDeep);
    slab(
        b,
        vec3(112.25, TOP, 71.837),
        10.491,
        6.308,
        49.38,
        Mat::Stone,
    );
    let face = vec3(105.743, (TOP + BOTTOM) * 0.5, 65.427);
    rescue::ladder(b, face.with_y(TOP), -Z, TOP - BOTTOM);
    for k in [-1., 1.] {
        let q = face + X * k * 2.027;
        beam(b, q - Y * 3.731, q + Y * 4.681, 0.218, RED);
        let p = q + Y * 4.711;
        lantern(b, p, 0.736, true);
        icicle(b, q - Z * 0.264 + Y * 1.896, 1.412, 0.179);
    }
    stair(
        b,
        vec3(114.269, BOTTOM, 50.64),
        vec3(114.269, TOP, 65.53),
        4.22,
        Mat::Wood,
    );
    // A wing of the old winter store, built around the haulage gallery.
    let gable = vec3(121.529, TOP, 70.714);
    b.solid(
        Mat::StoneDeep,
        gable - vec3(1.087, 9.417, 7.155),
        gable + vec3(1.114, 10.989, 7.228),
    );
    // The pulley is built right into the blind end of the store.
    // Only one working side of the high carriage is exposed.
    let gear = vec3(120.281, TOP + 4.681, HIGH.z);
    for (r, h) in [(2.318, 0.098), (1.973, 0.073), (0.661, 0.109)] {
        circle(b.buf(Mat::Gold, gear), gear, X, r, h, 32);
    }
    for j in 0..12 {
        let a = TAU * j as f32 / 12.;
        let d = Z * a.cos() + Y * a.sin();
        rod(b, gear + d * 0.627, gear + d * 1.914, 0.146, Mat::Wood, RED);
        gold(b, gear + d * 1.957, gear + d * 2.157, 0.141);
    }
    b.buf(Mat::Ember, gear)
        .tube(&[gear - X * 0.091, gear + X * 0.322], 0.484, 0.538, 18);
    lamp(b, gear - X * 1.803, vec3(2.32, 1.473, 0.658), 6.91);
    for k in [-1., 1.] {
        let head = gear + Z * k * 3.663;
        beam(b, head.with_y(TOP - 1.017), head + Y * 6.184, 0.277, RED);
        for t in [0.96, 2.347, 6.611] {
            let at = head.with_y(TOP + t);
            gold(b, at, at + Y * 0.269, 0.304);
        }
        let eye = head + Y * 1.37 - X * 0.614;
        beam(b, head + Y * 2.19, eye + Y * 1.284, 0.125, CEDAR);
        lantern(b, eye, 0.97, true);
    }
    let rear = vec3(111.44, TOP, 77.571);
    b.solid(
        Mat::Plaster,
        rear - vec3(10.376, 0.19, 0.41),
        rear + vec3(10.828, 10.51, 0.506),
    );
    let cap = vec3(111.567, 40.422, 70.894);
    roof(b, cap, 12.257, 9.015, 3.711, BLUE);
    for x in [102.21, 111.139, 120.037] {
        let base = vec3(x, TOP, 65.989);
        let head = base.with_y(cap.y);
        beam(b, base.with_y(-19.), head + Y * 0.261, 0.341, RED);
        beam(b, head - Y * 2.319, head + Z * 4.221, 0.277, CEDAR);
        beam(b, head - Z * 3.727, head + Z * 10.773, 0.369, TEAL);
        let p = head - Z * 2.259 - Y * 1.29;
        lantern(b, p, 0.962, true);
        for k in [-1., 1.] {
            let a = head + Z * 0.728 + X * k * 1.16;
            icicle(b, a - Z * 4.292, 1.491 + 0.39 * k, 0.21);
        }
    }
    for i in 0..4 {
        let p = rear.with_x(104.76 + i as f32 * 4.263) - Z * 0.572 + Y * 4.374;
        circle(b.buf(Mat::Trim, p), p, Z, 1.924, 0.147, 29);
        circle(b.buf(Mat::Gold, p), p, Z, 1.646, 0.058, 29);
        for j in -3..=3 {
            let a = j as f32 * 0.417;
            let d = Y * (1.742f32.powi(2) - a * a).sqrt();
            let q = p - Z * 0.073 + X * a;
            rod(b, q - d, q + d, 0.066, Mat::Wood, CEDAR);
        }
        lantern(b, p - Z * 0.518, 0.764, i % 2 == 0);
    }
    let shoulder = vec3(128.469, BOTTOM - 1.349, 54.771);
    mountain::spur(b, shoulder, 8.16, 3114);
    for i in 0..3 {
        let q = vec3(127.982, BOTTOM, 49.58 + i as f32 * 5.079);
        mountain::pine(b, q, 9.42 + terrain::hash(42, 1, i) * 4., 946 + i);
    }
    let beamtop = SEAT + Y * 6.21;
    let hook = PAN + Y * 6.611;
    let flue = D + X * 9.41 + Y * 5.837;
    for (a, c) in [(beamtop, hook), (hook, flue)] {
        rod(b, a, c, 0.118, Mat::Wood, CEDAR);
        let d = (c - a).normalize();
        for t in [0.25, 0.5, 0.75] {
            let p = a.lerp(c, t);
            gold(b, p, p + d * 0.374, 0.173);
        }
    }
    lamp(
        b,
        vec3(112.19, 35.077, 72.886),
        vec3(2.577, 1.962, 1.23),
        9.181,
    );
}

pub(super) fn build(b: &mut Builder) {
    // The original two states of the chimney still load fully solved.
    // Each new latch also survives a fall before the second is reached.
    b.level.rules.plates = Some((Vent, Some(Vent)));
    b.level
        .rules
        .joins
        .extend([(vec![Vent], SnowShoe), (vec![Vent], SnowCable)]);
    slab(
        b,
        vec3(82.786, BOTTOM, 57.993),
        6.968,
        10.718,
        41.773,
        Mat::Stone,
    );
    truck(b, FIRST, PAN, SnowShoe);
    truck(b, HIGH, SEAT, SnowCable);
    gatehouse(b);
    bridge(b);
    let root = vec3(83.19, 21.13, 41.77);
    mountain::spur(b, root, 10.89, 1703);
    for k in [-1., 1.] {
        let foot = vec3(84.19 + 3.85 * k, 22.517, 41.883);
        mountain::pine(b, foot, 7.612 + 2.19 * k, 91 + k as i32);
    }
    b.inscription(vec3(68.191, 24., 52.681), -X, "reading.pass_twin");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{World, level, physics::Physics};

    #[test]
    fn either_carriage_latches_on_its_own_rail_and_the_legacy_chimney_stays_open() {
        let mut ph = Physics::new();
        let mut world = World::from_level(level::build(Chapter::Pass), &mut ph);
        let drive = |world: &mut World, ph: &mut Physics, p: Vec3| {
            for _ in 0..38 {
                world.update(1. / 60., ph, p, 0, &mut vec![]);
            }
        };
        world.restore_deeds(7, &[Cloth], &mut ph);
        drive(&mut world, &mut ph, PAN);
        assert!(!world.achieved(SnowShoe));
        assert_eq!(world.slide_block(0, X * 0.29, &mut ph), Vec3::ZERO);
        world.slide_block(0, PAN - FIRST, &mut ph);
        drive(&mut world, &mut ph, SEAT);
        assert!(world.achieved(SnowShoe));
        assert!(!world.achieved(SnowCable) && !world.achieved(Vent));
        world.restore_deeds(7, &world.deeds(), &mut ph);
        assert_eq!(world.slide_block(0, -Z * 0.29, &mut ph), Vec3::ZERO);
        assert_eq!(world.slide_block(1, Z * 0.29, &mut ph), Vec3::ZERO);
        world.slide_block(1, SEAT - HIGH, &mut ph);
        drive(&mut world, &mut ph, D);
        assert!(world.achieved(SnowCable) && world.achieved(Vent));
        for facts in [world.deeds(), vec![Cloth, Vent]] {
            world.restore_deeds(7, &facts, &mut ph);
            drive(&mut world, &mut ph, D);
            for (i, p) in [PAN, SEAT].into_iter().enumerate() {
                let stone = world.blocks[i];
                assert!((stone.pos - Y * stone.half.y).distance(p) < 0.002);
                assert!(world.block_latched(stone.id));
            }
            assert!(world.achieved(SnowShoe) && world.achieved(SnowCable) && world.achieved(Vent));
            assert!(!world.achieved(Thaw));
        }
    }
}
