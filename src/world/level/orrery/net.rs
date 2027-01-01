//! Canvas maintenance slings hung under vulnerable takeoffs. They catch
//! a short jump, but have only one climb, back to the departure bank.
use super::*;

pub(super) use super::super::craft::sling;

pub(super) fn climb(b: &mut Builder, lip: Vec3, outward: Vec3, h: f32) {
    let yaw = dir_yaw(outward);
    let mid = lip - Y * (h * 0.5);
    let post = Frame3::yaw(mid - outward * 0.26 - Y * 0.11, yaw);
    b.show_at(Mat::Wood, post, vec3(1.18, h * 0.5, 0.252), Vec3::ONE);
    b.hull_at(post, vec3(1.11, h * 0.5, 0.223), Surface::Wood);
    b.vines(mid, outward, 1.03, h * 0.5, true);
    for s in [-1., 1.] {
        let top = lip + Y.cross(outward) * s * 1.03;
        b.buf(Mat::Trim, top)
            .tube(&[top - Y * (h - 0.1), top], 0.055, 0.055, 8);
    }
}
