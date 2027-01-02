//! Everything the one-shot player can start, and how it sits in the mix.
use crate::types::Sfx;

pub const ALL: [Sfx; 61] = [
    Sfx::StepGrass,
    Sfx::StepStone,
    Sfx::Jump,
    Sfx::Land,
    Sfx::HardLand,
    Sfx::LedgeGrab,
    Sfx::Climb,
    Sfx::Slip,
    Sfx::Dodge,
    Sfx::Shot,
    Sfx::ShotHit,
    Sfx::MeleeSwing,
    Sfx::MeleeHit,
    Sfx::Grapple,
    Sfx::GrappleRelease,
    Sfx::Hurt,
    Sfx::Death,
    Sfx::Heal,
    Sfx::EnemyAlert,
    Sfx::EnemyShot,
    Sfx::EnemyStep,
    Sfx::EnemyHit,
    Sfx::EnemyDie,
    Sfx::BossRoar,
    Sfx::BossSlam,
    Sfx::Lever,
    Sfx::PlateDown,
    Sfx::BlockPush,
    Sfx::DoorOpen,
    Sfx::Gem,
    Sfx::Relic,
    Sfx::Checkpoint,
    Sfx::UiMove,
    Sfx::UiAccept,
    Sfx::UiBack,
    Sfx::DialogueTick,
    Sfx::Flutter,
    Sfx::Rustle,
    Sfx::Tick,
    Sfx::Spikes,
    Sfx::ManAlert,
    Sfx::ManHurt,
    Sfx::ManDown,
    Sfx::Gunshot,
    Sfx::Bark,
    Sfx::Growl,
    Sfx::Yelp,
    Sfx::Blunderbuss,
    Sfx::Bell,
    Sfx::Chirp,
    Sfx::Splat,
    Sfx::Spring,
    Sfx::Shatter,
    Sfx::Splinter,
    Sfx::Chime,
    Sfx::HookBite,
    Sfx::PlateRattle,
    Sfx::PlateBend,
    Sfx::PlateTear,
    Sfx::PlateFall,
    Sfx::PlateClank,
];

/// Everything the one-shot player can start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
    Game(Sfx),
    Bird,
    Drip,
}
pub const CUES: usize = ALL.len() + 2;

/// How a cue sits in the mix.
#[derive(Clone, Copy, Debug)]
pub struct Mix {
    pub gain: f32,
    /// Distance in metres at which it starts to fade; `None` plays centred at full level.
    pub reach: Option<f32>,
    pub reverb: f32,
    /// 0..1: how far the music steps back.
    pub duck: f32,
    /// Random pitch variation in cents.
    pub wander: f32,
}

impl Cue {
    pub fn index(self) -> usize {
        match self {
            Cue::Game(s) => s as usize,
            Cue::Bird => ALL.len(),
            Cue::Drip => ALL.len() + 1,
        }
    }
    pub fn all() -> impl Iterator<Item = Cue> {
        ALL.into_iter().map(Cue::Game).chain([Cue::Bird, Cue::Drip])
    }

