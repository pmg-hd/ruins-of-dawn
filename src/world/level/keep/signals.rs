//! Gearing is integral. The mark in the save is the index of the
//! detent, never an interpolated angle. Zero encodes the starting pose.
use super::*;
const POSTERN: [Flag; 5] = [
    PosternBit0,
    PosternBit1,
    PosternBit2,
    PosternBit3,
    PosternBit4,
];
const ROOK: [Flag; 7] = [
    RookBit0, RookBit1, RookBit2, RookBit3, RookBit4, RookBit5, RookBit6,
];
const ANTLER: [Flag; 5] = [AntlerBit0, AntlerBit1, AntlerBit2, AntlerBit3, AntlerBit4];
const TUSK: [Flag; 5] = [TuskBit0, TuskBit1, TuskBit2, TuskBit3, TuskBit4];
const ROSE: [Flag; 8] = [
    RoseBit0, RoseBit1, RoseBit2, RoseBit3, RoseBit4, RoseBit5, RoseBit6, RoseBit7,
];
const PIKE: [Flag; 5] = [PikeBit0, PikeBit1, PikeBit2, PikeBit3, PikeBit4];
const KNELL: [Flag; 3] = [KnellBit0, KnellBit1, KnellBit2];
const HAWK: [Flag; 3] = [HawkBit0, HawkBit1, HawkBit2];

#[derive(Clone, Copy)]
pub(super) struct Train {
    pub key: Flag,
    pub hub: Vec3,
    pub count: usize,
    pub base: u8,
    pub initial: [u8; 4],
    pub end: [u8; 4],
    pub moves: [[u8; 4]; 4],
    pub bits: &'static [Flag],
}
const BLANK: [u8; 4] = [0; 4];
pub(super) const TRAINS: [Train; 4] = [
    Train {
        key: StagPanel,
        hub: K,
        count: 3,
        base: 3,
        initial: [1, 2, 2, 0],
        end: [0, 2, 1, 0],
        moves: [[1, 1, 0, 0], [0, 1, 1, 0], [0, 0, 1, 0], BLANK],
        bits: &ANTLER,
    },
    Train {
        key: BoarScreen,
        hub: M,
        count: 3,
        base: 3,
        initial: [1, 2, 2, 0],
        end: [1, 0, 2, 0],
        moves: [[1, 1, 0, 0], [0, 1, 1, 0], [1, 0, 1, 0], BLANK],
        bits: &TUSK,
    },
    Train {
        key: ChoirStep,
        hub: C,
        count: 4,
        base: 4,
        initial: [1, 0, 0, 1],
        end: BLANK,
        moves: [[1, 1, 0, 0], [0, 1, 0, 1], [0, 0, 1, 0], [0, 0, 1, 1]],
        bits: &ROSE,
    },
    Train {
        key: SpearRack,
        hub: E,
        count: 3,
        base: 3,
        initial: [2, 0, 0, 0],
        end: [0, 1, 2, 0],
        moves: [[1, 2, 0, 0], [0, 1, 2, 0], [0, 0, 1, 0], BLANK],
        bits: &PIKE,
    },
];
impl Train {
    pub fn advance(&self, v: [u8; 4], i: usize) -> [u8; 4] {
        std::array::from_fn(|j| (v[j] + self.moves[i][j]) % self.base)
    }
    pub fn rank(&self, v: [u8; 4]) -> u8 {
        v[..self.count]
            .iter()
            .rev()
            .fold(0, |x, &d| x * self.base + d)
    }
    pub fn store(&self, f: &mut Keys, v: [u8; 4]) {
        save(f, self.bits, self.rank(v) ^ self.rank(self.initial));
    }
    pub fn read(&self, f: &Keys) -> [u8; 4] {
        if f.contains(&self.key) {
            return self.end;
        }
        let mut n = bits(f, self.bits) ^ self.rank(self.initial);
        if u16::from(n) >= u16::from(self.base).pow(self.count as u32) {
            return self.initial;
        }
        std::array::from_fn(|_| {
            let p = n % self.base;
            n /= self.base;
            p
        })
    }
}

