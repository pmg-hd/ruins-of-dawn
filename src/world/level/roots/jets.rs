//! Grated relief valves downstream of the mill and organ.
//! Warning lights, reed motion, sound and harm use the same clock.
use super::*;
use houses::{DEEP, HEAT, LIGHT};
use sculpture::{blade, oval};
const PADS: [Vec3; 2] = [vec3(-83., 54., 102.), vec3(91., 38., 129.)];
const PERIOD: f32 = 5.791;
const ACTIVE: f32 = 1.232;
const WARN: f32 = 4.518;
const RADIUS: f32 = 2.;
fn phase(t: f32, i: usize) -> f32 {
    (t + i as f32).rem_euclid(PERIOD)
}

#[derive(Default)]
pub(super) struct Vents {
    warning: [usize; 3],
    valve: [usize; 2],
    plume: [usize; 2],
}
pub(super) fn build(b: &mut Builder, w: &mut Vents) {
    for (i, p) in PADS.into_iter().enumerate() {
        let color = if i == 0 { HEAT } else { SKY };
        let mut grille = Buf {
            tint: INK,
            ..Default::default()
        };
        let mut rim = Buf {
            tint: BRASS,
            ..Default::default()
        };
        grille.lathe(
            Frame3::at(p),
            &[(1.973, -0.143), (1.859, 0.026), (0., 0.022)],
            23,
            false,
        );
        ring(&mut rim, p + Y * 0.022, Y, 1.919, 0.063, 24);
        ring(&mut rim, p + Y * 0.035, Y, 1.418, 0.027, 24);
        for k in 0..12 {
            let d = Quat::from_rotation_y(k as f32 * TAU / 12.) * X;
            let v = Y.cross(d);
            let q = p + d * 0.629 + Y * 0.063;
            blade(
                &mut rim,
                q,
                p + d * 1.719 + Y * 0.043 + v * 0.418,
                Y,
                0.208,
                0.048,
            );
        }
        cast(b, Mat::Tiles, p, &grille);
        cast(b, Mat::Trim, p, &rim);
        let mut m = Model::new();
        let iron = part(&mut m, Mat::Tiles, color);
        iron.lathe(
            Frame3::at(Vec3::ZERO),
            &[
                (0., -0.346),
                (0.636, -0.291),
                (0.877, -0.011),
                (0.698, 0.075),
                (0., 0.081),
            ],
            14,
            true,
        );
        ring(
            part(&mut m, Mat::Gold, BRASS),
            Y * 0.056,
            Y,
            0.677,
            0.047,
            15,
        );
        let gold = part(&mut m, Mat::Gold, LIME);
        for a in 0..4 {
            let d = Quat::from_rotation_y(FRAC_PI_2 * a as f32) * X;
            blade(gold, Y * 0.089, d * 0.651 + Y * 0.096, Y, 0.147, 0.053);
        }
        w.valve[i] = b.model(m);
        // The stanchions are fully outside the stamped danger circle.
        // Their sight glasses turn the same colour as the pressure band.
        for s in [-1., 1.] {
            let q = p + X * s * 3.197;
            let riser = q - Y * 1.61;
            let end = q + Y * 2.356;
            tube(b, riser, end, 0.317, Mat::Trim, DEEP);
            tube(b, q - Y * 0.116, q + Y * 0.615, 0.516, Mat::Stone, LIGHT);
            tube(
                b,
                end - Y * 0.417,
                end + Y * 0.371,
                0.412,
                Mat::Tiles,
                color,
            );
            let mut lip = Buf {
                tint: BRASS,
                ..Default::default()
            };
            for y in [0.647, 1.119, 1.873, 2.69] {
                ring(&mut lip, q + Y * y, Y, 0.361, 0.102, 10);
            }
            cast(b, Mat::Gold, q, &lip);
            let mut pipe = Buf {
                tint: color,
                ..Default::default()
            };
            let v = riser + X * s * 1.769;
            pipe.tube(
                &[q + Y, v + Y * 1.629, v - Y * 2.541, riser - Y * 5.102],
                0.294,
                0.467,
                11,
            );
            cast(b, Mat::Trim, q, &pipe)
        }
        let mut m = Model::new();
        let jet = part(&mut m, Mat::Marble, if i == 0 { LIME } else { MINT });
        for k in 0..5 {
            let d = Quat::from_rotation_y(k as f32 * TAU / 5.) * X;
            let mut path = Vec::new();
            for a in 0..10 {
                let u = a as f32 / 9.;
                let v = Quat::from_rotation_y(u * 2.927) * d;
                path.push(Y * (u * (4.929 + 0.241 * k as f32) - 0.273) + v * (0.847 + 0.511 * u));
            }
            jet.tube(&path, 0.103, 0.023, 7)
        }
        w.plume[i] = b.model(m)
    }
    for (i, &mat) in [Mat::Trim, Mat::Ember, Mat::Glow].iter().enumerate() {
        let mut m = Model::new();
        let g = part(&mut m, mat, if i == 0 { INK } else { LIME });
        ring(g, Y * 0.078, Y, 1.718, 0.049, 19);
        for s in [-1., 1.] {
            let q = X * s * 3.197;
            for j in 0..3 {
                ring(g, q + Y * (1.319 + j as f32 * 0.171), Y, 0.329, 0.063, 10);
            }
            oval(g, q + Y * 2.869, Vec3::splat(0.202), Quat::IDENTITY, 8)
        }
        w.warning[i] = b.model(m)
    }
}
impl Vents {
    pub fn draw(&self, c: &City, _t: f32, f: &Keys, put: &mut impl FnMut(usize, Vec3, Quat)) {
        for (i, p) in PADS.into_iter().enumerate() {
            let u = phase(c.time, i);
            let off = f.contains(&Brake);
            let charge = if off {
                0.
            } else if u >= WARN {
                city::ease((u - WARN) / (PERIOD - WARN))
            } else {
                1. - city::ease((u - ACTIVE) / 0.371)
            };
            let glow = if off || u >= ACTIVE && u < WARN {
                0
            } else if u >= WARN {
                1
            } else {
                2
            };
            put(self.warning[glow], p, Quat::IDENTITY);
            put(
                self.valve[i],
                p + Y * (0.053 + 0.223 * charge),
                Quat::from_rotation_y(2.784 * charge),
            );
            if glow == 2 {
                let rise = city::ease(u / 0.186) * city::ease((ACTIVE - u) / 0.228);
                put(
                    self.plume[i],
                    p - Y * (1. - rise) * 6.09,
                    Quat::from_rotation_y(u * 4.652),
                );
            }
        }
    }
}
impl City {
    pub(super) fn hazards(&mut self, t: f32, dt: f32, p: Vec3, f: &Keys, ev: &mut Vec<Event>) {
        if f.contains(&Brake) {
            return;
        }
        for (i, q) in PADS.into_iter().enumerate() {
            let u = phase(t, i);
            let dist = p.distance(q);
            if dist < 18. {
                if u >= WARN && u - WARN < dt {
                    ev.push(Event::Sfx(Sfx::Tick, q))
                }
                if u < dt {
                    ev.push(Event::Sfx(Sfx::PlateDown, q))
                }
            }
            if u < ACTIVE && dist < RADIUS && self.damage <= 0. {
                ev.push(Event::HurtPlayer {
                    amount: 0.135,
                    from: q,
                    melee: None,
                });
                ev.push(Event::Burst(
                    if i == 0 { Burst::Dust } else { Burst::Splash },
                    q,
                    Y,
                ));
                self.damage = 2.087;
            }
        }
    }
    pub(crate) fn air(&self, f: &mut Frame, keys: &Keys) {
        well::bloom(self, f);
        if keys.contains(&Brake) {
            return;
        }
        for (j, q) in PADS.into_iter().enumerate() {
            let u = phase(self.time, j);
            if (ACTIVE..WARN).contains(&u) {
                continue;
            }
            for i in 0..18 {
                let k = i as f32;
                let t = (self.time * 1.811 + k * 0.241).fract();
                let side = X * (k * 2.94).sin() * 1.237 + Z * (5.816 * k).cos() * 1.343;
                let high = if u >= ACTIVE { 0.742 } else { 6.928 };
                f.particles.push(Particle {
                    pos: q + Y * high * t + side,
                    size: 1.239,
                    rot: t * 1.548,
                    color: if j == 0 { LIME } else { MINT }.extend(0.74 * (1. - t)),
                    sprite: Sprite::Smoke,
                    additive: false,
                    stretch: Y * t,
                });
            }
        }
    }
    pub(crate) fn lights(&self, all: &mut Vec<PointLight>, f: &Keys) {
        if f.contains(&CitySeal) {
            all.push(PointLight {
                pos: DAIS + Y * 3.929 + well::offset(self.departed.unwrap_or(0.)),
                color: vec3(2.73, 1.87, 0.73),
                radius: 8.218,
            });
        }
        if f.contains(&Brake) {
            return;
        }
        for (i, p) in PADS.into_iter().enumerate() {
            let u = phase(self.time, i);
            if (ACTIVE..WARN).contains(&u) {
                continue;
            }
            all.push(PointLight {
                pos: p + Y * 1.951,
                color: if u >= WARN {
                    vec3(3.13, 1.36, 0.36)
                } else {
                    vec3(1.892, 3.91, 2.711)
                },
                radius: 5.236,
            })
        }
    }
}

