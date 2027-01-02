//! Freight from the washery sets the first pair of points. The short
//! tongue is above the dispatcher's table, on the live side of the
//! signal box. The long cable runs over the open edge of the ravine.
use super::*;
use smith::*;

const COAL: Vec3 = vec3(0.203, 0.137, 0.128);
const ENAMEL: Vec3 = vec3(0.99, 0.685, 0.27);
const WEIGHT: Vec3 = vec3(4.513, 18., 116.79);
const SOCKET: Vec3 = vec3(-4.281, 18., 116.79);
pub(super) const EAST: Vec3 = vec3(81.777, 30.752, 55.231);
pub(super) const BRAKE: Vec3 = vec3(149.817, 22.442, 6.046);

fn transfer(b: &mut Builder) {
    let half = super::super::temple::BLOCK_HALF;
    let home = WEIGHT + Y * half.y;
    let col = b.hull(home - half, home + half, Surface::Stone);
    b.footprints.pop();
    b.level.blocks.push(BlockDef { home, half, col });
    b.level.plates.push(PlateDef {
        pos: SOCKET,
        half: 0.883,
    });
    b.level.block_pawls.push(RailUp);
    b.level.block_zones.push(Aabb::new(WEIGHT, SOCKET));
    b.level.rules.plates = Some((RailUp, Some(RailUp)));
    // There is no standing room on the back of the counterweight.
    // The open fork points at the socket and the cable runs from
    // that socket, through the drum, all the way to the raised span.
    let heel = WEIGHT + X * 1.647;
    solid(
        b,
        Mat::StoneDeep,
        heel + Y * 2.837,
        vec3(0.721, 3.153, 1.839),
        COAL,
    );
    for k in [-1., 1.] {
        let pad = Z * 0.617 * k + Y * 0.042;
        rod(
            b,
            Mat::Gold,
            WEIGHT + pad + X * 0.682,
            SOCKET + pad + X * 0.943,
            0.051,
            WHITE,
        );
        let side = heel + Z * 1.437 * k;
        girder(
            b,
            side - X * 0.937 - Y * 0.149,
            side + Y * 7.41 - X * 0.937,
            0.245,
            0.201,
            Mat::Trim,
            RED,
        );
        let q = SOCKET + Z * k * 1.627;
        girder(
            b,
            q - Y * 0.254,
            q + Y * 7.59,
            0.192,
            0.223,
            Mat::Trim,
            TARNISH,
        );
        let band = q - Y * 0.036;
        for h in [0.681, 1.031, 4.983] {
            painted(
                b,
                Mat::Trim,
                band + Y * h,
                vec3(0.246, 0.071, 0.263),
                ENAMEL,
                0.016,
            );
        }
        let wheel = q + Y * 5.374;
        ring(b.buf(Mat::Gold, wheel), wheel, Z, 1.471, 0.138, 24);
        ring(b.buf(Mat::Trim, wheel), wheel, Z, 1.117, 0.17, 24);
        for i in 0..5 {
            let a = i as f32 * PI / 5.;
            let arm = X * a.cos() + Y * a.sin();
            rod(
                b,
                Mat::Wood,
                wheel - arm * 1.381,
                wheel + arm * 1.381,
                0.124,
                WHITE,
            );
        }
        lamp_housing(b, q + Y * 3.211 + Z * k * 0.469, false);
        let link = q + Y * 6.934;
        let pulley = vec3(12.697, 28.39, link.z);
        beam(b, link, pulley, 0.107, COAL);
        if k < 0. {
            beam(b, pulley, pulley.with_z(119.943), 0.108, COAL);
        }
        beam(b, pulley.with_y(17.74), pulley + Y * 0.486, 0.254, COPPER);
    }
    for i in 1..8 {
        let p = WEIGHT.lerp(SOCKET, i as f32 / 9.) + Y * 0.031;
        for k in [-1., 1.] {
            rod(b, Mat::Trim, p + Z * k * 0.393, p - X * 0.324, 0.044, IRON);
        }
    }
    let hopper = heel + Y * 6.38;
    solid(b, Mat::Trim, hopper, vec3(1.014, 0.657, 1.912), IRON);
    for i in 0..4 {
        let r = 1.131 + 0.24 * i as f32;
        painted(
            b,
            Mat::Wood,
            hopper + Y * (0.613 + 0.49 * i as f32),
            vec3(r, 0.257, r + 0.889),
            WHITE,
            0.044,
        );
    }
    let ax = SOCKET + Y * 5.371;
    beam(b, ax - Z * 2.047, ax + Z * 2.033, 0.218, ENAMEL);
    // After the pull, walk around the parked weight and its drum.
    let a = WEIGHT - X * 1.73;
    let c = SOCKET - X * 1.74;
    let aisle = Z * 2.91;
    for pair in [a, a + aisle, c + aisle, c].windows(2) {
        b.leg(Move::Walk, pair[0], pair[1]);
    }
}

