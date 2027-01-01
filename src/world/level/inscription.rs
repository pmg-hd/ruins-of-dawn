//! Short, optional readings. The stone has a collision volume. Kaia
//! stops on the reader's side, in front of the engraved face.
use super::{
    build::{Builder, Mat},
    shapes::Frame3,
};
use crate::{types::*, world::UseKind};

impl Builder {
    pub fn inscription(&mut self, foot: Vec3, outward: Vec3, line: &'static str) {
        let face = outward.with_y(0.).normalize();
        let side = Vec3::Y.cross(face);
        let point = |x, y, z| foot + side * x + Vec3::Y * y + face * z;
        let frame = |x, y, z| Frame3::yaw(point(x, y, z), dir_yaw(face));
        let at = point(0., 0., 0.24);
        self.usable(UseKind::Inscription(line), at, face, true);
        for (h, w, r, d, mat) in [
            (0.065, 0.68, 0.099, 0.38, Mat::StoneDeep),
            (0.23, 0.61, 0.077, 0.30, Mat::Marble),
            (0.85, 0.535, 0.552, 0.20, Mat::StoneDeep),
            (1.43, 0.574, 0.054, 0.252, Mat::Gold),
            (1.53, 0.628, 0.068, 0.28, Mat::Marble),
        ] {
            self.solid_at(mat, frame(0., h, 0.), vec3(w, r, d));
        }
        // An open book over three lines of chiselled type. The recessed
        // shadow, binding and page edges survive low contrast or no bloom.
        self.show_at(
            Mat::Rune,
            frame(0., 1., 0.21),
            vec3(0.438, 0.35, 0.022),
            Vec3::ONE,
        );
        for s in [-1., 1.] {
            let q = point(0., 1.14, 0.27);
            self.buf(Mat::Gold, foot).tube(
                &[
                    q + Vec3::Y * 0.078,
                    q + Vec3::Y * 0.116 + side * s * 0.107,
                    q + Vec3::Y * 0.12 + side * s * 0.219,
                    q - Vec3::Y * 0.038 + side * s * 0.219,
                    q - Vec3::Y * 0.055 + side * s * 0.094,
                    q - Vec3::Y * 0.094,
                ],
                0.019,
                0.015,
                6,
            );
            for h in [0.54, 1.277] {
                self.buf(Mat::Gold, foot).cylinder(
                    frame(0.48 * s, h, 0.193),
                    0.026,
                    0.038,
                    0.046,
                    8,
                );
            }
        }
        for (i, l) in [0.31, 0.265, 0.214].into_iter().enumerate() {
            let y = 0.947 - 0.087 * i as f32;
            self.show_at(
                Mat::Marble,
                frame(0., y, 0.254),
                vec3(l, 0.013, 0.011),
                vec3(0.88, 0.83, 0.69),
            );
        }
    }
}
