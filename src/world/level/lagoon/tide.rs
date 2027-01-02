//! The shop sign is a forward-only traffic puzzle. Keeping a leading bit
//! in the move history makes undo unambiguous after a save, even when two
//! different games reach the same row of fish.
use super::*;
const HISTORY: [Flag; 16] = [
    ShoalBit0, ShoalBit1, ShoalBit2, ShoalBit3, ShoalBit4, ShoalBit5, ShoalBit6, ShoalBit7,
    ShoalBit8, ShoalBit9, ShoalBit10, ShoalBit11, ShoalBit12, ShoalBit13, ShoalBit14, ShoalBit15,
];
const SONG: [Flag; 3] = [LessonBit0, LessonBit1, LessonBit2];
const FORKS: [Flag; 4] = [KeelBit0, KeelBit1, KeelBit2, KeelBit3];
const SHUTTERS: [Flag; 6] = [LampBit0, LampBit1, LampBit2, LampBit3, LampBit4, LampBit5];
fn bits(f: &Keys, keys: &[Flag]) -> u16 {
    keys.iter()
        .enumerate()
        .fold(0, |a, (i, k)| a | ((f.contains(k) as u16) << i))
}
fn record(f: &mut Keys, keys: &[Flag], v: u16) {
    for (i, k) in keys.iter().enumerate() {
        if v & (1 << i) != 0 {
            f.insert(*k);
        } else {
            f.remove(k);
        }
    }
}

pub(super) const BEGIN: [i8; 7] = [1, 2, 3, 0, -1, -2, -3];
pub(super) const EXCHANGED: [i8; 7] = [-1, -2, -3, 0, 1, 2, 3];
pub(super) const LESSON: [usize; 5] = [2, 0, 1, 0, 2];
pub(super) const SLOTS: [u8; 3] = [1, 3, 3];
pub(super) const CHANNEL: u8 = 0b1001;
pub(super) const PITCH: f32 = 3.06;
pub(super) const BALL: f32 = 3.6;
pub(super) const PLATE: f32 = 4.32;

pub(super) fn advance(mut fish: [i8; 7], blue: bool) -> Option<[i8; 7]> {
    let gap = fish.iter().position(|&a| a == 0)?;
    let sign = if blue { -1 } else { 1 };
    let mut from = gap as isize - sign as isize;
    if fish.get(from as usize)?.signum() == -sign {
        from -= sign as isize;
    }
    if fish.get(from as usize)?.signum() != sign {
        return None;
    }
    fish.swap(gap, from as usize);
    Some(fish)
}
pub(super) fn school(v: u16) -> Option<[i8; 7]> {
    if v == 0 {
        return None;
    }
    let mut row = BEGIN;
    for bit in (0..v.ilog2()).rev() {
        row = advance(row, v & (1 << bit) != 0)?;
    }
    Some(row)
}
fn places(fish: [i8; 7]) -> [f32; 6] {
    [1, 2, 3, -1, -2, -3].map(|v| fish.iter().position(|&a| a == v).unwrap() as f32)
}
// The third ring drives the second backwards. The middle drives the
// outside, whose own control has a ratchet with no return coupling.
pub(super) fn shutter(mut rings: [u8; 3], i: usize) -> [u8; 3] {
    rings[i] = (rings[i] + 1) % 4;
    if i == 1 {
        rings[0] = (rings[0] + 1) % 4;
    }
    if i == 2 {
        rings[1] = (rings[1] + 3) % 4;
    }
    rings
}
pub(super) fn here(hub: Vec3, i: usize, n: usize) -> Vec3 {
    hub + Z * PLATE + X * ((i as f32 - (n - 1) as f32 * 0.5) * PITCH)
}
fn index(at: Vec3, base: Vec3, n: usize) -> usize {
    (((at.x - base.x) / PITCH + (n - 1) as f32 * 0.5).round() as usize).min(n - 1)
}

