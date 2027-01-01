//! All cuts are stacks, with the open end facing the traverser. Store
//! only complete moves. A cancelled selection leaves the track unchanged.
use super::*;
pub(super) const ASSAY: [Flag; 5] = [AssayBit0, AssayBit1, AssayBit2, AssayBit3, AssayBit4];
pub(super) const STENCIL: [Flag; 7] = [
    StencilBit0,
    StencilBit1,
    StencilBit2,
    StencilBit3,
    StencilBit4,
    StencilBit5,
    StencilBit6,
];
pub(super) const SHUNT: [Flag; 8] = [
    ShuntBit0, ShuntBit1, ShuntBit2, ShuntBit3, ShuntBit4, ShuntBit5, ShuntBit6, ShuntBit7,
];
pub(super) const SIGNAL: [Flag; 3] = [SignalBit0, SignalBit1, SignalBit2];
pub(super) const BOILER: [Flag; 6] = [
    BoilerBit0, BoilerBit1, BoilerBit2, BoilerBit3, BoilerBit4, BoilerBit5,
];

pub(super) const INITIAL: [u8; 5] = [3, 5, 1, 4, 2];
pub(super) const KEY: [u8; 5] = [2, 5, 1, 4, 3];
pub(super) const ORDER: [usize; 5] = [1, 0, 2, 2, 0];
pub(super) const STOPS: [u8; 3] = [7, 3, 9];
pub(super) const STROKE: [i8; 3] = [2, -3, 5];
pub(super) const LIGHT: u8 = 3;

// Position in each comparison. -1 and 1 are the two pans, zero is the rack.
pub(super) const PAIRS: [[i8; 5]; 4] = [
    [0, 0, 0, 0, 0],
    [-1, -1, 1, 1, 0],
    [-1, 1, 1, 0, -1],
    [1, 0, -1, 1, -1],
];

pub(super) fn bits(f: &Keys, keys: &[Flag]) -> u8 {
    keys.iter()
        .enumerate()
        .fold(0, |v, (i, k)| v | ((f.contains(k) as u8) << i))
}
pub(super) fn save(f: &mut Keys, keys: &[Flag], value: u8) {
    for (i, k) in keys.iter().enumerate() {
        if value & (1 << i) == 0 {
            f.remove(k);
        } else {
            f.insert(*k);
        }
    }
}

// Factoradic indices keep the order stable across respawns. Invalid codes
// fall back to the unloaded rack when reading an old or incomplete save.
pub(super) fn rank(row: &[u8]) -> u8 {
    let mut code = 0;
    for (i, &v) in row.iter().enumerate() {
        code = code * (row.len() - i) as u8 + row[i + 1..].iter().filter(|&&k| k < v).count() as u8;
    }
    code
}
pub(super) fn unpack<const N: usize>(mut code: u8, initial: [u8; N]) -> [u8; N] {
    let mut row = [0; N];
    for i in (0..N).rev() {
        let radix = (N - i) as u8;
        let v = 1 + code % radix;
        code /= radix;
        row[i] = v;
        for next in &mut row[i + 1..] {
            if *next >= v {
                *next += 1;
            }
        }
    }
    if code == 0 { row } else { initial }
}
pub(super) fn change(mut row: [u8; 5], lever: usize) -> [u8; 5] {
    match lever {
        0 => row[..3].rotate_left(1),
        1 => row.swap(1, 3),
        _ => row[2..].rotate_right(1),
    }
    row
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct Sidings {
    pub cars: [u8; 4],
    pub lengths: [usize; 3],
}
pub(super) const MIXED: Sidings = Sidings {
    cars: [4, 2, 3, 1],
    lengths: [4, 0, 0],
};
pub(super) const COUPLED: Sidings = Sidings {
    cars: [1, 2, 3, 4],
    lengths: [4, 0, 0],
};

impl Sidings {
    fn end(self, i: usize) -> usize {
        self.lengths[..=i].iter().sum()
    }
    pub fn slot(self, id: u8) -> (usize, usize) {
        let n = self.cars.iter().position(|&k| k == id).unwrap();
        let i = (0..3).find(|&i| n < self.end(i)).unwrap();
        (i, n + self.lengths[i] - self.end(i))
    }
    pub fn transfer(self, from: usize, to: usize) -> Option<(Self, u8)> {
        if from == to || self.lengths[from] == 0 || self.lengths[to] >= [4, 2, 2][to] {
            return None;
        }
        let mut result = self;
        let a = self.end(from) - 1;
        let b = self.end(to) - usize::from(from < to);
        if a < b {
            result.cars[a..=b].rotate_left(1);
        } else {
            result.cars[b..=a].rotate_right(1);
        }
        result.lengths[from] -= 1;
        result.lengths[to] += 1;
        Some((result, self.cars[a]))
    }
    pub fn encode(self) -> u8 {
        let dims = (self.lengths[1] + self.lengths[2] * 3) as u8;
        (rank(&self.cars) + dims * 24) ^ rank(&MIXED.cars)
    }
    pub fn decode(code: u8) -> Self {
        let n = code ^ rank(&MIXED.cars);
        if n >= 216 {
            return MIXED;
        }
        let a = ((n / 24) % 3) as usize;
        let b = (n / 72) as usize;
        Self {
            cars: unpack(n % 24, MIXED.cars),
            lengths: [4 - a - b, a, b],
        }
    }
}
pub(super) fn pump(pressure: u8, n: usize, lever: usize) -> Option<(u8, usize)> {
    let new = pressure as i8 + STROKE[lever];
    if !(0..=10).contains(&new) {
        return None;
    }
    let pressure = new as u8;
    Some((pressure, n + usize::from(STOPS.get(n) == Some(&pressure))))
}
