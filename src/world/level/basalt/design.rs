//! The same engraved templates drive the artwork and the tests.
//! The numbers saved here describe the works. A held hose, a carried
//! ring and glass still in the ladle are deliberately not deeds.
use super::*;

pub(super) const MASKS: [&[Flag]; 2] = [
    &[CoalVeil0, CoalVeil1, CoalVeil2, CoalVeil3],
    &[SpumeVeil0, SpumeVeil1, SpumeVeil2, SpumeVeil3, SpumeVeil4],
];
const LEVELS: [[Flag; 5]; 2] = [
    [SaltLevel0, SaltLevel1, SaltLevel2, SaltLevel3, SaltLevel4],
    [
        SteamLevel0,
        SteamLevel1,
        SteamLevel2,
        SteamLevel3,
        SteamLevel4,
    ],
];
pub(super) const WEIGHTS: [Flag; 6] = [
    YokeStop0, YokeStop1, YokeStop2, YokeStop3, YokeStop4, YokeStop5,
];
pub(super) const ELBOWS: [Flag; 8] = [
    CrookTurn0, CrookTurn1, CrookTurn2, CrookTurn3, CrookTurn4, CrookTurn5, CrookTurn6, CrookTurn7,
];
pub(super) const DISCS: [Flag; 5] = [BrakeRing0, BrakeRing1, BrakeRing2, BrakeRing3, BrakeRing4];
pub(super) const CAPACITY: [[u8; 3]; 2] = [[8, 5, 3], [10, 7, 3]];
pub(super) const BRIDGES: [Flag; 3] = [FirstPour, SecondPour, ThirdPour];
// Both gauges are indexed from the cool end of the bench.
pub(super) const SPOUT: [usize; 3] = [1, 2, 0];
pub(super) const BELLS: [usize; 3] = [3, 1, 2];
pub(super) const PERIOD: f32 = 2.78;

pub(super) fn stage(f: &Keys) -> usize {
    BRIDGES.iter().filter(|key| f.contains(*key)).count()
}
// Older profiles have a single bridge deed rather than three separate casts.
pub(crate) fn restore_casts(f: &mut Keys) {
    if f.contains(&GlassCast) {
        f.extend(BRIDGES)
    }
}
pub(super) fn bed(f: &Keys) -> usize {
    SPOUT.iter().position(|&s| s == nozzle(f)).unwrap()
}
pub(super) fn nozzle(f: &Keys) -> usize {
    if f.contains(&MiddleSpout) {
        1
    } else if f.contains(&OuterSpout) {
        2
    } else {
        0
    }
}
pub(super) fn light(bit: u16, j: usize) -> bool {
    bit & (1u16 << j) != 0
}
pub(super) const CUTS: [&[u16]; 2] = [
    &[0b000_011_111, 0b010_010_010, 0b111_100_000, 0b100_110_010],
    &[0x0113, 0x8442, 0x0721, 0x2130, 0x7480],
];
pub(super) const TARGET: [u16; 2] = [0b010_111_111, 0b0100_1110_1011_1111];
pub(super) const ANSWER: [u8; 2] = [0b1101, 0b10111];
pub(super) fn screen(i: usize, mask: u8) -> u16 {
    CUTS[i].iter().enumerate().fold(TARGET[i], |seen, (j, m)| {
        if (mask ^ ANSWER[i]) & (1 << j) == 0 {
            seen
        } else {
            seen ^ m
        }
    })
}
pub(super) fn shutters(i: usize, f: &Keys) -> u8 {
    if f.contains(&[Pumice, SprayShield][i]) {
        ANSWER[i]
    } else {
        bits(f, MASKS[i])
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct Pans(pub [u8; 3]);
impl Pans {
    pub fn read(i: usize, f: &Keys) -> Self {
        let [a, b, c] = CAPACITY[i];
        if f.contains(&[SaltFlap, EvenHead][i]) || (i == 1 && f.contains(&VentOpen)) {
            return Self([a / 2, a / 2, 0]);
        }
        let state = bits(f, &LEVELS[i]);
        let (y, z) = ((state & 7).min(b), (state >> 3).min(c));
        if y + z > a {
            return Self([a, 0, 0]);
        }
        Self([a - y - z, y, z])
    }
    pub fn transfer(self, i: usize, src: usize, dst: usize) -> Self {
        let mut v = self.0;
        let n = v[src].min(CAPACITY[i][dst] - v[dst]);
        v[src] -= n;
        v[dst] += n;
        Self(v)
    }
    pub fn store(self, i: usize, f: &mut Keys) {
        save(f, &LEVELS[i], self.0[1] + 8 * self.0[2]);
    }
    pub fn even(self) -> bool {
        self.0[0] == self.0[1] && self.0[2] == 0
    }
}

// The middle spindle moves a block on both beams. Two iron billets
// at notch x balance as much torque as one at notch 2x.
pub(super) fn notch(v: u8, j: usize) -> u8 {
    (v >> (2 * j)) & 3
}
pub(super) fn click(v: u8, j: usize) -> u8 {
    let shift = 2 * j;
    (v & !(3 << shift)) | (((notch(v, j) + 1) & 3) << shift)
}
pub(super) fn moment(v: u8) -> [i8; 2] {
    let [x, y, z] = [0, 1, 2].map(|i| notch(v, i) as i8 + 1);
    [2 * x + y - 9, y + 2 * z - 11]
}
pub(super) fn yoke(f: &Keys) -> u8 {
    if f.contains(&HammerLock) {
        0b11_10_10
    } else {
        bits(f, &WEIGHTS)
    }
}

// Viewed from the furnace: inlet → lower bend → lower bend → outlet.
// The mark for each valve is repeated on the corresponding handle.
pub(super) const BENDS: [u8; 4] = [2, 0, 1, 3];
pub(super) fn crooks(f: &Keys) -> u8 {
    if f.contains(&RibSocket) {
        0b11_01_00_10
    } else {
        bits(f, &ELBOWS)
    }
}
pub(super) fn connected(v: u8) -> usize {
    BENDS
        .iter()
        .enumerate()
        .take_while(|&(j, &n)| notch(v, j) == n)
        .count()
}

// One trit per brake disc, smallest first. A saved position can never
// contain a large disc resting on a smaller one.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
pub(super) struct Governor(pub u8);
impl Governor {
    pub fn read(f: &Keys) -> Self {
        if f.contains(&ArrestCar) {
            Self(26)
        } else {
            Self(bits(f, &DISCS) % 27)
        }
    }
    pub fn post(self, j: usize) -> usize {
        (self.0 as usize / [1, 3, 9][j]) % 3
    }
    pub fn top(self, k: usize) -> usize {
        (0..3).find(|&j| self.post(j) == k).unwrap_or(3)
    }
    pub fn shift(self, src: usize, dst: usize) -> Option<Self> {
        let j = self.top(src);
        if j >= self.top(dst) {
            return None;
        }
        Some(Self(
            (self.0 as i16 + (dst as i16 - src as i16) * [1, 3, 9][j]) as u8,
        ))
    }
    pub fn at(self, j: usize) -> Vec3 {
        let k = self.post(j);
        let height = (j + 1..3).filter(|&q| self.post(q) == k).count() as f32;
        O + vec3((k as f32 - 1.) * 3.69, 1.87 + height * 0.756, 8.32)
    }
}
