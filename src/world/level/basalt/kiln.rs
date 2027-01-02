//! A tool can change its local setting without finishing its job.
//! Mark every completed change for autosave, including a partial puzzle.
use super::*;
use design::*;

#[derive(Clone, Debug, Default)]
pub struct Kiln {
    pub(super) held: Option<(Flag, usize)>,
    pub(super) flow: Option<(usize, usize, usize, f32)>,
    pub(super) brake: Option<(usize, Vec3, f32)>,
    pub(super) bad: Option<(Vec3, f32)>,
    pub(super) turned: Option<(Flag, usize, f32)>,
    pub(super) wrong: f32,
    pub(super) casting: Option<f32>,
    pub(super) spoiled: bool,
    pub(super) poured: Option<(usize, f32)>,
    pub(super) depart: Option<f32>,
    pub(super) feed: f32,
    pub(super) ride: f32,
    pub(super) down: bool,
    pub(super) riding: bool,
    focus: Camera,
    pub(super) hold: f32,
    pub(super) cooldown: f32,
}

pub(super) fn handle(p: Vec3, n: usize, j: usize) -> Vec3 {
    p + X * ((j as f32 - 0.5 * (n as f32 - 1.)) * 3.07) + Z * 3.87
}
fn index(p: Vec3, n: usize, q: Vec3) -> usize {
    ((q.x - handle(p, n, 0).x) / 3.07)
        .round()
        .clamp(0., (n - 1) as f32) as usize
}
impl Kiln {
    pub(crate) fn reset(&mut self, f: &Keys) {
        *self = Self {
            ride: 1.,
            feed: if f.contains(&RibReady) { 1. } else { 0. },
            ..Default::default()
        };
    }
    pub(crate) fn ready(&self, d: Device, f: &Keys) -> bool {
        if self.depart.is_some() || d.needs.is_some_and(|k| !f.contains(&k)) {
            return false;
        }
        match d.sets {
            Some(RibSocket) => self.wrong <= 0. && !f.contains(&RibSocket),
            Some(MiddleSpout) => self.casting.is_none() && !self.spoiled && !f.contains(&GlassCast),
            Some(GlassCast) => {
                !f.contains(&GlassCast)
                    && match d.prompt {
                        "prompt.recycle" => self.spoiled,
                        "prompt.quench" => self.casting.is_some(),
                        _ => {
                            self.casting.is_none() && !self.spoiled && !f.contains(&BRIDGES[bed(f)])
                        }
                    }
            }
            Some(ArrestCar) => self.brake.is_none() && !f.contains(&ArrestCar),
            _ => d.ready(f),
        }
    }
    pub(super) fn inspect(&mut self, eye: Vec3, target: Vec3, hold: f32) {
        self.focus = Camera {
            eye,
            target,
            fov_y: 0.886,
            ..Default::default()
        };
        self.hold = hold;
    }
    fn failure(&mut self, p: Vec3, ev: &mut Vec<Event>) {
        self.bad = Some((p, 0.77));
        ev.push(Event::Sfx(Sfx::BlockPush, p));
        ev.push(Event::Rumble(0.14, 0.13));
    }
    fn select(&mut self, key: Flag, dst: usize, p: Vec3, ev: &mut Vec<Event>) -> Option<usize> {
        ev.push(Event::Sfx(Sfx::Tick, p));
        if let Some((k, src)) = self.held.take()
            && k == key
        {
            return (src != dst).then_some(src);
        }
        self.held = Some((key, dst));
        None
    }
    pub(crate) fn operate(
        &mut self,
        d: Device,
        at: Vec3,
        f: &mut Keys,
        ev: &mut Vec<Event>,
    ) -> bool {
        if !self.ready(d, f) {
            return false;
        }
        let Some(key) = d.sets else {
            self.depart = Some(0.);
            self.held = None;
            self.hold = 0.;
            ev.push(Event::Sfx(Sfx::Relic, at));
            return false;
        };
        self.bad = None;
        let solved = match key {
            Pumice | SprayShield => {
                let i = usize::from(key == SprayShield);
                let p = [J, N][i];
                let j = index(p, MASKS[i].len(), at);
                let v = shutters(i, f) ^ (1 << j);
                save(f, MASKS[i], v);
                self.turned = Some((key, j, 0.));
                self.inspect(p + vec3(0., 4.77, -2.15), p + vec3(0., 4.37, 9.), 2.09);
                screen(i, v) == TARGET[i]
            }
            SaltFlap | EvenHead => {
                let i = usize::from(key == EvenHead);
                let p = [K, G][i];
                let dst = index(p, 3, at);
                let a = Pans::read(i, f);
                self.inspect(p + vec3(0., 4.61, -1.93), p + vec3(0., 4.09, 9.23), 1.98);
                if self.held.is_none() && a.0[dst] == 0 {
                    self.failure(at, ev);
                    return false;
                }
                let Some(src) = self.select(key, dst, at, ev) else {
                    return false;
                };
                let next = a.transfer(i, src, dst);
                if next == a {
                    self.failure(at, ev);
                    return false;
                }
                next.store(i, f);
                self.flow = Some((i, src, dst, 0.));
                ev.push(Event::Burst(Burst::Splash, p + Y * 2. + Z * 8., Y));
                next.even()
            }
            HammerLock => {
                let j = index(L, 3, at);
                let v = click(yoke(f), j);
                save(f, &WEIGHTS, v);
                self.turned = Some((key, j, 0.));
                self.inspect(L + vec3(0., 5.72, -1.37), L + vec3(0., 5.02, 9.4), 1.9);
                moment(v) == [0, 0]
            }
            RibSocket => {
                self.inspect(M + vec3(0., 5.08, -1.54), M + vec3(0., 4.87, 9.12), 2.24);
                if d.prompt == "prompt.forkleft" {
                    let j = index(M, 4, at);
                    let v = click(crooks(f), j);
                    save(f, &ELBOWS, v);
                    self.turned = Some((key, j, 0.));
                    false
                } else if connected(crooks(f)) == 4 {
                    true
                } else {
                    self.wrong = 2.18;
                    self.failure(at, ev);
                    return false;
                }
            }
            MiddleSpout | GlassCast => return self.glass(d, at, f, ev),
            VentOpen if !f.contains(&EvenHead) => {
                self.failure(at, ev);
                ev.push(Event::Burst(Burst::Dust, at, Y));
                return false;
            }
            ArrestCar => {
                let dst = index(O, 3, at);
                let now = Governor::read(f);
                self.inspect(O + vec3(0., 5.033, -1.04), O + vec3(0., 2.936, 8.3), 2.41);
                if self.held.is_none() && now.top(dst) == 3 {
                    self.failure(at, ev);
                    return false;
                }
                let Some(src) = self.select(key, dst, at, ev) else {
                    return false;
                };
                let Some(next) = now.shift(src, dst) else {
                    self.failure(at, ev);
                    return false;
                };
                self.brake = Some((now.top(src), now.at(now.top(src)), 0.));
                save(f, &DISCS, next.0);
                next.0 == 26
            }
            BlackLens => {
                self.inspect(
                    H + vec3(-3.693, 3.651, 5.712),
                    H + vec3(0., 3.492, -8.479),
                    2.913,
                );
                return d.activate(f, at, ev);
            }
            SeaValve => {
                self.inspect(vec3(-143., 49., 70.341), vec3(-164., 44., 67.361), 1.528);
                true
            }
            RibCart => {
                self.inspect(D + vec3(-10.56, 5.372, -5.28), D + vec3(4., 6., 9.), 2.48);
                true
            }
            _ => return d.activate(f, at, ev),
        };
        if solved {
            f.insert(key);
            self.held = None;
            ev.push(Event::Sfx(Sfx::DoorOpen, at));
            ev.push(Event::Rumble(0.2, 0.31));
        } else {
            ev.push(Event::Sfx(Sfx::Lever, at))
        }
        true
    }
    fn glass(&mut self, d: Device, at: Vec3, f: &mut Keys, ev: &mut Vec<Event>) -> bool {
        let j = bed(f);
        let k = nozzle(f);
        let mut save = false;
        match d.prompt {
            "prompt.spout" => {
                f.remove(&MiddleSpout);
                f.remove(&OuterSpout);
                if k == 0 {
                    f.insert(MiddleSpout);
                } else if k == 1 {
                    f.insert(OuterSpout);
                }
                self.turned = Some((MiddleSpout, k, 0.));
                save = true;
            }
            "prompt.pourglass" => {
                self.casting = Some(0.);
                self.poured = None;
            }
            "prompt.quench" => {
                let n = self.chimes();
                self.casting = None;
                ev.push(Event::Burst(Burst::Splash, E + vec3(0., 2.6, 8.16), Y));
                if n != BELLS[j] || !f.contains(&HeaderTank) {
                    self.spoiled = true;
                    self.failure(at, ev);
                    return false;
                }
                f.insert(BRIDGES[j]);
                if stage(f) == 3 {
                    f.insert(GlassCast);
                }
                self.poured = Some((j, 0.));
                let p = PLATES[j];
                self.inspect(p + vec3(12., 6.32, 12.), p - Y * 1.26, 2.48);
                ev.push(Event::Sfx(Sfx::DoorOpen, at));
                ev.push(Event::Rumble(0.23, 0.31));
                return true;
            }
            "prompt.recycle" => {
                self.spoiled = false;
            }
            _ => unreachable!(),
        }
        self.inspect(E + vec3(0., 4.56, -1.71), E + vec3(0., 4.22, 9.31), 1.42);
        ev.push(Event::Sfx(Sfx::Lever, at));
        save
    }
    pub(super) fn chimes(&self) -> usize {
        ((self.casting.unwrap_or_default() / PERIOD).floor() as usize).min(3)
    }
    pub(crate) fn looking(&self) -> bool {
        self.depart.is_some() || self.hold > 0.
    }
    pub(crate) fn steer(&mut self, i: &Input) -> bool {
        if i.mv.length_squared() > 0.03 || i.look.length_squared() > 0.0001 || i.jump.pressed {
            self.hold = 0.
        }
        if self.depart.is_some_and(|t| t > 1.) && i.interact.pressed {
            self.depart = Some(skyline::TIME)
        }
        self.depart.is_some()
    }
    pub(crate) fn view(&self, c: &mut Camera, reduced: bool) {
        if let Some(t) = self.depart {
            skyline::view(c, t, reduced)
        } else if self.hold > 0. {
            *c = self.focus
        }
    }
    pub(crate) fn passage(&self) -> Option<Mat4> {
        self.depart
            .map(|t| Mat4::from_translation(skyline::offset(t)))
    }
}
