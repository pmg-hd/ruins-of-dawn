//! Levers latch only completed settings. The traverser animates the last
//! move while the logical result is already safe to save and restore.
use super::*;
use codes::*;
pub(super) const STEP: f32 = 3.14;
pub(super) const SHUNT_TIME: f32 = 1.56;
pub(super) fn handle(hub: Vec3, i: usize) -> Vec3 {
    hub + Z * 4.63 + X * ((i as f32 - 1.) * STEP)
}
fn index(at: Vec3, hub: Vec3) -> usize {
    (((at.x - hub.x) / STEP).round() + 1.).clamp(0., 2.) as usize
}
#[derive(Clone, Debug)]
pub(super) struct Works {
    pub weigh: usize,
    pub marked: u8,
    pub tilt: f32,
    pub key: [u8; 5],
    pub x: [f32; 5],
    pub cut: Sidings,
    pub held: Option<usize>,
    pub shift: Option<(Sidings, u8, f32)>,
    pub rope: f32,
    pub reject: f32,
    pub pedal: usize,
    pub pressure: u8,
    pub index: usize,
    pub needle: f32,
    pub depart: Option<f32>,
    pub error: Option<(Vec3, f32)>,
    pub hold: f32,
    pub focus: Camera,
}
impl Default for Works {
    fn default() -> Self {
        Self {
            weigh: 0,
            marked: 0,
            tilt: 0.,
            key: INITIAL,
            x: positions(INITIAL),
            cut: MIXED,
            held: None,
            shift: None,
            rope: 0.,
            reject: 0.,
            pedal: 0,
            pressure: 0,
            index: 0,
            needle: 0.,
            depart: None,
            error: None,
            hold: 0.,
            focus: Camera::default(),
        }
    }
}
fn positions(row: [u8; 5]) -> [f32; 5] {
    std::array::from_fn(|i| row.iter().position(|&v| v == i as u8 + 1).unwrap() as f32)
}
fn ease(x: &mut f32, to: f32, step: f32) {
    *x += (to - *x).clamp(-step, step);
}
impl Works {
    pub(super) fn restore(&mut self, f: &Keys) {
        let code = bits(f, &ASSAY);
        self.weigh = usize::from(code & 3);
        self.marked = (code >> 2).min(4);
        self.tilt = PAIRS[self.weigh][LIGHT as usize] as f32;
        self.key = if f.contains(&LampGrate) {
            KEY
        } else {
            unpack(bits(f, &STENCIL) ^ rank(&INITIAL), INITIAL)
        };
        self.x = positions(self.key);
        self.cut = if f.contains(&Ratchet) {
            COUPLED
        } else {
            Sidings::decode(bits(f, &SHUNT))
        };
        self.rope = if f.contains(&CableLoop) { 1. } else { 0. };
        self.pedal = if f.contains(&InspectMirror) {
            ORDER.len()
        } else {
            (bits(f, &SIGNAL) as usize).min(ORDER.len() - 1)
        };
        let code = bits(f, &BOILER);
        if f.contains(&SafetyCatch) {
            self.index = STOPS.len();
            self.pressure = STOPS[self.index - 1];
        } else {
            self.pressure = (code & 15).min(10);
            self.index = usize::from(code >> 4).min(STOPS.len() - 1);
        }
        self.needle = self.pressure as f32;
    }
    fn close_up(&mut self, hub: Vec3) {
        let (target, eye, hold) = if hub == L {
            (vec3(0., 1.42, 9.46), vec3(0., 11.42, 3.17), 2.6)
        } else if hub == J {
            (vec3(0., 4.17, 9.32), vec3(0., 4.66, -0.98), 2.07)
        } else if hub == M {
            (vec3(0., 4.31, 9.31), vec3(0., 4.77, 0.26), 2.19)
        } else {
            (vec3(0., 3.83, 9.41), vec3(0., 4.14, 0.48), 1.82)
        };
        self.focus = Camera {
            target: hub + target,
            eye: hub + eye,
            fov_y: 0.97,
            ..Default::default()
        };
        self.hold = hold;
    }
    pub(super) fn inspect(&mut self, point: Vec3, eye: Vec3, time: f32) {
        self.focus = Camera {
            target: point,
            eye,
            fov_y: 0.94,
            ..Default::default()
        };
        self.hold = time;
    }
    pub(super) fn rigging(&mut self, dt: f32, latched: bool) {
        self.reject = (self.reject - dt).max(0.);
        let dest = if latched {
            1.
        } else if self.reject > 0. {
            -1.
        } else {
            0.
        };
        ease(&mut self.rope, dest, dt * 1.19);
    }
    pub(super) fn tick(&mut self, dt: f32, ev: &mut Vec<Event>) {
        self.hold = (self.hold - dt).max(0.);
        self.error = self
            .error
            .and_then(|(p, time)| (time > dt).then_some((p, time - dt)));
        ease(
            &mut self.tilt,
            PAIRS[self.weigh][LIGHT as usize] as f32,
            dt * 1.98,
        );
        for (x, t) in self.x.iter_mut().zip(positions(self.key)) {
            ease(x, t, dt * 3.62);
        }
        ease(&mut self.needle, self.pressure as f32, dt * 6.59);
        if let Some((old, id, t)) = self.shift {
            if t + dt >= SHUNT_TIME {
                self.shift = None;
                ev.push(Event::Sfx(Sfx::HardLand, L));
            } else {
                self.shift = Some((old, id, t + dt));
            }
        }
        if let Some(t) = self.depart {
            let now = t + dt;
            for (beat, sound) in [
                (0.31, Sfx::Bell),
                (0.94, Sfx::Bell),
                (1.67, Sfx::DoorOpen),
                (5.03, Sfx::HardLand),
                (8.01, Sfx::HardLand),
                (10.21, Sfx::Relic),
            ] {
                if t < beat && now >= beat {
                    ev.push(Event::Sfx(sound, H));
                    ev.push(Event::Rumble(0.18, 0.23));
                }
            }
            if now >= engine::TIME {
                self.depart = None;
                ev.push(Event::RelicTaken);
            } else {
                self.depart = Some(now);
            }
        }
    }
    fn fail(&mut self, at: Vec3, ev: &mut Vec<Event>) -> bool {
        self.error = Some((at, 1.28));
        ev.push(Event::Sfx(Sfx::BlockPush, at));
        false
    }
    pub(super) fn operate(
        &mut self,
        flag: Flag,
        at: Vec3,
        f: &mut Keys,
        ev: &mut Vec<Event>,
    ) -> bool {
        self.error = None;
        let solved = match flag {
            TipBridge => {
                self.close_up(J);
                let i = index(at, J);
                match i {
                    0 => self.weigh = if self.weigh == 3 { 1 } else { self.weigh + 1 },
                    1 => self.marked = (self.marked + 1) % 5,
                    _ if self.weigh < 2 || self.marked != LIGHT => return self.fail(at, ev),
                    _ => {}
                }
                save(f, &ASSAY, self.weigh as u8 | (self.marked << 2));
                i == 2
            }
            LampGrate => {
                self.close_up(K);
                self.key = change(self.key, index(at, K));
                save(f, &STENCIL, rank(&self.key) ^ rank(&INITIAL));
                self.key == KEY
            }
            Ratchet => {
                self.close_up(L);
                let target = index(at, L);
                let Some(from) = self.held.take() else {
                    if self.cut.lengths[target] == 0 {
                        return self.fail(at, ev);
                    }
                    self.held = Some(target);
                    ev.push(Event::Sfx(Sfx::Lever, at));
                    return false;
                };
                if from == target {
                    ev.push(Event::Sfx(Sfx::Lever, at));
                    return false;
                }
                let Some((row, id)) = self.cut.transfer(from, target) else {
                    return self.fail(at, ev);
                };
                self.shift = Some((self.cut, id, 0.));
                self.cut = row;
                save(f, &SHUNT, self.cut.encode());
                self.cut == COUPLED
            }
            InspectMirror => {
                self.close_up(M);
                let i = index(at, M);
                let correct = i == ORDER[self.pedal];
                self.pedal = if correct {
                    self.pedal + 1
                } else {
                    usize::from(i == ORDER[0])
                };
                save(f, &SIGNAL, self.pedal as u8);
                if !correct {
                    self.fail(at, ev);
                    return true;
                }
                ev.push(Event::Sfx([Sfx::Bell, Sfx::Checkpoint, Sfx::Gem][i], at));
                self.pedal == ORDER.len()
            }
            SafetyCatch => {
                self.close_up(O);
                let Some((v, n)) = pump(self.pressure, self.index, index(at, O)) else {
                    return self.fail(at, ev);
                };
                if n > self.index {
                    ev.push(Event::Sfx(Sfx::Bell, at));
                }
                self.pressure = v;
                self.index = n;
                save(f, &BOILER, v | ((n as u8) << 4));
                n == STOPS.len()
            }
            _ => unreachable!(),
        };
        if solved {
            f.insert(flag);
            ev.push(Event::Sfx(Sfx::DoorOpen, at));
            ev.push(Event::Rumble(0.19, 0.42));
        } else if flag != InspectMirror {
            ev.push(Event::Sfx(Sfx::Lever, at));
        }
        true
    }
}

