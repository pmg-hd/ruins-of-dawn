//! The mill conserves six turns of rope, the splitter routes water,
//! the fig replays impacts, and the last valve needs a physical stopper.
//! Only complete, latched repairs become save data.
use super::returns::Basket;
use super::*;

pub(super) const NOTES: [usize; 4] = [1, 0, 2, 1];
pub(super) const BALANCED: [u8; 3] = [2; 3];

#[derive(Clone, Debug)]
pub(crate) struct Rain {
    pub(super) baskets: [Basket; 3],
    pub(super) depth: [f32; 2],
    litres: [u8; 2],
    pub(super) loads: [u8; 3],
    pub(super) turns: [u8; 3],
    pub(super) knots: [f32; 3],
    pub(super) angles: [f32; 3],
    pub(super) struck: usize,
    pub(super) flash: [f32; 3],
    pub(super) demo: Option<f32>,
    pub(super) bloom: Option<f32>,
    from: [f32; 6],
    tween: f32,
    view: Camera,
    passage_focus: Vec3,
    hold: f32,
}

impl Default for Rain {
    fn default() -> Self {
        Self {
            baskets: [Basket::default(); 3],
            depth: [0.; 2],
            litres: [0; 2],
            loads: [5, 1, 0],
            turns: [2, 3, 1],
            knots: [5., 1., 0.],
            angles: [2., 3., 1.],
            struck: 0,
            flash: [0.; 3],
            demo: None,
            bloom: None,
            from: [0.; 6],
            tween: 1.,
            view: Camera::default(),
            passage_focus: Vec3::ZERO,
            hold: 0.,
        }
    }
}

pub(super) fn wind(q: &mut [u8; 3], i: usize) -> bool {
    if q[i] == 0 {
        return false;
    }
    q[i] -= 1;
    q[(i + 1) % 3] += 1;
    true
}
pub(super) fn turn(q: &mut [u8; 3], i: usize) {
    q[i] = (q[i] + 1) % 4;
    if i != 1 {
        q[1] = (q[1] + 3) % 4;
    }
}
pub(super) fn index(p: f32) -> usize {
    (p / 3.32 + 1.).round().clamp(0., 2.) as usize
}

