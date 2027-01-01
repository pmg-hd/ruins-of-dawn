use super::*;
use rolling::yard;
// The test truck runs on a demonstration railway at the signal box.
// Each switch physically displaces a tongue. A failed trial parks at
// its own dead end until recalled from either station.
#[derive(Default, Clone, Copy, PartialEq, Debug)]
pub(super) enum Trial {
    #[default]
    Ready,
    FirstStop,
    SecondStop,
    Bell,
}
#[derive(Default, Clone, Debug)]
pub struct Traffic {
    pub(super) works: works::Works,
    trial: Trial,
    seconds: f32,
    travel: f32,
    struck: bool,
    pub(super) lifts: [lifts::Lift; 2],
    yard_time: f32,
}

pub struct Stock {
    pub(crate) plant: foundry::Foundry,
    pub cart: usize,
    pub collider: usize,
    pub tub: usize,
    pub tubs: [usize; 2],
    pub brake: u32,
    pub(crate) cages: [lifts::Cage; 2],
}

const RIDE: f32 = 15.;
pub(super) fn axis() -> Vec3 {
    (F - N).with_y(0.).normalize()
}
pub(super) fn dock(end: bool) -> Vec3 {
    if end {
        F - axis() * 16.35 - Y * 0.24
    } else {
        N + axis() * 16.35 - Y * 0.24
    }
}
pub(super) fn turnout(t: Trial, seconds: f32) -> Vec3 {
    let u = (seconds / 3.).clamp(0., 1.);
    let start = E + vec3(-8., 1., -7.);
    let junction = start + X * 5.;
    let second = junction + X * 5.;
    let q = [
        start,
        junction,
        if t == Trial::FirstStop {
            junction - Z * 4.
        } else {
            second
        },
        match t {
            Trial::FirstStop => junction - Z * 4.,
            Trial::SecondStop => second - Z * 4.,
            _ => second + X * 5.,
        },
    ];
    let k = (u * 3.).floor().min(2.) as usize;
    q[k].lerp(q[k + 1], u * 3. - k as f32)
}
impl Traffic {
    pub(crate) fn restore(&mut self, flags: &mut BTreeSet<Flag>) {
        *self = Self::default();
        self.works.restore(flags);
        if flags.contains(&YardTub) {
            self.yard_time = 2.;
        }
        if flags.contains(&BellTest) {
            self.trial = Trial::Bell;
            self.seconds = 3.;
        }
        // A dispatched load is unique. A reload settles it at the staffed
        // receiver so the unattended car can never strand the passenger.
        if flags.contains(&Dispatch) {
            flags.insert(LoadAshore);
            self.travel = RIDE + 3.;
        }
    }
    pub(crate) fn empty(&self, flags: &BTreeSet<Flag>) -> Vec3 {
        let t = self.yard_time.clamp(0., 2.);
        yard(0., 0.)
            + X * (t.min(1.) * 5.)
            + if flags.contains(&YardFork) {
                Z * (-5. * (t - 1.).max(0.))
            } else {
                X * (5. * (t - 1.).max(0.))
            }
    }
    pub(crate) fn tub(&self) -> Vec3 {
        turnout(self.trial, self.seconds)
    }
    pub(crate) fn car(&self, flags: &BTreeSet<Flag>) -> Vec3 {
        let k = ((self.travel - 2.) / (RIDE - 2.)).clamp(0., 1.);
        let over = if flags.contains(&HandBrake) || self.travel < RIDE {
            0.
        } else {
            (((self.travel - RIDE) / 2.).min(1.) * PI).sin() * 1.5
        };
        dock(false).lerp(dock(true), k * k * (3. - 2. * k)) + axis() * over
    }
    pub(crate) fn enabled(&self, dev: Device, flags: &BTreeSet<Flag>) -> bool {
        if dev.needs.is_some_and(|k| !flags.contains(&k)) {
            return false;
        }
        match dev.sets {
            Some(Ratchet) => self.works.shift.is_none() && dev.ready(flags),
            None => self.works.depart.is_none() && dev.ready(flags),
            Some(YardFork) => !flags.contains(&YardTub),
            Some(YardTub) => !flags.contains(&YardTub) || self.yard_time >= 2.,
            Some(RailUp | ShortRail) => self.trial == Trial::Ready,
            Some(BellTest) => {
                self.trial == Trial::Ready || self.seconds >= 3. && self.trial != Trial::Bell
            }
            Some(HandBrake) => {
                !flags.contains(&LoadAshore)
                    && !flags.contains(&HandBrake)
                    && self.travel >= RIDE - 4.
            }
            _ => dev.ready(flags),
        }
    }
    pub(crate) fn use_control(
        &mut self,
        dev: Device,
        at: Vec3,
        flags: &mut BTreeSet<Flag>,
        ev: &mut Vec<Event>,
    ) -> bool {
        if !self.enabled(dev, flags) {
            return false;
        }
        match dev.sets {
            Some(flag @ (TipBridge | LampGrate | Ratchet | InspectMirror | SafetyCatch)) => {
                self.works.operate(flag, at, flags, ev)
            }
            None => {
                self.works.depart = Some(0.);
                ev.push(Event::Sfx(Sfx::Lever, at));
                false
            }
            Some(PumpDrain) => {
                self.works
                    .inspect(vec3(-34.2, 10.69, 71.3), vec3(-31.44, 12.35, 61.09), 4.64);
                dev.activate(flags, at, ev)
            }
            Some(flag @ (RailUp | ShortRail | YardFork | YardTub)) => {
                if flag == YardTub {
                    self.yard_time = 0.;
                    self.works
                        .inspect(A + vec3(0., 0.6, -8.), A + vec3(-2., 8.15, 0.6), 2.03);
                }
                if !flags.remove(&flag) {
                    flags.insert(flag);
                }
                ev.push(Event::Sfx(Sfx::Lever, at));
                true
            }
            Some(BellTest) => {
                self.works.inspect(
                    E + vec3(0., 1.51, -8.4),
                    E + vec3(0., 10.52, 3.96),
                    if self.trial == Trial::Ready {
                        3.43
                    } else {
                        0.85
                    },
                );
                self.trial = if self.trial != Trial::Ready {
                    Trial::Ready
                } else if !flags.contains(&RailUp) {
                    Trial::FirstStop
                } else if !flags.contains(&ShortRail) {
                    Trial::SecondStop
                } else {
                    Trial::Bell
                };
                self.seconds = 0.;
                ev.push(Event::Sfx(Sfx::Lever, at));
                false
            }
            Some(CableLoop) => {
                let narrow = dev.prompt == "prompt.narrow";
                let sign = if narrow { -1. } else { 1. };
                self.works.inspect(
                    G + vec3(9.13 * sign, 4.24, 0.),
                    G + vec3(1.781 * sign, 4.68, -3.87),
                    2.04,
                );
                if narrow {
                    self.works.reject = 1.727;
                    ev.push(Event::Sfx(Sfx::BlockPush, at));
                    false
                } else {
                    dev.activate(flags, at, ev)
                }
            }
            Some(JawLift) => {
                self.works.inspect(
                    G + vec3(1.963, 2.651, 7.674),
                    G + vec3(0., 3.233, 1.218),
                    1.854,
                );
                if flags.contains(&CableLoop) {
                    dev.activate(flags, at, ev)
                } else {
                    ev.push(Event::Sfx(Sfx::Lever, at));
                    false
                }
            }
            _ => dev.activate(flags, at, ev),
        }
    }
    pub(crate) fn adjust(&self, dev: &mut Device) {
        if dev.sets == Some(YardTub) {
            dev.prompt = if self.yard_time > 0. {
                "prompt.recallcar"
            } else {
                "prompt.testcar"
            };
        }
        if dev.sets == Some(BellTest) {
            dev.prompt = if self.trial == Trial::Ready {
                "prompt.testcar"
            } else {
                "prompt.recallcar"
            };
        }
    }
    pub(crate) fn chains(&mut self, player: Vec3, crouching: bool, ev: &mut Vec<Event>) {
        let p = dock(false).lerp(dock(true), 7. / 16.);
        let d = player - p;
        if !self.struck
            && self.travel > 2.
            && self.travel < RIDE
            && d.dot(axis()).abs() < 0.48
            && d.dot(Y.cross(axis())).abs() < 2.
            && (0.1..1.68).contains(&d.y)
            && !crouching
        {
            self.struck = true;
            ev.push(Event::HurtPlayer {
                amount: 0.12,
                from: p + Y * 1.7,
                melee: None,
            });
        }
    }
    pub(crate) fn tick(&mut self, dt: f32, flags: &mut BTreeSet<Flag>, ev: &mut Vec<Event>) {
        self.works.tick(dt, ev);
        self.works.rigging(dt, flags.contains(&CableLoop));
        if flags.contains(&YardTub) && self.yard_time < 2. {
            self.yard_time += dt;
            if self.yard_time >= 2. {
                ev.push(Event::Sfx(Sfx::HardLand, self.empty(flags)));
            }
        }
        if self.trial != Trial::Ready && self.seconds < 3. {
            self.seconds += dt;
            if self.seconds >= 3. {
                if self.trial == Trial::Bell {
                    flags.insert(BellTest);
                    ev.push(Event::Sfx(Sfx::Bell, self.tub()));
                } else {
                    ev.push(Event::Sfx(Sfx::HardLand, self.tub()));
                }
            }
        }
        if flags.contains(&Dispatch) && !flags.contains(&LoadAshore) {
            self.travel += dt;
            if self.travel >= RIDE + if flags.contains(&HandBrake) { 0. } else { 2. } {
                flags.insert(LoadAshore);
                ev.push(Event::Sfx(Sfx::DoorOpen, F));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn control(flag: Flag) -> Device {
        Device {
            prompt: "prompt.testcar",
            needs: None,
            sets: Some(flag),
        }
    }
    #[test]
    fn cable_shows_the_loose_fit_before_returning_and_reloads_on_the_large_wheel() {
        let (mut t, mut f, mut ev) = (
            Traffic::default(),
            Keys::from([LoadAshore, Dispatch]),
            vec![],
        );
        let wrong = Device {
            prompt: "prompt.narrow",
            ..control(CableLoop)
        };
        assert!(!t.use_control(wrong, G, &mut f, &mut ev));
        for _ in 0..65 {
            t.tick(1. / 60., &mut f, &mut ev);
        }
        assert_eq!(t.works.rope, -1.);
        assert!(!f.contains(&CableLoop));
        for _ in 0..110 {
            t.tick(1. / 60., &mut f, &mut ev);
        }
        assert_eq!(t.works.rope, 0.);
        assert!(t.use_control(control(CableLoop), G, &mut f, &mut ev));
        t.tick(0.28, &mut f, &mut ev);
        assert!((0.2..0.5).contains(&t.works.rope));
        t.restore(&mut f);
        assert_eq!(t.works.rope, 1.);
        assert!(!t.enabled(wrong, &f));
    }
    #[test]
    fn mine_tests_require_recall_and_lock_both_tongues_at_the_bell() {
        let (mut t, mut flags, mut ev) = (Traffic::default(), BTreeSet::new(), vec![]);
        let mut buffers = Vec::new();
        for switch in [RailUp, ShortRail] {
            t.use_control(control(BellTest), E, &mut flags, &mut ev);
            assert!(!t.enabled(control(BellTest), &flags));
            t.tick(3.1, &mut flags, &mut ev);
            assert!(!flags.contains(&BellTest));
            buffers.push(t.tub());
            assert!(!t.enabled(control(switch), &flags));
            t.use_control(control(BellTest), D, &mut flags, &mut ev);
            assert_eq!(t.tub(), turnout(Trial::Ready, 0.));
            assert!(t.use_control(control(switch), D, &mut flags, &mut ev));
        }
        assert_ne!(buffers[0], buffers[1]);
        t.restore(&mut flags);
        t.use_control(control(BellTest), E, &mut flags, &mut ev);
        t.tick(3.1, &mut flags, &mut ev);
        assert!(flags.contains(&BellTest));
        t.restore(&mut flags);
        for flag in [RailUp, ShortRail, BellTest] {
            assert!(!t.enabled(control(flag), &flags));
        }
    }
    #[test]
    fn mine_brake_buffer_and_reloading_all_deliver_one_car() {
        for brake in [true, false] {
            let (mut t, mut flags, mut ev) = (
                Traffic::default(),
                BTreeSet::from([Dispatch, BellTest]),
                vec![],
            );
            t.tick(RIDE - 2., &mut flags, &mut ev);
            let mut loaded = t.clone();
            let mut saved = flags.clone();
            loaded.restore(&mut saved);
            assert!(saved.contains(&LoadAshore));
            assert!(!loaded.enabled(control(Dispatch), &saved));
            assert!(loaded.car(&saved).distance(dock(true)) < 0.001);
            if brake {
                assert!(t.use_control(control(HandBrake), N, &mut flags, &mut ev));
            }
            t.tick(3., &mut flags, &mut ev);
            assert_eq!(flags.contains(&LoadAshore), brake);
            if !brake {
                assert!(t.car(&flags).distance(dock(true)) > 1.);
            }
            t.tick(1., &mut flags, &mut ev);
            assert!(flags.contains(&LoadAshore));
            assert!(t.car(&flags).distance(dock(true)) < 0.001);
            let narrow = Device {
                prompt: "prompt.narrow",
                ..control(CableLoop)
            };
            assert!(!t.use_control(narrow, G, &mut flags, &mut ev));
            assert!(!t.use_control(control(JawLift), G, &mut flags, &mut ev));
            assert!(t.use_control(control(CableLoop), G, &mut flags, &mut ev));
            assert!(t.use_control(control(JawLift), G, &mut flags, &mut ev));
        }
    }
}
