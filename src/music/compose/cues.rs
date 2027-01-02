//! Short answers to events and the bridges between pieces. Each is written around D and transposed to the homes where it is needed.
use super::{
    band::Inst::*,
    score::{Layer, Piece},
};
use crate::{
    music::{
        Sting,
        bank::{Home, Moment, Rate::*},
    },
    types::Music,
};

/// A cue and how it enters.
pub struct Draft {
    pub moment: Moment,
    pub home: Home,
    /// Waits for the next multiple of this many beats; 0 starts at once.
    pub grid: f32,
    /// How far the music steps back, in dB.
    pub duck: f32,
    /// Seconds during which the cue has the stage for itself.
    pub alone: f32,
    pub score: Piece,
}
impl Draft {
    /// Sounds the moment it is asked for.
    pub fn at_once(&self) -> bool {
        self.grid == 0.0 && matches!(self.moment, Moment::Gem(_) | Moment::Sting(_))
    }
}

const D_MAJOR: Home = Home { tonic: 2, minor: false };
const D_MINOR: Home = Home { tonic: 2, minor: true };

/// What every level uses: the answers in the key of the title, and what sounds alone.
pub fn shared(pieces: &[Piece]) -> Vec<Draft> {
    let mut out = Book(vec![]);
    out.gems(D_MAJOR);
    // Nothing happens to Kaia on the title screen; only the relic leads to the ending.
    out.add(D_MAJOR, Moment::Sting(Sting::Relic), 0.0, -60.0, 9.0, relic());
    out.add(D_MINOR, Moment::Sting(Sting::Death), 0.0, -60.0, 5.5, death());
    out.add(D_MINOR, Moment::Sting(Sting::FightWon), 1.0, -60.0, 0.0, fight_won());
    out.guardian(pieces);
    for p in pieces.iter().filter(|p| p.music == Music::Boss) {
        out.add(p.home, Moment::Sting(Sting::Death), 0.0, -60.0, 5.5, death());
    }
    out.0
}

/// The answers in the keys of a level, and the bridges that lead into its own pieces.
pub fn of_level(pieces: &[Piece]) -> Vec<Draft> {
    let mut out = Book(vec![]);
    let places = || pieces.iter().filter(|p| p.music != Music::Boss);
    for (i, home) in places().map(|p| p.home).enumerate() {
        if !places().take(i).any(|p| p.home == home) {
            out.gems(home);
            out.reactions(home);
            out.add(home, Moment::Sting(Sting::Secret), 0.5, -6.0, 0.0, secret(home.minor));
            out.add(home, Moment::Sting(Sting::PuzzleSolved), 1.0, -8.0, 0.0, puzzle(home.minor));
        }
    }
    for p in pieces.iter().filter(|p| p.music == Music::Combat) {
        out.add(p.home, Moment::Pickup(Music::Combat), 0.0, -7.0, 0.0, to_combat(p));
    }
    out.guardian(pieces);
    out.0
}

