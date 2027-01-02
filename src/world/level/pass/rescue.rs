//! A fall costs height, health and the approach. A short jump lands
//! on the repair sling. Its only ladder goes to the departure bank.
use super::super::craft::sling;
use super::*;
use craftwork::{beam, gold};

pub(super) fn ladder(b: &mut Builder, lip: Vec3, d: Vec3, h: f32) {
    let side = Y.cross(d);
    let middle = lip - Y * (h * 0.5);
    let wall = Frame3::yaw(middle - d * 0.29 - Y * 0.14, dir_yaw(d));
    b.show_at(Mat::Wood, wall, vec3(1.31, h * 0.5, 0.29), TEAL);
    b.hull_at(wall, vec3(1.25, h * 0.5, 0.255), Surface::Wood);
    b.level.walls.push(crate::world::ClimbWall {
        center: middle,
        normal: d,
        half_w: 1.19,
        half_h: h * 0.5,
        top_exit: true,
    });
    let n = (h / 0.4).floor() as usize;
    for i in 0..n {
        let rung = lip + d * 0.09 - Y * h * ((i as f32 + 0.5) / n as f32);
        gold(b, rung - side * 1.18, rung + side * 1.18, 0.061);
    }
    for k in [-1., 1.] {
        let q = lip + side * 1.19 * k;
        beam(b, q - Y * h, q - Y * 0.11, 0.087, RED);
    }
}
pub(super) fn catch(b: &mut Builder, lip: Vec3, d: Vec3, h: f32, run: f32, half: f32) {
    let floor = lip - Y * h;
    sling(b, floor - d * 0.09, floor + d * run, half);
    ladder(b, lip, d, h);
    // Lash the canvas underneath the frame on the two banks.
    let side = Y.cross(d);
    for k in [-1., 1.] {
        for to in [0., run] {
            let q = floor + d * to + side * (half - 0.14) * k;
            let up = if to == 0. { -d } else { d };
            beam(b, q - Y * 0.1, q + Y * (h - 0.58) + up * 0.23, 0.112, CEDAR);
        }
    }
}
pub(super) fn build(b: &mut Builder) {
    catch(b, J - Z * 20.94, Z, 6.84, 8.89, 2.37);
    catch(b, N - Z * 21.64, Z, 7.61, 8.18, 3.03);
    catch(b, M - X * 14.28 + Y * 0.076, -X, 7.09, 2.57, 1.92);
    // The middle pinnacles have a narrow shaft under the cap.
    // A solid buttress closes the sling behind the last one.
    let support = Frame3::at(N - Z * 13.41 - Y * 4.14);
    let half = vec3(3.16, 3.45, 0.49);
    b.show_at(Mat::StoneDeep, support, half, Vec3::ONE);
    b.hull_at(support, half - Vec3::splat(0.051), Surface::Stone);
    let base = F + X * 14.07 - Y * 6.48;
    let end = vec3(50.49, 45.41, 174.);
    sling(b, base, end, 2.61);
    // A recall can bring the cabin home while she is still climbing.
    // The exit sits to the side, beyond its whole swept footprint.
    let lip = F + X * 14.19 + Z * 5.29;
    sling(
        b,
        base + X * 1.96 + Z * 2.49 - Y * 0.024,
        base + X * 1.96 + Z * 7.06 - Y * 0.024,
        2.01,
    );
    ladder(b, lip, X, 6.504);
    for k in [-1., 1.] {
        for (toe, h) in [(base, 6.48), (end, 9.59)] {
            let at = toe + Z * 2.53 * k;
            let delta = if toe == base { -X } else { X };
            beam(b, at, at + Y * (h - 0.58) + delta * 0.26, 0.121, CEDAR);
        }
    }
}
