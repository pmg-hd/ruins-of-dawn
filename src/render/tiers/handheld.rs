//! Phones and tablets: every pixel has to be cheap, and the picture may get smaller to keep the pace.
use super::super::{Ink, Quality, Settings};

pub(super) fn preset(q: Quality) -> Settings {
    let low = Settings {
        water: Quality::Low,
        shadow_size: 1024,
        shadow_taps: 1,
        render_scale: 0.67,
        max_height: 600,
        samples: 1,
        bloom_levels: 3,
        shafts: false,
        occlusion: false,
        ink: Ink::of(q),
        simple: true,
        rich: false,
        drops: 320,
        movers: 4,
        loose: 16,
        grass_range: 32.0,
        lush: 0.5,
        lamps: 8,
        far_every: 20,
        shadow_slack: 1.5,
        least_caster: 6.0,
        slack: 1.0,
        min_size: 0.006,
    };
    match q {
        // A single GPU core and 30 frames per second.
        Quality::Lowest => Settings {
            water: Quality::Lowest,
            shadow_size: 640,
            render_scale: 0.6,
            max_height: 432,
            bloom_levels: 2,
            drops: 140,
            movers: 2,
            loose: 10,
            grass_range: 22.0,
            lush: 0.3,
            lamps: 5,
            far_every: 45,
            shadow_slack: 2.6,
            slack: 2.4,
            min_size: 0.015,
            ..low
        },
        _ => low,
    }
}
