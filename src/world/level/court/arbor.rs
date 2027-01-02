//! The high walks. Kaia can reach the seed store before clearing
//! the hall. The watch guards the seed, not the climb.
use super::super::craft::{fixtures::*, slab};
use super::*;

const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const LOW: f32 = 4.84;
const LOFT: f32 = 7.29;
pub(super) const SEAT: f32 = LOFT + 0.45;
const BEAM: Vec3 = vec3(0.52, 0.297, 0.121);
const OXIDE: Vec3 = vec3(0.195, 0.516, 0.488);
const COPPER: Vec3 = vec3(0.929, 0.56, 0.212);
const LINE: f32 = 55.54;
const EAST: f32 = 8.478;
const TABLE: f32 = 4.713;
const WEIGHT: f32 = 2.379;

// From the new galleries a follow camera can reach the coffered
// ceiling. Give the vault and its ribs the same profile as the stone.
pub(super) fn vault(b: &mut Builder, lo: Vec3, hi: Vec3) {
    ceiling(b, lo, hi);
    b.hull(lo, hi, Surface::Stone);
    let mut z = lo.z + 1.5;
    while z < hi.z {
        b.hull(
            vec3(lo.x, lo.y - 0.631, z - 0.35),
            vec3(hi.x, lo.y + 0.1, z + 0.35),
            Surface::Stone,
        );
        z += 6.;
    }
}

// Cuttings trail below the carrying rails. Keep the swing line,
// the tops of the baskets and the sentries' sight lines clear.
fn runners(b: &mut Builder, at: Vec3, across: Vec3, number: i32) {
    let hash = |i: i32| terrain::hash(number, 27, i);
    let width = 0.11 + hash(1) * 0.129;
    let len = 1.02 + 0.985 * hash(2);
    let bend = |t: f32| {
        at - Y * len * t + X * width * (t * 5.78).sin() + Z * (0.145 * t + 0.053 * (t * 9.).sin())
    };
    let pts: Vec<_> = (0..=10).map(|i| bend(i as f32 * 0.1)).collect();
    let g = b.buf(Mat::Wood, at);
    g.tint = vec3(0.246, 0.395, 0.171);
    g.tube(&pts, 0.044, 0.015, 6);
    g.tint = Vec3::ONE;
    for i in 0..8 {
        let t = 0.082 + i as f32 * 0.126;
        let base = bend(t);
        let phase = if i % 2 == 0 { 1. } else { -1. };
        let spread = across * phase - Y.cross(across) * 0.467;
        let v = Y.cross(spread).normalize();
        let l = 0.428 + 0.349 * hash(i + 8) - t * 0.234;
        let g = b.buf(Mat::Leaf, base);
        g.tint = vec3(0.274, 0.649, 0.325).lerp(vec3(0.426, 0.831, 0.527), hash(i + 31));
        g.surface(4, 6, |u, s| {
            let cross = 2. * u - 1.;
            let arch = (PI * s).sin();
            base + l
                * (spread * s
                    + v * cross * 0.315 * arch
                    + Y * (arch * (0.273 - 0.084 * cross.abs()) - s * s * 0.38))
        });
        g.tint = Vec3::ONE;
    }
    if number % 2 == 0 {
        let tip = bend(1.);
        let g = b.buf(Mat::Tiles, tip);
        g.tint = vec3(0.978, 0.422, 0.176);
        g.lathe(
            Frame3::at(tip),
            &[(0., -0.361), (0.12, -0.197), (0.09, -0.064), (0., 0.032)],
            9,
            false,
        );
        g.tint = Vec3::ONE;
        ring(b.buf(Mat::Gold, tip), tip - Y * 0.101, Y, 0.105, 0.018, 10);
    }
}

