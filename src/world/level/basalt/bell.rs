//! Two scale beams in front of the trip hammer. The teeth on the tail are
//! half as far apart and carry two white blocks. Each brass tooth
//! on the long arm carries a double billet or the single green one.
//! The green lead screw moves one single block on *both* beams.
use super::*;
use apparatus::{Solid, moving};
use design::*;
#[derive(Default)]
pub(super) struct Hammer {
    pub arms: [Solid; 2],
    billet: [usize; 3],
    bolt: usize,
}
fn axle(i: usize) -> Vec3 {
    L + vec3(1.13, 3.02 + 4.11 * i as f32, 8.322)
}
fn offset(v: u8, j: usize) -> f32 {
    (notch(v, j) as f32 + 1.) * 0.924
}
fn action(k: &Kiln, f: &Keys, j: usize) -> f32 {
    let v = offset(yoke(f), j);
    if let Some((HammerLock, s, u)) = k.turned
        && s == j
    {
        let from = if v < 0.9241 { 3.696 } else { v - 0.924 };
        return from + (v - from) * cycles::ease(u / 0.787);
    }
    v
}
pub(super) fn tilt(k: &Kiln, f: &Keys, i: usize) -> (Vec3, Quat) {
    let torque = (2. * action(k, f, i * 2) + action(k, f, 1)) / 0.924 - [9., 11.][i];
    let angle = torque.clamp(-4., 4.) * 0.052;
    (axle(i), Quat::from_rotation_z(angle))
}
impl Hammer {
    pub fn draw(&self, k: &Kiln, f: &Keys, put: &mut impl FnMut(usize, Vec3, Quat)) {
        for i in 0..2 {
            let (u, q) = tilt(k, f, i);
            for j in [i * 2, 1] {
                let t = action(k, f, j);
                let p = u + q * vec3(
                    -t - if j == 1 { 0. } else { 0.262 },
                    if j == 1 { -0.631 } else { 0.637 },
                    -0.452,
                );
                put(self.billet[j], p, q);
                if j != 1 {
                    put(self.billet[j], p + q * X * 0.524, q)
                }
            }
            if moment(yoke(f))[i] == 0 {
                put(self.bolt, u + X * 4.757 - Z * 0.686, Quat::IDENTITY);
            }
        }
    }
}
pub(super) fn build(b: &mut Builder, w: &mut Molds) {
    gauges::frame(b, L, 7.77, 9.861);
    for i in 0..2 {
        let q = axle(i);
        let mut beam = Model::new();
        box_at(
            &mut beam,
            Mat::Trim,
            -X * 0.38,
            vec3(5.793, 0.192, 0.228),
            vec3(0.71, 0.421, 0.128),
        );
        for j in 1..=4 {
            let p = -X * (0.924 * j as f32) - Z * 0.187;
            box_at(&mut beam, Mat::Trim, p, vec3(0.081, 0.29, 0.104), INK);
        }
        let n = 9 + i * 2;
        for j in 1..=n {
            let p = X * (j as f32 * 0.462) - Z * 0.21;
            box_at(
                &mut beam,
                Mat::Trim,
                p,
                vec3(0.084, if j % 5 == 0 { 0.412 } else { 0.237 }, 0.112),
                INK,
            );
        }
        // Fixed mass and the key that lines up with the stationary slot.
        let p = X * (n as f32 * 0.462) + Y * 0.637;
        for t in [-0.262, 0.262] {
            box_at(
                &mut beam,
                Mat::Marble,
                p + X * t,
                vec3(0.242, 0.458, 0.248),
                SALT,
            );
        }
        box_at(
            &mut beam,
            Mat::Trim,
            X * 5.29,
            vec3(0.717, 0.101, 0.092),
            SALT,
        );
        w.bell.arms[i] = moving(b, beam);
        for s in [-1., 1.] {
            let pin = q + vec3(s * 5.925, 0., -0.198);
            for sign in [-1., 1.] {
                let p = pin + Y * sign * 0.391;
                solid(b, Mat::Trim, p, vec3(0.498, 0.177, 0.226), SALT);
                rod(
                    b,
                    Mat::Glow,
                    p - Y * sign * 0.146 - X * 0.41 - Z * 0.219,
                    p - Y * sign * 0.146 + X * 0.41 - Z * 0.219,
                    0.047,
                    JADE,
                );
            }
        }
        tube(b, q + Z * 1.341, q - Z * 0.516, 0.294, Mat::Trim, OXIDE);
        tube(b, q - Z * 0.497, q - Z * 0.661, 0.392, Mat::Gold, SALT);
        lamp(
            b,
            q - Z * 2.75 + X * 1.151,
            vec3(0.791, 0.739, 0.622),
            6.472,
        );
    }
    for (i, dye) in controls::DYES[..3].iter().enumerate() {
        w.bell.billet[i] = gauges::marker(b, Mat::Cloth, vec3(0.242, 0.458, 0.248), *dye);
    }
    w.bell.bolt = gauges::marker(b, Mat::Glow, vec3(0.321, 0.172, 0.097), JADE);
    let center = L + Z * 12.72 + Y * 14.135;
    for k in [-1., 1.] {
        let side = center + X * 6.14 * k;
        tube(
            b,
            side.with_y(L.y - 1.),
            side + Y * 6.,
            0.897,
            Mat::StoneDeep,
            FLINT,
        );
        tube(
            b,
            side - Y * 3.46,
            side + Y * 4.617,
            0.568,
            Mat::Trim,
            OXIDE,
        );
        girder(
            b,
            side + Y * 0.135,
            center + Y * 5.,
            0.423,
            0.651,
            Mat::Trim,
            OXIDE,
        );
        let q = center + X * k * 2.832;
        tube(b, q - Y * 4.432, q + Y * 6.297, 0.162, Mat::Gold, SALT);
    }
    girder(
        b,
        center - X * 7.487 + Y * 5.354,
        center + X * 7.487 + Y * 5.354,
        0.528,
        0.696,
        Mat::Trim,
        BRASS,
    );
    let mut hammer = Model::new();
    box_at(
        &mut hammer,
        Mat::StoneDeep,
        Vec3::ZERO,
        vec3(3.493, 1.485, 1.372),
        FLINT,
    );
    for k in [-1., 1.] {
        box_at(
            &mut hammer,
            Mat::Trim,
            X * k * 2.832,
            vec3(0.517, 1.627, 1.431),
            BRASS,
        );
    }
    heights::moving(
        b,
        hammer,
        center - Y * 2.01,
        vec3(3.482, 1.454, 1.332),
        Quat::IDENTITY,
        Y * 4.073,
        HammerLock,
    );
}
