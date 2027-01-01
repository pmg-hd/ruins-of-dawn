//! The instruments encode only durable detents. A saved game can land
//! mid-repair without persisting an in-flight camera or a stale animation.
use super::*;

const ELBOWS: [Flag; 8] = [
    FlameQuarter,
    FlameHalf,
    AshQuarter,
    AshHalf,
    CoilQuarter,
    CoilHalf,
    HearthQuarter,
    HearthHalf,
];
const SILK: [Flag; 6] = [SilkOne, SilkTwo, SilkThree, SilkFour, SilkFive, SilkSix];
const STEAM: [Flag; 8] = [
    HotOne, HotTwo, HotFour, HotEight, ColdOne, ColdTwo, ColdFour, ColdEight,
];
const ORDER: [Flag; 5] = [
    BellRankOne,
    BellRankTwo,
    BellRankFour,
    BellRankEight,
    BellRankSixteen,
];
pub(super) const SILK_PATTERN: u8 = 0b110010;
pub(super) const HEARTH: [u8; 4] = [1, 3, 2, 0];
pub(super) const OFFSET: [u8; 4] = [2, 1, 3, 2];
pub(super) const MARKS: [i8; 2] = [7, 8];
pub(super) const PLATES: [i8; 2] = [2, 3];
pub(super) const BELL_ORDER: [u8; 4] = [3, 2, 0, 1];
const SORTED: [u8; 4] = [0, 1, 2, 3];

fn load(f: &BTreeSet<Flag>, bits: &[Flag]) -> u8 {
    bits.iter()
        .enumerate()
        .fold(0, |v, (i, key)| v | (u8::from(f.contains(key)) << i))
}
fn store(f: &mut BTreeSet<Flag>, bits: &[Flag], value: u8) {
    for (i, key) in bits.iter().enumerate() {
        if (value >> i) & 1 != 0 {
            f.insert(*key);
        } else {
            f.remove(key);
        }
    }
}

// Lehmer code keeps the four hanging pieces a permutation. All twenty
// four orders fit in five bits. Code zero is the untouched instrument.
pub(super) fn rank(bells: [u8; 4]) -> u8 {
    let mut rest = BELL_ORDER.to_vec();
    let mut n = 0;
    for bell in bells {
        let i = rest.iter().position(|v| *v == bell).unwrap();
        n = n * rest.len() as u8 + i as u8;
        rest.remove(i);
    }
    n
}
pub(super) fn unrank(mut n: u8) -> [u8; 4] {
    n %= 24;
    let mut rest = BELL_ORDER.to_vec();
    [6, 2, 1, 1].map(|stride| {
        let i = n / stride;
        n %= stride;
        rest.remove(i as usize)
    })
}

#[derive(Clone, Debug)]
pub(crate) struct Choir {
    pub(super) elbow: [u8; 4],
    pub(super) silk: u8,
    pub(super) gauge: [i8; 2],
    pub(super) bells: [u8; 4],
    pub(super) angle: [f32; 4],
    pub(super) sash: [f32; 6],
    pub(super) piston: [f32; 2],
    pub(super) places: [f32; 4],
    pub(super) thaw: f32,
    pub(super) rotor: f32,
    pub(super) drum: f32,
    pub(super) cap: f32,
    pub(super) strike: Option<f32>,
    pub(super) awake: bool,
    pub(super) cable: cradle::Travel,
    focus: Camera,
    hold: f32,
    flash: f32,
}
impl Default for Choir {
    fn default() -> Self {
        Self {
            elbow: OFFSET,
            silk: 0,
            gauge: PLATES,
            bells: BELL_ORDER,
            angle: OFFSET.map(f32::from),
            sash: [0.; 6],
            piston: PLATES.map(f32::from),
            places: [2., 3., 1., 0.],
            thaw: 0.,
            rotor: 0.,
            drum: 0.,
            cap: 0.,
            strike: None,
            awake: false,
            cable: Default::default(),
            focus: Default::default(),
            hold: 0.,
            flash: 0.,
        }
    }
}