// Two entrances. The bent steel stair above the mirror tram leads
// straight to the balcony. From the station there is a shorter climb
// up the caged ladder behind the riveters' lights.
fn signal(b: &mut Builder) {
    let y = EAST.y;
    let low = vec3(77.73, 25., 61.922);
    let l = low.with_y(y);
    let main = vec3(82.114, y, 59.118);
    slab(b, main, 4.273, 6.248, 1.018, Mat::Wood);
    platforms::ladder(b, l, -X, y - 25., 1.439);
    let cross = vec3(81.777, y, 66.357);
    slab(b, cross, 2.454, 1.071, 0.912, Mat::Trim);
    let step = cross + Z * 5.731;
    slab(b, step, 2.497, 1.511, 0.927, Mat::Wood);
    b.leg(Move::Jump, cross + Z * 0.904, step - Z * 1.35);
    let lower = vec3(81.777, 25.037, 69.999);
    slab(b, lower, 3.735, 5.012, 1.692, Mat::Stone);
    platforms::ladder(b, cross + Z * 1.144, Z, y - lower.y, 1.367);
    platforms::ladder(b, step - Z * 1.583, -Z, y - lower.y, 1.356);
    stair(
        b,
        step + Z * 1.481,
        step.with_y(25.046) + Z * 10.139,
        4.971,
        Mat::Wood,
    );
    let end = vec3(81.777, 25.046, 84.226);
    slab(b, end, 3.061, 2.051, 0.964, Mat::PavingDeep);
    // The rail descends seven metres in 35 m. Its landing is level
    // with the new branch where they meet.
    stair(
        b,
        end - X * 3.039,
        vec3(67.752, 22.844, 84.226),
        4.016,
        Mat::Stone,
    );
    for k in [-1., 1.] {
        let a = main + X * 3.823 * k;
        for p in [a - Z * 5.737, a + Z * 5.866] {
            let head = p + Y * 6.221;
            girder(b, p.with_y(-16.), head, 0.307, 0.314, Mat::Trim, IRON);
            let st = p + Y * 3.689;
            lamp_housing(b, st - X * k * 0.532, true);
            girder(b, st, head - X * k * 2.481, 0.157, 0.211, Mat::Wood, WHITE);
            let mid = p - Y * 2.511;
            ring(b.buf(Mat::Gold, mid), mid, X, 0.892, 0.135, 18);
            girder(
                b,
                p - Y * 10.72,
                p - X * k * 2.981 - Y * 1.297,
                0.241,
                0.216,
                Mat::Wood,
                WHITE,
            );
        }
        let side = end + X * 2.612 * k;
        beam(b, side.with_y(-13.), side + Y * 1.24, 0.259, COAL);
        let post = step + X * k * 1.968;
        girder(
            b,
            post.with_y(-16.),
            post + Y * 0.417,
            0.224,
            0.211,
            Mat::Trim,
            TARNISH,
        );
        girder(
            b,
            post - Y * 5.627,
            side - Y * 1.76,
            0.136,
            0.262,
            Mat::Trim,
            IRON,
        );
        let eave = main + Y * 6.211 + X * k * 5.113;
        let crown = main + Y * 8.919;
        for i in -5..=5 {
            let h = Z * i as f32 * 1.328;
            let frame = Frame3 {
                at: (eave + crown) * 0.5 + h,
                rot: Quat::from_rotation_z(-k * 0.487),
            };
            let hw = vec3(eave.distance(crown) * 0.5, 0.162, 0.652);
            b.show_at(Mat::Wood, frame, hw, if i % 2 == 0 { RED } else { COPPER });
            b.hull_at(frame, hw - Vec3::splat(0.027), Surface::Wood);
        }
    }
    // The double bands mark the second tongue on the large gauge.
    let panel = EAST - Z * 2.106 + Y * 3.317;
    solid(b, Mat::Wood, panel, vec3(3.584, 3.669, 0.381), COAL);
    let dial = panel + Z * 0.447 + Y * 0.563;
    // A porcelain switch diagram with embossed stops for either line.
    // The two branches have the same colours as the signal lamps below.
    for i in 0..23 {
        let angle = PI * (i as f32 - 11.) / 15.;
        let d = X * angle.sin() + Y * angle.cos();
        let face = dial + Z * 0.082;
        let major = i % 3 == 2;
        rod(
            b,
            Mat::Marble,
            face + d * if major { 1.577 } else { 1.707 },
            face + d * 1.855,
            if major { 0.055 } else { 0.033 },
            if major { ENAMEL } else { WHITE },
        );
    }
    for s in [-1., 1.] {
        let p = dial + X * s * 2.647;
        let low = p - Y * 2.936;
        let high = p + Y * 2.366;
        tube(b, low, high, 0.134, Mat::Trim, TARNISH);
        for j in 0..6 {
            let q = low.lerp(high, (j as f32 + 0.34) / 5.68);
            tube(b, q - Y * 0.067, q + Y * 0.071, 0.194, Mat::Gold, WHITE);
        }
    }
    for r in [1.529, 1.919] {
        ring(b.buf(Mat::Gold, dial), dial, Z, r, 0.109, 32);
    }
    for k in [-1., 1.] {
        rod(
            b,
            Mat::Trim,
            dial - Y * 1.443,
            dial + X * k * 1.013 + Y * 1.319,
            0.139,
            TARNISH,
        );
    }
    lamp(b, dial + Z * 1.719, vec3(2.19, 1.27, 0.641), 6.93);
    let top = main + Y * 8.917;
    beam(b, top - Z * 7.35, top + Z * 7.35, 0.192, IRON);
}