impl Rain {
    pub(crate) fn restore(&mut self, f: &BTreeSet<Flag>) {
        *self = Self::default();
        if f.contains(&Reed) {
            self.litres = [4, 3];
            self.depth = [4., 3.];
        }
        if f.contains(&Tension) {
            self.loads = BALANCED;
            self.knots = [2.; 3];
        }
        if f.contains(&ForkSet) {
            self.turns = [0; 3];
            self.angles = [0.; 3];
        }
        if f.contains(&Beat) {
            self.struck = NOTES.len();
        }
    }
    pub(crate) fn looking(&self) -> bool {
        self.bloom.is_some() || self.hold > 0.
    }
    pub(crate) fn steer(&mut self, input: &Input) -> bool {
        if input.mv.length_squared() > 0.034
            || input.jump.pressed
            || input.look.length_squared() > 0.0001
        {
            self.hold = 0.;
        }
        self.bloom.is_some()
    }
    pub(crate) fn view(&self, c: &mut Camera, reduced: bool) {
        if let Some(t) = self.bloom {
            petals::view(c, t, reduced);
        } else if self.hold > 0. {
            *c = self.view;
        } else {
            under_beam(c, self.passage_focus);
        }
    }
    pub(crate) fn passage(&self) -> Option<Mat4> {
        self.bloom
            .map(|t| Mat4::from_translation(Y * petals::rise(t)))
    }
    fn frame(&mut self, eye: Vec3, target: Vec3, secs: f32) {
        self.view = Camera {
            eye,
            target,
            fov_y: 0.86,
            ..Default::default()
        };
        self.hold = secs;
    }
    fn animate(&mut self) {
        self.from[..3].copy_from_slice(&self.knots);
        self.from[3..].copy_from_slice(&self.angles);
        self.tween = 0.;
    }
    pub(crate) fn tick(&mut self, dt: f32, p: Vec3, f: &BTreeSet<Flag>, ev: &mut Vec<Event>) {
        self.passage_focus = p;
        self.update_baskets(dt, p, f, ev);
        self.hold = (self.hold - dt).max(0.);
        self.tween = (self.tween + dt * 1.83).min(1.);
        let k = terrain::smooth(0., 1., self.tween);
        for (depth, goal) in self.depth.iter_mut().zip(self.litres) {
            *depth += (goal as f32 - *depth).clamp(-6.3 * dt, 6.3 * dt);
        }
        for i in 0..3 {
            self.knots[i] = self.from[i] * (1. - k) + self.loads[i] as f32 * k;
            let a = self.from[i + 3];
            let d = (self.turns[i] as f32 - a + 2.).rem_euclid(4.) - 2.;
            // A full revolution is orientation zero. Canonicalise at rest so
            // the visible channel and the test for water use the same detent.
            self.angles[i] = if self.tween == 1. {
                self.turns[i] as f32
            } else {
                a + d * k
            };
            self.flash[i] = (self.flash[i] - dt * 1.69).max(0.);
        }
        if let Some(t) = self.demo {
            let next = t + dt;
            for (hit, i) in NOTES.iter().enumerate() {
                let time = 0.74 + hit as f32 * 0.82;
                if t < time && next >= time {
                    self.flash[*i] = 1.;
                    ev.push(Event::Sfx(
                        Sfx::PlateDown,
                        O + Z * 7. + X * ((*i as f32 - 1.) * 3.32),
                    ));
                }
            }
            self.demo = (next < 4.09).then_some(next);
        }
        if let Some(t) = self.bloom {
            let next = t + dt;
            if t < 1.41 && next >= 1.41 {
                ev.push(Event::Sfx(Sfx::Relic, FLOWER));
                ev.push(Event::Rumble(0.31, 0.54));
            }
            if next >= petals::DURATION {
                self.bloom = None;
                ev.push(Event::RelicTaken);
            } else {
                self.bloom = Some(next);
            }
        }
    }
    fn see_stair(&mut self) {
        self.frame(
            B + vec3(-0.92, 9.45, 17.24),
            B + vec3(1., 7.78, 28.98),
            4.62,
        );
    }
    fn demonstrate(&mut self) {
        self.struck = 0;
        self.demo = Some(0.);
        self.frame(O + vec3(0., 5.2, -5.9), O + vec3(0., 4.1, 7.64), 4.09);
    }
    pub(crate) fn operate(
        &mut self,
        d: Device,
        p: Vec3,
        f: &mut BTreeSet<Flag>,
        ev: &mut Vec<Event>,
    ) -> bool {
        if !d.ready(f) || self.bloom.is_some() {
            return false;
        }
        let Some(flag) = d.sets else {
            if f.contains(&BronzeSeed) {
                self.hold = 0.;
                self.bloom = Some(0.);
                ev.push(Event::Sfx(Sfx::Lever, FLOWER));
            }
            return false;
        };
        let solved = match flag {
            Tension => {
                self.animate();
                let pull = wind(&mut self.loads, index(p.z - C.z));
                self.frame(C + vec3(6.45, 4.81, 0.), C + vec3(-8.7, 4.16, 0.), 1.41);
                if !pull {
                    ev.push(Event::Sfx(Sfx::BlockPush, p));
                    return false;
                }
                self.loads == BALANCED
            }
            ForkSet => {
                self.animate();
                turn(&mut self.turns, index(p.x - E.x));
                let linked = self.turns == [0; 3];
                if linked && f.contains(&Cable) && f.contains(&Reed) {
                    self.see_stair();
                } else {
                    self.frame(E + vec3(0., 4.41, -6.88), E + vec3(0., 3.17, 8.34), 1.81);
                }
                linked
            }
            Beat => {
                if d.prompt == "prompt.rain_listen" {
                    self.demonstrate();
                    return false;
                }
                self.demo = None;
                let i = index(p.x - O.x);
                self.flash[i] = 1.;
                if NOTES.get(self.struck) == Some(&i) {
                    self.struck += 1;
                } else {
                    self.demonstrate();
                    ev.push(Event::Sfx(Sfx::BlockPush, p));
                    return false;
                }
                self.struck == NOTES.len()
            }
            Reed => {
                let old = self.litres;
                measures::valve(&mut self.litres, index(p.z - M.z));
                self.frame(M + vec3(-6.43, 4.89, 0.), M + vec3(8.42, 3.66, 0.), 1.66);
                if old == self.litres {
                    ev.push(Event::Sfx(Sfx::BlockPush, p));
                    return false;
                }
                self.litres[0] == 4
            }
            Cable => {
                let ready = f.contains(&ForkSet) && f.contains(&Reed);
                if ready {
                    self.see_stair();
                } else {
                    self.frame(E + vec3(-14., 6., -9.), E + vec3(0., 4.01, 6.), 2.1);
                }
                true
            }
            BronzeSeed => {
                self.frame(H + vec3(-6., 5.36, 0.6), FLOWER + Y * 2., 2.61);
                true
            }
            _ => true,
        };
        if solved {
            ev.push(Event::Burst(Burst::Magic, p + Y, Y));
            return d.activate(f, p, ev);
        }
        ev.push(Event::Sfx(
            if flag == Beat {
                Sfx::PlateDown
            } else {
                Sfx::Lever
            },
            p,
        ));
        false
    }
}

