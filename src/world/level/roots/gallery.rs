//! The archive has three public approaches. The brake opens a fourth
//! stair. Its inscription is divided across the three changes of direction.
use super::*;
use steps::*;
pub(super) fn build(b: &mut Builder) {
    plot(b, [-29., 22.], [180., 205.], 48., Mat::Paving);
    plot(b, [-23., -10.], [205., 220.31], 48., Mat::Stone);
    lane(
        b,
        vec3(-23., 48., 211.),
        vec3(-38., 48., 211.),
        6.262,
        Mat::PavingDeep,
    );
    arch(b, vec3(-30.717, 48., 211.), -X, Globe, BRASS);
    lane(
        b,
        vec3(0., 48., 205.),
        vec3(0., 48., 218.),
        9.242,
        Mat::Paving,
    );
    arch(b, vec3(0., 48., 212.), Z, Brake, MINT);
    flight(b, vec3(0., 48., 218.), vec3(0., 52., 226.), 8.54);
    plot(b, [-9., 8.], [226., 248.], 52., Mat::Stone);
    flight(b, vec3(8., 52., 235.), vec3(19., 59., 235.), 7.783);
    plot(b, [19., 22.81], [228.873, 241.], 59., Mat::PavingDeep);
    // A broken quarter of the frieze. The last word is seen from
    // the lip, but must be reached from the north stair.
    swing(b, vec3(27.81, 59., 235.), X);
    plot(b, [32.81, 49.62], [225.379, 244.], 59., Mat::PavingDeep);
    plot(b, [49.62, 61.], [230.207, 240.], 59., Mat::Wood);
    flight(b, vec3(53., 59., 240.), vec3(53., 66., 250.), 8.11);
    plot(b, [32., 65.], [250., 271.], 66., Mat::Paving);
    lane(
        b,
        vec3(37., 66., 250.),
        vec3(37., 66., 245.),
        8.537,
        Mat::Wood,
    );
    lane(
        b,
        vec3(32., 66., 255.),
        vec3(15., 66., 255.),
        9.01,
        Mat::Stone,
    );
    arch(b, vec3(24., 66., 255.), -X, NamesLift, BRASS);
    flight(b, vec3(15., 66., 255.), vec3(0., 74., 255.), 7.691);
    // Recess the southern retaining wall: the wave frieze occupies the
    // space below this corner, including its outer two dolphin tails.
    plot(b, [-28., -7.584], [241., 274.], 74., Mat::Paving);
    plot(b, [-7.584, 0.], [249.759, 274.], 74., Mat::Paving);
    flight(b, vec3(-28., 74., 267.), vec3(-36., 78., 267.), 6.914);
    plot(b, [-43., -36.], [258., 275.], 78., Mat::Stone);
    lane(
        b,
        vec3(-43., 78., 267.),
        vec3(-56., 78., 267.),
        9.426,
        Mat::Stone,
    );
    arch(b, vec3(-49., 78., 267.), -X, WellCap, LIME);
    plot(b, [-65., -56.], [251.3, 272.4], 78., Mat::PavingDeep);
    jump(b, vec3(-65., 78., 255.), -X, 6.188);
    flight(b, vec3(-68.18, 78., 255.), vec3(-75., 80., 255.), 7.76);
}
