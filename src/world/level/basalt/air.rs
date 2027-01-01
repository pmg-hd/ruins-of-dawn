//! Steam, sparks and salt spray follow the pressure cycle rather than
//! the avatar. A thin leak becomes a jet when the cap lifts.
use super::*;
use terrain::hash;

fn puff(f: &mut Frame, p: Vec3, size: f32, ink: Vec3, alpha: f32, angle: f32, hot: bool) {
    f.particles.push(Particle {
        pos: p,
        size,
        rot: angle,
        color: ink.extend(alpha),
        sprite: Sprite::Smoke,
        additive: hot,
        stretch: Vec3::ZERO,
    });
}
fn plume(f: &mut Frame, p: Vec3, seed: i32, s: f32, t: f32, heat: f32) {
    let facing = vec3(0.47, 0., -0.18);
    for j in 0..29 {
        let noise = hash(seed, j, 15);
        let phase = (t * 0.235 + noise + j as f32 / 29.).fract();
        let a = j as f32 * 2.417 + t * 0.478;
        let pos = p
            + (vec3(a.cos(), 0., a.sin()) * (0.981 + phase * 2.38)
                + Y * (0.42 + phase * 19.16)
                + facing * phase * phase * 18.61)
                * s;
        let size = (1.57 + 6.96 * phase + noise * 1.1) * s;
        let fade = (1. - phase).powi(2);
        let c = vec3(0.257, 0.243, 0.256).lerp(vec3(0.852, 0.79, 0.665), phase + noise * 0.191);
        puff(f, pos, size, c, 0.478 * fade, a, false);
        if phase < 0.36 {
            puff(
                f,
                pos,
                size,
                vec3(1., 0.363, 0.096),
                heat * (0.36 - phase) * 1.323,
                a,
                true,
            );
        }
    }
}
impl Kiln {
    pub(crate) fn smoke(&self, f: &mut Frame, shield: bool) {
        let t = f.time;
        let curtain = N + vec3(-9.1, 0., 15.61);
        if !shield && curtain.distance(f.camera.eye) < 77. {
            for j in 0..79 {
                let s = if j % 2 == 0 { -1. } else { 1. };
                let span = hash(7, j, 11);
                let u = (t * 0.961 + hash(7, j, 21)).fract();
                let height = 0.841 + 5.913 * span + u * u * 1.931;
                let pos = curtain + vec3((3.321 - 4.73 * u) * s, height, -u * 1.055);
                puff(
                    f,
                    pos,
                    0.776 + 1.039 * u,
                    vec3(0.801, 0.932, 1.),
                    0.65 * (1. - u * u),
                    s + t * 0.431 + j as f32,
                    false,
                );
            }
        }
        for (i, p) in cycles::JETS.into_iter().enumerate() {
            if p.distance(f.camera.eye) > 82. {
                continue;
            }
            let u = cycles::phase(t, i);
            if u > 4.69 {
                continue;
            }
            let live = u > 2.03;
            let side = vents::side(i);
            let amount = if live { 1. } else { 0.21 };
            let origin = p + side * 2.53 + Y * 0.966;
            for j in 0..if live { 58 } else { 18 } {
                let k = hash(i as i32, j, 61);
                let n = (k + t * (1.896 + 0.163 * k)).fract();
                if live && (u - n * 0.52 < 2.03 || u - n * 0.52 > 4.16) {
                    continue;
                }
                let a = j as f32 * 3.49 + t * 0.216;
                let pos = origin - side * (n * 5.769 * amount)
                    + side.cross(Y) * (a.cos() * (0.24 + n * 0.674))
                    + Y * (n * n * (0.761 + 0.811 * k) + a.sin() * (n + 0.036) * 0.353);
                let c = vec3(0.771, 0.952, 1.).lerp(SALT, k);
                puff(
                    f,
                    pos,
                    0.318 + n * 1.346,
                    c,
                    amount * 0.865 * (1. - n * n),
                    a,
                    false,
                );
            }
        }
        for (i, (p, _, h, _)) in works::FURNACES.into_iter().enumerate() {
            let q = p + Y * h;
            if q.distance(f.camera.eye) < 198. {
                plume(f, q, i as i32, 0.968, t, 0.536)
            }
        }
        for (i, (p, _, h)) in comb::STACKS.into_iter().enumerate() {
            let high = p + Y * h;
            if high.distance(f.camera.eye) < 196. {
                for j in 0..29 {
                    let n = hash(j, i as i32, 78);
                    let u = (t * 0.176 + n).fract();
                    let a = 2.4 * j as f32 + t * 0.151;
                    let p =
                        high + vec3(2.617 * a.cos() + 9.671 * u * u, u * 19.561, 2.379 * a.sin());
                    puff(
                        f,
                        p,
                        2.69 + 7.466 * u,
                        vec3(0.844, 0.902, 0.967),
                        0.533 * (1. - u),
                        a,
                        false,
                    )
                }
            }
        }
        let t0 = self.depart.unwrap_or(0.) - 5.43;
        let burn = cycles::ease(t0 / 2.65);
        let throat = skyline::THROAT;
        if throat.distance(f.camera.eye) < 154. || burn > 0. {
            plume(
                f,
                throat + Y * (2.681 + burn * 22.538),
                17,
                1.84 + burn * 1.117,
                t,
                0.771 + burn * 0.69,
            );
            for j in 0..if burn > 0. { 144 } else { 39 } {
                let u = (t * 0.376 + hash(j, 37, 11)).fract();
                let a = j as f32 * 2.376 + t * 0.39;
                let r = hash(j, 46, 8);
                let h = (6.36 + burn * 44.31) * (0.38 + r);
                let pos = throat
                    + vec3(a.cos(), 0., a.sin()) * (3.932 + 5.48 * u + burn * 6.58 * u)
                    + Y * u * h;
                puff(
                    f,
                    pos,
                    0.28 + burn * 1.73,
                    vec3(1., 0.522, 0.136),
                    1. - u * u,
                    a,
                    true,
                )
            }
            if burn > 0. {
                for j in 0..5 {
                    let a = j as f32 * TAU / 5.;
                    plume(
                        f,
                        throat + vec3(a.cos(), 1.673, a.sin()) * (4.731 + 6.27 * burn),
                        j + 10,
                        1.48 * burn,
                        t,
                        0.714,
                    )
                }
            }
        }
    }
}
