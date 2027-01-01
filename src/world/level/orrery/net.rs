//! Canvas maintenance slings hung under vulnerable takeoffs. They catch
//! a short jump, but have only one climb, back to the departure bank.
use super::*;

pub(super) fn sling(b: &mut Builder, a: Vec3, c: Vec3, half: f32) {
    let d = (c - a).normalize();
    let side = Y.cross(d).normalize();
    let up = d.cross(side);
    let rot = Quat::from_mat3(&glam::Mat3::from_cols(side, up, d));
    let at = a.lerp(c, 0.5) - up * 0.102;
    let h = vec3(half, 0.102, a.distance(c) * 0.5);
    b.show_at(Mat::Wood, Frame3 { at, rot }, h, vec3(0.71, 0.56, 0.39));
    b.hull_at(
        Frame3 { at, rot },
        h - vec3(0.045, 0., 0.042),
        Surface::Wood,
    );
    let count = (a.distance(c) / 0.54).ceil() as usize;
    for i in 0..=count {
        let p = a.lerp(c, i as f32 / count as f32);
        b.buf(Mat::Wood, p)
            .tube(&[p - side * half, p + side * half], 0.033, 0.033, 6);
    }
    for i in -5i32..=5 {
        let lateral = side * (i as f32 * half / 5.);
        let r = if i.abs() == 5 { 0.064 } else { 0.023 };
        b.buf(Mat::Wood, a)
            .tube(&[a + lateral, c + lateral], r, r, 6);
    }
    for s in [-1., 1.] {
        let edge = side * s * (half - 0.14);
        b.buf(Mat::Wood, a)
            .tube(&[a + edge - up * 0.21, c + edge - up * 0.21], 0.18, 0.18, 7);
    }
}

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