    pub fn mix(self) -> Mix {
        let world = |gain: f32, reach: f32| Mix { gain, reach: Some(reach), reverb: 1.0, duck: 0.0, wander: 60.0 };
        let screen = |gain: f32| Mix { gain, reach: None, reverb: 0.5, duck: 0.0, wander: 0.0 };
        let Cue::Game(s) = self else {
            return match self {
                Cue::Bird => Mix { reverb: 2.5, wander: 150.0, ..world(0.09, 30.0) },
                _ => Mix { reverb: 2.2, wander: 300.0, ..world(0.12, 30.0) },
            };
        };
        match s {
            Sfx::StepGrass => Mix { ..world(0.17, 6.0) },
            Sfx::StepStone => Mix { ..world(0.20, 6.0) },
            Sfx::Jump => world(0.30, 7.0),
            Sfx::Land => world(0.42, 7.0),
            Sfx::HardLand => Mix { duck: 0.35, ..world(0.80, 9.0) },
            Sfx::LedgeGrab => world(0.45, 7.0),
            Sfx::Climb => world(0.30, 6.0),
            Sfx::Slip => world(0.40, 7.0),
            Sfx::Dodge => world(0.42, 7.0),
            Sfx::Shot => Mix { wander: 45.0, ..world(0.62, 10.0) },
            Sfx::ShotHit => Mix { wander: 120.0, ..world(0.50, 12.0) },
            Sfx::MeleeSwing => world(0.40, 7.0),
            Sfx::MeleeHit => Mix { duck: 0.15, ..world(0.78, 9.0) },
            Sfx::Grapple => world(0.58, 10.0),
            Sfx::GrappleRelease => world(0.40, 8.0),
            Sfx::Hurt => Mix { duck: 0.35, ..world(0.68, 10.0) },
            Sfx::Death => Mix { duck: 0.7, wander: 0.0, ..screen(0.80) },
            Sfx::Heal => Mix { reverb: 0.8, ..screen(0.48) },
            Sfx::EnemyAlert => world(0.55, 14.0),
            Sfx::EnemyShot => world(0.52, 13.0),
            Sfx::EnemyStep => world(0.50, 14.0),
            Sfx::EnemyHit => world(0.52, 12.0),
            Sfx::EnemyDie => Mix { duck: 0.3, ..world(0.85, 15.0) },
            Sfx::BossRoar => Mix { duck: 0.65, ..world(0.90, 40.0) },
            Sfx::BossSlam => Mix { duck: 0.65, ..world(1.90, 35.0) },
            Sfx::Lever => world(0.55, 9.0),
            Sfx::PlateDown => world(0.62, 11.0),
            Sfx::BlockPush => world(0.52, 9.0),
            Sfx::DoorOpen => Mix { duck: 0.3, ..world(0.85, 20.0) },
            Sfx::Bell => Mix { reverb: 0.85, wander: 12.0, ..world(0.59, 24.0) },
            Sfx::Gem => Mix { reverb: 0.8, ..screen(0.40) },
            Sfx::Relic => Mix { duck: 0.55, reverb: 1.0, ..screen(0.80) },
            Sfx::Checkpoint => Mix { reverb: 0.9, ..screen(0.45) },
            Sfx::UiMove => screen(0.14),
            Sfx::UiAccept => screen(0.30),
            Sfx::UiBack => screen(0.28),
            Sfx::DialogueTick => Mix { wander: 80.0, reverb: 0.1, ..screen(0.07) },
            Sfx::Flutter => Mix { wander: 150.0, ..world(0.34, 9.0) },
            Sfx::Rustle => Mix { wander: 150.0, reverb: 0.4, ..world(0.15, 6.0) },
            Sfx::Tick => Mix { wander: 0.0, ..screen(0.22) },
            Sfx::Spikes => world(0.5, 8.0),
            Sfx::ManAlert => Mix { wander: 90.0, ..world(0.60, 15.0) },
            Sfx::ManHurt => Mix { wander: 90.0, ..world(0.42, 11.0) },
            Sfx::ManDown => Mix { wander: 90.0, ..world(0.55, 13.0) },
            Sfx::Gunshot => Mix { duck: 0.2, ..world(0.75, 20.0) },
            Sfx::Blunderbuss => Mix { duck: 0.35, wander: 40.0, ..world(1.05, 26.0) },
            Sfx::Bark => Mix { wander: 120.0, ..world(0.62, 18.0) },
            Sfx::Growl => Mix { wander: 90.0, ..world(0.48, 10.0) },
            Sfx::Chirp => Mix { reverb: 1.4, wander: 110.0, ..world(0.34, 15.0) },
            Sfx::Splat => Mix { wander: 160.0, ..world(0.55, 10.0) },
            Sfx::Spring => Mix { wander: 130.0, ..world(0.42, 14.0) },
            Sfx::Shatter => Mix { wander: 170.0, ..world(0.62, 13.0) },
            Sfx::Splinter => Mix { wander: 130.0, ..world(0.66, 13.0) },
            Sfx::Chime => Mix { reverb: 1.2, wander: 240.0, ..world(0.13, 7.0) },
            Sfx::HookBite => Mix { wander: 90.0, ..world(0.72, 20.0) },
            Sfx::PlateRattle => Mix { wander: 140.0, ..world(0.40, 16.0) },
            Sfx::PlateBend => Mix { duck: 0.15, wander: 110.0, ..world(0.80, 22.0) },
            Sfx::PlateTear => Mix { duck: 0.55, ..world(1.25, 32.0) },
            Sfx::PlateFall => Mix { duck: 0.25, wander: 90.0, ..world(1.0, 22.0) },
            Sfx::PlateClank => Mix { wander: 170.0, ..world(0.50, 15.0) },
            Sfx::Yelp => Mix { wander: 120.0, ..world(0.50, 13.0) },
        }
    }
}