pub(crate) fn objective(f: &BTreeSet<Flag>) -> &'static str {
    if f.contains(&BronzeSeed) {
        "objective.rain_flower"
    } else if f.contains(&Pawl) {
        "objective.rain_seed"
    } else if f.contains(&Beat) {
        "objective.rain_bridge"
    } else if f.contains(&Perch) {
        "objective.rain_drum"
    } else if f.contains(&Filled) {
        "objective.rain_crown"
    } else if f.contains(&Cable) && f.contains(&Reed) {
        "objective.rain_fork"
    } else if f.contains(&Cable) {
        "objective.rain_east"
    } else if f.contains(&Reed) {
        "objective.rain_west"
    } else {
        "objective.canopy"
    }
}

// Only while passing along one of the two low races. The camera arm
// has already tested the walls. Keep its length on the floor plan and
// its horizontal bearing. Ease both sight lines below the woodwork.
fn under_beam(c: &mut Camera, p: Vec3) {
    for beam in [vec3(-48.931, 15.947, 31.167), vec3(34.835, 35.617, 138.619)] {
        let off = p - beam;
        if off.z.abs() > 1.467 || off.y.abs() > 0.41 || off.x.abs() > 4.7 {
            continue;
        }
        let gap = c.target - c.eye;
        let across = (c.eye.z - beam.z).abs().max(off.z.abs());
        let along = off.x * gap.x.signum();
        let t = terrain::smooth(1.464, 0.871, across)
            * terrain::smooth(-3.947, -1.16, along)
            * terrain::smooth(4.534, 1.827, along)
            * terrain::smooth(0.782, 0.956, gap.normalize_or_zero().x.abs())
            * terrain::smooth(1.103, 0.739, c.target.y - beam.y)
            * terrain::smooth(3.65, 2.587, c.eye.y - beam.y);
        let y = (c.eye.y - beam.y - 0.838).max(0.);
        c.eye.y -= t * y;
        c.target.y += (beam.y + 0.556 - c.target.y) * t;
    }
}

fn grip(b: &mut Builder, p: Vec3, dir: Vec3, prompt: &'static str, needs: Option<Flag>, key: Flag) {
    let at = p + dir * 0.83;
    b.usable(
        UseKind::Device(Device {
            prompt,
            needs,
            sets: Some(key),
        }),
        p,
        -dir,
        needs.is_none(),
    );
    let outer = Frame3::at(at);
    let mut base = Buf::default();
    base.lathe(
        outer,
        &[
            (0.61, -0.38),
            (0.59, 0.29),
            (0.38, 0.41),
            (0.38, 0.82),
            (0.52, 0.93),
            (0., 0.93),
        ],
        9,
        false,
    );
    b.mesh_hull(&base, Surface::Wood);
    b.buf(Mat::Wood, at).append(&base, Mat4::IDENTITY);
    b.buf(Mat::Gold, at).lathe(
        outer,
        &[(0.39, 0.78), (0.56, 0.84), (0.55, 0.97), (0., 0.99)],
        9,
        false,
    );
    let mut cap = Model::new();
    let side = Y.cross(dir);
    buf(&mut cap, Mat::Wood).tube(&[-Y * 0.34, Y * 0.16], 0.21, 0.22, 9);
    buf(&mut cap, Mat::Trim).tube(
        &[Y * 0.14 - side * 0.49, Y * 0.14 + side * 0.49],
        0.13,
        0.13,
        9,
    );
    buf(&mut cap, Mat::Ember).lathe(
        Frame3::at(Vec3::ZERO),
        &[(0.26, 0.09), (0.23, 0.26), (0., 0.32)],
        8,
        false,
    );
    heights::moving(
        b,
        cap,
        at + Y * 1.21,
        vec3(0.45, 0.236, 0.163),
        Quat::from_rotation_y(dir_yaw(dir)),
        -Y * 0.61,
        key,
    );
}