// The hoist is worked from a brake platform, outboard of the
// cable sheaves. A fall lands on the floor of the receiving bay.
// Only the rear ladder gives a second try at the exposed crossing.
fn sheaves(b: &mut Builder) {
    let h = BRAKE.y;
    let heel = vec3(149.811, h, -9.629);
    let center = vec3(149.817, h, -1.712);
    let side = vec3(150.321, 16.042, -1.451);
    slab(b, side, 3.434, 11.792, 1.421, Mat::PavingDeep);
    slab(b, heel, 3.794, 2.917, 0.719, Mat::Wood);
    platforms::ladder(b, heel - X * 3.894, -X, h - 16., 1.538);
    let return_lip = center - Z * 4.918;
    platforms::ladder(b, return_lip, Z, h - side.y, 1.567);
    slab(b, BRAKE, 2.743, 2.767, 0.882, Mat::Wood);
    let step = vec3(145.861, 19.791, 6.881);
    slab(b, step, 1.273, 1.891, 0.737, Mat::Trim);
    b.leg(Move::Swing, center - Z * 5.312, center + Z * 5.311);
    let crown = center + Y * 9.342;
    let eye = center + Y * 7.682;
    b.grapple_facing(eye, 5.5, crown, Z);
    for k in [-1., 1.] {
        let anchor = vec3(if k < 0. { 144.414 } else { 153.225 }, 16., center.z);
        let high = anchor.with_y(crown.y);
        if k > 0. {
            girder(
                b,
                anchor.with_y(-15.72),
                high + Y * 0.527,
                0.268,
                0.236,
                Mat::Trim,
                TARNISH,
            );
        }
        girder(
            b,
            high - Y * 4.782,
            crown + X * 0.81 * k,
            0.165,
            0.216,
            Mat::Trim,
            RED,
        );
        ring(b.buf(Mat::Gold, high), high, Z, 0.742, 0.176, 18);
        for z in [-11.891, 8.014] {
            let upright = vec3(149.88 + k * 2.304, h, z);
            let tip = upright + Y * 3.895;
            girder(
                b,
                upright.with_y(-15.717),
                tip,
                0.246,
                0.207,
                Mat::Wood,
                WHITE,
            );
            lamp_housing(b, tip - Y * 0.615 - X * k * 0.421, false);
            girder(
                b,
                upright - Y * 5.768,
                anchor - Y * 0.461,
                0.154,
                0.212,
                Mat::Trim,
                IRON,
            );
            for rise in [0.183, 2.576] {
                painted(
                    b,
                    Mat::Trim,
                    upright + Y * rise,
                    vec3(0.322, 0.099, 0.34),
                    RED,
                    0.052,
                );
            }
        }
    }
    let end = crown + X * 4.336;
    girder(b, crown - X * 6.619, end, 0.265, 0.291, Mat::Trim, RED);
    let winch = BRAKE + X * 2.417;
    // Wind the cable onto a drum visible from the catch platform.
    let spindle = winch - X * 0.189 + Y * 1.113;
    for k in [-1., 1.] {
        let shoe = spindle + Z * k * 0.759;
        girder(
            b,
            shoe - Y * 1.309,
            shoe + Y * 0.169,
            0.21,
            0.144,
            Mat::Trim,
            RED,
        );
        let rim = spindle + Z * k * 0.541;
        tube(b, rim - Z * 0.069, rim + Z * 0.068, 0.714, Mat::Trim, IRON);
        ring(
            b.buf(Mat::Gold, rim),
            rim + Z * k * 0.079,
            Z,
            0.545,
            0.052,
            22,
        );
    }
    tube(
        b,
        spindle - Z * 0.997,
        spindle + Z * 0.997,
        0.174,
        Mat::Gold,
        WHITE,
    );
    for j in -3..=3 {
        let cable = spindle + Z * (j as f32 * 0.127);
        ring(b.buf(Mat::Trim, cable), cable, Z, 0.373, 0.069, 20);
    }
    tube(b, spindle + X * 0.366, end, 0.081, Mat::Trim, IRON);
    tube(b, end, crown - X * 5.886, 0.073, Mat::Gold, WHITE);
    lamp(b, eye - Z * 1.119, vec3(2.478, 1.134, 0.568), 6.037);
    for k in [-1., 1.] {
        let p = crown + Z * k * 0.327;
        ring(b.buf(Mat::Gold, p), p, Z, 0.698, 0.156, 20);
        ring(b.buf(Mat::Trim, p), p, Z, 0.411, 0.168, 20);
    }
}