impl Traffic {
    pub(crate) fn looking(&self) -> bool {
        self.works.hold > 0. || self.works.depart.is_some()
    }
    pub(crate) fn steer(&mut self, input: &Input) -> bool {
        let s = &mut self.works;
        if input.mv.length_squared() > 0.032
            || input.look.length_squared() > 0.0001
            || input.jump.pressed
        {
            s.hold = 0.;
        }
        if s.depart.is_some_and(|t| t > 1.02) && input.interact.pressed {
            s.depart = Some(engine::TIME);
        }
        s.depart.is_some()
    }
    pub(crate) fn view(&self, c: &mut Camera, reduced: bool) {
        if let Some(t) = self.works.depart {
            engine::view(c, t, reduced);
        } else if self.works.hold > 0. {
            *c = self.works.focus;
        }
    }
    pub(crate) fn passage(&self) -> Option<Mat4> {
        self.works.depart.map(engine::passage)
    }
}

pub(crate) fn objective(f: &Keys) -> &'static str {
    [
        (TipBridge, "objective.mine"),
        (LampGrate, "objective.mine_teeth"),
        (PumpDrain, "objective.mine_pump"),
        (Ratchet, "objective.mine_sort"),
        (RailUp, "objective.mine_weight"),
        (InspectMirror, "objective.mine_signal"),
        (BellTest, "objective.mine_bell"),
        (Dispatch, "objective.mine_dispatch"),
        (LoadAshore, "objective.mine_arrive"),
        (JawLift, "objective.mine_jaw"),
        (SafetyCatch, "objective.mine_steam"),
        (CopperStamp, "objective.mine_punch"),
    ]
    .into_iter()
    .find_map(|(k, t)| (!f.contains(&k)).then_some(t))
    .unwrap_or("objective.mine_depart")
}
