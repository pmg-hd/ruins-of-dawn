//! Kaia's action voice: picks a recorded take for what she is doing, without repeating herself or nagging.
use crate::{assets, types::*};
use std::sync::LazyLock;

/// A take ready to play.
#[derive(Clone, Copy, Debug)]
pub struct Line {
    /// Mono at 48 kHz.
    pub pcm: &'static [f32],
    /// Playback speed; also shifts the pitch.
    pub rate: f32,
    pub gain: f32,
}

/// How one kind of action sounds.
struct Cue {
    takes: &'static [&'static str],
    /// Chance of making a sound at all: speaking on every jump gets tiring.
    chance: f32,
    /// A line only cuts off another of lower priority.
    priority: u8,
    /// Silence kept after the line, in seconds.
    rest: f32,
}
const fn cue(takes: &'static [&'static str], chance: f32, priority: u8, rest: f32) -> Cue { Cue { takes, chance, priority, rest } }

static JUMP: Cue = cue(&["jump_1", "jump_2", "jump_3"], 0.6, 1, 0.5);
static GRAB: Cue = cue(&["effort_1", "jump_3", "effort_2"], 0.7, 1, 0.6);
static CLIMB: Cue = cue(&["effort_1", "effort_2", "effort_3"], 0.35, 0, 1.4);
static ATTACK: Cue = cue(&["attack_1", "attack_2", "attack_3"], 0.9, 2, 0.05);
static DODGE: Cue = cue(&["attack_1", "jump_1", "jump_2"], 0.55, 2, 0.4);
static HARD_LAND: Cue = cue(&["effort_3", "hurt_2"], 1.0, 3, 0.4);
static SLIP: Cue = cue(&["fall_1", "fall_2"], 1.0, 3, 0.4);
static HURT: Cue = cue(&["hurt_1", "hurt_2", "hurt_3"], 1.0, 4, 0.2);
static HEAL: Cue = cue(&["heal_1", "heal_2", "heal_3"], 0.8, 1, 0.6);
static DEATH: Cue = cue(&["death_1", "death_2"], 1.0, 5, 3.0);
#[cfg(test)]
static ALL: [&Cue; 10] = [&JUMP, &GRAB, &CLIMB, &ATTACK, &DODGE, &HARD_LAND, &SLIP, &HURT, &HEAL, &DEATH];

fn cue_for(s: Sfx) -> Option<&'static Cue> {
    Some(match s {
        Sfx::Jump => &JUMP,
        Sfx::LedgeGrab => &GRAB,
        Sfx::Climb => &CLIMB,
        Sfx::MeleeSwing => &ATTACK,
        Sfx::Dodge => &DODGE,
        Sfx::HardLand => &HARD_LAND,
        Sfx::Slip => &SLIP,
        Sfx::Hurt => &HURT,
        Sfx::Heal => &HEAL,
        Sfx::Death => &DEATH,
        _ => return None,
    })
}

/// Kaia makes her sounds within an arm and a leg of `Player::pos`.
const REACH: f32 = 2.4;
/// Guardians swing their fists with the same event from up close: only a swing from her own chest is hers.
const OWN_SWING: f32 = 0.6;

#[derive(Default)]
pub struct Voice {
    /// Seconds until the current line and its pause end.
    busy: f32,
    priority: u8,
    last: &'static str,
    seed: u32,
}

impl Voice {
    pub fn update(&mut self, dt: f32) { self.busy = (self.busy - dt).max(0.0) }

