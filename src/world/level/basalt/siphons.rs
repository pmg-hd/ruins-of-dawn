//! Twin siphons on the ocean face. A full counterweight opens the
//! opposite crossing. The first feeds the gallery overhead and the
//! second feeds the low return. The hand valves still work independently.
use super::*;
use shelf::{foot, ladder, ram};
use works::{lampstand, pipe, porthole};

const GREEN: Vec3 = vec3(0.082, 0.381, 0.343);
const CHALK: Vec3 = vec3(0.916, 0.816, 0.715);
const HIGH: f32 = 50.214;
const ONE: Vec3 = vec3(-172.342, 44., 64.873);
const PAN: Vec3 = vec3(-172.342, 44., 73.846);
const TWO: Vec3 = vec3(-184.621, HIGH, 98.072);
const CORNER: Vec3 = vec3(-174.531, HIGH, 98.072);
const SEAT: Vec3 = vec3(-174.531, HIGH, 105.536);

fn rail(b: &mut Builder, start: Vec3, stop: Vec3) {
    b.level.block_zones.push(Aabb::new(start, stop));
    let d = (stop - start).normalize();
    let normal = Y.cross(d);
    for k in [-1., 1.] {
        let n = normal * 0.651 * k + Y * 0.056;
        rod(b, Mat::Gold, start + n, stop + n, 0.053, CHALK);
        for i in 0..6 {
            let edge = start.lerp(stop, (i as f32 + 0.274) / 6.) + n;
            rod(
                b,
                Mat::Trim,
                edge - normal * 0.133,
                edge + normal * 0.137,
                0.074,
                INK,
            );
        }
    }
}

fn trip(b: &mut Builder, home: Vec3, seat: Vec3, flag: Flag) {
    let half = super::super::temple::BLOCK_HALF;
    let p = home + Y * half.y;
    let col = b.hull(p - half, p + half, Surface::Stone);
    b.footprints.pop();
    b.level.blocks.push(BlockDef { home: p, half, col });
    b.level.plates.push(PlateDef {
        pos: seat,
        half: 0.923,
    });
    b.level.block_pawls.push(flag);
    let cold = flag == BrineRam;
    let color = if cold { JADE } else { OXIDE };
    let mast = seat + Z * 2.088;
    solid(
        b,
        Mat::StoneDeep,
        mast + Y * 3.089,
        vec3(1.396, 3.422, 0.611),
        FLINT,
    );
    let q = mast + Y * 3.875 - Z * 0.656;
    porthole(b, q, -Z, 1.136, !cold);
    let top = mast + Y * 6.811;
    for k in [-1., 1.] {
        let side = mast + X * k * 1.514;
        tube(
            b,
            side - Y * 0.23,
            side + Y * 6.862,
            0.331,
            Mat::Trim,
            GREEN,
        );
        for h in [0.416, 0.778, 2.311, 5.475, 6.741] {
            let c = side + Y * h;
            rod(b, Mat::Gold, c, c + Y * 0.132, 0.392, SALT);
        }
        let shoe = seat + X * k * 1.617;
        tube(
            b,
            shoe - Y * 0.18,
            shoe + Y * 0.69,
            0.227,
            Mat::Stone,
            FLINT,
        );
        let s = shoe + Y * 0.723;
        rod(b, Mat::Trim, s, s + Y * 0.15, 0.271, color);
        pipe(
            b,
            &[s + Y * 0.083, side + Y * 0.795, side + Y * 5.71],
            0.113,
            color,
        );
    }
    // The gauge cap rises with the weight. Twin rings on the return
    // match those on the second stone even without colour.
    let mut cap = Model::new();
    let r = if cold { 1.267 } else { 1.083 };
    part(&mut cap, Mat::Trim, color).lathe(
        Frame3::at(Vec3::ZERO),
        &[
            (0.711, -2.85),
            (0.711, -0.177),
            (r, 0.),
            (r, 0.391),
            (0.381, 0.492),
            (0., 0.49),
        ],
        14,
        true,
    );
    ring(
        part(&mut cap, Mat::Gold, SALT),
        Y * 0.137,
        Y,
        r + 0.035,
        0.094,
        20,
    );
    if !cold {
        ring(
            part(&mut cap, Mat::Gold, SALT),
            Y * 0.342,
            Y,
            r + 0.04,
            0.071,
            20,
        );
    }
    heights::moving(
        b,
        cap,
        top,
        vec3(0.747, 0.328, 0.764),
        Quat::IDENTITY,
        Y * 1.495,
        flag,
    );
    let feed = if cold {
        vec3(-184.434, HIGH + 4.836, 75.13)
    } else {
        vec3(-162.849, HIGH + 5.414, 91.642)
    };
    let head = mast + X * if cold { -1.514 } else { 1.514 };
    let elbow = head.with_y(feed.y);
    let base = feed.with_y(if cold { HIGH - 0.46 } else { 43.87 });
    pipe(
        b,
        &[head + Y * 4.712, elbow, feed.with_z(elbow.z), feed, base],
        0.306,
        color,
    );
    for height in [0.44, 0.942, 1.465] {
        let band = base + Y * height;
        rod(b, Mat::Gold, band, band + Y * 0.143, 0.395, CHALK);
    }
    lamp(
        b,
        q - Z * 1.712,
        if cold {
            vec3(0.332, 1.891, 2.177)
        } else {
            vec3(2.471, 0.873, 0.317)
        },
        6.331,
    );
}

