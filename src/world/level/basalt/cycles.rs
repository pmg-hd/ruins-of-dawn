//! Motion is derived from solved positions. The player can step away
//! during a pour or reject a camera cut without stopping the mechanism.
use super::*;
use design::*;

pub(super) const JETS: [Vec3; 6] = [
    vec3(-30., 6., -120.),
    vec3(32., 9., -66.),
    vec3(127.74, 38., 0.),
    vec3(-70.53, 24., 31.914),
    vec3(-67., 36., 59.),
    vec3(-88., 36., 72.),
];
pub(super) fn phase(t: f32, i: usize) -> f32 {
    (t + i as f32 * 3.291).rem_euclid(8.41)
}
pub(super) fn ease(u: f32) -> f32 {
    let s = u.clamp(0., 1.);
    s * s * (3. - 2. * s)
}
pub(super) fn brake_pos(k: &Kiln, f: &Keys, j: usize) -> Vec3 {
    let p = Governor::read(f).at(j);
    let Some((disc, from, t)) = k.brake else {
        return p;
    };
    if j != disc {
        return p;
    }
    let high = O.y + 5.341;
    if t < 0.31 {
        from.lerp(from.with_y(high), ease(t / 0.31))
    } else if t < 0.84 {
        from.with_y(high)
            .lerp(p.with_y(high), ease((t - 0.31) / 0.53))
    } else {
        p.with_y(high).lerp(p, ease((t - 0.84) / 0.33))
    }
}
impl Kiln {
    pub(crate) fn tick(&mut self, t: f32, dt: f32, p: Vec3, f: &Keys, ev: &mut Vec<Event>) {
        self.hold = (self.hold - dt).max(0.);
        self.cooldown = (self.cooldown - dt).max(0.);
        self.wrong = (self.wrong - dt).max(0.);
        if f.contains(&RibSocket) {
            self.recall(p, dt, ev);
        }
        if f.contains(&RibReady) {
            self.feed = (self.feed + 0.193 * dt).min(1.);
        }
        self.flow = self
            .flow
            .and_then(|(i, a, b, t)| (t + dt < 1.35).then_some((i, a, b, t + dt)));
        self.brake = self
            .brake
            .and_then(|(i, p, t)| (t + dt < 1.17).then_some((i, p, t + dt)));
        self.turned = self
            .turned
            .and_then(|(i, j, t)| (t + dt < 0.81).then_some((i, j, t + dt)));
        self.bad = self.bad.and_then(|(q, t)| (t > dt).then_some((q, t - dt)));
        self.poured = self
            .poured
            .and_then(|(n, t)| (t + dt < 1.92).then_some((n, t + dt)));
        if let Some((key, _)) = self.held {
            let center = match key {
                SaltFlap => K,
                EvenHead => G,
                _ => O,
            };
            if p.distance(center) > 14. {
                self.held = None;
            }
        }
        if let Some(u) = self.casting {
            let old = self.chimes();
            self.casting = Some((u + dt).min(PERIOD * 3. + 0.1));
            for _ in old..self.chimes() {
                ev.push(Event::Sfx(Sfx::Bell, E));
                ev.push(Event::Rumble(0.19, 0.15));
            }
        }
        if let Some(u) = self.depart {
            let v = u + dt;
            for (mark, snd) in [
                (0.24, Sfx::Lever),
                (1.3, Sfx::BlockPush),
                (3.07, Sfx::GrappleRelease),
                (5.44, Sfx::HardLand),
                (7.82, Sfx::Bell),
                (12.26, Sfx::BlockPush),
                (13.85, Sfx::Relic),
            ] {
                if u < mark && v >= mark {
                    ev.push(Event::Sfx(snd, H + skyline::offset(v)));
                    ev.push(Event::Rumble(0.16, 0.25));
                }
            }
            self.depart = (v < skyline::TIME).then_some(v);
            if self.depart.is_none() {
                ev.push(Event::RelicTaken);
            }
            return;
        }
        if self.cooldown <= 0. && landscape::hot(p) {
            self.cooldown = 0.94;
            ev.push(Event::HurtPlayer {
                amount: 1.,
                from: p - Y,
                melee: None,
            });
            ev.push(Event::Burst(Burst::Dust, p, Y));
        }
        for (i, q) in JETS.into_iter().enumerate() {
            if p.distance(q) > 14. {
                continue;
            }
            let u = phase(t, i);
            if u < dt {
                ev.push(Event::Sfx(Sfx::Slip, q));
            }
            if (2.03..4.16).contains(&u) {
                if (u * 11.).fract() < dt * 11. {
                    ev.push(Event::Burst(
                        if i < 2 { Burst::Splash } else { Burst::Dust },
                        q,
                        Y,
                    ));
                }
                if p.distance(q) < 2.51 && self.cooldown <= 0. {
                    ev.push(Event::HurtPlayer {
                        amount: 0.14,
                        from: q,
                        melee: None,
                    });
                    self.cooldown = 2.24;
                }
            }
        }
    }
}
pub(crate) fn objective(f: &Keys, checkpoint: u32) -> &'static str {
    let done = |key| f.contains(&key);
    if !done(Pumice) {
        return "objective.basalt";
    }
    if !done(HeaderTank) && (done(RibCart) || matches!(checkpoint, 3 | 4)) {
        return if done(SaltFlap) {
            "objective.basalt_fill"
        } else {
            "objective.basalt_salt"
        };
    }
    if !done(RibCart) && (done(HeaderTank) || matches!(checkpoint, 5 | 6)) {
        return if done(HammerLock) {
            "objective.basalt_send"
        } else {
            "objective.basalt_bell"
        };
    }
    if !done(RibCart) || !done(HeaderTank) {
        return "objective.basalt_two";
    }
    if !done(RibSocket) {
        return "objective.basalt_guides";
    }
    if !done(GlassCast) {
        return [
            "objective.basalt_plates",
            "objective.basalt_second",
            "objective.basalt_third",
        ][stage(f)];
    }
    if !done(SprayShield) {
        return "objective.basalt_baffle";
    }
    if !done(VentOpen) {
        return if !done(SeaValve) {
            "objective.basalt_sea"
        } else if !done(EvenHead) {
            "objective.basalt_balance"
        } else {
            "objective.basalt_close"
        };
    }
    if !done(ArrestCar) {
        return "objective.basalt_brakes";
    }
    if !done(BlackLens) {
        return "objective.basalt_lens";
    }
    "objective.basalt_home"
}
