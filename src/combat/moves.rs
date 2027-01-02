//! What Kaia can do with her fists and feet, and how the blows follow each other. The clips come from `brawl()` in tools/build_anims.py.
use crate::types::Strike;
use std::f32::consts::{PI, TAU};

/// The button of a link.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Limb {
    Fist,
    Foot,
}
impl Limb {
    fn letter(self) -> char {
        if self == Limb::Fist { 'P' } else { 'K' }
    }
}

/// In the order of `AnimInput::combo`, see `anim::blow`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Move {
    // Single blows that lead on to the next one.
    Rise,
    Round,
    Jab,
    Cross,
    Hook,
    Elbow,
    Knee,
    // Endings.
    Heel,
    Uppercut,
    Thrust,
    Sweep,
    Palms,
    Axe,
    BackFist,
    Flash,
    Hammer,
    // Across a gap, to somebody behind her, and after turning a weapon aside.
    LeapPunch,
    LeapKick,
    Mule,
    Counter,
    PointBlank,
    Tempest,
    // From the air, and the states that strike on their own.
    Crash,
    Slide,
    Flying,
    Dive,
    // Only the way there.
    Roll,
    WheelLeft,
    WheelRight,
    Under,
}
/// Added to `AnimInput::combo`: the same clip with left and right exchanged. It also starts a repeated move anew.
pub const MIRROR: u8 = 0x80;

/// Seconds count from the start of the move at its normal pace.
pub struct Blow {
    /// Moments of contact.
    pub beats: &'static [f32],
    /// Earliest moment the next one can start.
    pub chain: f32,
    /// She has her legs back. The clip goes on if nobody asks for anything.
    pub end: f32,
    pub damage: f32,
    /// From her axis to the surface of a target, and half the angle that it covers.
    pub reach: f32,
    pub arc: f32,
    /// Height of the contact above her feet.
    pub height: f32,
    pub how: Strike,
    /// Several at once.
    pub wide: bool,
    /// Whoever stands this close is thrown off balance by the blow on the floor.
    pub ring: f32,
    /// Trail in the air: tilt in degrees, which way it turns, and size.
    pub trail: (f32, f32, f32),
}
const fn blow(beats: &'static [f32], chain: f32, end: f32, damage: f32, reach: f32, arc: f32, height: f32, how: Strike, trail: (f32, f32, f32)) -> Blow {
    Blow { beats, chain, end, damage, reach, arc, height, how, wide: false, ring: 0.0, trail }
}
impl Blow {
    const fn wide(mut self) -> Self {
        self.wide = true;
        self
    }
    const fn ring(mut self, radius: f32) -> Self {
        (self.ring, self.wide) = (radius, true);
        self
    }
    pub fn contact(&self) -> f32 {
        self.beats.first().copied().unwrap_or(f32::MAX)
    }
    /// It ends something: the camera, the sound and the time feel it.
    pub fn heavy(&self) -> bool {
        self.damage >= 24.0
    }
}

