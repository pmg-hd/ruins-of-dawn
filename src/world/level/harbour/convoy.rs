//! A berth is a physical place in the customs basin. The little boats
//! cannot turn around, overlap, or pass one another. Either capstan can
//! undo the last move. The red prow carries the tow eye out to the boom.
use super::*;
use crate::world::level::craft::{bits, save};
use Flag::*;
use std::collections::BTreeSet;
type Flags = BTreeSet<Flag>;

#[derive(Clone, Copy)]
pub(super) struct Lighter {
    pub across: bool,
    pub lane: u8,
    pub size: u8,
    pub rest: u8,
    bits: &'static [Flag],
}
pub(super) const BOATS: [Lighter; 6] = [
    Lighter {
        across: true,
        lane: 2,
        size: 2,
        rest: 1,
        bits: &[Keel0, Keel1, Keel2],
    },
    Lighter {
        across: false,
        lane: 0,
        size: 3,
        rest: 2,
        bits: &[Keel3, Keel4],
    },
    Lighter {
        across: false,
        lane: 3,
        size: 3,
        rest: 0,
        bits: &[Keel5, Keel6],
    },
    Lighter {
        across: true,
        lane: 3,
        size: 3,
        rest: 2,
        bits: &[Keel7, Keel8],
    },
    Lighter {
        across: true,
        lane: 5,
        size: 3,
        rest: 2,
        bits: &[Keel9, Keel10],
    },
    Lighter {
        across: false,
        lane: 5,
        size: 3,
        rest: 0,
        bits: &[Keel11, Keel12],
    },
];

impl Lighter {
    fn hull(self, k: u8) -> u64 {
        let mut m = 0;
        for p in k..k + self.size {
            m |= 1u64
                << if self.across {
                    self.lane * 6 + p
                } else {
                    p * 6 + self.lane
                }
        }
        m
    }
    pub fn centre(self, at: f32) -> Vec3 {
        let middle = at + self.size as f32 * 0.5 - 3.;
        let lane = self.lane as f32 - 2.5;
        let (x, y) = if self.across {
            (middle, lane)
        } else {
            (lane, middle)
        };
        BASIN + (E * x + S * y) * CELL
    }
}
pub(super) const BASIN: Vec3 = vec3(-82., -0.238, -46.);
pub(super) const CELL: f32 = 3.47;

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub(super) struct Port(pub [u8; 6]);

impl Default for Port {
    fn default() -> Self {
        Self(BOATS.map(|v| v.rest))
    }
}
impl Port {
    pub fn read(f: &Flags) -> Self {
        let mut mask = 0;
        let mut port = Port::default();
        for (n, v) in BOATS.into_iter().enumerate() {
            let z = bits(f, v.bits) ^ v.rest;
            if z + v.size > 6 || mask & v.hull(z) != 0 {
                return Port::parked(f);
            }
            mask |= v.hull(z);
            port.0[n] = z
        }
        if f.contains(&TowEye) && !port.open() {
            Port::parked(f)
        } else {
            port
        }
    }
    fn parked(f: &Flags) -> Self {
        // A visit started before the docks were rebuilt already has
        // the eye, without a saved position for the six hulls.
        if f.contains(&TowEye) {
            Self([4, 0, 3, 0, 0, 3])
        } else {
            Self::default()
        }
    }
    pub fn open(self) -> bool {
        self.0[0] == 4
    }
    fn store(self, f: &mut Flags) {
        for (n, v) in BOATS.into_iter().enumerate() {
            save(f, v.bits, self.0[n] ^ v.rest)
        }
    }
    pub fn advance(mut self, n: usize, forward: bool) -> Option<Self> {
        let boat = BOATS[n];
        let new = self.0[n].checked_add_signed(if forward { 1 } else { -1 })?;
        if new + boat.size > 6 {
            return None;
        }
        let hull = boat.hull(new);
        for (k, o) in BOATS.iter().enumerate() {
            if n != k && hull & o.hull(self.0[k]) != 0 {
                return None;
            }
        }
        self.0[n] = new;
        Some(self)
    }
}

#[derive(Clone, Debug, Default)]
pub(super) struct Cranes {
    pub slide: [f32; 6],
    pub ropes: [f32; 12],
    pub jam: [f32; 6],
    pub wing: f32,
    pub boom: f32,
}
impl Cranes {
    pub fn reset(&mut self, f: &Flags) {
        *self = Self {
            slide: Port::read(f).0.map(f32::from),
            wing: f.contains(&QuayBird) as u8 as f32,
            boom: f.contains(&TowEye) as u8 as f32,
            ..Default::default()
        }
    }
    pub fn tick(&mut self, f: &Flags, dt: f32) {
        let goal = Port::read(f);
        for (n, p) in self.slide.iter_mut().enumerate() {
            *p += (goal.0[n] as f32 - *p).clamp(-dt * 1.98, dt * 1.98);
            self.jam[n] = (self.jam[n] - dt * 1.87).max(0.);
        }
        for p in &mut self.ropes {
            *p = (*p - dt * 1.92).max(0.)
        }
        if f.contains(&QuayBird) {
            self.wing = (self.wing + dt * 1.08).min(1.)
        }
        if f.contains(&TowEye) {
            self.boom = (self.boom + dt * 0.65).min(1.)
        }
    }
    pub fn tug(&mut self, f: &mut Flags, n: usize, p: Vec3, ev: &mut Vec<Event>) {
        let k = n / 2;
        self.ropes[n] = 1.;
        let was = Port::read(f);
        // Complete a stroke before the neighbouring hull can enter the
        // newly vacated slot. Interrupted strokes settle from the save.
        if self
            .slide
            .iter()
            .zip(was.0)
            .any(|(a, b)| (*a - b as f32).abs() > 0.006)
        {
            return;
        }
        if let Some(port) = was.advance(k, n % 2 == 1) {
            port.store(f);
            ev.push(Event::Sfx(Sfx::Lever, p));
            if port.open() {
                f.insert(TowEye);
                ev.push(Event::Sfx(Sfx::Bell, p));
            }
        } else {
            self.jam[k] = 1.;
            ev.push(Event::Sfx(Sfx::BlockPush, p))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashSet, VecDeque};
    #[test]
    fn every_arrangement_can_retrace_its_rope_and_reopen_the_lock() {
        let mut todo = VecDeque::from([(Port::default(), 0)]);
        let mut visited = HashSet::new();
        let mut first = None;
        let mut f = Flags::new();
        while let Some((p, d)) = todo.pop_front() {
            if !visited.insert(p) {
                continue;
            }
            p.store(&mut f);
            assert_eq!(Port::read(&f), p);
            if p.open() {
                first.get_or_insert(d);
                continue;
            }
            for i in 0..6 {
                for a in [true, false] {
                    if let Some(q) = p.advance(i, a) {
                        assert_eq!(q.advance(i, !a), Some(p));
                        todo.push_back((q, d + 1))
                    }
                }
            }
        }
        assert_eq!(first, Some(15));
        assert_eq!(visited.len(), 210);
        assert!(Port::read(&Flags::from([TowEye])).open());
        assert_eq!(Port::read(&Flags::from([Keel2])), Port::default());
    }
}