struct Book(Vec<Draft>);
impl Book {
    fn add(&mut self, home: Home, moment: Moment, grid: f32, duck: f32, alone: f32, mut score: Piece) {
        // The shortest way from D, and for open fifths and fourths also the one that makes their D the fifth of a major key.
        let near = |shift: i32| (shift + 5).rem_euclid(12) - 5;
        let mut shift = near(home.tonic as i32 - 2);
        let open = matches!(moment, Moment::Gem(_) | Moment::Sting(Sting::Checkpoint | Sting::EnemyDown));
        if open && !home.minor && near(shift - 5).abs() < shift.abs() {
            shift = near(shift - 5);
        }
        score.transpose(shift);
        // The player starts everything at once: one recording per layer.
        let bars = score.bars;
        score.layers.iter_mut().for_each(|l| l.cell = bars);
        self.0.push(Draft { moment, home, grid, duck, alone, score: score.finish() });
    }
    fn gems(&mut self, home: Home) {
        for step in 0..4 {
            self.add(home, Moment::Gem(step), 0.0, 0.0, 0.0, gem(step as usize));
        }
    }
    /// What can happen anywhere, also in front of a guardian.
    fn reactions(&mut self, home: Home) {
        self.add(home, Moment::Sting(Sting::EnemyDown), 0.5, -1.5, 0.0, enemy_down());
        self.add(home, Moment::Sting(Sting::Checkpoint), 0.5, -4.0, 0.0, checkpoint());
        self.add(home, Moment::Sting(Sting::NarrowEscape), 0.25, -5.0, 0.0, narrow_escape(home.minor));
    }
    /// The way into the music of a guardian, through it and out again.
    fn guardian(&mut self, pieces: &[Piece]) {
        for p in pieces.iter().filter(|p| p.music == Music::Boss) {
            if !self.0.iter().any(|c| c.home == p.home && matches!(c.moment, Moment::Gem(_))) {
                self.gems(p.home);
                self.reactions(p.home);
            }
            self.add(p.home, Moment::Sting(Sting::FightWon), 1.0, -60.0, 0.0, fight_won());
            self.add(p.home, Moment::Release, 1.0, -60.0, 0.0, release());
            self.add(p.home, Moment::Sting(Sting::BossPhase), 1.0, -5.0, 0.0, boss_phase());
            self.add(p.home, Moment::Pickup(Music::Boss), 0.0, -9.0, 0.0, to_boss(p));
        }
    }
}

/// Tempo at which `beats` of a bridge last about `secs` and end on a beat of the piece that follows.
fn into(next: &Piece, beats: u32, secs: f32) -> f32 {
    next.bpm * beats as f32 / (secs / next.beat_secs()).round().max(1.0)
}

fn sketch(bpm: f32, chords: &str) -> Piece {
    let mut s = Piece::new(Music::None, bpm, 4, "D");
    s.section("cue", chords);
    s
}

/// Two small bells; one gem after another climbs `D G A`, which belong to every scene.
fn gem(step: usize) -> Piece {
    let mut s = sketch(120.0, "D5");
    let bells = s.layer(Layer::new("gem", -9.0).hall(0.35).pan(0.15).rate(High));
    let pair = ["A5:.2 D6:3.8", "D6:.2 G6:3.8", "G6:.2 A6:3.8", "A6:.2 D7:3.8"][step];
    s.on(bells).line(Chime, 0.55, 0, pair).line(Celesta, 0.50, 0, pair);
    s
}

fn enemy_down() -> Piece {
    let mut s = sketch(150.0, "D5");
    let hit = s.layer(Layer::new("hit", -3.0).hall(0.35));
    s.on(hit).line(Brass, 0.80, 0, "D3+A3+D4:.4 r:3.6").line(Timpani, 0.85, 0, "D2:1 r:3").line(Strings, 0.60, 0, "D5+A5:.5 r:3.5");
    s
}

fn checkpoint() -> Piece {
    let mut s = sketch(80.0, "Dsus2");
    let harp = s.layer(Layer::new("harp", -2.0).hall(0.55).pan(-0.2));
    s.on(harp).line(Harp, 0.66, 0, "D4:.12 A4 D5 E5 A5 D6 E6:3.28").line(Bell, 0.46, 0, "D4:4");
    let glow = s.layer(Layer::new("glow", -7.0).hall(0.6).wide(0.6).rate(Low));
    s.on(glow).line(Strings, 0.50, 0, "D4+A4+E5:3 r:1");
    let star = s.layer(Layer::new("star", -7.0).hall(0.6).pan(0.35));
    s.on(star).line(Chime, 0.46, 0, "r:.72 A6:.4 D7:2.88");
    s
}

