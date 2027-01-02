use super::*;
pub(super) const MILL_SUN: Vec3 = vec3(-117., 22., 95.);
pub(super) const VIOLET_SUN: Vec3 = vec3(-18.1, 29., 204.);
pub(super) fn build(b: &mut Builder) {
    let edge = F - X * 10.5 - Z * 4.;
    stair(b, edge, edge - X * 7.6 - Y * 4., 3.06, Mat::Wood);
    pier(b, edge - X * 7.6 - Y * 4., VIOLET_SUN, 3.36, None);
    slab(b, VIOLET_SUN - Y * 0.12, 3.15, 2.46, 1.67, Mat::StoneDeep);
    for (i, (p, r)) in [
        (GLADE - X * 4.57 + Z * 1.25, 2.16),
        (GLADE + X * 2.45 + Z * 2.61, 1.46),
        (B - X * 6.41 - Z * 9., 3.61),
        (B + X * 7.18 - Z * 4.21, 2.42),
        (C + X * 5.1 + Z * 5.61, 2.12),
        (J - Z * 4.32, 3.44),
        (M + Z * 6.37, 4.46),
        (E + X * 8. - Z * 3., 2.87),
        (VIOLET_SUN - X * 2.23, 2.54),
    ]
    .into_iter()
    .enumerate()
    {
        tuft(b, p - Y * 0.12, r, i as i32 * 42);
        orchid(b, p, r * 0.67, vec3(1., 0.24, 0.21), i as i32 * 92);
    }
}