#[derive(Clone, Debug)]
pub(crate) struct Tide {
    history: u16,
    pub(super) fish: [i8; 7],
    pub(super) x: [f32; 6],
    pub(super) lesson: usize,
    pub(super) mask: u8,
    pub(super) plates: [f32; 4],
    pub(super) rings: [u8; 3],
    pub(super) angles: [f32; 3],
    pub(super) drop: Option<f32>,
    pub(super) stroke: Option<f32>,
    pub(super) school_lamp: f32,
    pub(super) last: usize,
    pub(super) spill: bool,
    pub(super) amber: f32,
    focus: Camera,
    hold: f32,
}
impl Default for Tide {
    fn default() -> Self {
        Self {
            history: 1,
            fish: BEGIN,
            x: places(BEGIN),
            lesson: 0,
            mask: 0,
            plates: [0.; 4],
            rings: [0; 3],
            angles: [0.; 3],
            drop: None,
            stroke: None,
            school_lamp: 0.,
            last: 0,
            spill: false,
            amber: 0.,
            focus: Default::default(),
            hold: 0.,
        }
    }
}
impl Tide {
    pub(crate) fn restore(&mut self, f: &Keys) {
        *self = Self::default();
        let history = bits(f, &HISTORY);
        if let Some(row) = school(history) {
            self.fish = row;
            self.history = history;
        }
        if f.contains(&JarVent) {
            self.fish = EXCHANGED;
        }
        self.x = places(self.fish);
        self.lesson = if f.contains(&SchoolBell) {
            LESSON.len()
        } else {
            bits(f, &SONG) as usize % LESSON.len()
        };
        self.mask = if f.contains(&PearlWeight) {
            CHANNEL
        } else {
            bits(f, &FORKS) as u8
        };
        self.plates = std::array::from_fn(|i| ((self.mask >> i) & 1) as f32);
        let code = bits(f, &SHUTTERS) as u8;
        self.rings = if f.contains(&BeaconLatch) {
            SLOTS
        } else {
            std::array::from_fn(|i| (code >> (i * 2)) & 3)
        };
        self.angles = self.rings.map(f32::from);
    }
    fn focus(&mut self, at: Vec3, eye: Vec3, hold: f32) {
        self.focus = Camera {
            eye,
            target: at,
            fov_y: 0.93,
            ..Default::default()
        };
        self.hold = hold;
    }
    pub(crate) fn looking(&self) -> bool {
        self.hold > 0. || self.stroke.is_some()
    }
    pub(crate) fn steer(&mut self, i: &Input) -> bool {
        if self.stroke.is_some_and(|t| t > 0.95) && i.interact.pressed {
            self.stroke = Some(whale::TIME);
        }
        if i.mv.length_squared() > 0.032 || i.look.length_squared() > 0.0001 || i.jump.pressed {
            self.hold = 0.;
        }
        self.stroke.is_some()
    }
    pub(crate) fn view(&self, c: &mut Camera, reduced: bool) {
        if let Some(t) = self.stroke {
            whale::view(c, t, reduced);
        } else if self.hold > 0. {
            *c = self.focus;
        }
    }
    pub(crate) fn ready(&self, d: Device, f: &Keys) -> bool {
        match d.sets {
            Some(VentClosed | MarketClosed | ArchFeed) => {
                f.contains(&ReserveFeed) && !f.contains(&AirLock)
            }
            Some(PearlWeight) => self.drop.is_none() && d.ready(f),
            None => self.stroke.is_none() && d.ready(f),
            _ => d.ready(f),
        }
    }
    pub(crate) fn tick(&mut self, dt: f32, f: &mut Keys, checkpoint: u32, ev: &mut Vec<Event>) {
        self.hold = (self.hold - dt).max(0.);
        self.school_lamp = (self.school_lamp - dt).max(0.);
        self.amber = (self.amber - dt).max(0.);
        for (x, to) in self.x.iter_mut().zip(places(self.fish)) {
            *x += (to - *x).clamp(-dt * 3.1, dt * 3.1);
        }
        for (i, h) in self.plates.iter_mut().enumerate() {
            *h += (((self.mask >> i) & 1) as f32 - *h).clamp(-dt * 2.95, dt * 2.95);
        }
        for (a, k) in self.angles.iter_mut().zip(self.rings) {
            let delta = (k as f32 - *a + 2.).rem_euclid(4.) - 2.;
            *a = (*a + delta.clamp(-dt * 1.85, dt * 1.85)).rem_euclid(4.);
        }
        if let Some(t) = self.drop {
            let now = t + dt;
            if (t * 5. / BALL) as i32 != (now * 5. / BALL) as i32 {
                ev.push(Event::Sfx(Sfx::Lever, G));
            }
            if now >= BALL {
                self.drop = None;
                if self.mask == CHANNEL {
                    f.insert(PearlWeight);
                    ev.push(Event::Progress(checkpoint));
                    ev.push(Event::Sfx(Sfx::Bell, G));
                    ev.push(Event::Rumble(0.17, 0.39));
                } else {
                    self.amber = 1.4;
                    ev.push(Event::Sfx(Sfx::BlockPush, G));
                }
            } else {
                self.drop = Some(now);
            }
        }
        if let Some(t) = self.stroke {
            let now = t + dt;
            for (beat, sound) in [
                (0.51, Sfx::Bell),
                (2.31, Sfx::HardLand),
                (5.02, Sfx::Relic),
                (7.19, Sfx::HardLand),
            ] {
                if t < beat && now >= beat {
                    ev.push(Event::Sfx(sound, H));
                    ev.push(Event::Rumble(0.27, 0.46));
                }
            }
            if now >= whale::TIME {
                self.stroke = None;
                ev.push(Event::RelicTaken);
            } else {
                self.stroke = Some(now);
            }
        }
    }

