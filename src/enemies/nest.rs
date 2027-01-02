//! Optional dry encounters. Only the selection and irreversible events cross
//! a checkpoint. Movement, a missed attack and the warning always start clean.
use super::{
    forge::{Forge, Paint, Solid, at, turn},
    *,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
pub(crate) enum Group {
    #[default]
    Quiet,
    Rats,
    Bats,
    Beetles,
    Spider,
    Reeds,
    SpoilTip,
    SumpRats,
    ShoreSkitter,
    HammerBeetles,
    FoldBeetles,
    DomeBats,
    Overflow,
    ShellRats,
    Cloister,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default)]
pub(crate) struct Pocket {
    pub group: Group,
    pub disturbed: bool,
    pub fallen: u8,
    pub retired: u8,
}

impl Pocket {
    pub fn cloister() -> Self { Self { group: Group::Cloister, ..Self::default() } }
    pub fn baths() -> Self { Self { group: Group::Overflow, ..Self::default() } }
    pub fn fold() -> Self { Self { group: Group::FoldBeetles, ..Self::default() } }
    pub fn coast() -> Self { Self { group: Group::ShoreSkitter, ..Self::default() } }
    pub fn mine() -> Self { Self { group:Group::SpoilTip, ..Self::default() } }
    pub fn nursery() -> Self { Self {group:Group::Reeds,..Self::default()} }
    pub fn dunes(slot: usize) -> Self {
        let mut rng = crate::world::terrain::Rng::new(0x9aa2 ^ (slot as u32 + 1).wrapping_mul(0x753dd));
        let group = if rng.unit() < 0.75 { Group::Beetles } else { Group::Spider };
        #[cfg(any(test, debug_assertions))]
        let group = match std::env::var("SHED").as_deref() {
            Ok("spider") => Group::Spider,
            Ok("beetles") => Group::Beetles,
            _ => group,
        };
        Self { group, ..Default::default() }
    }
    pub fn shed(slot: usize, run: u32) -> Self {
        let mut rng = crate::world::terrain::Rng::new(0x7651 ^ (slot as u32).rotate_left(16) ^ run);
        let value = rng.unit();
        let group = if value < 0.65 {
            Group::Rats
        } else if value < 0.85 {
            Group::Bats
        } else {
            Group::Quiet
        };
        #[cfg(any(test, debug_assertions))]
        let group = match std::env::var("SHED").as_deref() {
            Ok("rats") => Group::Rats,
            Ok("bats") => Group::Bats,
            Ok("quiet") => Group::Quiet,
            _ => group,
        };
        Self { group, ..Default::default() }
    }
}

const FIRST: u32 = 16_384;
const Y: Vec3 = Vec3::Y;

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
enum Phase {
    #[default]
    Rest,
    /// Has noticed her: trembles and can be heard, but stays where it is.
    Stir,
    Approach,
    Warn,
    Strike,
    Recover,
    Retreat,
    Fallen,
}

#[derive(Default, Clone, Copy)]
struct Animal {
    phase: Phase,
    at: Vec3,
    origin: Vec3,
    dir: Vec3,
    t: f32,
    lost: f32,
    misses: u8,
    touched: bool,
    velocity: Vec3,
    /// What it has taken so far.
    hurt: f32,
    flash: f32,
    /// Where it waits, once the roof over it has been felt out.
    perch: Option<Vec3>,
}

impl Animal {
    fn begin(&mut self, phase: Phase) {
        self.t = 0.;
        self.origin = self.at;
        self.phase = phase;
    }
}

#[derive(Default)]
pub(super) struct Nest {
    pub state: Option<Pocket>,
    pair: [Animal; 3],
    locker: Option<[MeshId; 4]>,
    active: Option<usize>,
    cooldown: f32,
    ready: f32,
    age: f32,
    models: Option<[MeshId; 4]>,
}

fn home(i: usize, bat: bool) -> Vec3 {
    if bat { vec3(-30.5 + i as f32 * 1.3, 10.48, 44.) } else { vec3(-29.2, 0.19, 45.3 + i as f32 * 3.85) }
}
fn shelter(p: Vec3) -> bool {
    (-34.7..-28.3).contains(&p.x)
        && (44.65..50.35).contains(&p.z)
        && p.y.abs() < 0.18
        && (p - vec3(-36.4, 0., 51.)).length() > 4.
        && (p - vec3(-33.4, 0., 52.)).length() > 4.
}