fn gallery(b: &mut Builder) {
    // The sea pump pushes a first, tangential piston out of the gulf.
    ram(
        b,
        vec3(-149., 44., 67.361),
        vec3(-160.83, 44., 67.361),
        5.826,
        SeaValve,
    );
    foot(
        b,
        vec3(-174.628, 44., 67.611),
        13.822,
        9.965,
        Mat::PavingDeep,
    );
    foot(b, vec3(-181.264, HIGH, 73.482), 4.083, 4.073, Mat::Stone);
    ladder(b, vec3(-181.264, HIGH, 69.407), -Z, HIGH - 44.);
    ram(
        b,
        vec3(-181.264, HIGH, 77.555),
        vec3(-181.264, HIGH, 89.776),
        5.893,
        BrineRam,
    );
    foot(
        b,
        vec3(-179.604, HIGH, 100.514),
        10.239,
        10.738,
        Mat::PavingDeep,
    );
    let below = vec3(-165.751, 44., 91.662);
    ram(
        b,
        below.with_z(89.793),
        below.with_z(77.576),
        5.816,
        SteamRam,
    );
    foot(b, below, 3.646, 1.873, Mat::Paving);
    stair(
        b,
        below.with_z(93.49),
        below.with_y(HIGH).with_z(104.223),
        5.751,
        Mat::Stone,
    );
    foot(
        b,
        vec3(-165.833, HIGH, 107.67),
        3.568,
        3.457,
        Mat::StoneDeep,
    );
    rail(b, ONE, PAN);
    rail(b, TWO, CORNER);
    rail(b, CORNER, SEAT);
    trip(b, ONE, PAN, BrineRam);
    trip(b, TWO, SEAT, SteamRam);
    ring(
        b.buf(Mat::Gold, CORNER),
        CORNER + Y * 0.064,
        Y,
        0.863,
        0.05,
        18,
    );
    b.level
        .rules
        .joins
        .push((vec![SeaValve, BrineRam, SteamRam], EvenHead));
    b.leg(Move::Walk, ONE - Z * 2.013, PAN - Z * 1.791);
    b.leg(Move::Walk, TWO - X * 1.884, CORNER - X * 1.932);
    b.leg(Move::Walk, CORNER - Z * 1.713, SEAT - Z * 1.811);
    b.inscription(vec3(-139.517, 44., 64.812), Z, "reading.ash_pressure");
}