fn cradle(b: &mut Builder, x0: f32, x1: f32, z0: f32, z1: f32, y: f32) {
    let p = vec3((x0 + x1) * 0.5, y, (z0 + z1) * 0.5);
    let w = (x1 - x0) * 0.5;
    let d = (z1 - z0) * 0.5;
    slab(b, p, w, d, 0.456, Mat::Wood);
    for k in [-1., 1.] {
        let at = p + X * k * (w - 0.333) - Y * 0.513;
        girder(
            b,
            at - Z * (d - 0.163),
            at + Z * (d - 0.163),
            0.187,
            0.162,
            Mat::Wood,
            BEAM,
        );
        let number = (x0 * 13. + z0 * 17. + k * 5.).round() as i32;
        runners(b, at - Z * (d * 0.315) - Y * 0.102, Z, number);
        runners(b, at + Z * (d * 0.499) - Y * 0.116, X, number + 1);
        for j in [-1., 1.] {
            let edge = at + Z * j * (d - 0.341);
            let cap = edge.with_y(13.743);
            tube(b, edge - Y * 0.171, cap, 0.093, Mat::Wood, BEAM);
            rod(
                b,
                Mat::Gold,
                edge + Y * 0.538,
                edge + Y * 0.823,
                0.133,
                COPPER,
            );
            ring(
                b.buf(Mat::Trim, edge),
                edge - Y * 0.116,
                Z,
                0.257,
                0.057,
                12,
            );
            painted(b, Mat::Stone, cap, vec3(0.423, 0.301, 0.419), OXIDE, 0.059);
        }
    }
}

pub(super) fn build(b: &mut Builder) {
    // The cradle faces the old wall. Follow the roots back towards
    // the courtyard before crossing above the archers.
    let west = -6.364;
    landing(b, vec3(-10.683, -0.216, 67.194), vec3(west, LOW, 71.655));
    b.vines(
        vec3(west, LOW * 0.5, 69.31),
        X,
        1.602,
        LOW * 0.5 - 0.044,
        true,
    );
    b.ledge(vec3(west, LOW, 67.521), vec3(west, LOW, 71.156), X, true);
    b.gold_band(
        vec3(west, LOW - 0.43, 67.401),
        vec3(west, LOW - 0.43, 71.244),
        X,
        0.216,
    );
    cradle(b, -10.824, -6.132, 59.691, 64.325, LOW);
    cradle(b, -10.461, -5.45, 53.441, 56.736, LOW);
    let hook = vec3(0., LOW + 7.7, LINE);
    b.grapple_facing(hook, 5.5, hook.with_y(14.12), X);
    for i in [-1., 1.] {
        let a = hook + Z * i * 1.33 + Y * 0.67;
        girder(
            b,
            a - X * 5.763,
            a + X * 5.763,
            0.217,
            0.31,
            Mat::Wood,
            BEAM,
        );
        rod(b, Mat::Gold, a, hook, 0.117, COPPER);
    }
    lamp(b, hook - Y * 0.453, AETHER * 1.619, 6.24);
    cradle(b, 5.45, 10.672, 53.032, 57.734, LOW);
    let lip = vec3(7.911, LOFT, LINE);
    landing(
        b,
        vec3(lip.x, LOW - 0.041, 53.282),
        vec3(11.092, LOFT, 60.965),
    );
    b.ledge(lip - Z * 1.731, lip + Z * 1.763, -X, true);
    for (i, z) in [63.951, 67.151, 70.351].into_iter().enumerate() {
        let bar = vec3(EAST, LOFT + 2.6 + i as f32 * 0.15, z);
        for k in [-1., 1.] {
            let end = bar + X * 2.071 * k;
            tube(
                b,
                end - Y * 0.227,
                end.with_y(14.132),
                0.124,
                Mat::Wood,
                OXIDE,
            );
            ring(b.buf(Mat::Gold, end), end, X, 0.247, 0.078, 12);
        }
        b.pole(bar - X * 2.073, bar + X * 2.073);
    }
    cradle(b, 5.531, 10.624, 73.772, 78.958, SEAT);

    // The pod hangs above the old altar. The broken offering table
    // on the other side lets her drop behind the sentries after the turn.
    landing(
        b,
        vec3(-2.721, SEAT - 0.808, 74.511),
        vec3(2.674, SEAT, 80.094),
    );
    for k in [-1., 1.] {
        let base = vec3(2.27 * k, 0., 78.811);
        b.column(base, SEAT - 0.689, 0.56);
        let q = base + Y * 5.61;
        girder(b, q, q - Z * 3.56 + Y * 1.469, 0.22, 0.289, Mat::Wood, BEAM);
        lamp(b, q - Y * 0.342, AETHER, 5.108);
    }
    landing(b, vec3(-7.991, -0.151, 75.741), vec3(-3.197, TABLE, 79.438));
    // The weight rises when the exit gate sinks. Before the seed is
    // taken, the table is too high to climb directly from the floor.
    stone_tread(
        b,
        vec3(-5.447, -0.137, 80.49),
        vec3(1.961, 1.37, 1.049),
        WEIGHT,
        Flag::SeedTaken,
    );
    let t = vec3(-5.497, TABLE - 0.516, 79.45);
    b.gold_band(t - X * 2.141, t + X * 2.182, Z, 0.364);
    lamp(
        b,
        vec3(-6.194, TABLE + 1.536, 77.313),
        vec3(1.188, 0.824, 0.363),
        5.961,
    );
}

