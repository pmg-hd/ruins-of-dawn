//! Pressure shakes the cap for two seconds before the hot jet crosses
//! the road. Quieter vents near the first quay teach the rhythm.
use super::*;
use apparatus::{Solid, moving};
use cycles::{JETS, phase};
#[derive(Default)]
pub(super) struct Steam {
    pub caps: [Solid; 6],
    hot: usize,
}
pub(super) fn side(i: usize) -> Vec3 {
    [X, -X, -Z, -Z, X, -Z][i]
}
fn foot(i: usize) -> Vec3 {
    JETS[i] + side(i) * 2.734
}
pub(super) fn cap(t: f32, i: usize) -> Vec3 {
    let u = phase(t, i);
    let rise = if u < 2.03 {
        0.184 * (t * 22.).sin().abs()
    } else if u < 4.16 {
        1.024
    } else {
        0.
    };
    foot(i) + Y * (0.764 + rise)
}
impl Steam {
    pub fn draw(&self, t: f32, put: &mut impl FnMut(usize, Vec3, Quat)) {
        for i in 0..JETS.len() {
            let u = phase(t, i);
            if u < 2.03 {
                put(self.hot, foot(i) + Y * 0.591, Quat::IDENTITY);
            }
        }
    }
}
pub(super) fn build(b: &mut Builder, w: &mut Molds) {
    let mut live = Model::new();
    ring(
        part(&mut live, Mat::Ember, FLAME),
        Vec3::ZERO,
        Y,
        0.823,
        0.105,
        14,
    );
    w.vents.hot = b.model(live);
    for i in 0..JETS.len() {
        let p = foot(i);
        let mut g = Buf {
            tint: FLINT,
            ..Default::default()
        };
        g.lathe(
            Frame3::at(p),
            &[
                (1.005, -0.223),
                (0.896, 0.322),
                (0.873, 0.592),
                (0.551, 0.614),
                (0.534, 0.063),
                (0., 0.052),
            ],
            12,
            false,
        );
        cast(b, Mat::StoneDeep, p, &g);
        for k in [-1., 1.] {
            let q = p + Y.cross(side(i)) * k * 0.979;
            tube(b, q - Y * 0.295, q + Y * 2.017, 0.128, Mat::Trim, BRASS);
        }
        let mut m = Model::new();
        part(&mut m, Mat::Trim, OXIDE).lathe(
            Frame3::at(Vec3::ZERO),
            &[
                (0., -0.156),
                (0.808, -0.147),
                (0.813, 0.191),
                (0.346, 0.387),
                (0., 0.442),
            ],
            10,
            false,
        );
        ring(
            part(&mut m, Mat::Trim, BRASS),
            Y * 0.159,
            Y,
            0.804,
            0.074,
            12,
        );
        w.vents.caps[i] = moving(b, m);
        if i >= 2 {
            lamp(b, p + Y * 1.767, vec3(3.691, 0.576, 0.192), 5.23);
        }
    }
}