// The two pans sit on different courses of the same rock face. From
// the bottom of the ladder the player can see the amber bell above
// the return stair; from that stair both pressure lines are visible.
fn headland(b: &mut Builder) {
    for (i, (x, y, z, r)) in [
        (-191.7, 62.84, 59.406, 6.541),
        (-201.215, 73.905, 67.22, 11.046),
        (-197.483, 54.369, 86.41, 7.771),
        (-207.313, 65.137, 102.04, 12.755),
        (-194.093, 55.354, 113.079, 6.478),
        (-187.853, 47.114, 114.068, 6.823),
        (-160.185, 40.577, 111.299, 5.263),
        (-175.432, 38.128, 56.134, 7.536),
    ]
    .into_iter()
    .enumerate()
    {
        shore::stone(b, vec3(x, y, z), r, 654 + i as i32);
    }
    // Oxblood firebrick, a salt-white flue, then the comb of short
    // cooling fins between them. Leave the seaward side open.
    works::kiln(b, vec3(-192.614, 43.574, 74.578), 3.152, 21.663, GREEN);
    works::kiln(b, vec3(-183.854, 49.13, 114.733), 3.451, 18.562, OXIDE);
    let pad = vec3(-187.674, 44., 70.613);
    solid(
        b,
        Mat::Tiles,
        pad + Y * 3.691,
        vec3(0.824, 4.537, 6.038),
        FLINT,
    );
    for i in 0..9 {
        let rise = (i as f32 * 0.52).sin() * 1.612 + 7.128;
        let a = pad + Z * (i as f32 * 1.263 - 5.036) + X * 0.894;
        let head = a + Y * rise;
        tube(b, a - Y * 0.457, head, 0.296, Mat::Trim, GREEN);
        for ring in [head - Y * 0.652, a + Y * 0.831, a + Y * 1.362] {
            rod(b, Mat::Gold, ring, ring + Y * 0.214, 0.35, BRASS);
        }
        pipe(
            b,
            &[
                head - Y * 0.133,
                head + Y * 0.657,
                head + Y * 0.657 - X * 1.352,
                head - X * 1.352 - Y * 2.763,
            ],
            0.231,
            CHALK,
        );
    }
    for (p, cold) in [
        (vec3(-162.214, 44., 63.826), true),
        (vec3(-178.747, HIGH, 76.256), true),
        (vec3(-178.681, HIGH, 91.03), false),
        (vec3(-168.192, HIGH, 106.325), false),
    ] {
        lampstand(b, p, cold);
    }
}

pub(super) fn build(b: &mut Builder) {
    gallery(b);
    headland(b);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{World, level, physics::Physics};

    #[test]
    fn a_cold_start_cannot_open_the_return_and_each_pawl_survives_reload() {
        let mut ph = Physics::new();
        let mut w = World::from_level(level::build(Chapter::Basalt), &mut ph);
        let tick = |w: &mut World, ph: &mut Physics| {
            for _ in 0..105 {
                w.update(1. / 60., ph, PAN, 0, &mut vec![]);
            }
        };
        w.restore_deeds(11, &[SprayShield, SeaValve], &mut ph);
        tick(&mut w, &mut ph);
        assert!(!w.achieved(BrineRam));
        assert_eq!(w.slide_block(0, X * 0.36, &mut ph), Vec3::ZERO);
        w.slide_block(0, PAN - ONE, &mut ph);
        tick(&mut w, &mut ph);
        assert!(w.achieved(BrineRam));
        assert!(!w.achieved(SteamRam) && !w.achieved(EvenHead));
        w.restore_deeds(11, &[SprayShield, SeaValve, BrineRam], &mut ph);
        tick(&mut w, &mut ph);
        assert!(w.block_latched(0) && !w.block_latched(1));
        assert_eq!(w.slide_block(1, Z * 0.31, &mut ph), Vec3::ZERO);
        w.slide_block(1, CORNER - TWO, &mut ph);
        tick(&mut w, &mut ph);
        assert!(!w.achieved(EvenHead));
        w.slide_block(1, SEAT - CORNER, &mut ph);
        tick(&mut w, &mut ph);
        assert!(w.achieved(SteamRam) && w.achieved(EvenHead));
        assert!(!w.achieved(VentOpen));
        w.restore_deeds(11, &[SprayShield, SeaValve, BrineRam, SteamRam], &mut ph);
        tick(&mut w, &mut ph);
        assert!(w.achieved(EvenHead));
        assert!(w.block_latched(0) && w.block_latched(1));
        for (block, seat) in w.blocks.iter().zip([PAN, SEAT]) {
            assert!((block.pos - Y * block.half.y).distance(seat) < 0.01);
        }
        // Saves made before the coast was built can still use the
        // three hand valves, independently of the two rams.
        w.restore_deeds(11, &[SprayShield, SeaValve, EvenHead], &mut ph);
        tick(&mut w, &mut ph);
        assert!(w.achieved(EvenHead) && !w.block_latched(1));
    }
}
