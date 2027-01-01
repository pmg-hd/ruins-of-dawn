//! The order and indices of the old deeds are permanent. New settings live
//! after them. Zero means a machine in the condition in which Kaia found it.
use super::*;
pub(super) const MARKET: &[Flag] = &[
    DyeLath0, DyeLath1, DyeLath2, DyeLath3, DyeLath4, DyeLath5, DyeLath6,
];
pub(super) const WEIR: &[Flag] = &[
    LockLath0, LockLath1, LockLath2, LockLath3, LockLath4, LockLath5, LockLath6, LockLath7,
    LockLath8, LockLath9,
];
pub(super) const SLACK: &[Flag] = &[Slack0, Slack1];
pub(super) const PIPES: &[Flag] = &[Reed0, Reed1, Reed2, Reed3, Reed4, Reed5, Reed6];
pub(super) const SMALL: &[Flag] = &[Orchard0, Orchard1, Orchard2, Orchard3, Orchard4];
pub(super) const LARGE: &[Flag] = &[
    WellStone0, WellStone1, WellStone2, WellStone3, WellStone4, WellStone5,
];
pub(super) const MAP: &[Flag] = &[CityMap0, CityMap1, CityMap2, CityMap3, CityMap4];
pub(super) const FRUIT: &[Flag] = &[GateFruit0, GateFruit1];
pub(super) const HANDS: [Flag; 3] = [WheelPath, GardenRoot, WindPath];
pub(super) const NAMES: [Flag; 3] = [Wave, LeafStone, NamesLift];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Rack(pub [u8; 4]);
impl Rack {
    pub fn read(f: &Keys, big: bool) -> Self {
        let (k, start, lock) = if big {
            (WEIR, [2, 4, 1, 1], WheelPath)
        } else {
            (MARKET, [2, 4, 2, 0], CanalPaddle)
        };
        if f.contains(&lock) {
            return Self([0; 4]);
        }
        let mut n = settings(f, k);
        Self(start.map(|a| {
            let v = (a + n % 5) % 5;
            n /= 5;
            v as u8
        }))
    }
    pub fn store(self, f: &mut Keys, big: bool) {
        let (keys, start) = if big {
            (WEIR, [2, 4, 1, 1])
        } else {
            (MARKET, [2, 4, 2, 0])
        };
        let n = (0..4)
            .rev()
            .fold(0, |a, j| a * 5 + u16::from((5 + self.0[j] - start[j]) % 5));
        record(f, keys, n)
    }
    // The last linkage uses a straight belt instead of crossed teeth.
    pub fn shift(mut self, i: usize, rows: usize) -> Self {
        self.0[i] = (self.0[i] + 1) % 5;
        let j = (i + 1) % rows;
        self.0[j] = (self.0[j] + if j == 0 { 1 } else { 4 }) % 5;
        self
    }
    pub fn slit(self, row: usize, j: usize) -> bool {
        matches!((j + 5 - self.0[row] as usize) % 5, 1 | 3)
    }
    pub fn falls(self, col: usize, rows: usize) -> usize {
        (0..rows).take_while(|&i| self.slit(i, col)).count()
    }
    pub fn clear(self, rows: usize) -> bool {
        [1, 3].iter().all(|&j| self.falls(j, rows) == rows)
    }
}
fn settings(f: &Keys, k: &[Flag]) -> u16 {
    k.iter()
        .enumerate()
        .fold(0, |s, (i, x)| s | ((f.contains(x) as u16) << i))
}
fn record(f: &mut Keys, k: &[Flag], value: u16) {
    for (i, x) in k.iter().enumerate() {
        if value & (1 << i) == 0 {
            f.remove(x);
        } else {
            f.insert(*x);
        }
    }
}