pub(super) fn route(b: &mut Builder) {
    b.go(Move::Walk, vec3(-2.4, 0., 69.31));
    b.go(Move::Walk, vec3(-5.42, 0., 69.31));
    b.go(Move::Vines, vec3(-6.364, LOW, 69.31));
    b.go(Move::Mantle, vec3(-6.821, LOW, 69.31));
    b.go(Move::Walk, vec3(-8.126, LOW, 69.31));
    b.go(Move::Walk, vec3(-8.126, LOW, 67.397));
    b.go(Move::Jump, vec3(-8.126, LOW, 63.948));
    b.go(Move::Walk, vec3(-8.126, LOW, 59.907));
    b.go(Move::Jump, vec3(-8.126, LOW, 56.367));
    b.go(Move::Walk, vec3(-8.126, LOW, LINE));
    b.go(Move::Walk, vec3(-5.85, LOW, LINE));
    b.go(Move::Swing, vec3(0., LOW + 7.7, LINE));
    b.go(Move::Swing, vec3(6.25, LOW, LINE));
    b.go(Move::Walk, vec3(6.831, LOW, LINE));
    b.go(Move::Grab, vec3(7.911, LOFT, LINE));
    b.go(Move::Mantle, vec3(8.361, LOFT, LINE));
    b.go(Move::Walk, vec3(EAST, LOFT, 60.151));
    for (i, z) in [63.951, 67.151, 70.351].into_iter().enumerate() {
        b.go(Move::Pole, vec3(EAST, LOFT + 2.6 + i as f32 * 0.15, z));
    }
    b.go(Move::Pole, vec3(EAST, SEAT, 74.551));
    b.go(Move::Walk, vec3(EAST, SEAT, 76.325));
    b.go(Move::Walk, vec3(5.88, SEAT, 76.325));
    b.go(Move::Jump, vec3(2.387, SEAT, 76.325));
    b.go(Move::Walk, vec3(0., SEAT, 76.4));
}

pub(super) fn down(b: &mut Builder) {
    b.go(Move::Walk, vec3(-2.374, SEAT, 77.037));
    b.go(Move::Drop, vec3(-4.974, TABLE, 77.037));
    b.go(Move::Walk, vec3(-5.447, TABLE, 79.19));
    b.go(Move::Drop, vec3(-5.447, WEIGHT, 80.496));
    b.go(Move::Walk, vec3(-5.447, WEIGHT, 81.236));
    b.go(Move::Drop, vec3(-5.447, 0., 82.612));
}

// A drying terrace covers part of the east walk. The planks lost to
// the wind expose the lower road, so a miss lands on the roof.
pub(super) fn kites(b: &mut Builder) {
    let y = 14.573;
    let lip = 21.443;
    let x = 22.794;
    b.floor(vec3(21.336, 11.741, 17.476), vec3(24.938, y, lip));
    b.ledge(vec3(21.462, y, lip), vec3(24.83, y, lip), Z, true);
    let bank = vec3(x, y, lip);
    b.gold_band(
        bank - X * 1.128 - Y * 0.394,
        bank + X * 1.949 - Y * 0.394,
        Z,
        0.256,
    );
    for (a, c, s) in [(10.903, 14.376, -1.), (5.126, 7.733, 1.)] {
        let z = (a + c) * 0.5;
        let center = vec3(x, y, z);
        slab(b, center, 2.186, (c - a) * 0.5, 0.453, Mat::Wood);
        for dz in [a + 0.392, c - 0.387] {
            let toe = vec3(24.899, 12.118, dz);
            let beam = toe.with_y(y - 0.528);
            girder(b, beam, beam - X * 4.176, 0.123, 0.144, Mat::Wood, BEAM);
            girder(b, toe, beam - X * 0.973, 0.156, 0.161, Mat::Wood, BEAM);
        }
        let pole = center - X * 1.977;
        tube(
            b,
            pole - Y * 0.676,
            pole + Y * 2.685,
            0.105,
            Mat::Wood,
            BEAM,
        );
        let upper = pole + Y * 2.437;
        ball(b.buf(Mat::Gold, pole), upper + Y * 0.326, 0.151);
        let silk = b.buf(Mat::Cloth, pole);
        silk.tint = if s > 0. { OXIDE } else { COPPER };
        silk.surface(6, 6, |u, v| {
            upper - X * (u * 1.672) + Z * (s * 0.243 * (u * 5.467).sin())
                - Y * (1.728 * v * (1. - 0.68 * u) + u * 0.141)
        });
        silk.tint = Vec3::ONE;
    }
    let sun = vec3(x, y + 0.792, 6.416);
    b.item(Pickup::Secret, sun);
    lamp(b, sun + Y * 0.771, vec3(1.492, 0.817, 0.322), 4.853);
}

