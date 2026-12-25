//! Expressions: `Face` to morph weights, fallback blinking and eye movement.
use crate::types::*;

/// The animator normally blinks for her; after this long without a blink she does it on her own.
const PATIENCE: f32 = 6.0;
const BLINK: f32 = 0.18;
/// Largest eye rotation: yaw, pitch.
const EYE_RANGE: Vec2 = vec2(0.2, 0.13);

#[derive(Default)]
pub struct Expression {
    pub weights: Vec<f32>,
    /// Yaw and pitch of the eyes, relative to the head.
    pub eyes: Vec2,
    names: Vec<String>,
    since_blink: f32,
    until_glance: f32,
    glance: Vec2,
    seed: u32,
}

impl Expression {
    pub fn new(morphs: &[Morph]) -> Self {
        Self { weights: vec![0.0; morphs.len()], names: morphs.iter().map(|m| m.name.clone()).collect(), ..Default::default() }
    }

    /// `look` is the wanted eye direction in head axes, if anything catches her attention.
    pub fn update(&mut self, dt: f32, face: &Face, look: Option<Vec3>) {
        let own = self.own_blink(dt, face.blink);
        let smiling = face.joy.clamp(0.0, 1.0);
        for (w, name) in self.weights.iter_mut().zip(&self.names) {
            let v = match name.as_str() {
                // The joyful face already closes the eyes; adding both would push the lids through the cheeks.
                "blink" => face.blink.max(own) * (1.0 - smiling),
                "joy" => face.joy,
                "angry" => face.angry,
                "sorrow" => face.sorrow,
                "surprised" => face.surprised,
                "fun" => face.fun,
                "mouth_a" => face.mouth_a,
                "mouth_o" => face.mouth_o,
                _ => 0.0,
            };
            *w = v.clamp(0.0, 1.0);
        }
        let goal = look.map_or_else(|| self.idle_glance(dt), |d| vec2(d.x.atan2(d.z), d.y.atan2(vec2(d.x, d.z).length())));
        self.eyes += (goal.clamp(-EYE_RANGE, EYE_RANGE) - self.eyes) * (1.0 - (-dt * 22.0).exp());
    }

    fn own_blink(&mut self, dt: f32, animated: f32) -> f32 {
        self.since_blink = if animated > 0.1 { 0.0 } else { self.since_blink + dt };
        let t = self.since_blink - PATIENCE;
        if t > BLINK {
            // Closer to the next one than to the last, so she blinks every 2 to 5 seconds.
            self.since_blink = 1.0 + self.random() * 3.0;
        }
        (1.0 - (t / BLINK * 2.0 - 1.0).abs()).max(0.0).sqrt()
    }

    /// Small eye movements that keep her alive when nothing asks for attention.
    fn idle_glance(&mut self, dt: f32) -> Vec2 {
        self.until_glance -= dt;
        if self.until_glance <= 0.0 {
            self.until_glance = 0.8 + self.random() * 2.4;
            self.glance = vec2(self.random() - 0.5, self.random() * 0.5 - 0.25) * 0.12;
        }
        self.glance
    }

    /// Deterministic 0..1.
    fn random(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.seed >> 8) as f32 / (1 << 24) as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn expression() -> Expression {
        let named = |n: &str| Morph { name: n.into(), deltas: vec![] };
        Expression::new(&[named("blink"), named("joy"), named("mouth_a")])
    }

    #[test]
    fn blinks_on_its_own_only_when_nobody_else_does() {
        let mut e = expression();
        let mut blinks = 0;
        for _ in 0..60 * 40 {
            let before = e.weights[0];
            e.update(1.0 / 60.0, &Face::default(), None);
            blinks += (before < 0.5 && e.weights[0] >= 0.5) as u32;
        }
        assert!((8..=22).contains(&blinks), "{blinks} blinks in 40 s");
    }

    #[test]
    fn joy_replaces_the_blink() {
        let mut e = expression();
        e.update(0.016, &Face { joy: 1.0, blink: 1.0, mouth_a: 2.0, ..Default::default() }, None);
        assert_eq!(e.weights, [0.0, 1.0, 1.0]);
    }

    #[test]
    fn eyes_stay_in_range() {
        let mut e = expression();
        for _ in 0..60 {
            e.update(0.016, &Face::default(), Some(vec3(-1.0, 1.0, -1.0)));
        }
        assert!(e.eyes.x < -0.15 && e.eyes.x >= -EYE_RANGE.x && e.eyes.y <= EYE_RANGE.y);
    }
}