fn secret(minor: bool) -> Piece {
    let mut s = sketch(96.0, if minor { "Bbmaj7 C | Dsus2" } else { "Gmaj7 A | Dadd9" });
    let bells = s.layer(Layer::new("bells", -2.0).cell(2).hall(0.65).pan(0.2));
    s.on(bells).line(
        Chime,
        0.55,
        0,
        if minor { "D6:.25 F6 A6 D6 F6 A6 C7 A6 G6 C7 E6 G6 C7 D7 E7 C7 | A6:.5 D7:3.5" } else { "D6:.25 F#6 B6 D6 F#6 A6 D7 B6 E6 A6 C#7 E6 A6 D7 E7 C#7 | A6:.5 D7:3.5" },
    );
    let harp = s.layer(Layer::new("harp", -5.0).cell(2).hall(0.5).pan(-0.3));
    s.on(harp).arp(Harp, 0.60, "G3", 0.25, "0 1 2 3 4 5 6 7 0 1 2 3 4 5 6 7 0 2 4 5 6 7 8 9 . . . . . . . .");
    let choir = s.layer(Layer::new("choir", -5.0).cell(2).rate(Low).hall(0.6).wide(0.8));
    s.on(choir).pad(Choir, 0.48, 3, "A3");
    s
}

fn puzzle(minor: bool) -> Piece {
    let mut s = sketch(104.0, if minor { "Bb C | D" } else { "G A | D" });
    let lead = s.layer(Layer::new("lead", 0.0).cell(2).hall(0.5).wide(0.3));
    let call = if minor { "D5:.75 E5:.25 F5:1 A5:.75 G5:.25 E5:1 | F#5:1 A5:1 D6:2" } else { "D5:.75 E5:.25 F#5:1 A5:.75 F#5:.25 E5:1 | F#5:1 A5:1 D6:2" };
    s.on(lead).line(Strings, 0.80, 0, call).line(Celesta, 0.60, 0, call).octave(-1).line(Horn, 0.74, 0, call);
    let low = s.layer(Layer::new("low", -4.0).cell(2).rate(Low).hall(0.4).wide(0.5));
    s.on(low).pad(Strings, 0.50, 3, "D3").arp(Bass, 0.62, "G1", 2.0, "0").line(Timpani, 0.60, 1, "D2:4");
    let harp = s.layer(Layer::new("harp", -7.0).cell(2).hall(0.5).pan(-0.3));
    s.on(harp).arp(Harp, 0.56, "D4", 0.25, "0 1 2 3 4 3 2 1 0 1 2 3 4 5 6 7 0 1 2 3 4 5 6 7 8 . . . . . . .");
    s
}

fn narrow_escape(minor: bool) -> Piece {
    let mut s = sketch(132.0, if minor { "Dm" } else { "D" });
    let run = s.layer(Layer::new("run", 0.0).hall(0.45).pan(-0.1));
    let up = if minor { "D4:.25 E4 F4 G4 A4 Bb4 C5 D5 A5:.75 r:1.25" } else { "D4:.25 E4 F#4 G4 A4 B4 C#5 D5 A5:.75 r:1.25" };
    s.on(run).line(Spiccato, 0.78, 0, up).octave(1).line(Spiccato, 0.56, 0, up).octave(0).line(Harp, 0.60, 0, up);
    s.on(run).line(Timpani, 0.70, 0, "D2:2 A2:2").line(Horn, 0.72, 0, "r:2 D4+A4:.8 r:1.2");
    s
}