// Opposite the broken tiles, the archivists' gallery starts above
// the west bank and ends over the entrance. Both ends of the pit
// stay clear for a climb out after a missed jump.
pub(super) fn archive(b: &mut Builder) {
    let y = 2.614;
    let z = 17.684;
    b.floor(vec3(-49.963, -0.174, z), vec3(-45.442, y, 22.943));
    // The winged guardian occupies the west end of the wall.
    // Gild only the edge with room for hands, shoulders and feet.
    let start = -47.328;
    let end = -45.578;
    b.gold_band(
        vec3(start, y - 0.357, z),
        vec3(end, y - 0.357, z),
        -Z,
        0.178,
    );
    b.ledge(vec3(start, y, z), vec3(end, y, z), -Z, true);
    slab(b, vec3(-43.856, y, 19.052), 1.576, 1.374, 0.362, Mat::Wood);
    let r = vec3(-37.075, y, 19.164);
    slab(b, r, 2.109, 1.643, 0.543, Mat::Tiles);
    let ledge = vec3(-30.227, y, 19.314);
    slab(b, ledge, 1.614, 1.698, 0.622, Mat::Paving);
    for (q, dx) in [(r, 1.524), (ledge, 1.277)] {
        let toe = q.with_z(22.814) - Y * 0.594;
        for s in [-1., 1.] {
            let heel = toe + X * dx * s;
            let end = heel.with_z(q.z - 1.112);
            girder(b, heel, end, 0.161, 0.211, Mat::Wood, BEAM);
            tube(
                b,
                end + Y * 0.128,
                end.with_y(9.552),
                0.073,
                Mat::Trim,
                COPPER,
            );
        }
        let panel = q.with_z(22.718) + Y * 1.978;
        painted(
            b,
            Mat::Tiles,
            panel,
            vec3(1.304, 1.912, 0.144),
            OXIDE,
            0.054,
        );
        reliefs::papyrus(b, panel - Z * 0.107, q.x > -33.);
        lamp(b, panel - Z * 0.84, vec3(0.167, 0.964, 1.223), 5.037);
    }
    let sun = ledge + Y * 0.819 + Z * 1.042;
    b.item(Pickup::Secret, sun);
}

// The high seal lowers the bottom tread. From the court a first-time
// visitor cannot climb the stair in reverse and bypass the whole roof.
pub(super) fn tread(b: &mut Builder) -> f32 {
    let low = 3.1;
    stone_tread(
        b,
        vec3(W - 1.5, 4.144, 38.2),
        vec3(1.5, 2.271, 1.6),
        low,
        Flag::HighSun,
    );
    low
}

fn stone_tread(b: &mut Builder, top: Vec3, half: Vec3, finish: f32, seal: Flag) {
    let pos = top - Y * half.y;
    let mut m = Model::new();
    buf(&mut m, Mat::Stone).bevel_box(Frame3::at(Vec3::ZERO), half, 0.048);
    let trim = buf(&mut m, Mat::Gold);
    for t in [0.231, 0.558] {
        let c = vec3(-half.x, half.y - t, 0.);
        trim.bevel_box(Frame3::at(c), vec3(0.027, 0.053, half.z - 0.089), 0.011);
    }
    let ring = Frame3 {
        at: vec3(-half.x + 0.013, half.y - 1.577, 0.),
        rot: Quat::from_rotation_z(PI * 0.5),
    };
    trim.lathe(
        ring,
        &[(0.677, 0.), (0.625, 0.067), (0.51, 0.067), (0.457, 0.)],
        28,
        true,
    );
    let model = b.model(m);
    let col = b.hull(pos - half, pos + half, Surface::Stone);
    b.level.gates.push(Gate {
        model,
        col,
        pos,
        travel: Y * (finish - top.y),
        open_when: Some(seal),
        shut_when: None,
        secs: 1.55,
    });
}

