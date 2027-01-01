//! Papyrus galleries and the two-leaf bridge.
use super::*;

pub(super) fn build(b: &mut Builder) {
    tile(b, (16.5, 28.5), (86., 88.), 3.);
    stone(b, (16.41, 20.), (86.04, 87.21), 13.9, Mat::Stone);
    stone(b, (25., 28.56), (86.04, 87.21), 13.81, Mat::Stone);
    stair(b, vec3(22.5, 3., 88.), vec3(22.5, 9., 99.), 12.);
    stone(b, (15.14, 16.5), (86., 99.13), 13.27, Mat::Stone);
    stone(b, (28.5, 29.83), (86., 99.14), 13.31, Mat::Stone);
    lotus::garden(b);
    stone(b, (-42.38, -41.), (98.9, 124.28), 15.08, Mat::Stone);
    stone(b, (-41.1, 16.51), (97.73, 99.), 14.26, Mat::Stone);
    stone(b, (28.5, 30.19), (97.77, 99.), 14.54, Mat::Stone);
    stone(b, (30., 31.31), (98.94, 124.27), 16.46, Mat::StoneDeep);
    stone(b, (-41., -37.), (124., 125.07), 17.75, Mat::Stone);
    stone(b, (-25., -0.75), (124., 125.24), 18.48, Mat::Stone);
    // The east jamb has a bevel below the overhanging cornice.
    b.show(
        Mat::Stone,
        vec3(4.75, -11.23, 124.),
        vec3(30., 18.48, 125.24),
    );
    b.hull(
        vec3(4.75, -11.23, 124.051),
        vec3(29.958, 18.48, 125.24),
        Surface::Stone,
    );
    camp(b, vec3(10., 9., 111.), -X, None);
    sentry(
        b,
        vec3(-12., 9., 105.),
        vec3(-12., 9., 118.),
        SpawnKind::Sentinel,
        5,
    );
    b.item(Pickup::Medkit, vec3(1., 5.37, 118.));
    tile(b, (-37., -25.), (124., 126.), 9.);
    throat(b, vec3(-31., 9., 125.), Z, LotusWon);
    stair(b, vec3(-31., 9., 126.), vec3(-31., 21., 149.), 12.);
    stone(b, (-38.44, -37.), (124., 149.24), 26.34, Mat::Stone);
    stone(b, (-25., -23.5), (124., 149.13), 26.76, Mat::Stone);
    tile(b, (-45., -3.), (149., 179.), 21.);
    stone(b, (-45., -37.), (147.37, 149.), 27.16, Mat::Stone);
    stone(b, (-25., -21.43), (147.63, 149.), 26.93, Mat::Stone);
    // The new weight platform is higher than the old boundary.
    // Project the upper court's cornice past the last climbable stone.
    stone(b, (-14.57, -3.), (147.63, 149.), 32.21, Mat::Stone);
    nilometer::build(b);
    stone(b, (-46.32, -45.), (148.81, 179.29), 31.23, Mat::Stone);
    stone(b, (-45.16, -2.9), (179., 180.73), 32.64, Mat::Stone);
    stone(b, (-3., -1.73), (148.87, 157.), 32.16, Mat::Stone);
    stone(b, (-3., -1.73), (169., 179.05), 32.42, Mat::Stone);
    scales_bridge(b, BRIDGE, X, -Z);
    stone(b, (-3.07, 23.16), (155.71, 157.12), 25.26, Mat::StoneDeep);
    stone(b, (-3.18, 23.05), (168.89, 170.21), 25.37, Mat::StoneDeep);
    tile(b, (23., 55.), (142., 180.), 21.);
    stone(b, (55., 56.27), (141.86, 180.17), 29.64, Mat::Stone);
    stone(b, (22.81, 55.23), (180., 181.38), 28.67, Mat::Stone);
    stone(b, (21.51, 23.), (141.85, 157.), 27.18, Mat::Stone);
    stone(b, (21.48, 23.), (169., 180.12), 27.62, Mat::Stone);
    stone(b, (22.84, 38.5), (140.62, 142.), 26.08, Mat::Stone);
    stone(b, (50.5, 55.13), (140.68, 142.), 26.11, Mat::Stone);
    camp(b, vec3(41., 21., 157.), -Z, None);
    tile(b, (38.5, 50.5), (136., 142.), 21.);
    crossing(b, vec3(44.5, 21., 136.), -Z, -X);
    tile(b, (38.5, 50.5), (120., 126.), 21.);
    stair(b, vec3(44.5, 21., 120.), vec3(44.5, 8., 94.), 12.);
    tile(b, (38.5, 50.5), (86., 94.), 8.);
    stone(b, (37.13, 38.5), (86., 142.), 26.64, Mat::Stone);
    stone(b, (50.5, 51.97), (86., 142.), 26.59, Mat::Stone);
    stone(b, (38.46, 42.), (86.03, 87.15), 14.57, Mat::Stone);
    stone(b, (47., 50.57), (86.03, 87.15), 14.53, Mat::Stone);
}
