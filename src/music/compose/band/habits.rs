//! What the score has to know about every instrument before it is heard.
use super::{Inst, Inst::*, SWELL_SECS};

#[derive(Clone, Copy, Debug)]
pub struct Habits {
    /// See the methods of `Inst`.
    pub range: (u8, u8),
    pub drum: bool,
    pub rings: bool,
    pub purity: f32,
    pub looseness: f32,
    pub attack: f32,
    pub length: f32,
    pub reference: &'static [u8],
    pub release: f32,
    /// Seconds a drum sounds, whatever the score says.
    pub ring: f32,
    /// Players of a section, who are never exactly together: how many, and how many seconds apart at most.
    pub section: (u64, f32),
}

const BASE: Habits = Habits {
    range: (60, 60),
    drum: false,
    rings: false,
    purity: 23.0,
    looseness: 0.005,
    attack: 0.0,
    length: 1.0,
    reference: &[60],
    release: 0.0,
    ring: 0.0,
    section: (1, 0.0),
};
/// Goes on by itself until somebody damps it.
const RINGS: Habits = Habits { rings: true, purity: 25.0, ..BASE };
const BLOWN: Habits = Habits { looseness: 0.009, length: 0.97, release: 0.16, ..BASE };
const DRUM: Habits = Habits { drum: true, purity: 18.0, ..BASE };