pub(super) fn controls(b: &mut Builder) {
    for (p, dir, prompt, needs, key) in [
        (J - X * 6., -X, "prompt.weir", None, Weir),
        (K + X * 5., X, "prompt.rain_bucket", None, Sluice),
        (L + Z * 5., Z, "prompt.cable", Some(Tension), Cable),
        (
            grotto::INTAKE + X * 1.41,
            X,
            "prompt.screen",
            Some(Sluice),
            ScreenOff,
        ),
        (N - X * 5., -X, "prompt.rain_perch", Some(Filled), Perch),
        (O - X * 6.2, -X, "prompt.rain_listen", Some(Perch), Beat),
        (staves::PLUG, Z, "prompt.drain_open", Some(Beat), FarDrain),
    ] {
        grip(b, p, dir, prompt, needs, key);
    }
    for i in -1..=1 {
        let x = i as f32 * 3.32;
        grip(
            b,
            M + X * 4.42 + Z * x,
            X,
            measures::PROMPTS[(i + 1) as usize],
            Some(ScreenOff),
            Reed,
        );
        grip(
            b,
            if i == -1 {
                tackle::WINCH
            } else {
                C - X * 4.15 + Z * x
            },
            if i == -1 { X } else { -X },
            "prompt.rain_wind",
            Some(Weir),
            Tension,
        );
        grip(
            b,
            E + Z * 4.3 + X * x,
            Z,
            "prompt.rain_channel",
            None,
            ForkSet,
        );
        grip(
            b,
            O + Z * 4.15 + X * x,
            Z,
            "prompt.rain_strike",
            Some(Perch),
            Beat,
        );
    }
    for (p, n, line) in [
        (M - X * 4.183 - Z * 3.287, -Z, "hint.rain_vessels"),
        (E + X * 4.655 + Z * 4.622, -Z, "hint.rain_fork"),
        (O - X * 4.89 - Z * 4.32, -Z, "hint.rain_drum"),
        (G - X * 7.628 - Z * 2.471, -X, "hint.rain_balance"),
    ] {
        b.inscription(p, n, line);
    }
    heights::device(
        b,
        H - Z * 4.96,
        -Z,
        "prompt.collect",
        Some(Pawl),
        BronzeSeed,
    );
    b.usable(
        UseKind::Device(Device {
            prompt: "prompt.rain_bloom",
            needs: Some(BronzeSeed),
            sets: None,
        }),
        FLOWER,
        -Z,
        false,
    );
    stopper(b);
}

fn stopper(b: &mut Builder) {
    let half = super::super::temple::BLOCK_HALF;
    let start = G + X * 4. + Z * 4.31;
    let end = G + X * 4. - Z * 4.24;
    let home = start + Y * half.y;
    let col = b.hull(home - half, home + half, Surface::Stone);
    b.footprints.pop();
    b.level.blocks.push(BlockDef { home, half, col });
    b.level.plates.push(PlateDef {
        pos: end,
        half: 0.89,
    });
    b.level.rules.plates = Some((NearStop, Some(NearStop)));
    b.level
        .block_zones
        .push(Aabb::new(end - X * 0.065 - Y, start + X * 0.065 + Y * 3.));
    for s in [-1., 1.] {
        let d = X * s * (half.x + 0.08);
        b.buf(Mat::Trim, start)
            .tube(&[start + d + Z * 0.45, end + d - Z * 0.61], 0.055, 0.055, 8);
    }
    b.buf(Mat::StoneDeep, end).lathe(
        Frame3::at(end),
        &[(1.37, -0.09), (1.34, 0.045), (1., 0.054), (0.94, -0.13)],
        20,
        false,
    );
}
