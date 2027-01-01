//! The cloth, loose snow and lateral push share a gust cycle. The
//! hanging rings sit in the lee, with one calm landing at each end.
use super::*;
pub(super) const STREAMERS: [Vec3; 6] = [
    vec3(-3.73, 11., -82.),
    vec3(-3.6, 14.2, -60.),
    vec3(60.81, 23.9, 24.81),
    vec3(61.28, 27.6, 30.),
    vec3(61.28, 29.4, 34.),
    vec3(62.3, 62.5, 201.),
];
pub(super) fn gust(t: f32) -> f32 {
    ((t * 0.96).sin() * 2.14).clamp(0., 1.)
}
pub(in crate::world::level) fn wind(p: Vec3, t: f32) -> Vec3 {
    let air = if (61.28..67.6).contains(&p.x) && (24.13..33.97).contains(&p.z) {
        10.6
    } else if p.x.abs() < 3.36 && (-86.4..-80.9).contains(&p.z) {
        5.2
    } else if (62.7..69.4).contains(&p.x) && (198.8..209.2).contains(&p.z) {
        8.27
    } else {
        0.
    };
    X * (gust(t) * air)
}
pub(super) fn strip(b: &mut Builder) -> usize {
    for p in STREAMERS {
        craftwork::beam(b, p - Y * 13.78, p + Y * 0.41, 0.137, CEDAR);
        craftwork::gold(b, p - Y * 0.17, p + Y * 0.27, 0.228);
    }
    let mut m = Model::new();
    let cloth = buf(&mut m, Mat::Cloth);
    for (i, dye) in [RED, vec3(1., 0.8, 0.21), RED].into_iter().enumerate() {
        cloth.tint = dye;
        let (a, z) = [(0., 0.72), (0.72, 0.81), (0.81, 1.)][i];
        cloth.surface(3, 10, |u, v| {
            let f = a + v * (z - a);
            vec3(
                0.19 * (f * 9.3).sin(),
                -f * (3.57 - 0.38 * (2. * u - 1.).abs()),
                (u - 0.5) * (0.98 - 0.35 * f),
            )
        });
    }
    b.model(m)
}
pub(in crate::world::level) fn weather(f: &mut Frame, flags: &BTreeSet<Flag>, c: &Choir) {
    sluice::vapour(f);
    drives::plumes(f, flags);
    let eye = f.camera.eye;
    let g = gust(f.time);
    for i in 0..320 {
        let h = |j| terrain::hash(j, i, 842);
        let phase = f.time * 0.96;
        let dx = f.time * 0.83 + 1.85 * (phase - 0.91 * phase.cos());
        let drift = vec3(
            dx + 0.4 * (phase + h(7) * 6.).cos(),
            -f.time * (0.82 + h(5)),
            f.time * 0.43,
        );
        let d = vec3(h(1), h(2), h(4)) * 30. + drift - eye;
        let d = d - (d / 30.).round() * 30.;
        if !(2.0..208.).contains(&d.length_squared()) || d.y + eye.y < 20.6 && eye.x < -76. {
            continue;
        }
        f.particles.push(Particle {
            pos: eye + d,
            size: 0.052 + h(6) * 0.081,
            rot: phase + h(8) * 4.,
            color: vec4(0.95, 0.97, 1., 0.74),
            sprite: Sprite::Soft,
            additive: false,
            stretch: X * (0.031 + g * 0.164),
        });
    }
    if flags.contains(&Thaw) || c.strike.is_some() {
        wings::flakes(f, c);
    }
}