impl Group {
    fn hp(self) -> f32 { match self { Group::Rats | Group::SumpRats | Group::ShellRats => 30., Group::Bats | Group::DomeBats => 20., _ if self.spider() => 80., _ => 60. } }
    fn count(self) -> usize { match self {Group::Spider | Group::ShoreSkitter=>1,Group::SumpRats=>3,_=>2} }
    fn floor(self) -> f32 { match self {Group::Reeds=>32.,Group::SpoilTip=>34.,Group::SumpRats=>6., Group::ShoreSkitter=>9., Group::HammerBeetles=>38., Group::FoldBeetles | Group::DomeBats => crate::world::level::orrery::nest(self == Group::DomeBats).y, Group::Overflow=>17., Group::Cloister=>24.,Group::ShellRats=>3.,_=>0.} }
    fn spider(self) -> bool { matches!(self, Group::Spider | Group::Reeds | Group::Cloister | Group::ShoreSkitter | Group::Overflow) }
    fn shelled(self) -> bool { matches!(self,Group::Beetles|Group::SpoilTip|Group::HammerBeetles|Group::FoldBeetles) || self.spider() }
    fn den(self, i: usize) -> Vec3 {
        match self {
            Group::Cloister => vec3(-77.+i as f32*2.,27.7,-6.),
            Group::Overflow => vec3(271.+i as f32*2.,20.9,274.),
            Group::ShellRats => vec3(196.+i as f32*2.,3.19,386.),
            Group::FoldBeetles => crate::world::level::orrery::nest(false) + vec3(-2.5+i as f32*2.,0.23,0.),
            Group::DomeBats => crate::world::level::orrery::nest(true) + vec3(-2.5+i as f32*2.,5.7,0.),
            Group::ShoreSkitter => vec3(76.,13.,-69.),
            Group::HammerBeetles => vec3(143.+i as f32*2.,38.23,-7.),
            Group::SpoilTip => vec3(181.+2.*i as f32,34.23,-13.),
            Group::SumpRats => vec3(63.+2.*i as f32,6.19,269.),
            Group::Beetles => vec3(3.5 + 4. * i as f32, 0.23, 33.3),
            Group::Spider => vec3(6., 5.6, 34.),
            Group::Reeds => vec3(-13. + i as f32*4., 36.5, 66.),
            _ => home(i, self == Group::Bats),
        }
    }
    fn arena(self, p: Vec3) -> bool {
        if matches!(self, Group::FoldBeetles | Group::DomeBats) {
            let d = (p-crate::world::level::orrery::nest(self == Group::DomeBats)).abs();
            return d.x < 7.5 && d.y < 0.45 && d.z < 6.;
        }
        if matches!(self, Group::Cloister | Group::ShoreSkitter | Group::HammerBeetles | Group::Overflow | Group::ShellRats) {
            let d = (p-self.den(0)).abs();
            d.x < 4.4 && d.z < 3.6 && (p.y-self.floor()).abs() < 0.3
        } else if self == Group::SpoilTip {
            (177.0..185.0).contains(&p.x) && (-17.0..-10.0).contains(&p.z) && (p.y-self.floor()).abs()<0.3
        } else if self == Group::SumpRats {
            (60.0..71.0).contains(&p.x) && (265.0..271.0).contains(&p.z) && (p.y-self.floor()).abs()<0.3
        } else if self == Group::Reeds {
            (-16.9..-6.5).contains(&p.x) && (61.0..70.0).contains(&p.z) && (p.y-self.floor()).abs()<0.3
        } else if self.shelled() {
            (1.0..10.0).contains(&p.x) && (32.0..40.8).contains(&p.z) && p.y.abs() < 0.2
        } else { shelter(p) }
    }
}
impl Nest {
    pub fn load(&mut self, gpu: &Gpu, r: &mut Renderer, desert: bool) {
        let mat = r.add_material(gpu, &Material { outline: 0.002, shade: vec3(0.66, 0.59, 0.74), ..Default::default() });
        let forms = if desert { [shell(false), shell(true), leg(), ripple()] } else { [rat(), bat(), wing(), tail()] };
        self.models = Some(forms.map(|f| r.add_mesh(gpu, &f.build(mat, mat))));
    }
    pub fn load_mixed_nest(&mut self,gpu:&Gpu,r:&mut Renderer) {
        self.load(gpu,r,false);
        self.locker=self.models.take();
        self.load(gpu,r,true);
    }
    pub fn restore(&mut self, state: Option<Pocket>) {
        let group = state.unwrap_or_default().group;
        self.state = state;
        self.pair = std::array::from_fn(|i| Animal { at: group.den(i), dir: -Vec3::X, ..Default::default() });
        (self.ready, self.cooldown, self.active) = (0., 0., None);
    }
    pub fn targets(&self, out: &mut Vec<Target>) {
        let Some(s) = self.state else { return };
        for (i, a) in self.pair.iter().enumerate() {
            // What can be seen can be shot at, even before it moves.
            if i < s.group.count() && (a.phase != Phase::Rest || self.ready > 0. && s.retired & (1 << i) == 0) && a.phase != Phase::Retreat && s.fallen & (1 << i) == 0 {
                out.push(Target { id: FIRST + i as u32, pos: a.at, radius: 0.31, hp: 1. - a.hurt / s.group.hp(), boss: false });
            }
        }
    }
    pub fn advance(&mut self, dt: f32, p: Vec3, manual: bool, docked: bool, ph: &Physics, ev: &mut Vec<Event>) {
        // One active arena at a time. In a two-room save the low nibble belongs
        // to the current room and the high nibble remembers the other room.
        if let Some(mut pocket)=self.state {
            let next=match pocket.group {
                Group::Overflow if docked && p.distance(Group::ShellRats.den(0)) < 22. => Some(Group::ShellRats),
                Group::ShellRats if p.distance(Group::Overflow.den(0)) < 22. => Some(Group::Overflow),
                Group::FoldBeetles if docked && p.distance(Group::DomeBats.den(0)) < 22. => Some(Group::DomeBats),
                Group::DomeBats if p.distance(Group::FoldBeetles.den(0)) < 22. => Some(Group::FoldBeetles),
                Group::ShoreSkitter if docked && p.distance(Group::HammerBeetles.den(0)) < 22. => Some(Group::HammerBeetles),
                Group::HammerBeetles if p.distance(Group::ShoreSkitter.den(0)) < 22. => Some(Group::ShoreSkitter),
                Group::SpoilTip if docked && p.distance(Group::SumpRats.den(0))<22.=>Some(Group::SumpRats),
                Group::SumpRats if p.distance(Group::SpoilTip.den(0))<22.=>Some(Group::SpoilTip),
                _=>None,
            };
            if let Some(group)=next {
                pocket.fallen=pocket.fallen.rotate_left(4);
                pocket.retired=pocket.retired.rotate_left(4);
                pocket.group=group;
                self.restore(Some(pocket));
            }
        }
        let Some(s) = &mut self.state else { return };
        // They are where they live long before she gets there.
        for (i, a) in self.pair.iter_mut().enumerate().filter(|(_, a)| a.perch.is_none()) {
            let mut at = s.group.den(i);
            if s.group == Group::Cloister {
                // The grass of the cloister would hide them: one sits in the web between the pillars, the other on the paving under it.
                at = [vec3(-77.4, 28., -10.5), vec3(-76.4, 24.23, -9.4)][i.min(1)];
            } else if s.group.spider() {
                // A thread needs a roof to hang from. Without one it waits on the floor, where she can see it too.
                at.y = s.group.floor() + 0.23;
                let roof = ph.ray(at + Y * 0.9, Y, 8.).map(|h| h.t + 0.9);
                at.y += roof.filter(|h| *h > 2.6).map_or(0., |h| h - 0.75);
            }
            (a.at, a.perch) = (at, Some(at));
        }
        let bat = matches!(s.group, Group::Bats | Group::DomeBats);
        if s.group == Group::Quiet || ((s.fallen | s.retired) & 7).count_ones() >= s.group.count() as u32 && self.pair.iter().all(|a| a.phase == Phase::Rest) {
            return;
        }
        if !s.group.arena(p) && self.pair.iter().all(|a| a.phase == Phase::Rest) {
            self.ready = 0.;
            return;
        }
        self.age += dt;
        let here = s.group.arena(p) && (matches!(s.group, Group::SpoilTip | Group::ShoreSkitter | Group::FoldBeetles) || !(bat || s.group.shelled()) || docked);
        self.ready = if manual && here { self.ready + dt } else { 0. };
        self.cooldown -= dt;
        let mut hit = 0;
        let mut impact = [Vec3::ZERO; 3];
        let mut wound = [0.; 3];
        ev.retain(|e| {
            if let Event::HitEnemy { id, dir, amount, .. } = *e
                && (FIRST..FIRST + s.group.count() as u32).contains(&id)
            {
                hit |= 1 << (id - FIRST);
                impact[(id - FIRST) as usize] = dir;
                wound[(id - FIRST) as usize] += amount;
                return false;
            }
            true
        });
        for (i, a) in self.pair.iter_mut().enumerate() {
            if i >= s.group.count() { continue }
            let bit = 1 << i;
            if s.fallen & bit != 0 {
                if a.phase == Phase::Fallen && a.t < 2. {
                    a.t += dt;
                    a.velocity.y -= 15. * dt;
                    let m = ph.move_capsule(a.at - Y * 0.19, 0.18, 0.38, a.velocity * dt, false);
                    a.at = m.pos + Y * 0.19;
                    if m.grounded {
                        a.velocity = if a.velocity.y < -2. { a.velocity * vec3(0.36, -0.28, 0.36) } else { Vec3::ZERO };
                    }
                }
                continue;
            }
            a.flash = (a.flash - dt * 9.).max(0.);
            if hit & bit != 0 && a.phase != Phase::Retreat && a.hurt + wound[i] < s.group.hp() {
                a.hurt += wound[i];
                a.flash = 1.;
                ev.push(Event::Burst(Burst::Impact, a.at, -impact[i]));
                // Loses its footing and its turn. The others do not wait for it.
                let push = a.at + impact[i].with_y(0.).normalize_or_zero() * 0.14;
                if !matches!(a.phase, Phase::Rest | Phase::Stir) && s.group.arena(push.with_y(s.group.floor())) {
                    a.at = push;
                }
                if matches!(a.phase, Phase::Warn | Phase::Strike) {
                    self.active = None;
                    self.cooldown = 0.7;
                    a.begin(Phase::Recover);
                } else if a.phase == Phase::Rest {
                    s.disturbed = true;
                    a.begin(Phase::Stir);
                }
            } else if hit & bit != 0 && a.phase != Phase::Retreat {
                if self.active == Some(i) {
                    self.active = None;
                }
                self.cooldown = self.cooldown.max(0.9);
                s.fallen |= bit;
                ev.push(Event::Sfx(Sfx::Rustle, a.at));
                ev.push(Event::Burst(Burst::Dust, a.at, Y));
                ev.push(Event::EnemyDied(FIRST + i as u32));
                if s.group.shelled() {
                    a.begin(Phase::Fallen);
                    a.velocity = impact[i].with_y(0.).normalize_or_zero() * 3.6 + Y * 3.9;
                } else {
                    a.begin(Phase::Rest);
                }
                continue;
            }
            let perch = a.perch.unwrap_or(a.at);
            let height = s.group.floor() + if bat { 1.22 } else if s.group.shelled() { 0.23 } else { 0.19 };
            let pos = p.with_y(height);
            let sight = p + Y * 1.12 - a.at;
            let seen = here && ph.ray(a.at, sight, (sight.length() - 0.18).max(0.)).is_none();
            a.lost = if seen { 0. } else { a.lost + dt };
            a.t += dt;
            if a.phase != Phase::Rest && a.phase != Phase::Retreat && (!here || a.lost >= 3. || !manual && a.phase == Phase::Warn) {
                if self.active == Some(i) {
                    self.active = None;
                    self.cooldown = 1.2;
                }
                a.begin(Phase::Retreat);
            }
            match a.phase {
                Phase::Rest if self.ready > 0.35 && seen && s.retired & bit == 0 => {
                    s.disturbed = true;
                    a.begin(Phase::Stir);
                    ev.push(Event::Sfx(if bat { Sfx::Flutter } else { Sfx::Rustle }, a.at));
                    ev.push(Event::Burst(Burst::Dust, a.at, Y));
                }
                Phase::Stir => {
                    a.dir = (pos - a.at).with_y(0.).normalize_or(a.dir);
                    if a.t > 0.8 {
                        a.begin(Phase::Approach);
                    }
                }
                Phase::Rest | Phase::Fallen => {}
                Phase::Retreat => {
                    a.at = a.at.move_towards(perch, dt * if bat { 5. } else { 2.6 });
                    if a.at == perch {
                        a.begin(Phase::Rest);
                    }
                }
                Phase::Approach => {
                    if s.group.spider() && a.at.y > height {
                        a.at.y = (a.at.y - dt * 3.4).max(height);
                        continue;
                    }
                    let d = pos - a.at;
                    a.dir = d.with_y(0.).normalize_or_zero();
                    let gap = if bat { 3.5 } else { 1.75 };
                    if d.length() > gap {
                        a.at = a.at.move_towards(pos, dt * if bat { 4.6 } else { 1.65 });
                    } else if seen && self.active.is_none() && self.cooldown < 0. && self.ready > 0.35 {
                        self.active = Some(i);
                        a.touched = false;
                        a.begin(Phase::Warn);
                        ev.push(Event::Sfx(if bat { Sfx::Flutter } else { Sfx::Rustle }, a.at));
                    } else {
                        // Waits for its turn on the move, around her.
                        let way = a.dir.cross(Y) * if i % 2 == 0 { 1. } else { -1. } - a.dir * 0.35;
                        let next = a.at + way * dt * 1.15;
                        if s.group.arena(next.with_y(s.group.floor())) && ph.ray(a.at, way, 0.5).is_none() {
                            a.at = next;
                        }
                    }
                }
                Phase::Warn => {
                    let t = a.t / if bat { 1.3 } else { 0.7 };
                    if bat {
                        let angle = t * std::f32::consts::TAU;
                        a.at = a.origin + Y * (angle.sin() * 0.38) + a.dir.cross(Y) * (angle.cos() - 1.) * 0.4;
                    }
                    if t >= 1. {
                        a.at = a.at.with_y(height);
                        a.begin(Phase::Strike);
                    }
                }
                Phase::Strike => {
                    let k = (a.t / if bat { 0.50 } else { 0.36 }).min(1.);
                    let next = a.origin + a.dir * (k * if bat { 4. } else { 2. });
                    if s.group.arena(next.with_y(s.group.floor())) {
                        a.at = next;
                    }
                    if !a.touched && a.at.distance(pos) < 0.58 && seen && manual {
                        ev.push(Event::HurtPlayer { amount: if s.group.shelled() { 0.07 } else { 0.03 }, from: a.at, melee: None });
                        a.touched = true;
                    }
                    if k >= 1. {
                        self.active = None;
                        self.cooldown = 1.3;
                        if !a.touched {
                            a.misses += 1;
                        }
                        a.begin(Phase::Recover);
                    }
                }
                Phase::Recover => {
                    if a.t > if bat { 1.8 } else { 1.35 } {
                        if bat && a.misses >= 2 {
                            s.retired |= bit;
                            a.begin(Phase::Retreat);
                        } else {
                            a.begin(Phase::Approach);
                        }
                    }
                }
            }
        }
    }

