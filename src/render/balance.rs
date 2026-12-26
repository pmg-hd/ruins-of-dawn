//! Lowers the resolution when the GPU cannot keep up, and raises it again when there is time to spare.

/// Shares of the resolution that the quality asks for.
const STEPS: [f32; 4] = [1.0, 0.9, 0.8, 0.7];
/// What is aimed at: 30 frames per second.
const FRAME: f32 = 1000.0 / 30.0;

pub struct Balance {
    step: usize,
    /// Time between two frames in milliseconds, smoothed.
    frame: f32,
    /// Seconds since the last change, and how many of them it takes to go up again.
    since: f32,
    patience: f32,
}
impl Default for Balance {
    fn default() -> Self { Self { step: 0, frame: FRAME, since: 0.0, patience: 4.0 } }
}

impl Balance {
    pub fn scale(&self) -> f32 { STEPS[self.step] }

    /// `dt`: seconds since the last frame. `gpu`: milliseconds that the GPU works on one. Returns whether the resolution changes.
    pub fn update(&mut self, dt: f32, gpu: Option<f32>) -> bool {
        // Loading, or a visit to another app.
        if dt > 0.5 {
            return false;
        }
        self.since += dt;
        self.frame += (dt * 1000.0 - self.frame) * 0.08;
        let Some(gpu) = gpu.filter(|_| self.since > 1.5) else { return false };
        // An idle GPU slows its clock down, so a long time alone proves nothing: frames have to be late as well.
        let late = self.frame > FRAME * 1.08 && gpu > FRAME * 0.85;
        if late && self.step + 1 < STEPS.len() {
            // Too high again right after going up: wait longer the next time.
            self.patience = if self.since < 8.0 { (self.patience * 2.0).min(60.0) } else { self.patience };
            self.change(self.step + 1);
            return true;
        }
        if self.step > 0 && self.since > self.patience {
            let next = gpu * (STEPS[self.step - 1] / STEPS[self.step]).powi(2);
            if next < FRAME * 0.85 {
                self.change(self.step - 1);
                return true;
            }
        }
        false
    }

    fn change(&mut self, step: usize) { (self.step, self.since, self.frame) = (step, 0.0, FRAME) }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Plays for some seconds on a GPU that takes `full` milliseconds at full resolution. Returns the number of changes.
    fn play(b: &mut Balance, seconds: f32, full: f32) -> usize {
        let (mut t, mut changes) = (0.0, 0);
        while t < seconds {
            let gpu = full * b.scale().powi(2);
            let dt = gpu.max(FRAME) / 1000.0;
            changes += b.update(dt, Some(gpu)) as usize;
            t += dt;
        }
        changes
    }

    #[test]
    fn resolution_follows_the_load_and_settles() {
        let mut b = Balance::default();
        assert_eq!(play(&mut b, 20.0, 25.0), 0, "fast enough");
        play(&mut b, 20.0, 50.0);
        assert!(50.0 * b.scale().powi(2) < FRAME * 1.08, "{}", b.scale());
        assert_eq!(play(&mut b, 60.0, 50.0), 0, "stays where it is");
        play(&mut b, 60.0, 15.0);
        assert_eq!(b.scale(), 1.0);
        play(&mut b, 20.0, 500.0);
        assert_eq!(b.scale(), STEPS[STEPS.len() - 1]);
        assert!(!b.update(3.0, Some(500.0)), "a pause is no slow frame");
        assert!(!Balance::default().update(0.1, None), "nothing is known");
    }
}
