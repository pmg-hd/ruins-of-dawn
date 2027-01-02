//! The end of the fight. Nobody kills the Simurgh: the storm that held it leaves, it gets up, bows to her, and keeps watch over the gate
//! of its treasury from then on.
use super::*;

/// Seconds after the last hit: the storm pours out of it, tears loose, and the bird is itself again.
pub(super) const LEAVES: f32 = 3.0;
pub(super) const WAKES: f32 = 3.5;
/// Seconds since then: it has got up, bows, takes off and lands on the gate.
const STANDS: f32 = 1.3;
const BOWS: f32 = 3.1;
const OFF: f32 = 3.3;
pub(crate) const PERCHED: f32 = 5.5;
/// Where it sits from then on, seen from the middle of its nest, and where it slept before, from the same place.
const ROOST: Vec3 = Vec3::new(18.0, 8.05, 0.0);
const SLEPT: Vec3 = Vec3::new(0.0, 7.0, 14.0);

/// How a tame bird holds itself, all 0..1.
pub(super) struct Ease {
    pub folded: f32,
    pub limp: f32,
    pub upright: f32,
    pub bow: f32,
    /// It shakes the dust off its feathers.
    pub ruffle: f32,
}

impl Simurgh {
    /// One that she has freed before.
    pub fn freed(id: u32, zone: u32, slept: Vec3, yaw: f32) -> Self {
        let mut s = Self::new(id, zone, slept, yaw);
        s.center = slept - SLEPT;
        s.pos = s.center + ROOST;
        s.yaw = -PI * 0.5;
        (s.mode, s.t, s.count, s.beat) = (Mode::Tame, PERCHED + 2.0, 3, 0.0);
        s.rig = Rig::new(&s.pose(s.center), s.pos);
        s
    }
    /// Head of the freed bird and how long it has been free, for who wants to look at it.
    pub fn released(&self) -> Option<(Vec3, f32)> {
        (self.mode == Mode::Tame).then(|| (self.rig.joint(HEAD).pos, self.t))
    }
    /// 0..1 while the storm still pours out of it.
    pub fn storm_leaving(&self) -> f32 {
        if self.mode == Mode::Dying { smooth((self.t - 0.4) / 0.9) * (1.0 - smooth((self.t - LEAVES) / 0.3)) } else { 0.0 }
    }
    /// 0..1: the flash as it tears loose.
    pub fn storm_gone(&self) -> f32 {
        match self.mode {
            Mode::Dying => smooth((self.t - LEAVES + 0.25) / 0.25),
            Mode::Tame => 1.0 - smooth(self.t / 1.6),
            _ => 0.0,
        }
    }

    pub(super) fn let_go_of_storm(&mut self, f: &mut Field) {
        if self.t < TUMBLE {
            self.drop_to(TUMBLE);
        } else if self.count == 0 {
            self.count = 1;
            f.quake(self.pos - Vec3::Y, 0.9);
            f.sfx(Sfx::HardLand, self.pos);
        }
        let heart = self.rig.joint(HEART).pos;
        let step = 1 + ((self.t - TUMBLE).max(0.0) / 0.3) as u32;
        if step > self.count && self.t < LEAVES && self.count > 0 {
            self.count = step;
            // It bucks each time a piece of the storm leaves.
            let k = [WING + 2, WING + 5, TAIL + 1, HEAD, WING + 1, WING + 4, TAIL + 3][step as usize % 7];
            let at = self.rig.joint(k).pos;
            self.rig.kick(Vec3::Y * 1.6 + flat(at - self.pos).normalize_or_zero() * 1.2);
            f.burst(Burst::Leaves, at, Vec3::Y);
            f.burst(Burst::Impact, at, Vec3::Y);
            f.sfx(Sfx::EnemyHit, at);
            f.ev.push(Event::Shake(0.2));
            f.ev.push(Event::Rumble(0.4, 0.12));
        }
        if self.t >= LEAVES && !self.hit_done {
            self.hit_done = true;
            self.rig.kick(Vec3::Y * 4.0);
            for d in [Vec3::Y, Vec3::X, Vec3::NEG_X, Vec3::Z] {
                f.burst(Burst::Magic, heart, d);
                f.burst(Burst::Sparkle, heart, d * 2.0);
            }
            f.sfx(Sfx::BossSlam, heart);
            f.sfx(Sfx::Heal, heart);
            f.quake(self.pos - Vec3::Y, 1.0);
            f.ev.push(Event::SlowMo(0.9));
            f.ev.push(Event::EnemyDied(self.id));
        }
        if self.t > WAKES {
            self.from = self.pos;
            self.go(Mode::Tame);
        }
    }