    pub(crate) fn operate(
        &mut self,
        d: Device,
        p: Vec3,
        f: &mut Keys,
        ev: &mut Vec<Event>,
    ) -> bool {
        if !self.ready(d, f) {
            return false;
        }
        let mut sound = Sfx::Lever;
        let solved = match d.sets {
            Some(JarVent) => {
                let i = index(p, J, 3);
                let next = if i == 1 {
                    self.history >> 1
                } else {
                    self.history.checked_mul(2).unwrap_or(0) | u16::from(i == 2)
                };
                self.focus(J + vec3(0., 3.47, 9.), J + vec3(0., 4.19, 0.84), 2.26);
                if let Some(row) = school(next) {
                    self.history = next;
                    self.fish = row;
                    record(f, &HISTORY, next);
                } else {
                    self.amber = 0.94;
                    ev.push(Event::Sfx(Sfx::BlockPush, p));
                    return false;
                }
                self.fish == EXCHANGED
            }
            Some(SchoolBell) => {
                let i = index(p, E, 3);
                self.last = i;
                self.spill = i != LESSON[self.lesson];
                self.lesson = if self.spill {
                    usize::from(i == LESSON[0])
                } else {
                    self.lesson + 1
                };
                self.school_lamp = 1.18;
                self.focus(E + vec3(0., 3.94, 8.51), E + vec3(0., 4.29, -1.48), 2.21);
                record(f, &SONG, self.lesson as u16);
                sound = if self.spill {
                    Sfx::BlockPush
                } else {
                    [Sfx::Gem, Sfx::Bell, Sfx::Checkpoint][i]
                };
                self.lesson == LESSON.len()
            }
            Some(k @ (VentClosed | MarketClosed | ArchFeed)) => {
                if !f.remove(&k) {
                    f.insert(k);
                }
                // With the market sealed the footbridge rises, but the
                // far bell starves. Removing the bypass restores flow.
                if k == MarketClosed && f.contains(&MarketClosed) {
                    self.focus(
                        vec3(-29.453, 13.52, 113.55),
                        vec3(-37.379, 18.08, 119.211),
                        2.34,
                    );
                } else {
                    // Look up from the pool. At the height of the bell the
                    // light on its lower rim hides the raised floats.
                    self.focus(F + vec3(0., 4.74, 8.27), F + vec3(0., 3.32, -2.14), 2.31);
                }
                if f.contains(&VentClosed) && !f.contains(&MarketClosed) && f.contains(&ArchFeed) {
                    f.insert(AirLock);
                    ev.push(Event::Burst(Burst::Splash, p, Y));
                    ev.push(Event::Sfx(Sfx::Bell, p));
                    self.focus(F + vec3(-36., -1.7, 0.), F + vec3(-10., 3.6, 1.94), 4.42);
                } else {
                    ev.push(Event::Sfx(sound, p));
                }
                return true;
            }
            Some(PearlWeight) => {
                let i = index(p, G, 5);
                self.amber = 0.;
                if i == 2 {
                    self.drop = Some(0.);
                } else {
                    self.mask ^= 1 << if i > 2 { i - 1 } else { i };
                    record(f, &FORKS, self.mask.into());
                }
                self.focus(
                    G + vec3(0., 5.65, 9.65),
                    G + vec3(0., 5.61, -2.76),
                    if i == 2 { BALL + 1.01 } else { 2.16 },
                );
                false
            }
            Some(BeaconLatch) => {
                self.rings = shutter(self.rings, index(p, O, 3));
                record(
                    f,
                    &SHUTTERS,
                    (self.rings[0] | self.rings[1] << 2 | self.rings[2] << 4).into(),
                );
                self.focus(O + vec3(0., 5.66, 9.43), O + vec3(0., 5.61, -2.22), 2.23);
                self.rings == SLOTS
            }
            None => {
                self.stroke = Some(0.);
                ev.push(Event::Sfx(Sfx::Lever, p));
                return false;
            }
            _ => return d.activate(f, p, ev),
        };
        if solved {
            f.insert(d.sets.unwrap());
            ev.push(Event::Sfx(Sfx::Bell, p));
            ev.push(Event::Rumble(0.2, 0.29));
        } else {
            ev.push(Event::Sfx(sound, p));
        }
        true
    }
}

