//! Optional contact sheets from the normal follow camera, including the turns
//! *after* a named shot. Only requested windows render, even on a long replay.
use image::{RgbaImage, imageops};
use std::{collections::BTreeSet, path::Path};

const STEP: u32 = 6; // 10 samples a second at the game's fixed 60 Hz
const COLS: u32 = 6;
const ROWS: u32 = 6;
const WIDTH: u32 = 256;

struct Sheet {
    name: String,
    start: u32,
    pixels: RgbaImage,
}

pub(super) struct Review {
    pending: BTreeSet<String>,
    active: Vec<Sheet>,
}

impl Review {
    pub fn new(names: &str) -> Self {
        let pending = names
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(String::from)
            .collect();
        Self {
            pending,
            active: vec![],
        }
    }

    /// One readback also serves overlapping windows and the full-size still.
    pub fn due(&mut self, tick: u32, label: Option<&str>, (w, h): (u32, u32)) -> bool {
        if let Some(name) = label
            && self.pending.remove(name)
        {
            self.active.push(Sheet {
                name: name.into(),
                start: tick,
                pixels: RgbaImage::new(COLS * WIDTH, ROWS * (h * WIDTH / w).max(1)),
            });
        }
        self.active
            .iter()
            .any(|s| (tick - s.start).is_multiple_of(STEP))
    }

    pub fn add(&mut self, dir: &Path, tick: u32, frame: &RgbaImage) {
        let tile = imageops::thumbnail(
            frame,
            WIDTH,
            (frame.height() * WIDTH / frame.width()).max(1),
        );
        self.active.retain_mut(|s| {
            let elapsed = tick - s.start;
            if !elapsed.is_multiple_of(STEP) {
                return true;
            }
            let i = elapsed / STEP;
            let (x, y) = ((i % COLS) * tile.width(), (i / COLS) * tile.height());
            imageops::replace(&mut s.pixels, &tile, x.into(), y.into());
            if i + 1 < COLS * ROWS {
                return true;
            }
            s.write(dir);
            false
        });
    }

    pub fn finish(self, dir: Option<&Path>) {
        if let Some(dir) = dir {
            for s in &self.active {
                s.write(dir);
            }
        }
        assert!(
            self.pending.is_empty(),
            "unseen STRIPS markers {:?}. Check SHOTS, SUNS and the route",
            self.pending
        );
    }
}

impl Sheet {
    fn write(&self, dir: &Path) {
        self.pixels
            .save(dir.join(format!("{}-sequence.png", self.name)))
            .unwrap();
    }
}

#[test]
fn clips_follow_the_marker_not_the_absolute_time() {
    let mut r = Review::new("belfry, dive");
    let size = (960, 540);
    assert!(!r.due(1, Some("landing"), size));
    assert!(r.due(95, Some("belfry"), size));
    assert!(!r.due(96, None, size));
    assert!(r.due(97, Some("dive"), size));
    assert!(r.due(101, None, size));
    assert!(!r.due(102, None, size));
    assert!(r.due(103, None, size));
    assert!(r.pending.is_empty());
}
