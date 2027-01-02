//! One scene, two families of pictures.
//!
//! The game draws the same `Frame` everywhere. What differs is how much of it is worked out per pixel, and that is decided here:
//! `handheld` holds the presets of phones, which run the `SIMPLE` shaders, and `desktop` those of PCs and Macs, which may turn on `RICH`.
//! A change for one family must not touch the other. New effects go behind one of the two constants of `common.wgsl`, never into the
//! shared path, and the budget of a small phone is checked by `cost_of_every_checkpoint` in `budget.rs`.
//!
//! There are not two renderers: culling, batches, skinning, rooms and water are the same work, and a second copy would only drift away.
mod desktop;
mod handheld;
use super::{Quality, Settings};

pub(super) fn preset(q: Quality) -> Settings {
    match q {
        Quality::Lowest | Quality::Low => handheld::preset(q),
        _ => desktop::preset(q),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_two_families_stay_apart() {
        use Quality::*;
        for q in [Lowest, Low] {
            let s = preset(q);
            assert!(s.simple && !s.rich && !s.shafts && !s.occlusion && s.samples == 1, "{q:?}");
        }
        for q in [Medium, High, Ultra] {
            let s = preset(q);
            assert!(!s.simple && s.samples == 4, "{q:?}");
            assert_eq!(s.rich, q == Ultra);
        }
        // What the smallest phones got by with so far. Raising it needs a measurement on one.
        let s = preset(Lowest);
        assert!(s.max_height <= 432 && s.shadow_size <= 640 && s.grass_range <= 22.0 && s.lamps <= 5 && s.drops <= 140);
    }
}