// The sun disk projects far enough to stand on. The drying terrace
// has its own stepped parapet, with a long southern return over the
// lower court. Looking back out past it frames the porch.
pub(super) fn parapet(b: &mut Builder, back: f32) {
    b.solid(
        Mat::Stone,
        vec3(back, TOP - 1., 4.),
        vec3(back + 1., 21.477, 32.),
    );
    b.solid(
        Mat::Stone,
        vec3(W + 0.04, TOP - 0.6, 31.),
        vec3(back, 19.751, 32.),
    );
    b.solid(
        Mat::Stone,
        vec3(16.843, TOP - 0.737, 4.012),
        vec3(back, 21.184, 5.),
    );
    for (i, z) in [7.64, 12.67, 17.68, 22.658, 27.45].into_iter().enumerate() {
        let center = vec3(back, 18.924, z);
        b.mural(center, -X, vec2(1.716, 1.583), i % 4);
        for side in [-1., 1.] {
            let v = center + Z * side * 1.93;
            painted(
                b,
                Mat::Trim,
                v - X * 0.033,
                vec3(0.058, 1.843, 0.102),
                OXIDE,
                0.032,
            );
            let tip = v - X * 0.093 + Y * 1.863;
            ball(b.buf(Mat::Gold, tip), tip, 0.135);
        }
    }
    // A pair of deep brackets under the projecting stone.
    for z in [4.223, 4.789] {
        let a = vec3(19.957, 7.864, z);
        girder(
            b,
            a,
            a - X * 2.846 + Y * 3.343,
            0.146,
            0.154,
            Mat::Stone,
            COPPER,
        );
    }
    b.gold_band(vec3(16.987, 17.731, 5.), vec3(24.906, 17.731, 5.), Z, 0.414);
    b.mural(vec3(20.926, 19.478, 5.), Z, vec2(2.452, 1.258), 3);
}

#[test]
fn only_the_high_seal_lowers_the_return_stair() {
    use crate::{
        chapter::Chapter,
        player::{JUMP_HEIGHT, REACH},
        world::{World, physics::Physics},
    };
    let mut ph = Physics::new();
    let mut w = World::from_level(super::super::build(Chapter::Court), &mut ph);
    let last = vec3(18.4, 5.8, 37.8);
    for flags in [&[Flag::TilesSun, Flag::ClockSun][..], &[Flag::HighSun], &[]] {
        w.restore_deeds(0, flags, &mut ph);
        ph.step(1. / 60.);
        let top = ph.ray(last, -Y, 6.).expect("bottom stair").point.y;
        if flags.contains(&Flag::HighSun) {
            let next = ph.ray(vec3(18.4, 7., 36.), -Y, 4.).unwrap().point.y;
            assert!((top - 3.1).abs() < 0.01 && next - top <= 3.3);
        } else {
            assert!(top > JUMP_HEIGHT + REACH, "reverse approach at {top}");
        }
    }
}

#[test]
fn the_root_watch_covers_the_galleries() {
    use crate::{
        chapter::Chapter,
        world::{World, physics::Physics},
    };
    let mut ph = Physics::new();
    let mut w = World::from_level(super::super::build(Chapter::Court), &mut ph);
    w.restore_deeds(
        0,
        &[
            Flag::TilesSun,
            Flag::ClockSun,
            Flag::HighSun,
            Flag::RootsOpen,
        ],
        &mut ph,
    );
    let mut events = vec![];
    let dt = 1. / 60.;
    let landing = vec3(-8.126, LOW, LINE);
    w.update(dt, &mut ph, landing, 0, &mut events);
    assert!(events.iter().any(|e| matches!(e, Event::Trigger(20))));
    for _ in 0..120 {
        w.update(dt, &mut ph, landing, 1, &mut events);
    }
    assert!(!w.achieved(Flag::RootsWon));
    for _ in 0..220 {
        w.update(dt, &mut ph, landing, 0, &mut events);
    }
    assert!(events.iter().any(|e| matches!(e, Event::Trigger(21))));
    assert!(w.achieved(Flag::RootsWon));
    assert_eq!(
        w.checkpoints[w.current_checkpoint() as usize].pos,
        vec3(0., 0., 66.)
    );
    let count = |events: &[Event]| {
        events
            .iter()
            .filter(|e| matches!(e, Event::Say("say.court_seed")))
            .count()
    };
    for _ in 0..360 {
        w.update(dt, &mut ph, vec3(0., 0., 76.4), 0, &mut events);
    }
    assert_eq!(count(&events), 0);
    for _ in 0..360 {
        w.update(dt, &mut ph, vec3(0., SEAT, 76.4), 0, &mut events);
    }
    assert_eq!(count(&events), 1);
}
