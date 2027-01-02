//! The music of the levels, one file each. Nothing in them is shared: what several levels need is in `parts` and `score`.
mod basalt;
mod canopy;
mod court;
mod harbour;
mod home;
mod keep;
mod lagoon;
mod mine;
mod necropolis;
mod orrery;
mod pass;
mod prologue;
mod roots;

use super::{
    band::Inst::*,
    parts,
    score::{Layer, Piece, Scale},
};
use crate::{
    music::{
        Theme,
        bank::{Axis::*, Rate::*},
    },
    types::Music,
};

/// What a level brings: Explore, Temple, Combat and, if it has a guardian of its own, Boss.
pub struct Suite {
    pub pieces: Vec<Piece>,
    /// False for a stand-in that nobody hears: it is never recorded, and the level stays silent apart from what all levels share.
    pub written: bool,
}

pub fn of(theme: Theme) -> Suite {
    match theme {
        Theme::Prologue => prologue::suite(),
        Theme::Court => court::suite(),
        Theme::Harbour => harbour::suite(),
        Theme::Necropolis => necropolis::suite(),
        Theme::Canopy => canopy::suite(),
        Theme::Pass => pass::suite(),
        Theme::Roots => roots::suite(),
        Theme::Mine => mine::suite(),
        Theme::Basalt => basalt::suite(),
        Theme::Orrery => orrery::suite(),
        Theme::Lagoon => lagoon::suite(),
        Theme::Keep => keep::suite(),
        Theme::Home => home::suite(),
    }
}

impl Suite {
    fn new(pieces: impl IntoIterator<Item = Piece>) -> Self {
        Self { pieces: pieces.into_iter().map(Piece::finish).collect(), written: true }
    }

    /// The least that is a valid theme, in the key, tempo and metre where its real music may begin.
    fn sketch(tonic: &str, mode: &str, bpm: f32, meter: u32) -> Self {
        let (tune, low) = (Scale::new(&format!("{tonic}5"), mode), Scale::new(&format!("{tonic}3"), mode));
        let (rest, hold, chords) = (meter - 2, 2 * meter, format!("{tonic}{} | % | % | %", if low.minor() { "m" } else { "" }));
        let song = tune.sing(&format!("1:1 3:1 1:{rest} | 1:{meter} | 3:1 5:1 3:{rest} | 1:{meter}"));
        let fifth = tune.sing(&format!("1+5:{hold} | 1+5:{hold}"));
        let steps = low.sing(&format!("1:1 {}| 3:1 {}", "1 ".repeat(meter as usize - 1), "3 ".repeat(meter as usize - 1)));
        let beat = "x".to_string() + &"o".repeat(meter as usize - 1);
        let key = tonic.to_string() + if low.minor() { "m" } else { "" };

        let calm = |music| {
            let mut s = Piece::new(music, bpm, meter, &key);
            let bed = s.layer(parts::calm(Layer::new("bed", -6.0).rest().rate(Low).wide(0.6).hall(0.5)));
            let solo = s.layer(parts::calm(Layer::new("solo", 0.0).cell(4).hall(0.5)).fade(Peril, 0.7, 0.3).melody());
            let pulse = s.layer(parts::calm(Layer::new("pulse", -6.0).hall(0.3)).fade(Motion, 0.15, 0.50));
            let skins = s.layer(parts::calm(Layer::new("skins", -8.0).hall(0.3)).fade(Motion, 0.35, 0.70));
            for name in ["open", "song"] {
                s.section(name, &chords);
                s.on(bed).pad(Pad, 0.44, 2, "G3");
                s.on(pulse).arp(Pizzicato, 0.44, "E2", 1.0, "0 . 1");
                s.on(skins).drum(FrameDrum, 0.44, 1.0, &beat);
            }
            s.on(solo).line(Piano, 0.60, 0, &song);
            parts::edge(&mut s, &chords, 4, 0.5).line(Tremolo, 0.50, 0, &fifth);
            parts::heart(&mut s, 0.5, &format!("X.x{}", ".".repeat(hold as usize - 3)));
            parts::hunted(&mut s, &chords, 2, 0.3).line(Spiccato, 0.56, 0, &steps);
            parts::drone(&mut s, 2, 0.4).line(Strings, 0.50, 0, &low.sing(&format!("1+5:{hold}"))).drum(Taiko, 0.36, 1.0, &beat);
            parts::chase(&mut s, 1, 0.3).drum(MidDrum, 0.50, 0.5, "x.ox");
            parts::glow(&mut s, &chords, 4).line(Chime, 0.46, 0, &song);
            parts::voices(&mut s, 4).line(Choir, 0.36, 0, &fifth);
            parts::ache(&mut s, &chords, 2, 0.5).line(Strings, 0.60, 0, &low.sing(&format!("1:{hold} | 3:{meter} 1:{meter}")));
            s
        };
        let mut fight = Piece::new(Music::Combat, bpm, meter, &key);
        let drums = fight.layer(Layer::new("drums", -3.0).hall(0.2));
        let more = fight.layer(Layer::new("more", -5.0).hall(0.2).fade(Danger, 0.10, 0.40));
        let most = fight.layer(Layer::new("most", -7.0).hall(0.2).fade(Danger, 0.35, 0.65));
        let call = fight.layer(Layer::new("call", 0.0).cell(2).hall(0.3).fade(Danger, 0.50, 0.80).melody());
        let chords_low = fight.layer(Layer::new("chords", -6.0).rate(Low).hall(0.4).fade(Danger, 0.60, 0.90));
        fight.section("fight", &chords);
        fight.on(drums).drum(Taiko, 0.90, 1.0, &beat);
        fight.on(more).line(Spiccato, 0.60, 0, &steps);
        fight.on(most).drum(MidDrum, 0.60, 0.5, "x.ox");
        fight.on(call).line(Horn, 0.80, 0, &song);
        fight.on(chords_low).pad(Strings, 0.44, 2, "G3");
        parts::fight::edge(&mut fight, &chords, 2, 0.5).line(Tremolo, 0.50, 0, &fifth);
        parts::fight::heart(&mut fight, 0.5, &format!("X.x{}", ".".repeat(hold as usize - 3)));
        parts::fight::ache(&mut fight, &chords, 2, 0.6).line(Choir, 0.50, 0, &low.sing(&format!("1+5:{hold} | 1+5:{hold}")));
        Self { written: false, ..Self::new([calm(Music::Explore), calm(Music::Temple), fight]) }
    }
}
