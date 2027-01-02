//! On the last offering, follow the water from the seed to the oldest
//! branches. The camera can stay still and the scene can be skipped.
use crate::types::*;
use std::f32::consts::{PI, TAU};

pub(crate) const TREE: Vec3 = vec3(0., 0., 199.);
pub(crate) const ALTAR: Vec3 = vec3(0., 0., 189.);
const SECONDS: f32 = 7.5;
const LIGHT: Vec3 = vec3(0.36, 1.82, 1.64);
const POLLEN: Vec3 = vec3(1.92, 1.16, 0.22);

#[derive(Clone, Debug, Default)]
pub(crate) struct Bloom {
    time: Option<f32>,
}

fn ease(v: f32) -> f32 {
    let t = v.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

// The same bend drives the wooden mesh, the moving light and the shoots.
pub(crate) fn trunk(t: f32) -> Vec3 {
    TREE + vec3((t * 2.6).sin() * 1.8, t * 21. - 0.6, (t * 2.).sin() * 1.2)
}

impl Bloom {
    pub fn plant(&mut self) {
        self.time = Some(0.);
    }

    pub fn active(&self) -> bool {
        self.time.is_some()
    }

    pub fn steer(&mut self, input: &Input) -> bool {
        if self.time.is_some_and(|t| t > 0.7) && input.interact.pressed {
            self.time = Some(SECONDS);
        }
        self.active()
    }

    pub fn tick(&mut self, dt: f32, events: &mut Vec<Event>) {
        let Some(t) = self.time else { return };
        let next = t + dt;
        if t < 3.56 && next >= 3.56 {
            events.push(Event::Sfx(Sfx::Flutter, TREE));
            events.push(Event::Burst(
                Burst::Leaves,
                TREE + vec3(0., 5.6, -4.),
                Vec3::Y,
            ));
        }
        if next >= SECONDS {
            self.time = None;
            events.push(Event::RelicTaken);
        } else {
            self.time = Some(next);
        }
    }

    pub fn view(&self, camera: &mut Camera, still: bool) {
        let Some(t) = self.time else { return };
        let (eye, target, fov) = if !still && t < 2.04 {
            let k = ease(t / 2.04);
            (
                vec3(3.54 + k, 1.86 + 0.82 * k, 186.42 - 1.04 * k),
                ALTAR + vec3(0., 1.12, -0.53 + 2.4 * k),
                0.78,
            )
        } else {
            let k = if still { 1. } else { ease((t - 2.04) / 5.46) };
            (
                vec3(-7.81 - 3.3 * k, 4.6 + 3.2 * k, 171.2 - 6.5 * k),
                vec3(0., 6.38 + 5.63 * k, 197.),
                0.946,
            )
        };
        (camera.eye, camera.target, camera.fov_y) = (eye, target, fov);
    }

    // Mesh origins are at twig tips. A crown unfolds in place. The lower
    // branches leaf out first, before the one at the top of the tree.
    pub fn crown(&self, tip: Vec3) -> Option<Mat4> {
        let t = self.time.unwrap_or(SECONDS);
        let k = ease((t - 3.22 - (tip.y - 12.) * 0.128) / 1.61);
        (k > 0.01)
            .then(|| Mat4::from_scale_rotation_translation(Vec3::splat(k), Quat::IDENTITY, tip))
    }

    pub fn lights(&self, out: &mut Vec<PointLight>) {
        let Some(t) = self.time else { return };
        let k = ease((t - 1.48) / 3.15);
        let root = ALTAR.lerp(TREE, ease((t - 0.25) / 1.4));
        let pos =
            root + vec3(0., 1.4, 0.) + (trunk(k) - TREE).with_y(16.1 * k) - Vec3::Z * 3.52 * k;
        out.push(PointLight {
            pos,
            color: LIGHT.lerp(POLLEN, k) * 2.1,
            radius: 6.2 + 10. * k,
        });
    }

    pub fn air(&self, f: &mut Frame) {
        let Some(t) = self.time else { return };
        // Two streams meet at the root and spiral up the grooved bark.
        for j in [-1., 1.] {
            for i in 0..49 {
                let u = i as f32 / 48.;
                let age = t - 1.23 * u;
                let k = (age / 4.15).clamp(0., 1.);
                let along = (k / 0.36).min(1.);
                let h = ((k - 0.36) / 0.64).max(0.);
                let a = h * TAU * 1.27;
                let root = ALTAR.lerp(TREE - Vec3::Z * 2.56, along)
                    + vec3(j * (along * PI).sin() * 1.34, 1.46 - 0.9 * along, 0.);
                let up = trunk(h)
                    + vec3(
                        j * a.sin() * (2.56 - 1.4 * h),
                        1.16,
                        -a.cos() * (2.56 - 1.4 * h),
                    );
                let pos = if k < 0.36 { root } else { up };
                let fade = ease(age * 2.) * (1. - ease((age - 3.71) * 1.7)) * (1. - u * u);
                if fade > 0.01 {
                    f.particles.push(Particle {
                        pos,
                        size: 0.11 + fade * 0.18,
                        rot: 0.,
                        sprite: Sprite::Soft,
                        color: LIGHT.lerp(POLLEN, h).extend(fade),
                        additive: true,
                        stretch: Vec3::ZERO,
                    });
                }
            }
        }
        let h = crate::world::terrain::hash;
        for i in 0..118 {
            let age = t - 3.74 - h(i, 81, 3) * 2.7;
            if age < 0. {
                continue;
            }
            let a = h(i, 81, 6) * TAU;
            let r = 2. + h(i, 81, 7) * 9.4;
            let sway = age * 2.43 + a;
            let pos = TREE
                + vec3(
                    a.cos() * r + age * 0.82 + sway.sin() * 0.72,
                    13. + h(i, 81, 5) * 8.03 - age * 3.09,
                    a.sin() * r - age * 2.31 + sway.cos() * 0.37,
                );
            f.particles.push(Particle {
                pos,
                size: 0.12 + 0.17 * h(i, 81, 1),
                rot: sway,
                sprite: Sprite::Leaf,
                color: vec3(1., 0.93, 0.62)
                    .lerp(vec3(0.55, 0.98, 0.7), h(i, 81, 2))
                    .extend(ease(age * 3.)),
                additive: false,
                stretch: Vec3::ZERO,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_finished_bloom_completes_the_court() {
        for skip in [false, true] {
            let mut bloom = Bloom::default();
            let mut events = vec![];
            bloom.plant();
            let twig = vec3(4., 18., 197.);
            assert!(bloom.crown(twig).is_none());
            let press = Input {
                interact: Btn {
                    pressed: true,
                    ..Default::default()
                },
                ..Default::default()
            };
            assert!(bloom.steer(&press));
            bloom.tick(0.91, &mut events);
            assert!(bloom.active() && events.is_empty());
            if skip {
                assert!(bloom.steer(&press));
            }
            bloom.tick(0.01, &mut events);
            assert_eq!(bloom.active(), !skip);
            for _ in 0..10 {
                bloom.tick(1., &mut events);
            }
            assert!(!bloom.active());
            assert_eq!(
                events
                    .iter()
                    .filter(|e| matches!(e, Event::RelicTaken))
                    .count(),
                1
            );
            assert_eq!(
                bloom.crown(twig).unwrap().transform_point3(Vec3::ZERO),
                twig
            );
        }
    }
}
