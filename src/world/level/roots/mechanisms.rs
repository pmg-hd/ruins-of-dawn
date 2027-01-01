//! Patterns are cut into stone and repeated in brass on the controls.
use super::*;
pub(super) fn carve(b: &mut Builder, p: Vec3, face: Vec3, n: usize, r: f32) {
    let mut ink = Buf {
        tint: BRASS,
        ..Default::default()
    };
    glyph(&mut ink, p, face, n, r);
    cast(b, Mat::Gold, p, &ink);
}
pub(super) fn glyph(ink: &mut Buf, p: Vec3, face: Vec3, n: usize, r: f32) {
    let x = Y.cross(face);
    let mut etch = |path: &[(f32, f32)]| {
        let line = path
            .iter()
            .map(|&(u, v)| p + (x * u + Y * v) * r)
            .collect::<Vec<_>>();
        if n == 0 {
            // These waves are also cut in relief on the moving sphere.
            ink.strut(&line, r * 0.116, r * 0.108, 7);
        } else {
            ink.tube(&line, r * 0.116, r * 0.108, 7);
        }
    };
    match n {
        0 => {
            for h in [-0.291, 0.271] {
                etch(&[
                    (-0.937, h),
                    (-0.437, h + 0.207),
                    (0.397, h - 0.217),
                    (0.917, h),
                ])
            }
        }
        1 => {
            etch(&[
                (-0.72, -0.734),
                (-0.681, 0.21),
                (-0.319, 0.547),
                (0.691, 0.817),
                (0.683, -0.279),
                (0.225, -0.622),
                (-0.72, -0.734),
            ]);
            etch(&[(-0.7, -0.7), (0.39, 0.447)])
        }
        _ => {
            etch(&[(0., -0.991), (0., 0.963)]);
            for h in [-0.581, -0.093, 0.401] {
                etch(&[(-0.601, h + 0.31), (0., h), (0.592, h + 0.31)])
            }
        }
    }
}
