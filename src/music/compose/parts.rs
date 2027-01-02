//! Layers that answer to the mood, with the same thresholds in every level: whoever knows one level reads all of them by ear.
//!
//! Each function adds a layer and hands back the piece to write on it: `edge(&mut s, "D5 | %", 2, 0.5).line(Tremolo, 0.5, 0, "A5+D6:8")`. The
//! notes, the drums and the instruments are those of the level. `over` is the pedal: these layers loop on their own for as many bars as it
//! has, whatever the piece does, so they only use notes that fit every chord. `cell` is the number of bars per recording.
use super::score::{Layer, Piece};
use crate::music::bank::{Axis::*, Rate::*};

/// For everything that only belongs to a quiet walk: it makes room for hunters and wounds.
pub fn calm(l: Layer) -> Layer {
    l.fade(Danger, 0.30, 0.10).fade(Wounded, 0.60, 0.35)
}

/// A drop below the feet: something high and nervous.
pub fn edge<'a>(s: &'a mut Piece, over: &str, cell: u32, hall: f32) -> &'a mut Piece {
    s.free(over);
    let l = s.layer(Layer::new("edge", -5.0).cell(cell).wide(0.6).hall(hall).fade(Peril, 0.15, 0.60).fade(Danger, 0.7, 0.4));
    s.on(l)
}
/// A slow heart, for a long drop and for deep wounds. Follows `edge`, whose bars it shares.
pub fn heart(s: &mut Piece, step: f32, beats: &str) {
    use super::band::Inst::Heart;
    let l = s.layer(Layer::new("heart", -6.0).rate(Low).hall(0.1).fade(Peril, 0.35, 0.80));
    s.on(l).drum(Heart, 0.80, step, beats);
    s.also(l, |l| l.fade(Wounded, 0.35, 0.70));
}

/// Somebody is looking for her: a low figure that does not let go.
pub fn hunted<'a>(s: &'a mut Piece, over: &str, cell: u32, hall: f32) -> &'a mut Piece {
    s.free(over);
    let l = s.layer(Layer::new("hunted", -2.0).cell(cell).hall(hall).fade(Danger, 0.10, 0.30));
    s.on(l)
}
/// The ground under `hunted`, whose bars it shares.
pub fn drone(s: &mut Piece, cell: u32, hall: f32) -> &mut Piece {
    let l = s.layer(Layer::new("drone", -5.0).rate(Low).cell(cell).wide(0.4).hall(hall).fade(Danger, 0.10, 0.30));
    s.on(l)
}
/// They come closer: drums and a call, also over the bars of `hunted`.
pub fn chase(s: &mut Piece, cell: u32, hall: f32) -> &mut Piece {
    let l = s.layer(Layer::new("chase", -1.0).cell(cell).hall(hall).fade(Danger, 0.35, 0.60));
    s.on(l)
}

/// A vista, a secret, a riddle about to open: little lights.
pub fn glow<'a>(s: &'a mut Piece, over: &str, cell: u32) -> &'a mut Piece {
    s.free(over);
    let l = s.layer(Layer::new("glow", -9.0).cell(cell).wide(0.3).pan(0.2).hall(0.7).fade(Wonder, 0.10, 0.50));
    s.on(l)
}
/// Long notes around `glow`, whose bars they share.
pub fn voices(s: &mut Piece, cell: u32) -> &mut Piece {
    let l = s.layer(Layer::new("voices", -8.0).rate(Low).cell(cell).wide(0.8).hall(0.6).fade(Wonder, 0.20, 0.70));
    s.on(l)
}

/// Badly wounded: what is left of the music when the rest has gone.
pub fn ache<'a>(s: &'a mut Piece, over: &str, cell: u32, hall: f32) -> &'a mut Piece {
    s.free(over);
    let l = s.layer(Layer::new("ache", -3.0).rate(Low).cell(cell).wide(0.4).hall(hall).fade(Wounded, 0.35, 0.60).fade(Danger, 0.30, 0.10));
    s.on(l)
}

/// The same for a fight, which is loud already: they come later, and danger does not push them away.
pub mod fight {
    use super::*;

    pub fn edge<'a>(s: &'a mut Piece, over: &str, cell: u32, hall: f32) -> &'a mut Piece {
        s.free(over);
        let l = s.layer(Layer::new("edge", -6.0).cell(cell).wide(0.6).hall(hall).fade(Peril, 0.30, 0.80));
        s.on(l)
    }
    /// Follows `edge`, whose bars it shares.
    pub fn heart(s: &mut Piece, step: f32, beats: &str) {
        let l = s.layer(Layer::new("heart", -6.0).rate(Low).hall(0.1).fade(Wounded, 0.35, 0.70));
        s.on(l).drum(crate::music::compose::band::Inst::Heart, 0.9, step, beats);
    }
    pub fn ache<'a>(s: &'a mut Piece, over: &str, cell: u32, hall: f32) -> &'a mut Piece {
        s.free(over);
        let l = s.layer(Layer::new("ache", -4.0).rate(Low).cell(cell).wide(0.7).hall(hall).fade(Wounded, 0.40, 0.80));
        s.on(l)
    }
}