#[cfg(test)]
#[test]
fn the_reed_warns_before_the_burst_and_the_brake_closes_both_vents() {
    for (i, p) in PADS.into_iter().enumerate() {
        let mut c = City::default();
        let dt = 1. / 60.;
        let mut events = Vec::new();
        let mut flags = Keys::new();
        let test = |c: &mut City, u: f32, f: &Keys, a: Vec3, ev: &mut Vec<Event>| {
            c.hazards(u - i as f32, dt, a, f, ev)
        };
        test(&mut c, WARN + 0.002, &flags, p, &mut events);
        assert!(matches!(events.as_slice(), [Event::Sfx(Sfx::Tick, _)]));
        for u in [WARN + 0.061, PERIOD - 0.005, PERIOD + ACTIVE + dt] {
            test(&mut c, u, &flags, p, &mut events);
        }
        assert_eq!(events.len(), 1);
        let burst = PERIOD + 0.391;
        test(&mut c, burst, &flags, p + Z * 2.03, &mut events);
        assert_eq!(events.len(), 1);
        for _ in 0..3 {
            test(&mut c, burst, &flags, p, &mut events)
        }
        assert_eq!(
            events
                .iter()
                .filter(|e| matches!(e, Event::HurtPlayer { .. }))
                .count(),
            1
        );
        c.damage = 0.;
        flags.insert(Brake);
        events.clear();
        test(&mut c, burst, &flags, p, &mut events);
        assert!(events.is_empty());
    }
}
