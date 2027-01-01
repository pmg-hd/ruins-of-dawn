//! Markets run at different levels on the two sides of the ravine.
//! A broad turn reveals the trade of each quarter before its mechanism.
use super::*;
use steps::*;

fn dyers(b: &mut Builder) {
    flight(b, vec3(21., 20., -10.), vec3(39., 11., -10.), 8.48);
    plot(b, [39., 48.34], [-47.94, -4.37], 11., Mat::Stone);
    lane(
        b,
        vec3(48.34, 11., -43.),
        vec3(53., 11., -43.),
        8.16,
        Mat::Stone,
    );
    plot(b, [53., 81.], [-57., -29.], 11., Mat::Paving);
    // The cloth roofs have been laid over a gallery of limestone vaults.
    // A jump across the drying courts avoid the long grass below.
    lane(
        b,
        vec3(21., 20., -18.),
        vec3(27., 20., -18.),
        5.89,
        Mat::Wood,
    );
    lane(
        b,
        vec3(24., 20., -20.945),
        vec3(24., 20., -29.),
        5.81,
        Mat::Wood,
    );
    jump(b, vec3(24., 20., -29.), -Z, 6.046);
    plot(b, [20.61, 27.81], [-46.615, -32.18], 20., Mat::Wood);
    flight(b, vec3(27.81, 20., -43.), vec3(39., 11., -43.), 6.87);
    lane(
        b,
        vec3(81., 11., -43.),
        vec3(97., 11., -43.),
        9.28,
        Mat::PavingDeep,
    );
    arch(b, vec3(88., 11., -43.), X, CanalPaddle, SKY);
    flight(b, vec3(97., 11., -43.), vec3(111., 5., -43.), 8.041);
    plot(b, [111., 141.], [-55., -38.], 5., Mat::Stone);
}
fn kites(b: &mut Builder) {
    flight(b, vec3(-21., 20., -10.), vec3(-39., 27., -10.), 9.143);
    plot(b, [-48.42, -39.], [-21., -4.63], 27., Mat::Paving);
    jump(b, vec3(-43.7, 27., -21.), -Z, 5.941);
    plot(b, [-48.16, -39.17], [-47.97, -24.18], 27., Mat::PavingDeep);
    lane(
        b,
        vec3(-48.16, 27., -43.),
        vec3(-53., 27., -43.),
        8.263,
        Mat::Stone,
    );
    plot(b, [-81., -53.], [-57., -29.], 27., Mat::Paving);
    lane(
        b,
        vec3(-81., 27., -43.),
        vec3(-97., 27., -43.),
        9.34,
        Mat::PavingDeep,
    );
    arch(b, vec3(-88., 27., -43.), -X, Duct, COPPER);
    flight(b, vec3(-97., 27., -43.), vec3(-115., 39., -43.), 7.511);
    plot(b, [-135., -115.], [-51., -36.], 39., Mat::PavingDeep);
    lane(
        b,
        vec3(-126., 39., -36.),
        vec3(-126., 39., -29.),
        7.5,
        Mat::Wood,
    );
    swing(b, vec3(-126., 39., -24.), Z);
    lane(
        b,
        vec3(-126., 39., -19.),
        vec3(-126., 39., -10.),
        7.681,
        Mat::Wood,
    );
}
pub(super) fn build(b: &mut Builder) {
    dyers(b);
    kites(b);
}