static BLOWS: [Blow; Move::COUNT] = {
    use Strike::*;
    [
        blow(&[0.18], 0.32, 0.44, 15.0, 1.7, 1.2, 0.95, Belly, (-62.0, 0.3, 1.08)).wide(),
        blow(&[0.21], 0.38, 0.50, 18.0, 1.8, 1.2, 1.15, Head, (30.0, 1.0, 1.25)).wide(),
        blow(&[0.10], 0.20, 0.32, 9.0, 1.55, 1.0, 1.38, Head, (0.0, -0.4, 0.62)),
        blow(&[0.133], 0.25, 0.38, 12.0, 1.6, 1.0, 1.36, Head, (8.0, 0.5, 0.72)),
        blow(&[0.167], 0.30, 0.42, 15.0, 1.5, 1.3, 1.42, Head, (-6.0, -1.0, 0.86)),
        blow(&[0.133], 0.27, 0.40, 17.0, 1.45, 1.1, 1.40, Head, (-4.0, 1.0, 0.80)),
        blow(&[0.167], 0.29, 0.42, 17.0, 1.45, 1.0, 1.02, Belly, (-78.0, 0.3, 0.84)),
        // K K K: a circle of the heel.
        blow(&[0.38], 0.56, 0.70, 34.0, 2.1, 2.2, 0.95, Spin, (-20.0, -1.0, 1.5)).wide(),
        // P P P P: into the air.
        blow(&[0.233], 0.52, 0.64, 30.0, 1.6, 1.1, 1.35, Launch, (-86.0, 0.5, 1.15)),
        // P P P K and K P P K: away from her, into others and off ledges.
        blow(&[0.267], 0.50, 0.64, 30.0, 1.95, 0.8, 1.06, Shove, (78.0, 0.2, 1.12)),
        // P P K: off their feet, all around her.
        blow(&[0.27], 0.54, 0.68, 22.0, 1.95, PI, 0.30, Legs, (3.0, 1.0, 1.55)).wide(),
        // P K P: through a shield.
        blow(&[0.217], 0.40, 0.54, 26.0, 1.65, 1.0, 1.24, Break, (0.0, 0.1, 1.05)),
        // P K K: down on whoever lies there.
        blow(&[0.40], 0.58, 0.70, 36.0, 1.75, 0.9, 0.95, Slam, (88.0, 1.0, 1.35)),
        // K K P: round on her heel, and nobody knows where they are.
        blow(&[0.29], 0.46, 0.58, 26.0, 1.75, 1.9, 1.48, Spin, (-3.0, -1.0, 1.25)).wide(),
        // K P K: over backwards and out of the crowd.
        blow(&[0.22], 0.68, 0.78, 30.0, 1.65, 0.9, 1.10, Launch, (-88.0, 0.8, 1.45)),
        // A pause and P: both fists on the floor.
        blow(&[0.45], 0.68, 0.80, 42.0, 1.75, 1.0, 0.80, Slam, (90.0, 1.0, 1.30)).ring(2.7),
        blow(&[0.367], 0.50, 0.64, 22.0, 1.7, 1.0, 1.38, Head, (6.0, 0.6, 1.05)),
        blow(&[0.367], 0.56, 0.70, 28.0, 1.9, 1.0, 1.05, Shove, (64.0, 0.3, 1.2)),
        blow(&[0.20], 0.38, 0.50, 26.0, 1.9, 1.0, 1.02, Shove, (80.0, 0.2, 1.15)),
        blow(&[0.15], 0.34, 0.49, 44.0, 2.0, 1.35, 1.26, Break, (27.0, -1.0, 1.26)).wide(),
        // The pistols in the middle of it all: `Combat::shoot_close` deals the damage.
        blow(&[0.167, 0.30], 0.40, 0.52, 0.0, 0.0, 0.0, 1.3, Head, (0.0, 0.0, 0.0)),
        // Both buttons once the counter has earned it.
        blow(&[0.30, 0.60, 0.90], 1.10, 1.22, 34.0, 2.6, PI, 0.95, Launch, (-8.0, 1.0, 1.9)).ring(3.8),
        blow(&[0.01], 0.34, 0.46, 30.0, 1.5, PI, 0.60, Slam, (2.0, 1.0, 1.8)).ring(2.6),
        blow(&[0.08], 0.24, 0.39, 22.0, 1.2, 1.1, 0.24, Legs, (4.0, 1.0, 1.18)).wide(),
        blow(&[0.10], 0.43, 0.34, 30.0, 1.45, 1.0, 0.79, Shove, (-35.0, 1.0, 1.18)).wide(),
        blow(&[0.14], 0.60, 0.60, 20.0, 1.30, 1.2, 0.60, Slam, (-80.0, 0.5, 1.0)).wide(),
        blow(&[], 0.40, 0.44, 0.0, 0.0, 0.0, 0.0, Head, (0.0, 0.0, 0.0)),
        blow(&[], 0.42, 0.46, 0.0, 0.0, 0.0, 0.0, Head, (0.0, 0.0, 0.0)),
        blow(&[], 0.42, 0.46, 0.0, 0.0, 0.0, 0.0, Head, (0.0, 0.0, 0.0)),
        // Feet first below a raised shield.
        blow(&[0.28], 0.42, 0.52, 20.0, 1.55, 1.1, 0.24, Legs, (4.0, 1.0, 1.18)).wide(),
    ]
};

/// What follows what. Longer than this nothing goes on: the next press starts anew.
const TREE: [(&str, Move); 18] = [
    ("P", Move::Jab),
    ("PP", Move::Cross),
    ("PPP", Move::Hook),
    ("PPPP", Move::Uppercut),
    ("PPPK", Move::Thrust),
    ("PPK", Move::Sweep),
    ("PK", Move::Knee),
    ("PKP", Move::Palms),
    ("PKK", Move::Axe),
    ("K", Move::Rise),
    ("KK", Move::Round),
    ("KKK", Move::Heel),
    ("KKP", Move::BackFist),
    ("KP", Move::Elbow),
    ("KPK", Move::Flash),
    ("KPP", Move::Hook),
    ("KPPP", Move::Uppercut),
    ("KPPK", Move::Thrust),
];

