//! The seed opens a new crown. Its heart lifts the player above the
//! ravine while the outer petals unfurl in two interleaved rings.
use super::*;

pub(super) const DURATION: f32 = 10.4;
pub(super) fn rise(t: f32) -> f32 {
    16.8 * terrain::smooth(0.8, 8.4, t)
}

pub(super) fn view(camera: &mut Camera, t: f32, reduced: bool) {
    let focus = FLOWER + Y * rise(t);
    let phase = terrain::smooth(0.52, 9.68, t);
    let orbit = if reduced { 0.58 } else { phase * 1.47 + 0.36 };
    let d = vec3(orbit.sin(), 0., orbit.cos());
    camera.eye = focus + d * (6.91 + phase * 16.9) + Y * (4.22 + phase * 11.94);
    camera.target = focus + Y * 0.82 - d * (0.24 + phase * 8.21);
    camera.fov_y = 0.89;
}

/// A folded blade, not a camera-facing card. Cross veins and a pale
/// underside carry the same profile as the ridge up the middle.
pub(super) fn blade(seed: f32, wide: f32, len: f32, dye: Vec3) -> Model {
    let mut m = Model::new();
    let cloth = buf(&mut m, Mat::Cloth);
    cloth.tint = dye;
    let shape = |u: f32, v: f32| {
        let s = 2. * u - 1.;
        let bell = (PI * (v * 0.94 + 0.017)).sin();
        let x = s * wide * bell.powf(0.76);
        let y = len
            * (v * v * 0.29 + (0.14 * seed + 0.03) * (PI * v).sin() - 0.067 * s.abs() * bell)
            + 0.096 * (10. * v + seed).sin() * s;
        vec3(x, y, len * v)
    };
    cloth.surface(14, 20, shape);
    for (i, v) in cloth.verts.iter_mut().enumerate() {
        let u = (i % 15) as f32 / 14.;
        let t = (i / 15) as f32 / 20.;
        let d = (u * 2. - 1.).abs();
        let hue = vec3(1., 0.81, 0.19).lerp(dye, terrain::smooth(0., 0.68, t));
        let rim = terrain::smooth(0.84, 1., d) * 0.65 + terrain::smooth(0.79, 1., t) * 0.34;
        let c = hue.lerp(vec3(1., 0.86, 0.76), rim)
            * (1. - 0.24 * d + 0.081 * (t * 31. - d * 11.).cos());
        for (out, k) in v.color[..3].iter_mut().zip(c.to_array()) {
            *out = (k * 255.) as u8;
        }
    }
    for (v, c) in [(0.18, 0.36), (0.36, 0.58), (0.55, 0.72), (0.72, 0.86)] {
        for s in [0.09, 0.91] {
            cloth.tint = dye * 1.21;
            cloth.tube(&[shape(0.5, v), shape(s, c)], 0.041, 0.013, 5);
        }
    }
    cloth.tint = dye * 1.27;
    let mid: Vec<_> = (0..=16)
        .map(|i| shape(0.5, i as f32 / 16.) + Y * 0.024)
        .collect();
    cloth.tube(&mid, 0.087, 0.025, 6);
    m
}

pub(super) struct Crown {
    root: usize,
    inner: usize,
    outer: usize,
}
impl Crown {
    pub(super) fn build(b: &mut Builder) -> Self {
        let mut body = Model::new();
        let f = Frame3::at(Vec3::ZERO);
        let green = buf(&mut body, Mat::Stone);
        green.tint = vec3(0.18, 0.54, 0.29);
        green.lathe(
            f,
            &[
                (0.82, -20.),
                (0.96, -4.1),
                (1.56, -2.03),
                (2.39, -0.42),
                (2.4, 0.042),
                (0., 0.042),
            ],
            24,
            true,
        );
        buf(&mut body, Mat::Trim).lathe(
            f,
            &[
                (2.2, -0.22),
                (2.42, 0.01),
                (2.16, 0.086),
                (1.88, 0.095),
                (1.76, -0.1),
            ],
            24,
            false,
        );
        for i in 0..14 {
            let a = TAU * i as f32 / 14.;
            let d = vec3(a.cos(), 0., a.sin());
            let base = d * 1.78;
            buf(&mut body, Mat::Gold).tube(
                &[base - Y * 1.24, d * 2.16 + Y * 0.11],
                0.061,
                0.056,
                6,
            );
            buf(&mut body, Mat::Ember).tube(&[d * 2.16, d * 2.16 + Y * 0.24], 0.129, 0.071, 7);
        }
        let root = b.model(body);
        let inner = b.model(blade(0.82, 1.94, 5.81, vec3(1., 0.42, 0.34)));
        let outer = b.model(blade(0.18, 2.37, 8.14, vec3(0.92, 0.19, 0.38)));
        Self { root, inner, outer }
    }
    pub(super) fn draw(
        &self,
        r: &Rain,
        f: &BTreeSet<Flag>,
        mut put: impl FnMut(usize, Vec3, Quat),
    ) {
        if !f.contains(&BronzeSeed) {
            return;
        }
        let t = r.bloom.unwrap_or(0.);
        let origin = FLOWER + Y * rise(t);
        put(self.root, origin, Quat::IDENTITY);
        if r.bloom.is_none() {
            return;
        }
        for i in 0..16 {
            let a = i as f32 * PI / 8.;
            let yaw = Quat::from_rotation_y(a);
            let radial = yaw * Z;
            let outer = i % 2 == 0;
            // The bud is tucked against the stalk below the garden.
            // Allow the centre to clear the arch before opening.
            let start = 1.73 + i as f32 * 0.033;
            let open = terrain::smooth(start, 6.83, t);
            let tip = if outer { 0.56 } else { -0.12 };
            let pitch = 1.56 + (tip - 1.56) * open + 0.038 * open * (t * 1.81 + a * 3.).sin();
            let at = origin + radial * 1.26 - Y * if outer { 1.35 } else { 0.69 };
            put(
                if outer { self.outer } else { self.inner },
                at,
                yaw * Quat::from_rotation_x(pitch),
            );
        }
    }
}

/// The final draught carries pollen out of the open blossom. No
/// camera-relative flashes or changes in exposure.
pub(super) fn pollen(frame: &mut Frame, t: f32) {
    for k in 0..218 {
        let h = |i| terrain::hash(i, k, 591);
        let age = t - 4.89 - 3.73 * h(0);
        if !(0.0..4.6).contains(&age) {
            continue;
        }
        let a = h(1) * TAU + age * 0.24;
        let rad = 2.14 + age * (1.47 + 1.81 * h(2));
        let pos = FLOWER
            + vec3(
                a.cos() * rad,
                rise(t) + age * (0.83 + h(4) * 1.6) + 0.37 * (a + age * 2.).sin(),
                a.sin() * rad,
            );
        frame.particles.push(Particle {
            pos,
            size: 0.056 + h(3) * 0.104,
            rot: a,
            color: vec4(
                1.,
                0.76 + 0.22 * h(5),
                0.39,
                terrain::smooth(0., 0.56, age) * (1. - terrain::smooth(2.8, 4.6, age)),
            ),
            sprite: Sprite::Soft,
            additive: true,
            stretch: Vec3::ZERO,
        });
    }
}
