//! The river shrine remembers the weight of a stone and a traveller.
//! The tall plumb bobs close the two notches of the sun disc separately.
//! Only when they meet does the catch lock the traveller's plate down.
use super::*;
use crate::world::Block;
use carving::*;
const HEAVY: Vec3 = vec3(123.786, 6., 49.678);
const HEEL: Vec3 = vec3(119.316, 6., 45.79);
const KNEE: Vec3 = vec3(123.786, 6., 45.79);
const LIGHT: Vec3 = vec3(128., 6., 51.);

/// Registration order is also the renderer and player controller block id.
pub(crate) fn block_dock(id: usize) -> Option<(Flag, Vec3)> {
    match id {
        0 => Some((DartOne, vec3(-2.5, 3., scales::slit(id)))),
        1 => Some((DartTwo, vec3(-2.5, 3., scales::slit(id)))),
        2 => Some((FloodWon, HEAVY)),
        _ => None,
    }
}
pub(super) fn loads(
    p: Vec3,
    blocks: &[Block],
    flags: &mut BTreeSet<Flag>,
    events: &mut Vec<Event>,
) -> [bool; 2] {
    if flags.contains(&FloodWon) {
        return [true; 2];
    }
    let stone = blocks
        .get(2)
        .is_some_and(|b| (b.pos - Y * b.half.y).distance(HEAVY) < 0.224);
    let foot = (p - LIGHT).abs().cmple(vec3(1.32, 0.29, 1.3)).all();
    if stone && foot && flags.contains(&BasinWon) {
        flags.insert(FloodWon);
        events.push(Event::Sfx(Sfx::Bell, LIGHT));
        events.push(Event::Burst(Burst::Dust, HEAVY, Y));
    }
    [stone, foot]
}
fn plummet(b: &mut Builder, i: usize) {
    let k = 2. * i as f32 - 1.;
    let x = 128. + 3.937 * k;
    let at = vec3(x, 8.61, 55.482);
    let upper = at.with_y(15.43);
    let lower = at.with_y(6.11);
    let slot = vec3(0.768, 4.557, 0.239);
    let back = vec3(x, 10.536, 56.183);
    b.solid(Mat::StoneDeep, back - slot, back + slot);
    for s in [-1., 1.] {
        let edge = X * s * 0.679;
        rod(b, upper + edge, lower + edge, 0.091, BRASS);
        stud(b, at.with_y(11.831) + edge, -Z, 0.164);
    }
    // A bronze cage leaves the stroke of the bob visible from the
    // plates. Its front bars also guard the ledge above the foot.
    let recess = at.with_y(11.726);
    b.hull_at(
        Frame3::at(recess),
        vec3(0.816, 3.806, 0.743),
        Surface::Stone,
    );
    for x in [-0.778, -0.316, 0.316, 0.778] {
        let bar = recess + X * x - Z * 0.737;
        rod(b, bar.with_y(7.934), bar.with_y(15.521), 0.054, BRASS);
        if x.abs() > 0.7 {
            for z in [-0.185, 0.354] {
                let p = bar.with_z(recess.z + z);
                rod(b, p.with_y(7.937), p.with_y(15.494), 0.072, BRASS);
            }
        }
    }
    tint(b, recess.with_y(15.467), vec3(0.886, 0.162, 0.829), LAPIS);
    // The guides and weights sit behind a low, broad stone foot.
    let base = lower + Y * 0.39;
    b.solid(
        Mat::StoneDeep,
        base - vec3(0.79, 0.64, 0.748),
        base + vec3(0.79, 1.527, 0.73),
    );
    rod(b, upper, at, 0.066, BRASS);
    let mut m = Model::new();
    let g = buf(&mut m, Mat::Cloth);
    g.tint = if i == 0 { LAPIS } else { CLAY };
    g.lathe(
        Frame3::at(Vec3::ZERO),
        &[
            (0., -0.98),
            (0.521, -0.311),
            (0.537, 0.44),
            (0.33, 0.71),
            (0.178, 0.95),
            (0., 0.96),
        ],
        13,
        true,
    );
    buf(&mut m, Mat::Gold).lathe(
        Frame3::at(Vec3::ZERO),
        &[(0.557, -0.121), (0.569, 0.164), (0.313, 0.184)],
        13,
        true,
    );
    figure(b, m, at, Motion::Plummet(i));
    // The bronze track returns to the matching pan. A foot imprint and
    // the scored square distinguish them when colour is hard to see.
    let pan = if i == 0 { HEAVY } else { LIGHT };
    let hinge = pan.with_x(x);
    let y = Y * 0.042;
    rod(b, pan + y, hinge + y, 0.036, BRASS);
    rod(b, hinge + y, lower.with_y(pan.y) + y, 0.036, BRASS);
}
pub(super) fn build(b: &mut Builder) {
    let home = HEEL + Y * BLOCK_HALF.y;
    let col = b.hull(home - BLOCK_HALF, home + BLOCK_HALF, Surface::Stone);
    b.footprints.pop();
    b.level.blocks.push(BlockDef {
        home,
        half: BLOCK_HALF,
        col,
    });
    for (a, c, n) in [(HEEL, KNEE, Z), (KNEE, HEAVY, X)] {
        b.level.block_zones.push(Aabb::new(a, c));
        for sign in [-1., 1.] {
            let end = n * 0.612 * sign + Y * 0.03;
            rod(b, a + end, c + end, 0.057, BRASS);
        }
    }
    ring(b, KNEE + Y * 0.035, Y, 0.886, 0.078, Mat::Gold);
    tint(b, HEAVY + Y * 0.021, vec3(0.91, 0.017, 0.91), LAPIS);
    slab(
        b,
        LIGHT + Y * 0.085,
        vec3(1.281, 0.098, 1.283),
        -Y * 0.242,
        FloodWon,
    );
    for s in [-1., 1.] {
        let p = LIGHT + X * 1.587 * s + Y * 0.069;
        rod(b, p - Z * 1.27, p + Z * 1.27, 0.077, CLAY);
        let q = p + X * 0.242 * s;
        rod(b, q - Z * 0.326, q + Z * 0.167, 0.122, BRASS);
        for i in -1..=1 {
            stud(b, q + Z * 0.421 + X * i as f32 * 0.134, Y, 0.067)
        }
    }
    for i in 0..2 {
        plummet(b, i)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{level, physics::Physics};

    fn stand(w: &mut World, ph: &mut Physics, p: Vec3) {
        for _ in 0..60 {
            w.update(1. / 60., ph, p, 0, &mut vec![]);
        }
    }

    fn check_bobs(w: &World, expected: [bool; 2]) {
        let mut found = [0; 2];
        for item in &w.level.figures {
            if let Motion::Plummet(i) = item.motion {
                let (at, _) = item.pose(&w.state.scales, &w.state.flags, 0.).unwrap();
                let dy = if expected[i] { 3.22 } else { 0. };
                assert!(
                    (at - item.origin - Y * dy).length() < 0.002,
                    "arm {i}: {at:?}"
                );
                found[i] += 1;
            }
        }
        assert_eq!(found, [1, 1]);
    }

    #[test]
    fn the_river_scale_needs_both_loads_and_remembers_the_other_docks() {
        let mut ph = Physics::new();
        let mut w = World::from_level(level::build(Chapter::Necropolis), &mut ph);
        let facts = [DartOne, DartTwo, Drain, BasinWon];
        w.restore_deeds(6, &facts, &mut ph);
        assert_eq!(w.blocks.len(), 3);
        let block = |p| p + Y * BLOCK_HALF.y;
        assert_eq!(w.blocks[2].pos, block(HEEL));
        stand(&mut w, &mut ph, LIGHT);
        assert!(!w.achieved(FloodWon));
        check_bobs(&w, [false, true]);
        // Reach the corner, reverse each leg, then park against the stop.
        assert_eq!(w.slide_block(2, Z * 0.32, &mut ph), Vec3::ZERO);
        for p in [KNEE, HEEL, KNEE, HEAVY, KNEE, HEAVY] {
            let delta = block(p) - w.blocks[2].pos;
            w.slide_block(2, delta, &mut ph);
            assert!(w.blocks[2].pos.distance(block(p)) < 0.001);
        }
        stand(&mut w, &mut ph, KNEE);
        assert!(!w.achieved(FloodWon));
        check_bobs(&w, [true, false]);
        // An unlatched load resets at the dry landing. The earlier
        // dart traps must remain plugged regardless of the third stone.
        w.restore_deeds(6, &w.deeds(), &mut ph);
        assert_eq!(w.blocks[2].pos, block(HEEL));
        check_bobs(&w, [false, false]);
        w.slide_block(2, KNEE - HEEL, &mut ph);
        w.slide_block(2, HEAVY - KNEE, &mut ph);
        stand(&mut w, &mut ph, LIGHT);
        assert!(w.achieved(FloodWon));
        stand(&mut w, &mut ph, KNEE);
        check_bobs(&w, [true, true]);
        w.restore_deeds(6, &w.deeds(), &mut ph);
        check_bobs(&w, [true, true]);
        for i in 0..3 {
            let (flag, p) = block_dock(i).unwrap();
            assert!(w.achieved(flag));
            assert!(w.blocks[i].pos.distance(block(p)) < 0.001);
            assert_eq!(w.slide_block(i as u32, -Z * 0.4, &mut ph), Vec3::ZERO);
        }
    }
}