    pub(super) fn keep_watch(&mut self, f: &mut Field) {
        let roost = self.center + ROOST;
        let before = self.t - f.dt;
        let passed = |at: f32| before < at && self.t >= at;
        let (rise, bow) = (passed(0.5), passed(STANDS + 0.25));
        let (off, land) = (passed(OFF), passed(PERCHED));
        let head = self.rig.joint(HEAD).pos;
        if rise {
            f.sfx(Sfx::Flutter, self.pos);
            f.burst(Burst::Leaves, self.pos, Vec3::Y);
        }
        if bow {
            f.sfx(Sfx::Chime, head);
        }
        if off {
            self.from = self.pos;
            f.sfx(Sfx::Flutter, self.pos);
            f.burst(Burst::Dust, self.pos - Vec3::Y * 1.2, Vec3::Y);
            f.burst(Burst::Leaves, self.pos, Vec3::Y);
        }
        if land {
            f.sfx(Sfx::Flutter, roost);
            f.sfx(Sfx::Chime, roost);
            f.burst(Burst::Leaves, roost, Vec3::Y);
        }
        if self.t < OFF {
            // On its feet again, and turned to her.
            self.pos = self.from + Vec3::Y * 0.5 * smooth((self.t - 0.3) / 0.9);
            self.face(f, 2.4);
            return;
        }
        let k = ((self.t - OFF) / (PERCHED - OFF)).clamp(0.0, 1.0);
        let (from, before) = (self.from, self.pos);
        let along = smooth(k);
        self.pos = from.lerp(roost, along) + Vec3::Y * (PI * k).sin() * 2.2;
        self.vel = if k < 1.0 { (self.pos - before) / f.dt.max(1e-4) } else { Vec3::ZERO };
        if k < 0.72 {
            self.face_way(f, 5.0);
        } else {
            self.yaw = turn_towards(self.yaw, -PI * 0.5, 4.5 * f.dt);
        }
        let ease = 1.0 - (-f.dt * 4.0).exp();
        self.bank -= self.bank * ease;
        self.pitch -= self.pitch * ease;
    }

    pub(super) fn ease(&self) -> Ease {
        let t = self.t;
        let sits = smooth((t - PERCHED + 0.1) / 0.9);
        // Now and then it shakes its feathers.
        let now_and_then = smooth(((t * 0.11).fract() - 0.93) / 0.02) * sits;
        Ease {
            folded: (0.75 * smooth((t - 0.9) / 0.9) * (1.0 - smooth((t - OFF + 0.25) / 0.25))).max(sits),
            limp: 1.0 - smooth(t / 1.1),
            upright: if t < OFF { 0.55 } else { 0.25 + 0.6 * smooth((t - PERCHED + 0.6) / 0.6) },
            bow: smooth((t - STANDS) / 0.7) * (1.0 - smooth((t - BOWS + 0.5) / 0.5)),
            ruffle: (smooth((t - 0.4) / 0.2) * (1.0 - smooth((t - 1.1) / 0.3))).max(now_and_then),
        }
    }
    pub(super) fn tame_wings(&self) -> (f32, f32) {
        if (OFF - 0.15..PERCHED + 0.2).contains(&self.t) { (8.5, 0.62) } else { (0.0, 0.0) }
    }
}