fn fight_won() -> Piece {
    let mut s = sketch(100.0, "Bb C | D");
    let lead = s.layer(Layer::new("lead", 1.0).cell(2).hall(0.45).wide(0.3));
    let call = "D5:.75 E5:.25 F5:1 G5:.75 A5:.25 G5:1 | F#5:3 r:1";
    s.on(lead).line(Strings, 0.84, 0, call).octave(-1).line(Horn, 0.86, 0, call).octave(0);
    s.on(lead).line(Brass, 0.60, 0, "Bb2+F3+D4:2 C3+G3+E4:2 | D3+A3+F#4:2 r:2");
    let low = s.layer(Layer::new("low", -3.0).cell(2).rate(Low).hall(0.4).wide(0.6));
    s.on(low).pad(Strings, 0.52, 4, "D3").arp(Bass, 0.66, "A1", 2.0, "0").line(Choir, 0.44, 1, "D4+A4+D5:4");
    let drums = s.layer(Layer::new("drums", -1.0).cell(2).hall(0.35));
    s.on(drums).line(Timpani, 0.80, 0, "Bb1:2 C2:1 A1:.5 A1:.5 | D2:4").drum(Taiko, 0.90, 0.5, "X...X.xxX.......");
    let air = s.layer(Layer::new("air", -7.0).cell(2).rate(High).hall(0.35));
    s.on(air).hit(Cymbal, 0.55, 4.0);
    let harp = s.layer(Layer::new("harp", -7.0).cell(2).hall(0.5).pan(-0.3));
    s.on(harp).line(Harp, 0.55, 1, "D4:.125 F#4 A4 D5 F#5 A5 D6 F#6:3.125");
    s
}

/// Out of danger without a victory: the drums stop and the strings breathe out on an open fifth, common to all calm pieces.
fn release() -> Piece {
    let mut s = sketch(92.0, "Bb C | Dsus2");
    let low = s.layer(Layer::new("low", -3.0).cell(2).rate(Low).hall(0.5).wide(0.7));
    s.on(low).pad(Strings, 0.50, 3, "D3").arp(Bass, 0.58, "A1", 2.0, "0").pad(Pad, 0.44, 3, "A3");
    let lead = s.layer(Layer::new("lead", -2.0).cell(2).hall(0.55).pan(0.1));
    s.on(lead).line(Strings, 0.60, 0, "F5:1.5 D5:.5 E5:1.5 C5:.5 | D5:4").line(Horn, 0.52, 0, "D4:2 C4:2 | A3:4");
    let drums = s.layer(Layer::new("drums", -4.0).hall(0.4));
    s.on(drums).drum(Taiko, 0.80, 1.0, "X.o.....");
    s
}

fn death() -> Piece {
    let mut s = sketch(66.0, "Dm Bbmaj7 | Gm6/D Dm");
    let piano = s.layer(Layer::new("piano", -2.5).cell(2).hall(0.7));
    s.on(piano).line(Piano, 0.60, 0, "D5:.75 E5:.25 F5:1 E5:.5 D5:.5 A4:1 | Bb4:1 A4:3").line(Piano, 0.44, 0, "D3+A3:2 Bb2+F3:2 | G2+D3:1 D2+A2+F3:3");
    let low = s.layer(Layer::new("low", -7.0).cell(2).rate(Low).hall(0.6).wide(0.6));
    s.on(low).line(Strings, 0.50, 0, "D2+D3+A3:2 Bb2+F3:2 | G2+Bb3:1 D2+F3+A3:3").drum(Heart, 0.80, 0.5, "X.o.............");
    s
}

fn relic() -> Piece {
    let mut s = sketch(72.0, "Gmaj7 | A | Dadd9 | %");
    let harp = s.layer(Layer::new("harp", -7.0).cell(4).hall(0.55).pan(-0.3));
    s.on(harp).arp(Harp, 0.60, "G2", 0.125, "0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 14 13 12 11 10 9 8 7 6 5 4 3 4 5 6 7 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 14 13 12 11 10 9 8 7 8 9 10 11 12 13 14 15 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . .");
    let voices = s.layer(Layer::new("voices", -2.0).cell(4).hall(0.65).wide(0.8));
    s.on(voices).hairpin(0.7, 1.0).line(Choir, 0.72, 0, "D4+F#4+B4+D5:4 | E4+A4+C#5+E5:4 | F#4+A4+D5+F#5:6 r:2");
    let lead = s.layer(Layer::new("lead", 0.0).cell(4).hall(0.55).wide(0.4));
    s.on(lead).line(Strings, 0.84, 0, "D5:1.5 E5:.5 F#5:2 | A5:1.5 B5:.5 C#6:2 | D6:6 r:2").line(Horn, 0.76, 0, "D4:1.5 E4:.5 F#4:2 | E4:2 A4:2 | A4:6 r:2");
    let low = s.layer(Layer::new("low", -4.0).cell(4).rate(Low).hall(0.5).wide(0.6));
    s.on(low).line(Strings, 0.60, 0, "G2+D3+B3:4 | A2+E3+A3:4 | D2+A2+D3+A3:7 r:1").line(Timpani, 0.70, 2, "D2:4 | r:4");
    let stars = s.layer(Layer::new("stars", -7.0).cell(4).hall(0.65).pan(0.35));
    s.on(stars).line(Chime, 0.52, 0, "r:2 F#6:.5 B6 D7 F#7 | r:2 E6:.5 A6 C#7 E7 | A6:.5 D7 F#7 A7 F#7 D7 E7 A6 | D7:4");
    let air = s.layer(Layer::new("air", -7.0).cell(4).rate(High).hall(0.4));
    s.on(air).hit(Swell, 0.60, 8.0 - 1.6 * 1.2).hit(Cymbal, 0.62, 8.0);
    s
}