pub(super) const REEDS: [usize; 5] = [2, 0, 4, 1, 3];
const FOUND: [usize; 5] = [3, 1, 0, 4, 2];
// A rank in a permutation of five pipes is enough, including on a partial save.
pub(super) fn rank(p: [usize; 5]) -> u8 {
    let mut n = 0;
    for (i, &v) in p.iter().enumerate() {
        n = n * (5 - i) + p[i + 1..].iter().filter(|&&x| x < v).count();
    }
    n as u8
}
pub(super) fn pipes(f: &Keys) -> [usize; 5] {
    if f.contains(&WindPath) {
        return REEDS;
    }
    let mut n = ((bits(f, PIPES) as usize + rank(FOUND) as usize) % 120) as u8;
    let mut pool = [0, 1, 2, 3, 4];
    let mut out = [0; 5];
    for (i, k) in [24, 6, 2, 1, 1].into_iter().enumerate() {
        let j = (n / k) as usize;
        n %= k;
        out[i] = pool[j];
        pool[j..].rotate_left(1);
    }
    out
}
pub(super) fn swap(f: &mut Keys, i: usize) -> bool {
    let mut p = pipes(f);
    p.swap(i, i + 1);
    save(f, PIPES, (rank(p) + 120 - rank(FOUND)) % 120);
    p == REEDS
}

#[derive(Clone, Copy)]
pub(super) struct Bed {
    pub size: usize,
    pub stone: &'static [u8],
    pub key: Flag,
    pub slots: &'static [Flag],
    pub goals: u8,
}
pub(super) const BEDS: [Bed; 2] = [
    Bed {
        size: 5,
        stone: b"s..#..#1..............#..",
        key: GardenRoot,
        slots: SMALL,
        goals: 1,
    },
    Bed {
        size: 7,
        stone: b"s.3.#.......#.#...##....#..1............#.2##.#..",
        key: Sleeve,
        slots: LARGE,
        goals: 3,
    },
];
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Default)]
pub(super) struct Seed {
    pub at: usize,
    pub passed: u8,
}
impl Bed {
    pub fn read(self, f: &Keys) -> Seed {
        if f.contains(&self.key) {
            let at = self
                .stone
                .iter()
                .position(|&k| k == b'0' + self.goals)
                .unwrap();
            return Seed {
                at,
                passed: self.goals,
            };
        }
        let at = bits(f, self.slots) as usize;
        if self.stone.get(at).is_none_or(|c| *c == b'#') {
            return Seed::default();
        }
        Seed {
            at,
            passed: if self.goals == 1 {
                0
            } else {
                bits(f, FRUIT).min(2)
            },
        }
    }
    pub fn save(self, f: &mut Keys, p: Seed) {
        save(f, self.slots, p.at as u8);
        if self.goals > 1 {
            save(f, FRUIT, p.passed)
        }
    }
    // Each retainer catches on a settled ball, never on one rolling past it.
    // The centre rope returns both the ball and the ratchet.
    pub fn roll(self, mut p: Seed, j: usize) -> Seed {
        if j == 4 {
            return Seed::default();
        }
        let (dx, dy) = [(-1, 0), (0, 1), (0, -1), (1, 0)][j];
        while let (Some(x), Some(y)) = (
            (p.at % self.size).checked_add_signed(dx),
            (p.at / self.size).checked_add_signed(dy),
        ) {
            if x >= self.size || y >= self.size || self.stone[y * self.size + x] == b'#' {
                break;
            }
            p.at = y * self.size + x;
        }
        if self.stone[p.at] == b'1' + p.passed {
            p.passed += 1
        }
        p
    }
}

// A quarter turn about a fixed world axis. The six faces and four
// possible meridians form a group of 24, held in five save bits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct GlobePose(pub u8);
impl GlobePose {
    const AXES: [Vec3; 6] = [Y, Z, X, Vec3::NEG_Z, Vec3::NEG_X, Vec3::NEG_Y];
    pub fn read(f: &Keys) -> Self {
        if f.contains(&Globe) {
            Self(0)
        } else {
            Self((bits(f, MAP) + 17) % 24)
        }
    }
    pub fn store(self, f: &mut Keys) {
        save(f, MAP, (self.0 + 7) % 24)
    }
    pub fn rotation(self) -> Quat {
        let up = Self::AXES[(self.0 / 4) as usize];
        let base = if up.z.abs() > 0.9 { X } else { Z };
        let z = [base, up.cross(base), -base, base.cross(up)][(self.0 % 4) as usize];
        Quat::from_mat3(&Mat3::from_cols(up.cross(z), up, z))
    }
    pub fn turn(self, j: usize) -> Self {
        let r = Quat::from_axis_angle([X, Y][j], FRAC_PI_2) * self.rotation();
        (0..24)
            .map(Self)
            .find(|p| p.rotation().dot(r).abs() > 0.999)
            .unwrap()
    }
}
