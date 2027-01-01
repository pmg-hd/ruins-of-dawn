//! A stepped cone in relief matches the stack of brake discs on
//! the distant spindle. Lift, cross and lower along three axes.
use super::*;
use apparatus::{Solid, moving};
use design::*;
#[derive(Default)]
pub(super) struct Stack {
    pub discs: [Solid; 3],
    claw: usize,
}
impl Stack {
    pub fn draw(&self, k: &Kiln, f: &Keys, put: &mut impl FnMut(usize, Vec3, Quat)) {
        let live = Governor::read(f);
        if let Some((ArrestCar, index)) = k.held
            && live.top(index) < 3
        {
            let p = live.at(live.top(index));
            put(self.claw, p + Y * 0.637, Quat::IDENTITY);
        }
    }
}
pub(super) fn build(b: &mut Builder, w: &mut Molds) {
    gauges::frame(b, O, 6.621, 7.761);
    solid(
        b,
        Mat::StoneDeep,
        O + vec3(0., 0.653, 8.69),
        vec3(6.078, 0.821, 2.164),
        FLINT,
    );
    let mut guide = Model::new();
    ring(
        part(&mut guide, Mat::Ember, SALT),
        Vec3::ZERO,
        Y,
        1.367,
        0.094,
        18,
    );
    w.dial.claw = b.model(guide);
    for i in 0..3 {
        let p = O + vec3((i as f32 - 1.) * 3.69, 1.443, 8.32);
        tube(b, p - Y * 0.231, p + Y * 3.18, 0.138, Mat::Trim, BRASS);
        tube(
            b,
            p + Y * 3.109,
            p + Y * 3.247,
            0.156,
            if i == 2 { Mat::Glow } else { Mat::Gold },
            SALT,
        );
        let r = 0.724 + 0.367 * i as f32;
        let mut m = Model::new();
        let c = [JADE, BRASS, OXIDE][i];
        part(&mut m, Mat::Trim, c).lathe(
            Frame3::at(Vec3::ZERO),
            &[
                (0.221, -0.338),
                (r - 0.133, -0.338),
                (r, -0.197),
                (r, 0.197),
                (r - 0.106, 0.341),
                (0.221, 0.341),
                (0.221, -0.338),
            ],
            18,
            false,
        );
        ring(part(&mut m, Mat::Gold, SALT), Y * 0.122, Y, r, 0.038, 18);
        w.dial.discs[i] = moving(b, m);
        let goal = O + vec3(3.69, 5.43 + 0.432 * (2 - i) as f32, 9.227);
        solid(b, Mat::Trim, goal, vec3(r, 0.181, 0.171), c);
        for s in [-1., 1.] {
            let q = goal + X * s * (r - 0.252) - Z * 0.186;
            ball(b.buf(Mat::Glow, q), q, 0.088);
        }
    }
    for i in -3..=3 {
        let at = O + vec3(i as f32 * 0.612 - 2.327, 5.856, 9.269);
        tube(b, at - Y * 0.548, at + Y * 0.548, 0.124, Mat::Trim, BRASS);
    }
}