#[derive(Clone, Copy)]
pub(super) struct Game {
    pub hub: Vec3,
    pub goal: Flag,
    pub size: u8,
    pub blocks: &'static [u8],
    pub stop: Option<u8>,
    code: &'static [Flag],
}
pub(super) const GAMES: [Game; 2] = [
    Game {
        hub: J,
        goal: GuardSeat,
        size: 5,
        blocks: &[9, 10, 12, 23],
        stop: None,
        code: &POSTERN,
    },
    Game {
        hub: H,
        goal: RookCrown,
        size: 7,
        blocks: &[2, 4, 20, 22, 26, 31, 35, 41, 44],
        stop: Some(15),
        code: &ROOK,
    },
];
pub(super) const DIRS: [(i8, i8); 4] = [(-1, 0), (0, -1), (0, 1), (1, 0)];
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Turn {
    pub pos: u8,
    pub ivory: bool,
}
impl Game {
    pub fn goal_pos(self) -> u8 {
        self.size * self.size - 1 - self.size / 2
    }
    pub fn start(self) -> Turn {
        Turn {
            pos: self.size / 2,
            ivory: self.stop.is_none(),
        }
    }
    pub fn complete(self) -> Turn {
        Turn {
            pos: self.goal_pos(),
            ivory: true,
        }
    }
    pub fn read(self, f: &Keys) -> Turn {
        if f.contains(&self.goal) {
            return self.complete();
        }
        let v = bits(f, self.code) ^ (self.size / 2);
        let pos = v & 63;
        if pos >= self.size * self.size || self.blocks.contains(&pos) {
            return self.start();
        }
        Turn {
            pos,
            ivory: self.stop.is_none() || v & 64 != 0,
        }
    }
    pub fn store(self, f: &mut Keys, t: Turn) {
        let mark = if self.stop.is_some() && t.ivory {
            64
        } else {
            0
        };
        save(f, self.code, (t.pos | mark) ^ (self.size / 2));
    }
    pub fn slide(self, t: Turn, i: usize) -> Turn {
        let n = self.size as i8;
        let (dx, dy) = DIRS[i];
        let mut pos = t.pos;
        loop {
            let x = pos as i8 % n + dx;
            let y = pos as i8 / n + dy;
            if !(0..n).contains(&x) || !(0..n).contains(&y) {
                break;
            }
            let next = (y * n + x) as u8;
            if self.blocks.contains(&next) {
                break;
            }
            pos = next;
        }
        Turn {
            pos,
            ivory: t.ivory || self.stop == Some(pos),
        }
    }
    pub fn tile(self, i: u8) -> Vec3 {
        let side = 8.89 / self.size as f32;
        self.hub
            + vec3(
                (i % self.size) as f32 * side - 4.445 + side * 0.5,
                1.28 + (i / self.size) as f32 * side + side * 0.5,
                10.43,
            )
    }
}
// Six pins around the dial, read clockwise from the split crown.
pub(super) const SCORE: [usize; 6] = [0, 2, 1, 2, 2, 0];
pub(super) fn strike(n: usize, i: usize) -> usize {
    if SCORE.get(n) == Some(&i) {
        n + 1
    } else {
        usize::from(i == SCORE[0])
    }
}
pub(super) fn sequence(f: &Keys) -> usize {
    if f.contains(&Belfry) {
        SCORE.len()
    } else {
        (bits(f, &KNELL) as usize).min(SCORE.len() - 1)
    }
}
pub(super) fn record(f: &mut Keys, n: usize) {
    save(f, &KNELL, n as u8)
}
pub(super) const SIGHT: u8 = 5;
pub(super) const TIDE: u8 = 2;
const MOON: [Flag; 3] = [MoonBit0, MoonBit1, MoonBit2];
pub(super) fn moon(f: &Keys) -> u8 {
    if f.contains(&FalconPerch) {
        TIDE
    } else {
        bits(f, &MOON)
    }
}
pub(super) fn bird(f: &Keys) -> u8 {
    if f.contains(&FalconPerch) {
        SIGHT
    } else {
        bits(f, &HAWK)
    }
}
pub(super) fn wind(f: &mut Keys, i: usize) -> bool {
    let slot = (bird(f) + [1, 3][i]) % 8;
    save(f, &HAWK, slot);
    // The inner ratchet drives the outer ring backwards. The clutch
    // advances the moon on the second spindle instead.
    let tide = (moon(f) + [7, 2][i]) % 8;
    save(f, &MOON, tide);
    slot == SIGHT && tide == TIDE
}