pub(super) fn toggle(mask: u8, i: usize) -> u8 {
    let middle = 1 << i;
    mask ^ ((middle | (middle << 1) | (middle >> 1)) & 63)
}
pub(super) fn pump(start: [i8; 2], i: usize) -> Option<[i8; 2]> {
    let delta = if i == 0 { [3, -1] } else { [-1, 2] };
    let candidate = [start[0] + delta[0], start[1] + delta[1]];
    candidate
        .iter()
        .all(|v| (0..=9).contains(v))
        .then_some(candidate)
}
fn index(at: Vec3, base: Vec3, n: usize) -> usize {
    (((at.x - base.x) / 3.12 + (n - 1) as f32 * 0.5).round() as usize).min(n - 1)
}
fn drift(v: &mut f32, goal: f32, max: f32) {
    *v += (goal - *v).clamp(-max, max);
}

impl Choir {
    pub(crate) fn restore(&mut self, f: &BTreeSet<Flag>) {
        *self = Self::default();
        let bits = load(f, &ELBOWS);
        for i in 0..4 {
            self.elbow[i] = if f.contains(&Stove) {
                HEARTH[i]
            } else {
                (OFFSET[i] + ((bits >> (i * 2)) & 3)) % 4
            };
        }
        self.angle = self.elbow.map(f32::from);
        self.silk = if f.contains(&Cloth) {
            SILK_PATTERN
        } else {
            load(f, &SILK)
        };
        for (i, v) in self.sash.iter_mut().enumerate() {
            *v = ((self.silk >> i) & 1) as f32;
        }
        let steam = load(f, &STEAM);
        self.gauge = if f.contains(&Thaw) || (f.contains(&LowBaffle) && f.contains(&HighBaffle)) {
            MARKS
        } else {
            [
                (((steam & 15) ^ 2).min(9)) as i8,
                (((steam >> 4) ^ 3).min(9)) as i8,
            ]
        };
        self.piston = self.gauge.map(f32::from);
        self.bells = if f.contains(&BellStop) {
            SORTED
        } else {
            unrank(load(f, &ORDER))
        };
        for (i, b) in self.bells.iter().enumerate() {
            self.places[*b as usize] = i as f32;
        }
        self.cap = if f.contains(&Trap) { 1. } else { 0. };
        self.thaw = if f.contains(&Thaw) { 1. } else { 0. };
    }
    pub(crate) fn looking(&self) -> bool {
        self.hold > 0. || self.strike.is_some()
    }
    pub(crate) fn steer(&mut self, input: &Input) -> bool {
        if self.strike.is_some_and(|t| t > 0.74) && input.interact.pressed {
            self.strike = Some(wings::DURATION);
            return true;
        }
        if input.mv.length_squared() > 0.034
            || input.jump.pressed
            || input.look.length_squared() > 0.0001
        {
            self.hold = 0.;
        }
        self.strike.is_some()
    }
    pub(crate) fn view(&self, c: &mut Camera, reduced: bool) {
        if let Some(t) = self.strike {
            wings::view(c, t, reduced);
        } else if self.hold > 0. {
            *c = self.focus;
        }
    }
    fn look(&mut self, at: Vec3, span: f32, height: f32) {
        self.focus = Camera {
            eye: at + vec3(0., height + 0.64, 8.7 - span),
            target: at + vec3(0., height, 8.7),
            fov_y: 0.9,
            ..Default::default()
        };
        self.hold = 2.72;
    }
    pub(crate) fn tick(&mut self, dt: f32, p: Vec3, f: &BTreeSet<Flag>, ev: &mut Vec<Event>) {
        self.hold = (self.hold - dt).max(0.);
        self.flash = (self.flash - dt).max(0.);
        if f.contains(&Thaw) {
            self.thaw = (self.thaw + dt * 0.236).min(1.);
        }
        if f.contains(&WindDrive) {
            self.cable.tick(dt, p, ev);
            self.drum = self.cable.angle();
        }
        if f.contains(&Trap) {
            self.cap = (self.cap + dt * 0.93).min(1.);
        }
        if f.contains(&Flue) {
            self.rotor = (self.rotor + dt * 0.614).rem_euclid(TAU);
        }
        for (i, v) in self.angle.iter_mut().enumerate() {
            let dir = (self.elbow[i] as f32 - *v + 2.).rem_euclid(4.) - 2.;
            *v = (*v + dir.clamp(-dt * 2.3, dt * 2.3)).rem_euclid(4.);
        }
        for (i, v) in self.sash.iter_mut().enumerate() {
            drift(v, ((self.silk >> i) & 1) as f32, dt * 2.7);
        }
        for (v, t) in self.piston.iter_mut().zip(self.gauge) {
            drift(v, t as f32, dt * 4.9);
        }
        for (i, k) in self.bells.iter().enumerate() {
            drift(&mut self.places[*k as usize], i as f32, dt * 1.66);
        }
        if let Some(t) = self.strike {
            let now = t + dt;
            for (at, sound) in [
                (1.15, Sfx::Bell),
                (3.09, Sfx::HardLand),
                (4.54, Sfx::Flutter),
                (7.42, Sfx::Relic),
            ] {
                if t < at && now >= at {
                    ev.push(Event::Sfx(sound, H));
                    ev.push(Event::Rumble(0.2, 0.47));
                }
            }
            if now >= wings::DURATION {
                self.awake = true;
                self.strike = None;
                ev.push(Event::RelicTaken);
            } else {
                self.strike = Some(now);
            }
        }
    }
    pub(crate) fn ready(&self, d: Device, f: &BTreeSet<Flag>) -> bool {
        if self.awake || self.strike.is_some() {
            return false;
        }
        if matches!(d.sets, Some(LowBaffle | HighBaffle)) {
            return f.contains(&Trap)
                && f.contains(&Flue)
                && !f.contains(&Thaw)
                && !(f.contains(&LowBaffle) && f.contains(&HighBaffle));
        }
        d.ready(f)
    }
    pub(crate) fn operate(
        &mut self,
        d: Device,
        p: Vec3,
        f: &mut BTreeSet<Flag>,
        ev: &mut Vec<Event>,
    ) -> bool {
        if !self.ready(d, f) {
            return false;
        }
        let solved = match d.sets {
            Some(Stove) => {
                let i = index(p, K, 4);
                self.elbow[i] = (self.elbow[i] + 1) % 4;
                let bits = (0..4).fold(0, |v, k| {
                    v | (((self.elbow[k] + 4 - OFFSET[k]) % 4) << (2 * k))
                });
                store(f, &ELBOWS, bits);
                self.look(K, 12.27, 6.92);
                self.elbow == HEARTH
            }
            Some(Cloth) => {
                self.silk = toggle(self.silk, index(p, L, 6));
                store(f, &SILK, self.silk);
                self.look(L, 13.14, 4.21);
                self.silk == SILK_PATTERN
            }
            Some(LowBaffle | HighBaffle) => {
                self.look(E, 13.79, 6.71);
                let i = index(p, E, 3);
                if i == 1 {
                    self.gauge = PLATES;
                } else if let Some(v) = pump(self.gauge, i / 2) {
                    self.gauge = v;
                } else {
                    self.flash = 0.55;
                    ev.push(Event::Sfx(Sfx::BlockPush, p));
                    return false;
                }
                let [lo, hi] = self.gauge;
                store(f, &STEAM, ((lo as u8) ^ 2) | (((hi as u8) ^ 3) << 4));
                if self.gauge == MARKS {
                    f.insert(LowBaffle);
                    f.insert(HighBaffle);
                    true
                } else {
                    false
                }
            }
            Some(BellStop) => {
                let i = index(p, O, 3);
                self.bells.swap(i, i + 1);
                store(f, &ORDER, rank(self.bells));
                self.look(O, 12.7, 4.28);
                self.bells == SORTED
            }
            None => {
                self.strike = Some(0.);
                self.hold = 0.;
                ev.push(Event::Sfx(Sfx::Lever, p));
                return false;
            }
            _ => {
                if !d.activate(f, p, ev) {
                    return false;
                }
                // A repair is seen from the far side of the mechanism.
                // Returning to movement immediately yields the camera.
                let shot = match d.sets {
                    Some(BellRope) => Some((J + vec3(5., 3.43, 7.), J + vec3(-5.54, 4.58, 0.))),
                    Some(Heat) => Some((C + vec3(-6., 5., 10.), C + vec3(0., 7., 34.))),
                    Some(Trap) => Some((M + vec3(-15.2, 6.7, -14.), M + vec3(2.64, 4.32, 0.))),
                    Some(Flue) => Some((N + vec3(12.41, 7.04, -15.1), N + vec3(-4.4, 5.87, 0.))),
                    Some(Vent) => Some((D + vec3(14.18, 7.4, -14.22), D + vec3(-4., 2.41, 0.))),
                    Some(WindDrive) => {
                        Some((F + vec3(-8.86, 4.93, -3.18), F + vec3(6.97, 4.17, 5.9)))
                    }
                    Some(Ladder) => Some((G + vec3(-6., 5., -8.), G + vec3(-8., -5., -26.))),
                    _ => None,
                };
                if let Some((eye, target)) = shot {
                    self.focus = Camera {
                        eye,
                        target,
                        fov_y: 1.04,
                        ..Default::default()
                    };
                    self.hold = 2.83;
                }
                return true;
            }
        };
        if solved {
            f.insert(d.sets.unwrap());
            ev.push(Event::Sfx(Sfx::Bell, p));
            ev.push(Event::Rumble(0.2, 0.31));
        } else {
            ev.push(Event::Sfx(Sfx::Lever, p));
        }
        true
    }
    pub(super) fn jammed(&self) -> bool {
        self.flash > 0.
    }
}
pub(crate) fn objective(f: &BTreeSet<Flag>) -> &'static str {
    if f.contains(&EngravedChime) {
        "objective.pass_call"
    } else if f.contains(&BellStop) {
        "objective.pass_chime"
    } else if f.contains(&WindDrive) {
        "objective.pass_sort"
    } else if f.contains(&Thaw) {
        "objective.pass_cable"
    } else if f.contains(&Flue) && f.contains(&Trap) {
        "objective.pass_steam"
    } else if f.contains(&Heat) && !f.contains(&Trap) {
        "objective.pass_release"
    } else if f.contains(&Vent) && !f.contains(&Flue) {
        "objective.pass_wind"
    } else if f.contains(&Stove) && !f.contains(&Heat) {
        "objective.pass_spring"
    } else if f.contains(&Cloth) && !f.contains(&Vent) {
        "objective.pass_gust"
    } else if f.contains(&Flue) {
        "objective.pass_heat"
    } else if f.contains(&Trap) {
        "objective.pass_vent"
    } else if f.contains(&BellRope) {
        "objective.pass"
    } else {
        "objective.pass_clapper"
    }
}
pub(super) fn controls(b: &mut Builder) {
    for (base, n, key, prompt) in [
        (K, 4, Stove, "prompt.pass_elbow"),
        (L, 6, Cloth, "prompt.pass_ribbon"),
        (E, 3, LowBaffle, "prompt.pass_pump"),
        (O, 3, BellStop, "prompt.pass_fork"),
    ] {
        for i in 0..n {
            let p = base + Z * 4.2 + X * ((i as f32 - (n - 1) as f32 * 0.5) * 3.12);
            let (s, key) = if key == LowBaffle && i == 1 {
                ("prompt.pass_bleed", key)
            } else if key == LowBaffle && i == 2 {
                ("prompt.pass_cold", HighBaffle)
            } else {
                (prompt, key)
            };
            let needs = match key {
                LowBaffle | HighBaffle => Some(Trap),
                BellStop => Some(WindDrive),
                _ => None,
            };
            craftwork::grip(
                b,
                p,
                Z,
                Device {
                    prompt: s,
                    sets: Some(key),
                    needs,
                },
                i + 1,
            );
        }
    }
    for (p, d, prompt, needs, sets) in [
        (J - X * 4.7, -X, "prompt.rope", None, Some(BellRope)),
        (
            baths::WEST - X * 3.27,
            -X,
            "prompt.heat",
            Some(Stove),
            Some(Heat),
        ),
        (M - X * 4.67, -X, "prompt.trap", Some(Heat), Some(Trap)),
        (D + X * 5.1, X, "prompt.vent", Some(Cloth), Some(Vent)),
        (N + X * 5.1, X, "prompt.flue", Some(Vent), Some(Flue)),
        (
            F + Z * 5.1,
            Z,
            "prompt.winddrive",
            Some(Thaw),
            Some(WindDrive),
        ),
        (G - X * 4.7, -X, "prompt.rung", None, Some(Ladder)),
        (
            H - X * 4.5,
            -X,
            "prompt.pass_take",
            Some(BellStop),
            Some(EngravedChime),
        ),
        (
            H + Z * 5.1,
            Z,
            "prompt.pass_strike",
            Some(EngravedChime),
            None,
        ),
    ] {
        craftwork::grip(
            b,
            p,
            d,
            Device {
                prompt,
                needs,
                sets,
            },
            0,
        );
    }
}