/// The links so far, as letters of `TREE`.
pub type Trail = &'static str;

/// The blow for a press after `trail`, and what the trail is from then on.
pub fn follow(trail: Trail, limb: Limb) -> (Move, Trail) {
    let next = |trail: &str| TREE.iter().find(|(k, _)| k.len() == trail.len() + 1 && k.starts_with(trail) && k.ends_with(limb.letter())).map(|&(k, m)| (m, k));
    next(trail).or_else(|| next("")).unwrap_or((Move::Jab, "P"))
}
/// A blow from outside the tree counts as its first link.
pub fn opened(limb: Limb) -> Trail {
    if limb == Limb::Fist { "P" } else { "K" }
}

impl Move {
    pub const COUNT: usize = Move::Under as usize + 1;
    pub const ALL: [Move; Move::COUNT] = {
        use Move::*;
        [
            Rise, Round, Jab, Cross, Hook, Elbow, Knee, Heel, Uppercut, Thrust, Sweep, Palms, Axe, BackFist, Flash, Hammer, LeapPunch, LeapKick, Mule,
            Counter, PointBlank, Tempest, Crash, Slide, Flying, Dive, Roll, WheelLeft, WheelRight, Under,
        ]
    };
    /// From `AnimInput::combo`.
    pub fn of(combo: u8) -> Move {
        Self::ALL[(combo & !MIRROR) as usize % Self::COUNT]
    }
    pub fn blow(self) -> &'static Blow {
        &BLOWS[self as usize]
    }
    /// It covers the whole way to the target by itself, until its contact.
    pub fn leaps(self) -> bool {
        matches!(self, Move::LeapPunch | Move::LeapKick | Move::Under) || self.approaches()
    }
    /// Brings her there, and the blow is still to come.
    pub fn approaches(self) -> bool {
        matches!(self, Move::Roll | Move::WheelLeft | Move::WheelRight)
    }
    /// Goes on for as long as its state does.
    pub fn sweeping(self) -> bool {
        matches!(self, Move::Slide | Move::Flying | Move::Dive)
    }
    /// How far her body is turned from the direction of the blow.
    pub fn turned(self) -> f32 {
        match self {
            Move::Mule => PI,
            Move::WheelLeft => -TAU / 4.0,
            Move::WheelRight => TAU / 4.0,
            _ => 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn chain(keys: &str) -> Vec<Move> {
        let mut trail = "";
        keys.chars().map(|c| {
            let (m, t) = follow(trail, if c == 'P' { Limb::Fist } else { Limb::Foot });
            trail = t;
            m
        }).collect()
    }

    #[test]
    fn every_chain_ends_in_its_own_way() {
        use Move::*;
        for (keys, end) in [
            ("PPPP", Uppercut), ("PPPK", Thrust), ("PPK", Sweep), ("PKP", Palms), ("PKK", Axe), ("KKK", Heel), ("KKP", BackFist), ("KPK", Flash), ("KPPK", Thrust),
        ] {
            let all = chain(keys);
            assert_eq!(all.last(), Some(&end), "{keys}");
            assert!(end.blow().heavy() || end == Sweep, "{keys}");
            assert!(all[..all.len() - 1].iter().all(|m| !m.blow().heavy()), "{keys} {all:?}");
            // Whatever comes next begins a new chain.
            assert_eq!(chain(&format!("{keys}P")).last(), Some(&Jab), "{keys}");
            assert_eq!(chain(&format!("{keys}K")).last(), Some(&Rise), "{keys}");
        }
        let hows: BTreeSet<_> = [Uppercut, Thrust, Sweep, Palms, Axe, Heel].iter().map(|m| format!("{:?}", m.blow().how)).collect();
        assert_eq!(hows.len(), 6, "each of them is good for something else: {hows:?}");
    }

    #[test]
    fn the_table_is_in_order() {
        for (k, m) in Move::ALL.iter().enumerate() {
            assert_eq!(*m as usize, k);
            assert_eq!(Move::of(k as u8 | MIRROR), *m);
            let b = m.blow();
            assert!(b.beats.windows(2).all(|w| w[0] < w[1]), "{m:?}");
            assert!(m.sweeping() || b.beats.iter().all(|t| *t < b.chain) && b.chain <= b.end, "{m:?}");
        }
    }
}
