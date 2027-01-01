//! The wadi. From the saddle only the headdress is visible. Her path
//! descends below the aqueduct before climbing back along its crown.
use super::*;
pub(super) fn build(b: &mut Builder) {
    tile(b, (-24., -14.), (26., 41.), 0.);
    stone(b, (-15.1, -13.97), (25.9, 31.01), 10.83, Mat::Rock);
    stone(b, (-15.1, -13.97), (36.98, 41.04), 10.81, Mat::Rock);
    stair(b, vec3(-24., 0., 33.5), vec3(-37., -3., 33.5), 15.);
    stone(b, (-37.06, -14.86), (24.71, 26.), 6.5, Mat::Rock);
    stone(b, (-49., -14.91), (41., 42.57), 5.21, Mat::Rock);
    tile(b, (-49., -37.), (21., 41.), -3.);
    stone(b, (-50.49, -49.), (-6.84, 41.23), 2.71, Mat::Rock);
    stone(b, (-37., -35.64), (-7., 26.13), 6.47, Mat::Rock);
    broken(b, vec3(-43., -3., 21.), -Z, -X, false);
    tile(b, (-49., -37.), (-7., -5.), -3.);
    tile(b, (-90., -37.), (-34., -7.), -3.);
    camp(b, vec3(-48., -3., -17.), -X, None);
    stone(b, (-37., -35.33), (-34.13, -6.83), 9.41, Mat::Rock);
    stone(b, (-90.36, -36.71), (-35.91, -34.), 12.31, Mat::Rock);
    stone(b, (-92., -90.), (-34.31, -6.84), 11.81, Mat::Rock);
    stone(b, (-72., -48.92), (-7., -5.47), 8.41, Mat::Rock);
    stone(b, (-90.23, -84.), (-7., -5.47), 9.58, Mat::Rock);
    crane::build(b);
    sentry(
        b,
        vec3(-60., -3., -14.),
        vec3(-60., -3., -26.),
        SpawnKind::Sentinel,
        1,
    );
    b.item(Pickup::Medkit, vec3(-49., -2.45, -26.));
    tile(b, (-84., -72.), (-7., -3.), -3.);
    throat(b, vec3(-78., -3., -5.83), Z, WadiWon);
    stair(b, vec3(-78., -3., -3.), vec3(-78., 6., 14.), 12.);
    tile(b, (-84., -72.), (14., 20.), 6.);
    crossing(b, vec3(-78., 6., 20.), Z, X);
    tile(b, (-84., -72.), (30., 42.), 6.);
    stone(b, (-85.52, -84.), (-7.22, 42.34), 17.4, Mat::Rock);
    stone(b, (-72.15, -70.46), (-7.22, 42.15), 11.87, Mat::Rock);
    tile(b, (-88., -37.), (42., 72.), 6.);
    stone(b, (-89.48, -88.), (41.91, 72.36), 18.71, Mat::Stone);
    stone(b, (-88.25, -84.), (40.61, 42.), 14.04, Mat::Stone);
    stone(b, (-72., -37.), (40.99, 42.), 13.39, Mat::Stone);
    stone(b, (-88.1, -36.87), (72., 73.71), 21.63, Mat::Stone);
    stone(b, (-37., -35.54), (41.72, 52.), 13.61, Mat::Stone);
    stone(b, (-37., -35.54), (64., 72.14), 17.34, Mat::Stone);
    camp(b, vec3(-66., 6., 58.), X, None);
    pad(b, SphinxWon, Z);
    sentry(
        b,
        vec3(-49., 6., 49.),
        vec3(-49., 6., 66.),
        SpawnKind::Archer,
        3,
    );
    tile(b, (-37., -31.), (52., 64.), 6.);
    stair(b, vec3(-31., 6., 58.), vec3(-21., 3., 58.), 12.);
    tile(b, (-21., -11.), (52., 64.), 3.);
    for (z, a) in [(52., -1.), (64., 1.)] {
        stone(
            b,
            (-37.15, -10.8),
            ordered(z, z + a * 1.31),
            11.61,
            Mat::Stone,
        );
    }
    stone(b, (-12.1, -10.96), (51.89, 55.01), 13.65, Mat::Stone);
    stone(b, (-12.1, -10.96), (60., 64.03), 13.71, Mat::Stone);
    throat(b, vec3(-34., 6., 58.), X, SphinxWon);
}