pub(crate) fn objective(f: &Keys) -> &'static str {
    [
        (JarVent, "objective.lagoon"),
        (BathShutter, "objective.sea_baths"),
        (Towline, "objective.sea_tow"),
        (Diversion, "objective.sea_tide"),
        (FerryRudder, "objective.sea_ferry"),
        (SchoolBell, "objective.sea_lesson"),
        (ReserveFeed, "objective.sea_reserve"),
        (AirLock, "objective.sea_lock"),
        (TailPin, "objective.sea_chain"),
        (PearlWeight, "objective.sea_pearl"),
        (BeaconLatch, "objective.sea_iris"),
        (Compass, "objective.sea_keeper"),
    ]
    .into_iter()
    .find(|(k, _)| !f.contains(k))
    .map_or("objective.sea_call", |(_, s)| s)
}
pub(super) fn controls(b: &mut Builder) {
    for (hub, k, n, needs) in [
        (J, JarVent, 3, None),
        (E, SchoolBell, 3, Some(FerryRudder)),
        (F, AirLock, 3, Some(ReserveFeed)),
        (G, PearlWeight, 5, Some(TailPin)),
        (O, BeaconLatch, 3, Some(PearlWeight)),
    ] {
        for i in 0..n {
            let (prompt, sets, count) = match k {
                JarVent => (
                    ["prompt.sea_coral", "prompt.sea_back", "prompt.sea_blue"][i],
                    k,
                    [1, 0, 2][i],
                ),
                SchoolBell => (
                    ["prompt.sea_one", "prompt.sea_two", "prompt.sea_three"][i],
                    k,
                    i + 1,
                ),
                AirLock => (
                    ["prompt.roofpipe", "prompt.marketpipe", "prompt.archpipe"][i],
                    [VentClosed, MarketClosed, ArchFeed][i],
                    i + 1,
                ),
                PearlWeight if i == 2 => ("prompt.sea_drop", k, 0),
                PearlWeight => ("prompt.sea_fork", k, if i > 2 { i } else { i + 1 }),
                _ => (
                    ["prompt.sea_outer", "prompt.sea_mid", "prompt.sea_core"][i],
                    k,
                    i + 1,
                ),
            };
            let (p, d) = if k == AirLock {
                airworks::control(i)
            } else {
                (here(hub, i, n), Z)
            };
            stone::winch(
                b,
                p,
                d,
                Device {
                    prompt,
                    needs,
                    sets: Some(sets),
                },
                count,
            );
        }
    }
    for (p, d, prompt, needs, sets) in [
        (
            C - X * 5.,
            -X,
            "prompt.bathgate",
            JarVent,
            Some(BathShutter),
        ),
        (K + Z * 5., Z, "prompt.towline", BathShutter, Some(Towline)),
        (L + X * 5., X, "prompt.rudder", Diversion, Some(FerryRudder)),
        (
            M + Z * 5.,
            Z,
            "prompt.fulltank",
            SchoolBell,
            Some(ReserveFeed),
        ),
        (N - X * 5., -X, "prompt.tailpin", AirLock, Some(TailPin)),
        (H - X * 5., -X, "prompt.collect", BeaconLatch, Some(Compass)),
        (H + Z * 8.2, Z, "prompt.sea_sing", Compass, None),
    ] {
        stone::winch(
            b,
            p,
            d,
            Device {
                prompt,
                needs: Some(needs),
                sets,
            },
            0,
        );
    }
}
