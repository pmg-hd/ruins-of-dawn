//! The molten sea is contained inside an overturned cone. Keep the
//! underside visible from the first balcony and from the cable.
use super::*;
pub(super) const BOWL: Vec3 = vec3(-12., 7.193, 36.);
pub(super) const RADIUS: f32 = 40.819;
// Use the actual 39-sided lip, including the flat parts between radii.
pub(super) fn hot(p: Vec3) -> bool {
    let d = p - BOWL;
    if d.y.abs() > 0.284 || d.x * d.x + d.z * d.z > RADIUS * RADIUS {
        return false;
    }
    let half = PI / 39.;
    let a = d.x.atan2(d.z).rem_euclid(half * 2.) - half;
    d.with_y(0.).length() * a.cos() <= RADIUS * half.cos()
}
pub(super) fn build(b: &mut Builder) {
    let pit = BOWL;
    let mut bowl = Buf {
        tint: OXIDE,
        ..Default::default()
    };
    bowl.lathe(
        Frame3::at(pit),
        &[(42.773, -21.), (42.361, -0.856), (RADIUS, 0.), (0., 0.)],
        39,
        false,
    );
    cast(b, Mat::Magma, pit, &bowl);
    for j in 0..8 {
        let a = TAU * j as f32 / 8.;
        let q = pit + vec3(20.341 * a.cos(), 6.72, 21.633 * a.sin());
        lamp(b, q, vec3(6.259, 1.372, 0.223), 22.636);
    }
}