fn boss_phase() -> Piece {
    let mut s = sketch(126.0, "D5 | %");
    let hit = s.layer(Layer::new("hit", 4.0).cell(2).hall(0.5));
    s.on(hit).line(Brass, 0.92, 0, "D3+A3+D4+Eb4:2.5 r:1.5").line(Timpani, 0.95, 0, "D2:1 D2:1 A1:1 D2:1");
    s.on(hit).drum(Taiko, 1.0, 1.0 / 3.0, "X.....X..x.x............");
    let voices = s.layer(Layer::new("voices", 0.0).cell(2).hall(0.6).wide(0.8));
    s.on(voices).line(Choir, 0.85, 0, "D4+A4+Eb5:3 r:1").line(Tremolo, 0.70, 0, "D5+Eb5:4 | r:4");
    let air = s.layer(Layer::new("air", -2.0).cell(2).rate(High).hall(0.4));
    s.on(air).hit(Gong, 0.80, 0.0).hit(Cymbal, 0.70, 0.0);
    s
}

/// Two beats of the coming tempo, ending on its downbeat.
fn to_combat(next: &Piece) -> Piece {
    let mut s = Piece::new(Music::None, into(next, 2, 0.8), 2, "D");
    s.section("cue", "A7");
    let rush = s.layer(Layer::new("rush", 3.0).hall(0.3));
    let run = if next.home.minor { "A3:.25 Bb3 C#4 D4 E4 F4 G4 A4" } else { "A3:.25 B3 C#4 D4 E4 F#4 G4 A4" };
    s.on(rush).line(Spiccato, 0.80, 0, run).octave(1).line(Spiccato, 0.60, 0, run).octave(0).line(Horn, 0.80, 0, "A3+E4:2");
    s.on(rush).drum(MidDrum, 0.80, 0.25, "o.oxoxxX").drum(Taiko, 0.85, 0.5, "..xX");
    s
}

/// The last bar before the giant moves: a roll on the dominant.
fn to_boss(next: &Piece) -> Piece {
    let mut s = sketch(into(next, 4, 1.9), "A7b9");
    let roll = s.layer(Layer::new("roll", 3.0).hall(0.45));
    s.on(roll).line(Timpani, 0.70, 0, "A1:.25 A1 A1 A1 A1 A1 A1 A1 A1 A1 A1 A1 A1 A1 A1 A1").line(Brass, 0.80, 0, "A2+E3+Bb3:4");
    s.on(roll).drum(Taiko, 0.90, 1.0 / 3.0, "......x..xxX").line(Tremolo, 0.66, 0, "C#5+G5+Bb5:4");
    let voices = s.layer(Layer::new("voices", 0.0).hall(0.6).wide(0.8));
    s.on(voices).line(Choir, 0.70, 0, "A3+E4+Bb4:4");
    let air = s.layer(Layer::new("air", -2.0).rate(High).hall(0.3));
    s.on(air).swell_out(0.8);
    s
}
