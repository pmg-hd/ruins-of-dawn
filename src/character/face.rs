//! Expressions: `Face` to morph weights, fallback blinking and eye movement.
use crate::types::*;

/// The animator normally blinks for her; after this long without a blink she does it on her own.
const PATIENCE: f32 = 6.0;
const BLINK: f32 = 0.18;
/// Largest eye rotation: yaw, pitch.
const EYE_RANGE: Vec2 = vec2(0.2, 0.13);
/// Her irises stand close to the nose. Looking across it an eye turns less, so that its pupil stays in sight.
const ACROSS: f32 = 0.45;

#[derive(Default)]
pub struct Expression {
    pub weights: Vec<f32>,
    /// Yaw and pitch of the eyes, relative to the head.
    pub eyes: Vec2,
    /// How far the lids of her left and right eye are closed.
    shut: [f32; 2],
    names: Vec<String>,
    since_blink: f32,
    squint: f32,
    until_glance: f32,
    glance: Vec2,
    seed: u32,
}

impl Expression {
    pub fn new(morphs: &[Morph]) -> Self {
        Self { weights: vec![0.0; morphs.len()], names: morphs.iter().map(|m| m.name.clone()).collect(), ..Default::default() }
    }

    pub fn reset(&mut self) {
        self.since_blink = 0.0;
        self.squint = 0.0;
        self.until_glance = 0.0;
        self.eyes = Vec2::ZERO;
        self.shut = [0.0; 2];
        self.seed = 0;
    }

    /// React to water hitting the eyes. Open them again well before the hair dries.
    pub fn spray(&mut self, dt: f32, exposure: f32) {
        if exposure == 0.0 && self.squint == 0.0 { return }
        let goal = ((exposure - 0.08) * 1.38).clamp(0.0, 1.0);
        let rate = if goal > self.squint { 36.0 } else { 13.0 };
        self.squint += (goal - self.squint) * (1.0 - (-rate * dt).exp());
        if self.squint < 0.001 { self.squint = 0.0 }
    }

    /// `look` is the wanted eye direction in head axes, if anything catches her attention.
    pub fn update(&mut self, dt: f32, face: &Face, look: Option<Vec3>) {
        let wink = face.wink.clamp(-1.0, 1.0);
        let joy = face.joy.clamp(0.0, 1.0);
        let close = face.blink.max(self.squint);
        let blink = close.max(self.own_blink(dt, close.max(joy))).clamp(0.0, 1.0) * (1.0 - wink.abs());
        self.shut = [wink, -wink].map(|w| joy + (1.0 - joy) * (blink + w.max(0.0)));
        let open = (1.0 - joy) * (1.0 - blink - wink.abs()) / (face.angry + face.sorrow + face.surprised).max(1.0);
        let brows = 1.0 / (face.angry + face.sorrow + face.surprised + joy + face.fun + face.thoughtful).max(1.0);
        let vowels = face.mouth_a + face.mouth_i + face.mouth_u + face.mouth_e + face.mouth_o;
        let speech = 1.0 / vowels.max(1.0);
        let lips = (1.0 - vowels).max(0.0) / (face.angry + face.sorrow + face.surprised + joy + face.fun).max(1.0);
        for (w, name) in self.weights.iter_mut().zip(&self.names) {
            let v = match name.as_str() {
                // A blink or a wink moves the lids, without interrupting the brow or the mouth.
                "blink" => blink * (1.0 - joy),
                "wink_l" => wink * (1.0 - joy),
                "wink_r" => -wink * (1.0 - joy),
                "joy" => joy,
                "angry" => face.angry * open,
                "sorrow" => face.sorrow * open,
                "surprised" => face.surprised * open,
                "brow_joy" => joy * brows,
                "brow_angry" => face.angry * brows,
                "brow_sorrow" => face.sorrow * brows,
                "brow_surprised" => face.surprised * brows,
                "brow_fun" => face.fun * brows * 0.58,
                "brow_thought" => face.thoughtful * brows,
                "mouth_joy" => joy * lips,
                "mouth_angry" => face.angry * lips,
                "mouth_sorrow" => face.sorrow * lips,
                "mouth_surprised" => face.surprised * lips,
                "mouth_fun" => face.fun * lips,
                "mouth_a" => face.mouth_a * speech,
                "mouth_i" => face.mouth_i * speech,
                "mouth_u" => face.mouth_u * speech,
                "mouth_e" => face.mouth_e * speech,
                "mouth_o" => face.mouth_o * speech,
                _ => 0.0,
            };
            *w = v.clamp(0.0, 1.0);
        }
        let goal = look.map_or_else(
            || self.idle_glance(dt) + vec2(0.05, 0.03) * face.thoughtful,
            |d| vec2(d.x.atan2(d.z), d.y.atan2(vec2(d.x, d.z).length())),
        );
        self.eyes += (goal.clamp(-EYE_RANGE, EYE_RANGE) - self.eyes) * (1.0 - (-dt * 22.0).exp());
    }