    pub fn draw(&self, f: &mut Frame) {
        let Some(s) = self.state else { return };
        let Some([rat,bat,wing,tail])=(if matches!(s.group, Group::SumpRats | Group::DomeBats | Group::ShellRats) {self.locker}else{self.models}) else {return};
        if s.group == Group::Quiet || f.camera.eye.distance_squared(s.group.den(0)) > 32. * 32. {
            return;
        }
        for (i, a) in self.pair.iter().enumerate() {
            if i >= s.group.count() { continue }
            let down = a.phase == Phase::Fallen;
            if !down && s.fallen & (1 << i) != 0 {
                continue;
            }
            let t = self.age + i as f32 * 0.79;
            let bird = matches!(s.group, Group::Bats | Group::DomeBats);
            let rest = a.phase == Phase::Rest;
            let hangs = s.group.spider() && a.perch.is_some_and(|p| p.y > s.group.floor() + 1.) && a.at.y > s.group.floor() + 0.5 && !down;
            let bob = if a.phase == Phase::Stir {
                (a.t * 60.).sin() * 0.018
            } else if rest || down {
                0.
            } else if bird {
                (t * 9.).sin() * 0.066
            } else {
                (t * 21.).sin().abs() * 0.044
            };
            let root = Mat4::from_rotation_translation(Quat::from_rotation_y(dir_yaw(a.dir)), a.at + Y * bob);
            let tilt = if bird && rest {
                180.
            } else if a.phase == Phase::Warn {
                -15.
            } else {
                0.
            };
            let fold = if down { (a.t * 2.).min(1.) } else { 0. };
            let xf = root * turn(if hangs { 62. } else { tilt }, 0., fold * 174.);
            let flash = a.flash * 0.3;
            if s.group.shelled() {
                if hangs && let Some(top) = a.perch {
                    f.particles.push(Particle { pos: a.at, size: 0.022, rot: 0., color: vec4(0.90, 0.92, 0.97, 0.6), sprite: Sprite::Beam, additive: false, stretch: top + Y * 0.75 - a.at });
                }
                let spider = s.group.spider();
                let count = if spider { 4 } else { 3 };
                f.draws.push(Draw { flash, ..Draw::new(if spider { bat } else { rat }, xf) });
                for side in [-1., 1.] {
                    for j in 0..count {
                        let k = j as f32 - (count as f32 - 1.) * 0.5;
                        let still = rest || a.phase == Phase::Stir || hangs;
                        let stride = if still { 0.1 } else { 1. - fold } * (t * if still { 2. } else { 20. } + j as f32 * 3.14).sin() * side;
                        let pivot = xf * at(0.12 * side, 0., k * 0.137) * Mat4::from_scale(vec3(side, 1., 1.));
                        f.draws.push(Draw::new(wing, pivot * turn(0., -19. * k + stride * 13., stride.max(0.) * 16. - fold * 62.)));
                    }
                }
                if matches!(s.group, Group::Spider | Group::Beetles) && (a.phase == Phase::Warn || (a.phase == Phase::Approach && a.t < 0.85)) {
                    let k = 0.5 + a.t.fract();
                    f.draws.push(Draw::new(tail, Mat4::from_translation(a.at.with_y(s.group.floor()+0.027)) * Mat4::from_scale(vec3(k, 1., k))));
                }
                continue;
            }
            f.draws.push(Draw { flash, ..Draw::new(if bird { bat } else { rat }, xf) });
            if bird {
                for side in [-1., 1.] {
                    let flap = if rest { 66. } else { (t * 23.).sin() * 46. };
                    f.draws.push(Draw::new(wing, xf * Mat4::from_scale(vec3(side, 1., 1.)) * turn(0., 0., flap)));
                }
            } else {
                f.draws.push(Draw::new(tail, root * at(0., -0.05, -0.22) * turn(0., (t * 6.).sin() * 22., 0.)));
            }
        }
        if matches!(s.group, Group::Spider | Group::Beetles | Group::Bats | Group::Rats)
            && let Some(i) = self.active
            && self.pair[i].phase == Phase::Warn
        {
            f.particles.push(Particle {
                pos: self.pair[i].at + Y * 0.46,
                size: 0.18,
                rot: 0.,
                color: vec4(1., 0.56, 0.16, 0.97),
                sprite: Sprite::Soft,
                additive: true,
                stretch: Vec3::ZERO,
            });
        }
    }
}