impl Inst {
    pub fn habits(self) -> Habits {
        match self {
            // Keyboards and strings under fingers.
            Piano => Habits { range: (28, 96), looseness: 0.009, reference: &[50, 60, 72, 79], release: 0.45, ..RINGS },
            Harp => Habits { range: (31, 96), looseness: 0.009, reference: &[52, 60, 67], release: 0.7, ..RINGS },
            Pizzicato => Habits { range: (28, 88), reference: &[52, 60, 67], release: 0.25, section: (3, 0.010), ..BASE },
            Bass => Habits { range: (28, 60), reference: &[33, 38, 43], release: 0.25, ..BASE },
            Guitar => Habits { range: (40, 83), looseness: 0.008, reference: &[45, 55, 64, 72], release: 0.30, ..RINGS },
            Oud => Habits { range: (36, 77), looseness: 0.008, reference: &[45, 52, 62, 69], release: 0.28, ..BASE },
            Saz => Habits { range: (45, 84), looseness: 0.007, reference: &[55, 62, 69, 76], release: 0.35, ..RINGS },
            Lute => Habits { range: (41, 79), looseness: 0.008, reference: &[50, 57, 65, 72], release: 0.28, ..RINGS },
            Upright => Habits { range: (28, 60), looseness: 0.007, reference: &[33, 38, 43], release: 0.20, ..BASE },
            Flageolet => Habits { range: (60, 96), looseness: 0.009, reference: &[69, 76, 83], release: 1.1, ..RINGS },
            JawHarp => Habits { range: (33, 57), purity: 20.0, reference: &[38, 43, 50], release: 0.30, ..BASE },

            // Struck and ringing.
            Celesta => Habits { range: (60, 103), looseness: 0.009, reference: &[74, 79, 84], release: 1.2, ..RINGS },
            Chime => Habits { range: (67, 103), reference: &[81, 86], release: 1.2, ..RINGS },
            Bell => Habits { range: (43, 86), looseness: 0.012, reference: &[60, 65], release: 2.4, ..RINGS },
            Timpani => Habits { range: (31, 55), reference: &[33, 38, 43], release: 0.8, ..BASE },
            Santur => Habits { range: (50, 89), looseness: 0.007, reference: &[62, 69, 76], release: 1.2, ..RINGS },
            Kalimba => Habits { range: (55, 88), looseness: 0.008, reference: &[67, 72, 79], release: 0.5, ..RINGS },
            Marimba => Habits { range: (41, 96), reference: &[52, 60, 72], release: 0.35, ..RINGS },
            TongueDrum => Habits { range: (48, 84), looseness: 0.007, reference: &[57, 64, 72], release: 1.3, ..RINGS },
            SlitDrum => Habits { range: (38, 69), purity: 20.0, reference: &[45, 52, 57], release: 0.40, ..BASE },
            TubularBell => Habits { range: (55, 79), looseness: 0.008, reference: &[62, 67, 72], release: 2.8, ..RINGS },
            ElectricPiano => Habits { range: (36, 91), looseness: 0.008, reference: &[50, 60, 69, 76], release: 0.22, ..RINGS },

            // Bowed and rubbed.
            Strings => {
                Habits { range: (28, 93), purity: 20.0, looseness: 0.012, attack: 0.040, reference: &[50, 62, 74], release: 0.45, section: (5, 0.030), ..BASE }
            }
            Spiccato => Habits { range: (28, 88), purity: 20.0, attack: 0.008, length: 0.55, reference: &[48, 55, 62], release: 0.12, section: (4, 0.012), ..BASE },
            Tremolo => Habits { range: (43, 96), purity: 20.0, attack: 0.018, reference: &[81, 86], release: 0.5, section: (4, 0.040), ..BASE },
            Fiddle => Habits { range: (55, 91), looseness: 0.009, attack: 0.030, length: 0.98, reference: &[62, 69, 76], release: 0.32, ..BASE },
            HurdyGurdy => Habits { range: (36, 74), purity: 20.0, attack: 0.022, reference: &[43, 50, 62], release: 0.10, ..BASE },
            BowedMetal => Habits { range: (43, 81), purity: 22.0, looseness: 0.012, attack: 0.25, reference: &[50, 57, 64], release: 1.4, ..BASE },
            Glass => Habits { range: (55, 91), purity: 24.0, looseness: 0.012, attack: 0.11, reference: &[67, 74, 81], release: 0.9, ..BASE },

            // Voices, pipes and reeds.
            Choir => Habits { range: (36, 81), purity: 20.0, looseness: 0.012, attack: 0.040, reference: &[50, 62, 74], release: 0.8, section: (6, 0.050), ..BASE },
            Pad => Habits { range: (28, 91), purity: 20.0, looseness: 0.012, attack: 0.040, reference: &[52, 60, 67], release: 1.5, ..BASE },
            Organ => Habits { range: (36, 84), purity: 21.0, attack: 0.030, reference: &[48, 55, 64], release: 0.22, ..BASE },
            SqueezeBox => Habits { range: (48, 88), purity: 21.0, looseness: 0.008, attack: 0.016, length: 0.96, reference: &[57, 64, 72], release: 0.10, ..BASE },

            // Blown.
            Flute => Habits { range: (60, 96), attack: 0.025, reference: &[74, 79, 84], ..BLOWN },
            Ney => Habits { range: (55, 86), purity: 17.0, attack: 0.040, reference: &[62, 69, 76], release: 0.20, ..BLOWN },
            Duduk => Habits { range: (52, 76), attack: 0.040, reference: &[57, 62, 69], release: 0.18, ..BLOWN },
            Ocarina => Habits { range: (62, 89), purity: 20.0, attack: 0.022, reference: &[69, 74, 81], release: 0.14, ..BLOWN },
            WoodFlute => Habits { range: (57, 91), purity: 21.0, attack: 0.025, reference: &[67, 74, 79], ..BLOWN },
            Recorder => Habits { range: (60, 93), attack: 0.013, length: 0.94, reference: &[69, 74, 81], release: 0.11, ..BLOWN },
            Chalumeau => Habits { range: (38, 76), attack: 0.030, reference: &[46, 53, 62], release: 0.14, ..BLOWN },
            Horn => Habits { range: (41, 77), attack: 0.025, length: 0.94, reference: &[52, 60, 67], release: 0.28, section: (3, 0.014), ..BASE },
            Brass => Habits { range: (34, 82), purity: 20.0, attack: 0.018, length: 0.94, reference: &[48, 55, 62], release: 0.22, section: (4, 0.010), ..BASE },
            MuteBrass => Habits { range: (46, 82), purity: 21.0, attack: 0.016, length: 0.92, reference: &[55, 62, 69], release: 0.13, ..BLOWN },
            LowBrass => Habits { range: (28, 60), purity: 21.0, attack: 0.022, length: 0.94, reference: &[36, 43, 50], release: 0.20, section: (3, 0.012), ..BASE },

            // Drums and noise.
            Taiko => Habits { ring: 1.3, ..DRUM },
            MidDrum => Habits { ring: 0.6, ..DRUM },
            HighDrum => Habits { ring: 0.3, purity: 12.0, ..DRUM },
            FrameDrum => Habits { range: (60, 61), ring: 0.7, ..DRUM },
            Rim => Habits { ring: 0.4, ..DRUM },
            Shaker => Habits { ring: 0.16, purity: 12.0, ..DRUM },
            Heart => Habits { ring: 0.9, looseness: 0.0, ..DRUM },
            Gong => Habits { ring: 4.5, purity: 12.0, ..DRUM },
            Cymbal => Habits { ring: 3.2, purity: 12.0, ..DRUM },
            Swell => Habits { ring: SWELL_SECS + 0.25, purity: 12.0, looseness: 0.0, ..DRUM },
            HandDrum => Habits { range: (60, 65), ring: 0.75, purity: 16.0, reference: &[60, 61], ..DRUM },
            BigFrame => Habits { range: (60, 62), ring: 1.5, ..DRUM },
            FieldDrum => Habits { range: (60, 64), ring: 0.75, purity: 14.0, reference: &[60, 64], ..DRUM },
            SeedRattle => Habits { range: (60, 62), ring: 0.75, purity: 12.0, ..DRUM },
            RainStick => Habits { range: (60, 61), ring: 3.1, purity: 11.0, ..DRUM },
            Anvil => Habits { range: (60, 63), ring: 1.3, reference: &[60, 62], ..DRUM },
            Brushes => Habits { range: (60, 63), ring: 0.66, purity: 11.0, reference: &[60, 61], ..DRUM },
        }
    }

    /// Lowest and highest key that sound like the instrument; for drums the keys that pick a stroke.
    pub fn range(self) -> (u8, u8) {
        self.habits().range
    }
    pub fn is_drum(self) -> bool {
        self.habits().drum
    }
    /// Plucked and struck instruments ring on by themselves: patterns hold them until the chord changes.
    pub fn rings(self) -> bool {
        self.habits().rings
    }
    /// How far coding noise has to stay under the instrument in every band, in dB. Bare strings and bells need the cleanest recordings; a
    /// section of players covers more, and what is noise itself covers most.
    pub fn purity(self) -> f32 {
        self.habits().purity
    }
    /// How far from the grid the player may land, in seconds.
    pub fn looseness(self) -> f32 {
        self.habits().looseness
    }
    /// How early the player starts for the note to be heard on time.
    pub fn attack(self) -> f32 {
        self.habits().attack
    }
    /// Share of the written length that is played.
    pub fn length(self) -> f32 {
        self.habits().length
    }
    /// Typical notes, by which instruments are levelled.
    pub fn reference(self) -> &'static [u8] {
        self.habits().reference
    }
    /// Seconds a note goes on after its written end.
    pub fn release(self) -> f32 {
        self.habits().release
    }
}
