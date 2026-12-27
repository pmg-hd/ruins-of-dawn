//! What a guardian on watch sees and hears, and how sure it is that somebody is there.
use super::{
    Field,
    rig::smooth,
    steer::{self, angle_diff, flat},
};
use crate::{types::*, world::SpawnKind};

/// With more cover than this nobody tells her from the grass.
pub const HIDDEN: f32 = 0.5;
/// Nothing hides her at arm's length.
pub const TOUCH: f32 = 1.3;
/// From here on a guardian stops to look at what it noticed.
pub const CURIOUS: f32 = 0.35;
/// Noise makes them look; only the eyes make them sure.
const HEARSAY: f32 = 0.8;
/// How far away running and walking are heard.
const RUN_NOISE: f32 = 8.0;
const WALK_NOISE: f32 = 2.8;

/// Sudden sound that carries `reach` metres.
#[derive(Clone, Copy, Debug)]
pub struct Noise {
    pub at: Vec3,
    pub reach: f32,
}
/// What Kaia does loudly enough to turn heads.
pub fn noise(e: &Event) -> Option<Noise> {
    let Event::Sfx(s, at) = e else { return None };
    let reach = match s {
        Sfx::Shot => 24.0,
        Sfx::Blunderbuss => 32.0,
        Sfx::HardLand => 11.0,
        Sfx::ShotHit => 8.0,
        Sfx::Land => 6.5,
        Sfx::Dodge => 5.0,
        _ => return None,
    };
    Some(Noise { at: *at, reach })
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Senses {
    /// 0 = at ease, 1 = certain.
    pub suspicion: f32,
    /// Where it noticed something for the last time.
    pub place: Vec3,
    /// Seconds since then.
    pub quiet: f32,
}

/// Metres at which a guardian on watch makes out somebody who walks upright.
pub fn range(kind: SpawnKind) -> f32 {
    if kind == SpawnKind::Archer { 16.0 } else { 13.0 }
}

/// How well she can be seen from `eye` looking towards `gaze`: 0 = not at all, 1 = right in front.
pub fn sight(f: &Field, eye: Vec3, gaze: f32, range: f32) -> f32 {
    let to = f.player + Vec3::Y * if f.crouching { 0.8 } else { 1.3 } - eye;
    let reach = range * if f.crouching { 0.62 } else { 1.0 } * (1.0 - f.cover);
    let reach = reach.max(TOUCH);
    let dist = flat(to).length();
    let cone = 1.0 - smooth((angle_diff(gaze, dir_yaw(to)).abs() - 0.75) / 0.55);
    if dist > reach || to.y.abs() > 6.0 || cone <= 0.0 || !steer::visible(f.ph, eye, eye + to) {
        return 0.0;
    }
    cone * (0.25 + 0.75 * (1.0 - dist / reach))
}

impl Senses {
    /// Looks and listens for one step. Without news, doubt fades by `calm` per second.
    pub fn attend(&mut self, f: &Field, eye: Vec3, gaze: f32, range: f32, calm: f32) {
        self.quiet += f.dt;
        let clear = sight(f, eye, gaze, range);
        if clear > 0.0 {
            self.notice(f.player, self.suspicion + 1.7 * clear * f.dt);
        }
        let speed = flat(f.player_vel).length();
        let steps = if f.crouching || speed < 1.2 { 0.0 } else if speed < 3.4 { WALK_NOISE } else { RUN_NOISE };
        let near = 1.0 - f.player.distance(eye.with_y(f.player.y)) / steps.max(0.1);
        if near > 0.0 && self.suspicion < HEARSAY {
            self.notice(f.player, self.suspicion + 1.8 * near * f.dt);
        }
        for n in f.noises {
            let near = 1.0 - n.at.distance(eye) / n.reach;
            if near > 0.0 {
                self.hear(n.at, CURIOUS + 0.05 + 0.4 * near);
            }
        }
        if self.quiet > 0.7 {
            self.suspicion = (self.suspicion - calm * f.dt).max(0.0);
        }
    }
    /// Learns about `at` from a sound or from another guardian.
    pub fn hear(&mut self, at: Vec3, level: f32) {
        self.notice(at, self.suspicion.max(level.min(HEARSAY)));
    }
    fn notice(&mut self, at: Vec3, suspicion: f32) {
        *self = Self { suspicion: suspicion.min(1.0), place: at, quiet: 0.0 };
    }
}