    /// What Kaia lets out when `s` happens at `at`, if anything.
    pub fn react(&mut self, s: Sfx, at: Vec3, kaia: Vec3) -> Option<Line> {
        let cue = cue_for(s)?;
        let near = if s == Sfx::MeleeSwing { (at - kaia).with_y(0.0).length() < OWN_SWING } else { at.distance(kaia) < REACH };
        let taken = self.busy > 0.0 && cue.priority <= self.priority;
        if taken || !near || self.random() >= cue.chance { return None }
        let fresh: Vec<_> = cue.takes.iter().filter(|t| **t != self.last).collect();
        let take = *fresh[(self.random() * fresh.len() as f32) as usize];
        let pcm = pcm(take);
        let rate = 0.97 + 0.06 * self.random();
        self.last = take;
        self.priority = cue.priority;
        self.busy = pcm.len() as f32 / 48_000.0 / rate + cue.rest;
        Some(Line { pcm, rate, gain: 0.85 + 0.15 * self.random() })
    }

    /// Deterministic, in 0..1.
    fn random(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.seed >> 8) as f32 / 16_777_216.0
    }
}

static TAKES: LazyLock<Vec<(&'static str, Vec<f32>)>> = LazyLock::new(|| {
    ["jump_1", "jump_2", "jump_3", "attack_1", "attack_2", "attack_3", "hurt_1", "hurt_2", "hurt_3", "heal_1", "heal_2", "heal_3",
        "effort_1", "effort_2", "effort_3", "fall_1", "fall_2", "death_1", "death_2"]
        .map(|n| (n, decode(assets::load(&format!("voice/{n}.wav"))))).into()
});

/// Decodes every take, so the first shout does not stall a frame.
pub fn preload() { LazyLock::force(&TAKES); }

fn pcm(name: &str) -> &'static [f32] { TAKES.iter().find(|(n, _)| *n == name).map_or(&[], |(_, p)| p) }

/// Reads the 16-bit mono WAV files written by `tools/build_voice.py`.
fn decode(wav: &[u8]) -> Vec<f32> {
    let mut chunks = wav.get(12..).unwrap_or_default();
    while chunks.len() >= 8 {
        let (head, body) = chunks.split_at(8);
        let len = (u32::from_le_bytes([head[4], head[5], head[6], head[7]]) as usize).min(body.len());
        if &head[..4] == b"data" { return body[..len].chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]]) as f32 / 32768.0).collect() }
        chunks = &body[(len + len % 2).min(body.len())..];
    }
    vec![]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_take_decodes() {
        for name in ALL.iter().flat_map(|c| c.takes) {
            let p = pcm(name);
            let peak = p.iter().fold(0.0f32, |m, s| m.max(s.abs()));
            assert!((4_800..72_000).contains(&p.len()), "{name}: {} samples", p.len());
            assert!((0.2..0.95).contains(&peak), "{name}: peak {peak}");
        }
    }
    #[test]
    fn never_repeats_a_take() {
        let mut v = Voice::default();
        let mut last = "";
        for _ in 0..200 {
            v.update(5.0);
            assert!(v.react(Sfx::Hurt, Vec3::ZERO, Vec3::ZERO).is_some());
            assert_ne!(v.last, last);
            last = v.last;
        }
    }
    #[test]
    fn pain_interrupts_effort_but_not_the_reverse() {
        let mut v = Voice::default();
        while v.react(Sfx::Climb, Vec3::ZERO, Vec3::ZERO).is_none() {}
        assert!(v.react(Sfx::Hurt, Vec3::ZERO, Vec3::ZERO).is_some());
        assert!((0..50).all(|_| v.react(Sfx::Jump, Vec3::ZERO, Vec3::ZERO).is_none()));
    }
    #[test]
    fn stays_quiet_on_some_jumps_and_for_other_fighters() {
        let mut v = Voice::default();
        let spoken = (0..300).filter(|_| { v.update(5.0); v.react(Sfx::Jump, Vec3::ZERO, Vec3::ZERO).is_some() }).count();
        assert!((130..230).contains(&spoken), "{spoken} of 300");
        v.update(5.0);
        assert!((0..50).all(|_| v.react(Sfx::MeleeSwing, vec3(1.2, 1.1, 0.0), Vec3::ZERO).is_none()));
    }
}