pub(super) fn build(b: &mut Builder) {
    transfer(b);
    signal(b);
    sheaves(b);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{World, level, physics::Physics};

    #[test]
    fn the_weight_holds_the_washery_and_the_old_west_signal_still_loads() {
        let mut ph = Physics::new();
        let mut w = World::from_level(level::build(Chapter::Mine), &mut ph);
        let run = |w: &mut World, ph: &mut Physics| {
            for _ in 0..75 {
                w.update(1. / 60., ph, SOCKET, 0, &mut vec![]);
            }
        };
        w.restore_deeds(6, &[Ratchet], &mut ph);
        run(&mut w, &mut ph);
        assert!(!w.achieved(RailUp));
        assert_eq!(w.slide_block(0, Z * 0.362, &mut ph), Vec3::ZERO);
        w.slide_block(0, SOCKET - WEIGHT, &mut ph);
        run(&mut w, &mut ph);
        assert!(w.achieved(RailUp));
        assert!(!w.achieved(ShortRail) && !w.achieved(BellTest));
        assert_eq!(w.slide_block(0, X * 0.36, &mut ph), Vec3::ZERO);
        w.restore_deeds(6, &[Ratchet, RailUp], &mut ph);
        run(&mut w, &mut ph);
        let block = w.blocks[0];
        assert!(w.block_latched(block.id));
        assert!((block.pos - Y * block.half.y).distance(SOCKET) < 0.01);
        // The trigger was moved. Loading a saved flag must not require
        // a second trip up to the box or leave a duplicate remote.
        for (k, point) in [(ShortRail, EAST), (JawLift, BRAKE)] {
            let mut controls = w
                .usables
                .iter()
                .filter(|u| matches!(u.kind,UseKind::Device(d) if d.sets==Some(k)));
            assert!(controls.next().unwrap().pos.distance(point) < 0.001);
            assert!(controls.next().is_none());
        }
        assert!(
            !w.usables
                .iter()
                .any(|u| matches!(u.kind,UseKind::Device(d) if d.sets==Some(RailUp)))
        );
    }
}
