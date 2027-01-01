//! The broken stair, forum and two entrances to the nursery.
use super::*;
use steps::*;
pub(super) fn build(b: &mut Builder) {
    plot(b, [-14.3, 15.1], [-95., -63.], 31., Mat::Paving);
    jump(b, vec3(0., 31., -63.), Z, 6.23);
    plot(b, [-11.7, 6.1], [-59.82, -50.], 31., Mat::PavingDeep);
    jump(b, vec3(-6.32, 31., -50.), Z, 6.364);
    plot(b, [-11., -1.66], [-46.82, -43.], 31., Mat::Stone);
    flight(b, vec3(-6.32, 31., -43.), vec3(-6.32, 20., -21.), 8.56);
    pad(b, B, 21., 21., Mat::Paving);
    // The service balconies are offset from the three streets.
    plot(b, [-34.81, -21.], [11.22, 21.], 20., Mat::Stone);
    plot(b, [21., 42.73], [11.37, 21.], 20., Mat::Stone);
    // Two paths end at opposite sides of the cradle. The upper stair is
    // unbroken. In the shade the procession crosses two missing steps.
    flight(b, vec3(14.443, 20., 21.), vec3(14.443, 32., 44.), 7.34);
    lane(
        b,
        vec3(14.443, 32., 44.),
        vec3(14.443, 32., 54.),
        7.161,
        Mat::Wood,
    );
    flight(b, vec3(-14.531, 20., 21.), vec3(-14.531, 26., 32.), 7.64);
    lane(
        b,
        vec3(-14.531, 26., 32.),
        vec3(-14.531, 26., 36.),
        7.13,
        Mat::PavingDeep,
    );
    jump(b, vec3(-14.531, 26., 36.), Z, 5.788);
    lane(
        b,
        vec3(-14.531, 26., 39.18),
        vec3(-14.531, 26., 42.),
        7.11,
        Mat::Wood,
    );
    flight(b, vec3(-14.531, 26., 42.), vec3(-14.531, 32., 54.), 7.37);
    plot(b, [-18.62, 18.68], [54., 80.], 32., Mat::PavingDeep);
}
