//! A circuit in three terraces around the sun boat's stepped sanctuary.
use super::*;
pub(super) fn build(b: &mut Builder) {
    tile(b, (86., 99.), (76., 88.), 3.);
    stone(b, (86.05, 87.41), (75.98, 80.), 13.89, Mat::Stone);
    stone(b, (86.04, 87.28), (84., 88.11), 14.07, Mat::Stone);
    stair(b, vec3(99., 3., 82.), vec3(125., 16., 82.), 12.);
    tile(b, (125., 135.), (76., 88.), 16.);
    for (z, n) in [(75.19, Z), (88.72, -Z)] {
        for (a, c, open) in [
            (vec3(86., 3., z), vec3(99., 3., z), false),
            (vec3(99., 3., z), vec3(125., 16., z), false),
            (vec3(125., 16., z), vec3(134.73, 16., z), true),
        ] {
            citadel::parapet(b, a, c, n, if n == Z { 0.81 } else { 0.72 }, open);
        }
    }
    tile(b, (135., 178.), (61., 110.), 16.);
    stone(b, (133.63, 135.), (61., 76.), 23.62, Mat::Stone);
    stone(b, (133.64, 135.), (88., 110.), 23.36, Mat::Stone);
    stone(b, (134.84, 178.26), (59.41, 61.), 22.13, Mat::Stone);
    stone(b, (178., 179.42), (60.82, 110.36), 22.89, Mat::Stone);
    stone(b, (134.86, 149.), (110., 111.38), 23.85, Mat::Stone);
    stone(b, (161., 178.11), (110., 111.51), 23.73, Mat::Stone);
    camp(b, vec3(138., 16., 82.), X, None);
    sentry(
        b,
        vec3(164., 16., 78.),
        vec3(164., 16., 96.),
        SpawnKind::Archer,
        13,
    );
    sentry(
        b,
        vec3(155., 16., 101.54),
        vec3(155., 16., 89.736),
        SpawnKind::Sentinel,
        143,
    );
    b.item(Pickup::Medkit, vec3(142., 16.56, 71.));
    tile(b, (149., 161.), (110., 113.), 16.);
    broken(b, vec3(155., 16., 113.), Z, X, true);
    tile(b, (149., 161.), (139., 158.), 16.);
    stone(b, (161., 162.43), (109.89, 158.15), 22.36, Mat::Stone);
    stair(b, vec3(149., 16., 152.), vec3(117., 32., 152.), 12.);
    citadel::parapet(
        b,
        vec3(112.11, 32., 145.23),
        vec3(124., 32., 145.23),
        Z,
        0.77,
        true,
    );
    citadel::parapet(
        b,
        vec3(124., 28.51, 145.23),
        vec3(130.14, 25.46, 145.23),
        Z,
        0.77,
        false,
    );
    citadel::parapet(
        b,
        vec3(133.68, 23.661, 145.23),
        vec3(149.14, 16., 145.23),
        Z,
        0.77,
        false,
    );
    riggers::build(b);
    citadel::parapet(
        b,
        vec3(117., 32., 158.79),
        vec3(149., 16., 158.79),
        -Z,
        0.79,
        false,
    );
    stone(b, (149., 161.), (158., 159.58), 22.45, Mat::Stone);
    tile(b, (91., 117.), (146., 170.), 32.);
    stone(b, (89.48, 91.), (145.84, 170.33), 37.18, Mat::Stone);
    stone(b, (90.85, 117.15), (170., 171.54), 37.27, Mat::Stone);
    stone(b, (117., 118.34), (158., 170.31), 38.51, Mat::Stone);
    stone(b, (91., 100.), (144.64, 146.), 36.95, Mat::Stone);
    camp(b, vec3(111., 32., 152.), -X, None);
    eclipse::altar(b);
    throat(b, vec3(106., 32., 147.5), -Z, PyramidWon);
    stair(b, vec3(106., 32., 146.), vec3(106., 5., 100.), 12.);
    citadel::parapet(
        b,
        vec3(99.31, 5., 100.15),
        vec3(99.31, 32., 146.),
        X,
        0.81,
        false,
    );
    citadel::parapet(
        b,
        vec3(112.71, 5., 100.),
        vec3(112.71, 32., 145.03),
        -X,
        0.71,
        false,
    );
    stone(b, (112., 113.42), (89.93, 100.), 12.28, Mat::Stone);
    tile(b, (86., 112.), (89.37, 100.), 5.);
    stone(b, (86., 100.), (100., 101.46), 14.87, Mat::Stone);
    stone(b, (86.01, 87.48), (89.17, 91.), 16.61, Mat::Stone);
    stone(b, (86.03, 87.41), (97., 100.), 15.33, Mat::Stone);
}
