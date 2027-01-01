//! Windward shutters sit at the foot of the chimney. The vane at the
//! opposite height is reached around its back, above the cage.
use super::*;
use steps::*;
pub(super) fn build(b: &mut Builder) {
    plot(b, [-141., -111.], [-10., 18.], 39., Mat::Paving);
    flight(b, vec3(-141., 39., -4.), vec3(-153., 45., -4.), 7.841);
    plot(b, [-162.673, -153.], [-8.463, 5.], 45., Mat::Stone);
    plot(b, [-162., -134.], [5., 21.], 45., Mat::PavingDeep);
    arch(b, vec3(-138., 39., -4.), -X, Inlet, COPPER);
    lane(
        b,
        vec3(-139.421, 45., 21.),
        vec3(-139.421, 45., 26.),
        8.34,
        Mat::Wood,
    );
    swing(b, vec3(-139.421, 45., 31.), Z);
    plot(b, [-152., -135.], [36., 51.], 45., Mat::PavingDeep);
    lane(
        b,
        vec3(-135., 45., 43.),
        vec3(-118., 45., 43.),
        9.31,
        Mat::Paving,
    );
    arch(b, vec3(-128., 45., 43.), X, Fan, BRASS);
    plot(b, [-118., -109.], [38.31, 48.], 45., Mat::Stone);
    flight(b, vec3(-113.48, 45., 48.), vec3(-113.48, 54., 63.), 7.78);
    plot(b, [-141., -118.], [52., 82.], 54., Mat::Stone);
    plot(b, [-118., -107.62], [63., 81.8], 54., Mat::Stone);
    lane(
        b,
        vec3(-107.62, 54., 69.),
        vec3(-88., 54., 69.),
        9.14,
        Mat::Wood,
    );
    arch(b, vec3(-99., 54., 69.), X, WindPath, COPPER);
    plot(b, [-88., -77.616], [59.71, 91.], 54., Mat::PavingDeep);
    jump(b, vec3(-83., 54., 91.), Z, 5.978);
    lane(
        b,
        vec3(-83., 54., 94.18),
        vec3(-83., 54., 110.),
        6.93,
        Mat::Wood,
    );
    swing(b, vec3(-83., 54., 115.), Z);
    plot(b, [-98.456, -78.612], [120., 134.], 54., Mat::Paving);
    // A descent through a second set of kites leads to the book vault.
    flight(b, vec3(-94., 54., 134.), vec3(-94., 48., 148.), 7.81);
    plot(b, [-100., -70.644], [148., 161.], 48., Mat::Stone);
    lane(
        b,
        vec3(-75., 48., 161.),
        vec3(-75., 48., 171.),
        7.711,
        Mat::PavingDeep,
    );
    jump(b, vec3(-75., 48., 171.), Z, 6.43);
    plot(b, [-80., -68.412], [174.18, 202.713], 48., Mat::Paving);
    lane(
        b,
        vec3(-68.412, 48., 196.),
        vec3(-54., 48., 196.),
        7.12,
        Mat::Wood,
    );
    swing(b, vec3(-49., 48., 196.), X);
    lane(
        b,
        vec3(-44., 48., 196.),
        vec3(-29., 48., 196.),
        7.742,
        Mat::Stone,
    );
}
