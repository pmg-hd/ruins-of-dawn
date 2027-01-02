//! PCs, Macs and strong tablets: light shafts, contact shadows, reflections, and on top of that the detail behind `RICH`.
use super::super::{Ink, MAX_LIGHTS, Quality, Settings};

pub(super) fn preset(q: Quality) -> Settings {
    let high = Settings {
        water: Quality::High,
        shadow_size: 2048,
        shadow_taps: 9,
        render_scale: 1.0,
        max_height: 1440,
        samples: 4,
        bloom_levels: 5,
        shafts: true,
        occlusion: true,
        ink: Ink::of(q),
        simple: false,
        rich: false,
        drops: 1500,
        movers: 12,
        loose: 48,
        grass_range: 80.0,
        lush: 1.0,
        lamps: MAX_LIGHTS,
        far_every: 1,
        shadow_slack: 0.8,
        least_caster: 3.0,
        slack: 0.5,
        min_size: 0.002,
    };
    match q {
        Quality::Medium => Settings {
            water: Quality::Medium,
            shadow_size: 1536,
            shadow_taps: 4,
            render_scale: 0.8,
            max_height: 864,
            bloom_levels: 4,
            occlusion: false,
            drops: 700,
            movers: 6,
            loose: 28,
            grass_range: 50.0,
            lush: 0.8,
            lamps: 10,
            far_every: 2,
            shadow_slack: 1.0,
            least_caster: 4.0,
            slack: 0.7,
            min_size: 0.004,
            ..high
        },
        // Crisp shadows, lawns up to the horizon, rolling mist and weather in full.
        Quality::Ultra => Settings {
            shadow_size: 4096,
            max_height: 2160,
            bloom_levels: 6,
            rich: true,
            drops: 3200,
            loose: 64,
            grass_range: 135.0,
            lush: 1.6,
            shadow_slack: 1.0,
            slack: 0.3,
            min_size: 0.0012,
            ..high
        },
        _ => high,
    }
}