    /// Yaw and pitch of her left and right eye. Behind a closed lid an eye looks ahead, or it would bulge through.
    pub fn gaze(&self) -> [Vec2; 2] {
        [(self.shut[0], 1.0), (self.shut[1], -1.0)].map(|(shut, side)| {
            let yaw = self.eyes.x * if self.eyes.x * side < 0.0 { ACROSS } else { 1.0 };
            vec2(yaw, self.eyes.y) * (1.0 - ((shut - 0.4) / 0.5).clamp(0.0, 1.0))
        })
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
    fn spray_closes_the_eyes_without_cutting_off_speech() {
        let mut e = expression();
        let f = Face { mouth_a: 0.41, ..Default::default() };
        for water in [1.0, 0.0] {
            for _ in 0..18 {
                e.spray(1.0 / 60.0, water);
                e.update(1.0 / 60.0, &f, None);
            }
            assert!((e.weights[0] - water).abs() < 0.03);
            assert_eq!(e.weights[2], 0.41);
        }
        e.spray(0.1, 1.0);
        e.reset();
        e.update(0.0, &f, None);
        assert_eq!(e.weights[0], 0.0);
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
    fn winks_close_only_one_eye_while_talking() {
        let m = super::super::model::Model::parse(crate::assets::load("kaia/kaia.bin")).unwrap();
        let mut e = Expression::new(&m.morphs);
        assert!(m.morphs.iter().all(|m| !m.deltas.is_empty()));
        for (wink, closed, open) in [(1.0, "wink_l", "wink_r"), (-1.0, "wink_r", "wink_l")] {
            let face = Face { wink, blink: 1.0, fun: 0.8, mouth_o: 0.9, mouth_i: 0.4, ..Default::default() };
            e.update(1.0 / 60.0, &face, None);
            let index = |name| m.morphs.iter().position(|m| m.name == name).unwrap();
            let w = |name| e.weights[index(name)];
            assert_eq!((w(closed), w(open), w("blink")), (1.0, 0.0, 0.0));
            assert!(w("brow_fun") > 0.0 && w("mouth_fun") == 0.0);
            assert!((w("mouth_o") + w("mouth_i") - 1.0).abs() < 1e-5);
            for &(vertex, delta, _) in &m.morphs[index(closed)].deltas {
                let x = m.verts[vertex as usize].pos[0];
                assert!(x * wink >= -0.005 || Vec3::from(delta).length() < 0.0001, "{closed} also moves x={x}");
            }
        }
    }

    #[test]
    fn closed_eyes_look_ahead() {
        let mut e = expression();
        let aside = Some(vec3(1.0, -1.0, 1.0));
        for (face, closed) in [
            (Face::default(), [false, false]),
            (Face { joy: 1.0, ..Default::default() }, [true, true]),
            (Face { blink: 1.0, ..Default::default() }, [true, true]),
            (Face { wink: 1.0, ..Default::default() }, [true, false]),
            (Face { wink: -1.0, ..Default::default() }, [false, true]),
        ] {
            (0..60).for_each(|_| e.update(0.016, &face, aside));
            assert!(e.eyes.length() > 0.2, "she keeps the target in mind");
            assert_eq!(e.gaze().map(|g| g == Vec2::ZERO), closed);
        }
    }

    #[test]
    fn eyes_stay_in_range() {
        let mut e = expression();
        for _ in 0..60 {
            e.update(0.016, &Face::default(), Some(vec3(-1.0, 1.0, -1.0)));
        }
        assert!(e.eyes.x < -0.15 && e.eyes.x >= -EYE_RANGE.x && e.eyes.y <= EYE_RANGE.y);
        // The eye that looks across her nose turns less.
        let [left, right] = e.gaze();
        assert!(right == e.eyes && left.y == right.y && left.x < 0.0 && left.x > 0.5 * right.x);
    }
}