const FUR: Paint = Paint::new(0.49, 0.35, 0.30);
const EAR: Paint = Paint::new(0.91, 0.56, 0.48);
const INK: Paint = Paint::new(0.18, 0.15, 0.23);
const CREAM: Paint = Paint::new(0.94, 0.80, 0.65);

fn ball(f: &mut Forge, p: Vec3, size: Vec3, col: Paint) {
    let shape = Solid::loft(9, &[(-0.98, 0.18, 0.18), (-0.59, 0.82, 0.82), (0., 1., 1.), (0.59, 0.82, 0.82), (0.98, 0.18, 0.18)]);
    f.lit(shape, Mat4::from_scale_rotation_translation(size, Quat::IDENTITY, p), 0., col);
}
const CARAPACE: Paint = Paint::new(0.098, 0.51, 0.56);
const OCHRE: Paint = Paint::new(0.96, 0.65, 0.21);
pub(super) fn shell(spider: bool) -> Forge {
    let mut f = Forge::default();
    ball(&mut f, vec3(0., 0., -0.09), vec3(0.27, 0.225, 0.34), if spider { EAR } else { CARAPACE });
    ball(&mut f, vec3(0., 0., 0.23), vec3(0.19, 0.185, 0.16), INK);
    ball(&mut f, vec3(0., 0.19, -0.05), vec3(0.036, 0.042, 0.26), OCHRE);
    for side in [-1., 1.] {
        ball(&mut f, vec3(side * 0.106, 0.059, 0.36), Vec3::splat(0.041), OCHRE);
        ball(&mut f, vec3(side * 0.117, -0.038, 0.39), vec3(0.034, 0.05, 0.105), CREAM);
        for z in [-0.22, -0.07, 0.08] {
            ball(&mut f, vec3(0.15 * side, 0.154, z), vec3(0.057, 0.041, 0.026), if spider { INK } else { OCHRE });
        }
    }
    f
}
pub(super) fn leg() -> Forge {
    let mut f = Forge::default();
    for (a,b) in [(Vec3::ZERO,vec3(0.26,0.14,0.)),(vec3(0.26,0.14,0.),vec3(0.42,-0.243,0.))] {
        let shape = Solid::loft(6,&[(-0.5,0.034,0.034),(0.5,0.022,0.022)]);
        let rot = Quat::from_rotation_arc(Y,(b-a).normalize());
        f.lit(shape, Mat4::from_scale_rotation_translation(vec3(1.,a.distance(b),1.),rot,(a+b)*0.5),0.,INK);
    }
    ball(&mut f,vec3(0.26,0.14,0.),Vec3::splat(0.048),OCHRE);
    f
}
fn ripple() -> Forge {
    let mut f = Forge::default();
    for i in 0..15 {
        let a = i as f32 * std::f32::consts::TAU / 15.;
        ball(&mut f, vec3(a.cos(),0.,a.sin()) * 0.75, vec3(0.1,0.029,0.1), CREAM);
    }
    f
}
fn rat() -> Forge {
    let mut f = Forge::default();
    ball(&mut f, Vec3::ZERO, vec3(0.176, 0.174, 0.31), FUR);
    ball(&mut f, vec3(0., 0.04, 0.23), vec3(0.14, 0.147, 0.19), FUR);
    ball(&mut f, vec3(0., 0.01, 0.37), vec3(0.091, 0.075, 0.097), CREAM);
    ball(&mut f, vec3(0., 0.027, 0.46), Vec3::splat(0.031), EAR);
    for s in [-1., 1.] {
        ball(&mut f, vec3(0.119 * s, 0.165, 0.19), vec3(0.076, 0.089, 0.032), EAR);
        ball(&mut f, vec3(0.094 * s, 0.098, 0.334), Vec3::splat(0.03), INK);
        for z in [-0.14, 0.16] {
            ball(&mut f, vec3(0.09 * s, -0.144, z), vec3(0.064, 0.04, 0.093), EAR);
        }
    }
    f
}
fn tail() -> Forge {
    let mut f = Forge::default();
    let shape = Solid::loft(6, &[(0., 0.032, 0.032), (0.41, 0.011, 0.011)]);
    f.lit(shape, turn(-102., 0., 0.), 0., EAR);
    f
}
fn bat() -> Forge {
    let mut f = Forge::default();
    ball(&mut f, Vec3::ZERO, vec3(0.121, 0.164, 0.139), INK);
    ball(&mut f, vec3(0., 0.047, 0.105), vec3(0.106, 0.104, 0.08), FUR);
    for s in [-1., 1.] {
        let ear = Solid::loft(6, &[(0., 0.069, 0.034), (0.14, 0.008, 0.008)]);
        f.lit(ear, at(0.064 * s, 0.11, 0.068) * turn(0., 0., -s * 15.), 0., EAR);
        ball(&mut f, vec3(0.052 * s, 0.065, 0.171), Vec3::splat(0.021), CREAM);
    }
    f
}
fn wing() -> Forge {
    let mut f = Forge::default();
    for (x, z, w, h, a) in [(0.16, -0.021, 0.135, 0.165, 0.), (0.32, 0.08, 0.15, 0.136, -0.34), (0.52, 0.057, 0.12, 0.086, 0.6)] {
        let membrane = Solid::block(vec3(w, 0.012, h), vec2(0.9, 0.91));
        f.lit(membrane, at(x, 0., z) * turn(0., a * 57.29578, 0.), 0.006, Paint::new(0.29, 0.23, 0.36));
    }
    f
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn observatory_bats_wait_for_the_return_beam() {
        let ph = Physics::new();
        let mut nest = Nest::default();
        nest.restore(Some(Pocket::fold()));
        for (group, lit, count) in [
            (Group::FoldBeetles, false, 2),
            (Group::DomeBats, false, 0),
            (Group::DomeBats, true, 2),
        ] {
            let p = group.den(0).with_y(group.floor());
            for _ in 0..60 { nest.advance(1./60., p, true, lit, &ph, &mut vec![]); }
            let mut targets = vec![];
            nest.targets(&mut targets);
            assert_eq!(targets.len(), count);
            nest.restore(nest.state);
        }
    }

    #[test]
    fn basalt_trolley_bay_stays_quiet_until_delivery() {
        let ph = Physics::new();
        let mut nest = Nest::default();
        nest.restore(Some(Pocket::coast()));
        for (group, delivered, expected) in [
            (Group::ShoreSkitter, false, 1),
            (Group::HammerBeetles, false, 0),
            (Group::HammerBeetles, true, 2),
        ] {
            let p = group.den(0).with_y(group.floor());
            for _ in 0..60 { nest.advance(1./60., p, true, delivered, &ph, &mut vec![]); }
            let mut targets = vec![];
            nest.targets(&mut targets);
            assert_eq!(targets.len(), expected);
            nest.restore(nest.state);
        }
    }

    #[test]
    fn mine_encounters_remember_both_rooms_and_require_the_pump() {
        let ph=Physics::new();
        let mut nest=Nest::default();
        nest.restore(Some(Pocket::mine()));
        let mut ev=vec![];
        for (group,drained,count) in [(Group::SpoilTip,false,2),(Group::SumpRats,false,0),(Group::SumpRats,true,3),(Group::SpoilTip,true,1)] {
            let p=group.den(0).with_y(group.floor());
            for _ in 0..55 { nest.advance(1./60.,p,true,drained,&ph,&mut ev); }
            let mut targets=vec![];
            nest.targets(&mut targets);
            assert_eq!(targets.len(),count);
            if count>1 {
                ev.push(Event::HitEnemy{id:FIRST,amount:100.,at:p,dir:Y});
                nest.advance(1./60.,p,true,drained,&ph,&mut ev);
                nest.restore(nest.state);
            }
        }
        assert_eq!(nest.state.unwrap().fallen,0x11);
    }

    #[test]
    fn dunes_fall_before_settling_and_cannot_be_shot_twice() {
        let mut ph = Physics::new();
        ph.add_box(vec3(5., -1., 36.), vec3(12., 1., 12.), Quat::IDENTITY, crate::world::physics::Surface::Stone);
        ph.step(0.);
        for group in [Group::Spider, Group::Beetles] {
            let mut nest = Nest::default();
            nest.restore(Some(Pocket { group, ..Default::default() }));
            let p = vec3(4., 0., 37.);
            let mut ev = vec![];
            for frame in 0..210 {
                if matches!(frame, 64 | 65) {
                    ev.push(Event::HitEnemy { id: FIRST, amount: 100., at: p, dir: Vec3::X });
                }
                nest.advance(1. / 60., p, true, true, &ph, &mut ev);
                if frame == 80 {
                    assert!(nest.pair[0].at.y > 0.5);
                }
            }
            assert_eq!(ev.iter().filter(|e| matches!(e, Event::EnemyDied(FIRST))).count(), 1);
            assert_eq!(nest.pair[0].phase, Phase::Fallen);
            assert!((nest.pair[0].at.y - 0.19).abs() < 0.05);
            let mut targets = vec![];
            nest.targets(&mut targets);
            assert!(targets.iter().all(|t| t.id != FIRST));
        }
    }

    #[test]
    fn noon_ambush_requires_the_return_and_keeps_the_walkway_safe() {
        for group in [Group::Beetles, Group::Spider] {
            let mut nest = Nest::default();
            nest.restore(Some(Pocket { group, ..Default::default() }));
            let (ph, mut ev) = (Physics::new(), vec![]);
            let floor = vec3(4., 0., 37.);
            let bypass = vec3(10.35, 0., 37.);
            for (at, manual, shadow) in [(floor, true, false), (floor, false, true), (bypass, true, true)] {
                for _ in 0..180 {
                    nest.advance(1. / 60., at, manual, shadow, &ph, &mut ev);
                }
                assert!(!nest.state.unwrap().disturbed && ev.is_empty());
            }
            for _ in 0..84 {
                nest.advance(1. / 60., floor, true, true, &ph, &mut ev);
            }
            let mut targets = vec![];
            nest.targets(&mut targets);
            assert_eq!(targets.len(), if group == Group::Spider { 1 } else { 2 });
            ev.clear();
            for _ in 0..360 {
                nest.advance(1. / 60., bypass, true, true, &ph, &mut ev);
            }
            assert!(nest.pair.iter().all(|a| a.phase == Phase::Rest));
            assert!(!ev.iter().any(|e| matches!(e, Event::HurtPlayer { .. })));
        }
    }

    #[test]
    fn shed_waits_for_control_and_remembers_each_member() {
        let ph = Physics::new();
        let p = vec3(-31., 0., 47.);
        let dt = 1. / 60.;
        for group in [Group::Bats, Group::Rats, Group::Quiet] {
            let mut nest = Nest::default();
            nest.restore(Some(Pocket { group, ..Default::default() }));
            let mut ev = vec![];
            for _ in 0..240 {
                nest.advance(dt, p, group == Group::Bats, false, &ph, &mut ev);
            }
            assert!(ev.is_empty() && !nest.state.unwrap().disturbed);
            let mut damage = vec![];
            for frame in 0..720 {
                nest.advance(dt, p, true, true, &ph, &mut ev);
                for e in ev.drain(..) {
                    if let Event::HurtPlayer { amount, .. } = e {
                        assert_eq!(amount, 0.03);
                        damage.push(frame);
                    }
                }
                assert!(nest.pair.iter().filter(|a| matches!(a.phase, Phase::Strike | Phase::Warn)).count() <= 1);
            }
            if group == Group::Quiet {
                assert!(damage.is_empty());
                continue;
            }
            assert!(damage.len() >= 2 && damage.windows(2).all(|w| w[1] - w[0] >= 72), "{group:?} {damage:?}");
            ev.push(Event::HitEnemy { id: FIRST, amount: 100., at: p, dir: Y });
            nest.advance(dt, p, true, true, &ph, &mut ev);
            assert!(ev.iter().any(|e| matches!(e, Event::EnemyDied(FIRST))));
            let saved = serde_json::to_vec(&nest.state).unwrap();
            nest.restore(serde_json::from_slice(&saved).unwrap());
            assert_eq!(nest.state.unwrap(), Pocket { group, disturbed: true, fallen: 1, retired: 0 });
            for _ in 0..60 {
                nest.advance(dt, p, true, true, &ph, &mut ev);
            }
            let mut targets = vec![];
            nest.targets(&mut targets);
            assert_eq!(targets.iter().map(|t| t.id).collect::<Vec<_>>(), vec![FIRST + 1]);
            // The bypass and checkpoint never become part of the leash.
            for _ in 0..250 {
                nest.advance(dt, vec3(-36.4, 0., 51.), true, true, &ph, &mut ev);
            }
            assert!(nest.pair.iter().all(|a| a.phase == Phase::Rest));
            assert!(!ev.iter().any(|e| matches!(e, Event::HurtPlayer { .. })));
        }
    }
}
