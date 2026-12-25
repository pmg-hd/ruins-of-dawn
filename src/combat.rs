//! Aether pistols, lock-on, melee, perfect dodge and focus burst.
use crate::{
    character::Kaia,
    enemies::{
        Enemies,
        forge::{Forge, Paint, Solid, at, turn},
        models::{crescent, slash_texture},
        steer::{angle_diff, flat, turn_towards, visible},
    },
    gpu::Gpu,
    player::Player,
    render::Renderer,
    types::*,
    world::physics::Physics,
};
use std::f32::consts::{FRAC_PI_2, TAU};

pub const SHOT_DAMAGE: f32 = 10.0;
/// Seconds between shots; the hands alternate.
pub const CADENCE: f32 = 0.145;
const HEAT_PER_SHOT: f32 = 0.062;
const COOL_DELAY: f32 = 0.35;
const COOL_RATE: f32 = 0.5;
/// After overheating the pistols stay locked until the heat drops to this.
const REARM: f32 = 0.25;
const RANGE: f32 = 60.0;
const LOCK_RANGE: f32 = 36.0;
/// Half angle of the cone where a target can be acquired.
const LOCK_CONE: f32 = 0.85;
/// Free shots bend towards targets this close to the centre of the view.
const MAGNET: f32 = 0.16;
/// How long the pistols stay up after a shot from the hip.
const HOLD: f32 = 0.9;
/// Accumulated look, in radians, that counts as a flick.
const FLICK: f32 = 0.13;

const PERFECT_WINDOW: f32 = 0.38;
const PERFECT_FOCUS: f32 = 0.34;
const PERFECT_SLOWMO: f32 = 1.0;
/// Focus burst: real seconds of slow motion and the simulated seconds that fit in them.
const BURST_SLOWMO: f32 = 3.4;
const BURST_TIME: f32 = BURST_SLOWMO * 0.35;
const BURST_CADENCE: f32 = 0.05;
const BURST_DAMAGE: f32 = 1.4;

struct Kick {
    contact: f32,
    /// Earliest moment the next kick can start.
    chain: f32,
    end: f32,
    damage: f32,
    reach: f32,
}
const COMBO: [Kick; 3] = [
    Kick { contact: 0.17, chain: 0.32, end: 0.44, damage: 18.0, reach: 1.7 },
    Kick { contact: 0.23, chain: 0.40, end: 0.50, damage: 20.0, reach: 1.8 },
    Kick { contact: 0.38, chain: 0.60, end: 0.54, damage: 44.0, reach: 2.1 },
];

const YANK_FLIGHT: f32 = 0.2;
const YANK_PULL: f32 = 0.55;
const YANK_END: f32 = 0.8;
const YANK_RANGE: f32 = 26.0;

#[derive(Clone, Copy, Debug)]
struct Melee {
    step: usize,
    t: f32,
    landed: bool,
    queued: bool,
    /// Where the kick goes.
    yaw: f32,
}
#[derive(Clone, Copy, Debug)]
struct Tracer {
    hand: usize,
    end: Vec3,
    t: f32,
}
#[derive(Clone, Copy, Debug)]
struct Yank {
    t: f32,
    at: Vec3,
    done: bool,
}
/// Slash that stays in the air for a moment.
#[derive(Clone, Copy, Debug)]
struct Crescent {
    center: Vec3,
    yaw: f32,
    step: usize,
    t: f32,
}

#[derive(Default)]
struct Armory {
    pistol: MeshId,
    launcher: MeshId,
    hook: MeshId,
    cord: MeshId,
    slash: MeshId,
}

#[derive(Default)]
pub struct Combat {
    /// Aimed point: feeds `Player`, `AnimInput` and the camera.
    pub aim: Option<Vec3>,
    pub locked: Option<u32>,
    pub heat: f32,
    /// 0..1; when full, aiming and striking together releases the focus burst.
    pub focus: f32,
    pub fired: bool,
    /// Pistols locked until they cool down.
    pub overheated: bool,
    /// Action this system offers right now (i18n key).
    pub prompt: Option<&'static str>,

    armory: Armory,
    next_shot: f32,
    since_shot: f32,
    hold: f32,
    hand: usize,
    flash: [f32; 2],
    tracers: Vec<Tracer>,
    blind: f32,
    flick: f32,
    flick_ready: bool,
    since_aim: f32,
    melee: Option<Melee>,
    crescents: Vec<Crescent>,
    dodge_t: f32,
    rewarded: bool,
    burst: f32,
    yank: Option<Yank>,
    rope_t: f32,
    time: f32,
    hinted: u8,
}

impl Combat {
    pub fn new(gpu: &Gpu, r: &mut Renderer) -> Self {
        Self { armory: Armory::new(gpu, r), flick_ready: true, ..Default::default() }
    }

    pub fn update(&mut self, dt: f32, i: &Input, p: &mut Player, cam: &Camera, e: &mut Enemies, ph: &Physics, ev: &mut Vec<Event>) {
        self.tick(dt, p);
        if matches!(p.state, MoveState::Dead | MoveState::Victory) || p.hp <= 0.0 {
            self.lower();
            p.anim.fired = false;
            return;
        }
        self.keep_apart(p, e, ph);
        self.perfect_dodge(p, e, ev);
        self.start_burst(i, p, ev);
        self.kick(dt, i, p, cam, e, ev);
        self.pull_plates(dt, i, p, cam, e, ph, ev);
        self.take_aim(dt, i, p, cam, e, ph);
        self.shoot(i, p, e, ph, ev);
        p.anim.fired = self.fired;
    }

    fn tick(&mut self, dt: f32, p: &Player) {
        self.time += dt;
        self.fired = false;
        self.next_shot -= dt;
        self.since_shot += dt;
        self.hold -= dt;
        self.burst = (self.burst - dt).max(0.0);
        if self.burst > 0.0 {
            self.focus = self.burst / BURST_TIME;
        }
        if self.since_shot > COOL_DELAY || self.overheated {
            self.heat = (self.heat - COOL_RATE * dt).max(0.0);
        }
        self.overheated &= self.heat > REARM;
        self.flash.iter_mut().for_each(|f| *f = (*f - dt * 14.0).max(0.0));
        self.tracers.iter_mut().for_each(|t| t.t += dt);
        self.tracers.retain(|t| t.t < 0.09);
        self.crescents.iter_mut().for_each(|c| c.t += dt);
        self.crescents.retain(|c| c.t < 0.22);
        self.rope_t = if p.rope.is_some() { self.rope_t + dt } else { 0.0 };
    }
    fn lower(&mut self) {
        (self.aim, self.locked, self.melee, self.yank, self.prompt) = (None, None, None, None, None);
        self.hold = 0.0;
    }

    /// Stone bodies are solid: slides the player out of them without crossing walls.
    fn keep_apart(&self, p: &mut Player, e: &Enemies, ph: &Physics) {
        let on_foot = matches!(p.state, MoveState::Ground | MoveState::Land | MoveState::Melee | MoveState::Dodge | MoveState::Hurt | MoveState::Fall | MoveState::Jump);
        let push = e.push_out(p.pos, 0.3).clamp_length_max(0.14);
        if on_foot && push.length() > 1e-3 {
            p.pos = ph.move_capsule(p.pos, 0.3, 1.7, push, p.state != MoveState::Fall && p.state != MoveState::Jump).pos;
        }
    }

    // ---------- Focus ----------

    fn perfect_dodge(&mut self, p: &Player, e: &Enemies, ev: &mut Vec<Event>) {
        if p.state != MoveState::Dodge {
            (self.dodge_t, self.rewarded) = (0.0, false);
            return;
        }
        self.dodge_t += crate::game::STEP;
        if self.rewarded || !e.near_miss() || self.dodge_t > PERFECT_WINDOW {
            return;
        }
        self.rewarded = true;
        self.gain_focus(PERFECT_FOCUS, ev);
        self.heat = 0.0;
        self.overheated = false;
        ev.extend([
            Event::SlowMo(PERFECT_SLOWMO), Event::Sfx(Sfx::Gem, p.pos), Event::Burst(Burst::Magic, p.chest(), Vec3::ZERO),
            Event::Burst(Burst::Sparkle, p.chest(), Vec3::Y), Event::Rumble(0.25, 0.15),
        ]);
        self.hint_once(1, "combat.hint_dodge", ev);
    }
    fn gain_focus(&mut self, amount: f32, ev: &mut Vec<Event>) {
        if self.burst > 0.0 {
            return;
        }
        self.focus = (self.focus + amount).min(1.0);
        if self.focus >= 1.0 {
            self.hint_once(2, "combat.hint_focus", ev);
        }
    }
    fn hint_once(&mut self, bit: u8, key: &'static str, ev: &mut Vec<Event>) {
        if self.hinted & bit == 0 {
            self.hinted |= bit;
            ev.push(Event::Hint(key));
        }
    }
    fn start_burst(&mut self, i: &Input, p: &Player, ev: &mut Vec<Event>) {
        if self.focus < 1.0 || self.burst > 0.0 || !(i.aim.held && i.melee.pressed) || !can_shoot(p.state) {
            return;
        }
        self.burst = BURST_TIME;
        self.heat = 0.0;
        self.overheated = false;
        ev.extend([
            Event::SlowMo(BURST_SLOWMO), Event::Sfx(Sfx::Checkpoint, p.pos), Event::Shake(0.3), Event::Rumble(0.6, 0.3),
            Event::Burst(Burst::Magic, p.chest(), Vec3::Y), Event::Burst(Burst::Slash, p.chest(), Vec3::ZERO),
        ]);
    }

    // ---------- Melee ----------

    fn kick(&mut self, dt: f32, i: &Input, p: &mut Player, cam: &Camera, e: &Enemies, ev: &mut Vec<Event>) {
        let pressed = i.melee.pressed && self.burst < BURST_TIME;
        let Some(mut m) = self.melee else {
            if pressed && matches!(p.state, MoveState::Ground | MoveState::Land) {
                self.start_kick(0, i, p, cam, e, ev);
            }
            return;
        };
        if p.state != MoveState::Melee {
            self.melee = None;
            return;
        }
        m.t += dt;
        m.queued |= pressed;
        let k = &COMBO[m.step];
        p.yaw = turn_towards(p.yaw, m.yaw, 16.0 * dt);
        if m.t >= k.contact && !m.landed {
            m.landed = true;
            self.connect(k, m, p, e, ev);
        }
        self.melee = Some(m);
        if m.queued && m.t >= k.chain && m.step + 1 < COMBO.len() {
            self.start_kick(m.step + 1, i, p, cam, e, ev);
        } else if m.t >= k.end {
            self.melee = None;
            p.state = MoveState::Ground;
        }
    }

    fn start_kick(&mut self, step: usize, i: &Input, p: &mut Player, cam: &Camera, e: &Enemies, ev: &mut Vec<Event>) {
        let fwd = flat(cam.target - cam.eye).normalize_or(yaw_dir(p.yaw));
        let stick = fwd * i.mv.y + fwd.cross(Vec3::Y) * i.mv.x;
        let wish = if stick.length() > 0.3 { stick.normalize() } else { yaw_dir(p.yaw) };
        let near = e.targets().into_iter().filter(|t| t.pos.y - p.pos.y < 2.6).map(|t| (flat(t.pos - p.pos), t.radius))
            .filter(|(d, r)| d.length() - r < 3.4 && angle_diff(dir_yaw(wish), dir_yaw(*d)).abs() < 1.7)
            .min_by(|a, b| a.0.length().total_cmp(&b.0.length()));
        // Steps in just enough to connect. The player brakes at 14 m/s2, hence the root.
        let (dir, gap) = near.map_or((wish, 0.35), |(d, r)| (d.normalize_or(wish), (d.length() - r - 0.75).clamp(0.0, 2.2)));
        p.state = MoveState::Melee;
        p.anim.combo = step as u8;
        p.vel = dir * (28.0 * gap).sqrt();
        self.melee = Some(Melee { step, t: 0.0, landed: false, queued: false, yaw: dir_yaw(dir) });
        ev.push(Event::Sfx(Sfx::MeleeSwing, p.chest()));
    }

    fn connect(&mut self, k: &Kick, m: Melee, p: &Player, e: &Enemies, ev: &mut Vec<Event>) {
        self.crescents.push(Crescent { center: p.pos + Vec3::Y * [0.95, 1.15, 0.9][m.step], yaw: m.yaw, step: m.step, t: 0.0 });
        let front = yaw_dir(m.yaw);
        let width = if m.step == 2 { 2.2 } else { 1.2 };
        let mut hit = false;
        for t in e.targets() {
            let d = t.pos - p.chest();
            let flat_d = flat(d);
            let reachable = flat_d.length() - t.radius < k.reach && d.y.abs() < 1.1 + t.radius;
            if reachable && angle_diff(m.yaw, dir_yaw(flat_d)).abs() < width {
                hit = true;
                let at = t.pos - flat_d.normalize_or(front) * t.radius * 0.8;
                ev.push(Event::HitEnemy { id: t.id, amount: k.damage, at, dir: flat_d.normalize_or(front) });
                ev.push(Event::Burst(Burst::Slash, at, front));
            }
        }
        if hit {
            // A blink of slow motion works as hit stop.
            ev.extend([Event::Sfx(Sfx::MeleeHit, p.chest() + front), Event::SlowMo(if m.step == 2 { 0.12 } else { 0.05 }), Event::Shake(0.12 + 0.1 * m.step as f32)]);
            ev.push(Event::Rumble(0.4, 0.1));
            self.gain_focus(0.07, ev);
        }
    }

    // ---------- Grapple on the boss ----------

    #[allow(clippy::too_many_arguments)]
    fn pull_plates(&mut self, dt: f32, i: &Input, p: &Player, cam: &Camera, e: &mut Enemies, ph: &Physics, ev: &mut Vec<Event>) {
        let anchor = e.grapple_anchor().filter(|a| {
            let view = (cam.target - cam.eye).normalize_or(Vec3::Z);
            a.distance(p.pos) < YANK_RANGE && view.dot((*a - cam.eye).normalize_or(view)) > 0.35
        });
        self.prompt = anchor.filter(|_| self.yank.is_none()).map(|_| "combat.prompt_yank");
        let Some(mut y) = self.yank else {
            if let Some(at) = anchor.filter(|_| i.grapple.pressed && p.rope.is_none()) {
                self.yank = Some(Yank { t: 0.0, at, done: false });
                ev.push(Event::Sfx(Sfx::Grapple, p.chest()));
            }
            return;
        };
        y.t += dt;
        y.at = anchor.unwrap_or(y.at);
        if y.t >= YANK_PULL && !y.done {
            y.done = true;
            e.yank(ph, ev);
            ev.push(Event::Rumble(0.9, 0.3));
        }
        self.yank = (y.t < YANK_END && p.state != MoveState::Hurt).then_some(y);
    }

    // ---------- Aim ----------

    fn take_aim(&mut self, dt: f32, i: &Input, p: &Player, cam: &Camera, e: &Enemies, ph: &Physics) {
        if let Some(y) = self.yank {
            self.aim = Some(y.at);
            return;
        }
        if !can_shoot(p.state) {
            self.aim = None;
            if !matches!(p.state, MoveState::Dodge | MoveState::Melee | MoveState::Hurt) {
                self.locked = None;
            }
            return;
        }
        let view = View::new(cam, p);
        let targets = e.targets();
        if i.aim.held {
            self.update_lock(dt, i, &view, &targets, e, ph);
            self.since_aim = 0.0;
        } else {
            self.locked = None;
            self.since_aim += dt;
        }
        if i.fire.held && !self.overheated {
            self.hold = HOLD;
        }
        let locked = self.locked.and_then(|id| targets.iter().find(|t| t.id == id));
        self.aim = match locked {
            Some(t) => Some(t.pos),
            None if i.aim.held || self.hold > 0.0 => Some(self.free_aim(&view, &targets, ph)),
            None => None,
        };
    }

    fn update_lock(&mut self, dt: f32, i: &Input, view: &View, targets: &[Target], e: &Enemies, ph: &Physics) {
        let seen = |t: &Target| visible(ph, view.eye, t.pos) || visible(ph, view.chest, t.pos);
        if let Some(t) = self.locked.and_then(|id| targets.iter().find(|t| t.id == id)) {
            self.blind = if seen(t) { 0.0 } else { self.blind + dt };
            if self.blind > 1.2 || t.pos.distance(view.chest) > LOCK_RANGE * 1.2 {
                self.locked = None;
            }
        } else {
            self.locked = None;
        }
        let ranked = |skip: Option<u32>| {
            let score = |t: &Target| view.angle(t.pos) + t.pos.distance(view.chest) * 0.014 - if e.is_weak_point(t.id) { 0.35 } else { 0.0 };
            targets.iter().filter(|t| Some(t.id) != skip && view.angle(t.pos) < LOCK_CONE && t.pos.distance(view.chest) < LOCK_RANGE && seen(t))
                .min_by(|a, b| score(a).total_cmp(&score(b))).map(|t| t.id)
        };
        // Tapping aim twice also goes to the next target, for devices without a quick look.
        let current = self.locked;
        if current.is_none() {
            self.locked = ranked(None);
            self.blind = 0.0;
        } else if self.boss_reveals_weak_point(e, targets) {
            self.locked = ranked(None).or(current);
        }
        self.flick = self.flick * (-dt * 9.0).exp() + i.look.x;
        if self.flick.abs() < FLICK * 0.4 {
            self.flick_ready = true;
        }
        if self.flick.abs() > FLICK && self.flick_ready {
            self.flick_ready = false;
            self.switch(view, targets, self.flick.signum(), &seen);
        }
    }
    /// While locked on the armoured body, a core that opens up takes over.
    fn boss_reveals_weak_point(&self, e: &Enemies, targets: &[Target]) -> bool {
        self.locked.is_some_and(|id| !e.is_weak_point(id) && targets.iter().any(|t| t.boss && t.id == id)) && targets.iter().any(|t| e.is_weak_point(t.id))
    }
    /// Next target to that side of the current one, as seen on screen (1 = right).
    fn switch(&mut self, view: &View, targets: &[Target], side: f32, seen: &impl Fn(&Target) -> bool) {
        let Some(now) = self.locked.and_then(|id| targets.iter().find(|t| t.id == id)) else { return };
        let origin = view.side(now.pos);
        let next = targets.iter().filter(|t| t.id != now.id && view.angle(t.pos) < 1.3 && t.pos.distance(view.chest) < LOCK_RANGE && seen(t))
            .map(|t| ((view.side(t.pos) - origin) * side, t.id)).filter(|(d, _)| *d > 0.005).min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, id)) = next {
            self.locked = Some(id);
            self.blind = 0.0;
        }
    }

    /// Point under the centre of the view, attracted by targets close to it.
    fn free_aim(&self, view: &View, targets: &[Target], ph: &Physics) -> Vec3 {
        let magnet = targets.iter().filter(|t| t.pos.distance(view.chest) < LOCK_RANGE && view.angle(t.pos) < MAGNET + t.radius / t.pos.distance(view.eye).max(1.0))
            .filter(|t| visible(ph, view.chest, t.pos)).min_by(|a, b| view.angle(a.pos).total_cmp(&view.angle(b.pos)));
        if let Some(t) = magnet {
            return t.pos;
        }
        // Starts level with the player so that walls between her and the camera do not count.
        let skip = (view.chest - view.eye).dot(view.dir).max(0.0) + 0.6;
        let from = view.eye + view.dir * skip;
        let reach = ph.ray(from, view.dir, RANGE).map_or(RANGE, |h| h.t.max(1.5));
        from + view.dir * reach
    }

    // ---------- Shots ----------

    fn shoot(&mut self, i: &Input, p: &Player, e: &Enemies, ph: &Physics, ev: &mut Vec<Event>) {
        let Some(aim) = self.aim.filter(|_| i.fire.held && self.yank.is_none()) else { return };
        if self.next_shot > 0.0 || self.overheated || !can_shoot(p.state) {
            return;
        }
        let burst = self.burst > 0.0;
        self.next_shot = if burst { BURST_CADENCE } else { CADENCE };
        self.since_shot = 0.0;
        self.fired = true;
        self.hand = 1 - self.hand;
        self.flash[self.hand] = 1.0;
        let side = if self.hand == 0 { 1.0 } else { -1.0 };
        let to = (aim - p.chest()).normalize_or(yaw_dir(p.yaw));
        let from = p.chest() + Vec3::Y * 0.2 + Vec3::Y.cross(to).normalize_or(Vec3::X) * 0.14 * side + to * 0.35;
        ev.push(Event::Sfx(Sfx::Shot, from));
        ev.push(Event::Rumble(0.12, 0.05));

        let dir = (aim - from).normalize_or(to);
        let shot = trace(from, dir, &e.targets(), ph);
        self.tracers.push(Tracer { hand: self.hand, end: shot.end, t: 0.0 });
        if let Some(id) = shot.target {
            let amount = SHOT_DAMAGE * if burst { BURST_DAMAGE } else { 1.0 };
            ev.push(Event::HitEnemy { id, amount, at: shot.end, dir });
            ev.push(Event::Sfx(Sfx::ShotHit, shot.end));
            self.gain_focus(0.012, ev);
        } else if let Some(n) = shot.wall {
            ev.push(Event::Burst(Burst::Impact, shot.end, n));
        }
        if !burst {
            self.heat += HEAT_PER_SHOT;
        }
        if self.heat >= 1.0 {
            self.heat = 1.0;
            self.overheated = true;
            self.hold = 0.4;
            ev.push(Event::Burst(Burst::Dust, from, Vec3::Y));
            self.hint_once(4, "combat.hint_heat", ev);
        }
    }
}

fn can_shoot(s: MoveState) -> bool {
    matches!(s, MoveState::Ground | MoveState::Jump | MoveState::Fall | MoveState::Land)
}

/// Camera and body as seen by the aiming code.
struct View {
    eye: Vec3,
    dir: Vec3,
    chest: Vec3,
}
impl View {
    fn new(cam: &Camera, p: &Player) -> Self {
        Self { eye: cam.eye, dir: (cam.target - cam.eye).normalize_or(yaw_dir(p.yaw)), chest: p.chest() }
    }
    fn angle(&self, at: Vec3) -> f32 {
        self.dir.angle_between((at - self.eye).normalize_or(self.dir))
    }
    /// Horizontal position on screen: positive to the right.
    fn side(&self, at: Vec3) -> f32 {
        let d = (at - self.eye).normalize_or(self.dir);
        self.dir.cross(Vec3::Y).normalize_or(Vec3::X).dot(d)
    }
}

struct Shot {
    end: Vec3,
    target: Option<u32>,
    /// Normal of the wall it hit.
    wall: Option<Vec3>,
}
fn trace(from: Vec3, dir: Vec3, targets: &[Target], ph: &Physics) -> Shot {
    let wall = ph.ray(from, dir, RANGE);
    let limit = wall.as_ref().map_or(RANGE, |h| h.t);
    // Small spheres win over the big ones that contain them, so weak points can be hit through the body volume.
    let hit = targets.iter().filter_map(|t| Some((sphere(from, dir, t.pos, t.radius)?, t))).filter(|(d, _)| *d < limit)
        .min_by(|a, b| (a.0 + a.1.radius * 1.5).total_cmp(&(b.0 + b.1.radius * 1.5)));
    match (hit, wall) {
        (Some((d, t)), _) => Shot { end: from + dir * d, target: Some(t.id), wall: None },
        (None, Some(h)) => Shot { end: h.point, target: None, wall: Some(h.normal) },
        _ => Shot { end: from + dir * RANGE, target: None, wall: None },
    }
}
/// Distance along the ray to a sphere.
fn sphere(from: Vec3, dir: Vec3, center: Vec3, radius: f32) -> Option<f32> {
    let to = center - from;
    let along = to.dot(dir);
    let off = to.length_squared() - along * along;
    (along > 0.0 && off < radius * radius).then(|| (along - (radius * radius - off).sqrt()).max(0.0))
}

// ---------- Drawing ----------

const AETHER: Vec3 = Vec3::new(0.35, 1.0, 0.95);
const MUZZLE: Vec3 = Vec3::new(0.0, 0.052, 0.235);

impl Combat {
    /// Pistols in hand or holstered, tracers, flashes and the grapple rope.
    pub fn draw(&self, k: &Kaia, p: &Player, f: &mut Frame) {
        let guns = [0, 1].map(|h| self.pistol(k, p, h));
        for (h, g) in guns.iter().enumerate() {
            f.draws.push(Draw::new(self.armory.pistol, *g));
            self.draw_muzzle(h, *g, f);
        }
        for t in &self.tracers {
            draw_tracer(t, guns[t.hand].transform_point3(MUZZLE), f);
        }
        self.draw_grapple(k, p, f);
        for c in &self.crescents {
            self.draw_crescent(c, f);
        }
        if self.burst > 0.0 {
            self.draw_aura(p, f);
        }
    }

    fn drawn(&self) -> bool {
        self.aim.is_some() || self.hold > 0.0
    }

    fn pistol(&self, k: &Kaia, p: &Player, h: usize) -> Mat4 {
        let side = if h == 0 { 1.0 } else { -1.0 };
        if !self.drawn() || (self.yank.is_some() && h == 0) {
            // Barrel down inside the holster. The grip points forward and a bit outwards, clear of the coat tails.
            return holster(k, p, h, side) * at(0.004 * side, 0.052, 0.0) * turn(0.0, 180.0 + 22.0 * side, 0.0) * turn(90.0, 0.0, 0.0) * at(0.0, -0.05, 0.0);
        }
        let hand = bone(k, ["leftHand", "rightHand"][h], p, vec3(0.16 * side, 1.38, 0.5));
        // Barrel along the fingers, top towards the thumb (see the hand convention in `anim`).
        let grip = Mat4::from_cols((Vec3::Y * side).extend(0.0), Vec4::Z, (Vec3::X * side).extend(0.0), Vec4::W);
        let held = hand * at(0.078 * side, -0.02, 0.0) * grip;
        let (_, rot, pos) = held.to_scale_rotation_translation();
        let Some(aim) = self.aim else { return held };
        // The barrel points exactly at the target as long as the arm more or less does.
        let to = (aim - pos).normalize_or(Vec3::Z);
        let fix = Quat::from_rotation_arc((rot * Vec3::Z).normalize_or(to), to);
        let near = (rot * Vec3::Z).dot(to) > 0.6;
        let kick = Quat::from_rotation_x(-0.22 * self.flash[h] * self.flash[h]);
        let back = Vec3::Z * -0.035 * self.flash[h];
        let rot = if near { fix * rot } else { rot } * kick;
        Mat4::from_rotation_translation(rot, pos + rot * back)
    }

    fn draw_muzzle(&self, h: usize, gun: Mat4, f: &mut Frame) {
        let k = self.flash[h];
        let hot = if self.overheated { 0.5 + 0.5 * (self.time * 18.0).sin() } else { 0.0 };
        if k > 0.0 {
            let at = gun.transform_point3(MUZZLE);
            let dir = gun.transform_vector3(Vec3::Z);
            let color = AETHER.lerp(Vec3::ONE, 0.45);
            let mut push = |sprite, size, rot, alpha, stretch| {
                f.particles.push(Particle { pos: at, size, rot, color: color.extend(alpha), sprite, additive: true, stretch });
            };
            push(Sprite::Star, 0.10 + 0.22 * k, self.time * 40.0 + h as f32, k, Vec3::ZERO);
            push(Sprite::Soft, 0.20 * k, 0.0, 0.9 * k, Vec3::ZERO);
            push(Sprite::Spark, 0.055 * k, 0.0, k, dir * (0.32 * k + 0.05));
            f.lights.push(PointLight { pos: at, color: AETHER * 3.0 * k, radius: 4.5 });
        }
        if hot > 0.0 {
            let at = gun.transform_point3(vec3(0.0, 0.06, 0.09));
            f.particles.push(Particle { pos: at, size: 0.09, rot: 0.0, color: vec4(1.0, 0.4, 0.2, 0.5 * hot + 0.2), sprite: Sprite::Soft, additive: true, stretch: Vec3::ZERO });
        }
    }

    fn draw_crescent(&self, c: &Crescent, f: &mut Frame) {
        let k = c.t / 0.22;
        // Heights and tilts follow the three kicks: rising, roundhouse and spinning heel.
        let (tilt, spin, size) = [(-62.0f32, 0.3f32, 1.25), (14.0, 1.0, 1.5), (-6.0, -1.0, 1.9)][c.step];
        let sweep = spin * (k * 1.6 - 0.7);
        let rot = Quat::from_rotation_y(c.yaw + sweep) * Quat::from_rotation_z(tilt.to_radians());
        let flip = if spin < 0.0 { -1.0 } else { 1.0 };
        let mut d = Draw::new(self.armory.slash, Mat4::from_scale_rotation_translation(vec3(flip, 1.0, 1.0) * size * (0.85 + 0.25 * k), rot, c.center));
        d.tint.w = (1.0 - k) * (1.0 - k);
        f.draws.push(d);
    }

    fn draw_aura(&self, p: &Player, f: &mut Frame) {
        let k = self.burst / BURST_TIME;
        for n in 0..10 {
            let a = n as f32 * TAU / 10.0 + self.time * 5.0;
            let lift = (self.time * 2.2 + n as f32 * 0.37).fract();
            let pos = p.pos + yaw_dir(a) * 0.55 + Vec3::Y * lift * 1.9;
            f.particles.push(Particle { pos, size: 0.03, rot: 0.0, color: AETHER.extend(k * (1.0 - lift)), sprite: Sprite::Spark, additive: true, stretch: Vec3::Y * 0.28 });
        }
        f.lights.push(PointLight { pos: p.chest(), color: AETHER * 1.6 * k, radius: 5.0 });
    }

    // ---------- Grapple ----------

    fn draw_grapple(&self, k: &Kaia, p: &Player, f: &mut Frame) {
        let arm = bone(k, "leftLowerArm", p, vec3(0.3, 1.1, 0.1));
        // On top of the forearm, hook towards the hand.
        let base = arm * at(0.13, 0.031, 0.0) * turn(0.0, 90.0, 0.0);
        f.draws.push(Draw::new(self.armory.launcher, base));
        let muzzle = base.transform_point3(vec3(0.0, 0.02, 0.09));
        let (end, t) = match (p.rope, self.yank) {
            (Some(at), _) => (at, self.rope_t),
            (None, Some(y)) => (y.at, y.t),
            _ => {
                f.draws.push(Draw::new(self.armory.hook, base * at(0.0, 0.02, 0.09)));
                return;
            }
        };
        let flight = (t / YANK_FLIGHT).min(1.0);
        let tip = muzzle.lerp(end, flight);
        let start = p.anim.hands.filter(|_| p.rope.is_some()).map_or(muzzle, |h| h[1]);
        let slack = if self.yank.is_some() { 0.25 * (1.0 - smooth((t - YANK_FLIGHT) / 0.25)) } else { 0.12 * (-t * 2.0).exp() + 0.012 };
        self.draw_rope(start, tip, slack, t, f);
        if start != muzzle {
            self.draw_rope(muzzle, start, 0.05, t, f);
        }
        let dir = (tip - start).normalize_or(Vec3::Y);
        f.draws.push(Draw::new(self.armory.hook, Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::Z, dir), tip)));
        f.particles.push(Particle { pos: tip, size: 0.22, rot: self.time * 2.0, color: AETHER.extend(0.8), sprite: Sprite::Star, additive: true, stretch: Vec3::ZERO });
    }

    /// Rope with some sag and a ripple that dies out after the throw.
    fn draw_rope(&self, a: Vec3, b: Vec3, slack: f32, t: f32, f: &mut Frame) {
        let len = a.distance(b);
        if len < 0.02 {
            return;
        }
        let side = (b - a).cross(Vec3::Y).normalize_or(Vec3::X);
        let ripple = 0.22 * (-t * 5.0).exp();
        let n = ((len / 0.45) as usize).clamp(2, 24);
        let point = |k: usize| {
            let u = k as f32 / n as f32;
            let belly = 4.0 * u * (1.0 - u);
            a.lerp(b, u) - Vec3::Y * belly * slack * len * 0.25 + side * belly * ripple * (u * 14.0 - t * 40.0).sin()
        };
        for k in 0..n {
            let (p, q) = (point(k), point(k + 1));
            let d = q - p;
            let xf = Mat4::from_scale_rotation_translation(vec3(1.0, 1.0, d.length()), Quat::from_rotation_arc(Vec3::Z, d.normalize_or(Vec3::Z)), p);
            f.draws.push(Draw::new(self.armory.cord, xf));
        }
    }
}

/// Bone matrix, or a rough place on the body while the character is not posed yet.
fn bone(k: &Kaia, name: &str, p: &Player, fallback: Vec3) -> Mat4 {
    let m = k.bone(name);
    if m == Mat4::IDENTITY { Mat4::from_rotation_translation(p.rot(), p.pos + p.rot() * fallback) } else { m }
}
/// Mouth of the thigh holster. The model has a joint there; an older one without it answers with the head, so the thigh is used.
fn holster(k: &Kaia, p: &Player, h: usize, side: f32) -> Mat4 {
    let joint = k.bone(["leftHolster", "rightHolster"][h]);
    if joint != k.bone("head") {
        return joint;
    }
    bone(k, ["leftUpperLeg", "rightUpperLeg"][h], p, vec3(0.09 * side, 0.86, 0.0)) * at(0.105 * side, -0.10, 0.005)
}
fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn draw_tracer(t: &Tracer, from: Vec3, f: &mut Frame) {
    let to = t.end - from;
    let len = to.length().max(0.1);
    // A bright dash that crosses the whole distance in a few frames, over a thin fading line.
    let k = (t.t / 0.07).min(1.0);
    let head = from + to * (0.35 + 0.65 * k);
    let tail = from + to * k * 0.8;
    let fade = 1.0 - t.t / 0.09;
    let mut push = |pos, stretch, size, color: Vec3, alpha: f32| {
        f.particles.push(Particle { pos, size, rot: 0.0, color: color.extend(alpha), sprite: Sprite::Beam, additive: true, stretch });
    };
    push(from, to, 0.012, AETHER, 0.35 * fade);
    push(tail, head - tail, 0.026_f32.max(len * 0.0012), AETHER.lerp(Vec3::ONE, 0.5), 0.95);
}

// ---------- Meshes ----------

const WHITE: Paint = Paint::new(0.95, 0.95, 0.97).clean();
const GOLD: Paint = Paint::new(0.95, 0.74, 0.36).clean();
const NAVY: Paint = Paint::new(0.22, 0.32, 0.46).clean();
const TURQUOISE: Paint = Paint::new(0.30, 0.78, 0.80).clean();

impl Armory {
    fn new(gpu: &Gpu, r: &mut Renderer) -> Self {
        let body = r.add_material(gpu, &Material { shade: vec3(0.62, 0.66, 0.88), outline: 0.0014, outline_color: vec3(0.16, 0.13, 0.26), ..Default::default() });
        let glow = r.add_material(gpu, &Material { color: vec4(0.55, 1.0, 0.98, 1.0), emissive: AETHER * 1.7, shading: Shading::Unlit, ..Default::default() });
        let trail = r.add_texture(gpu, &slash_texture());
        let slash = r.add_material(gpu, &Material {
            base: Some(trail), color: vec4(0.72, 1.0, 1.0, 1.0), emissive: AETHER * 0.8, shading: Shading::Unlit, alpha: Alpha::Blend, double_sided: true, ..Default::default()
        });
        let mut forge = |build: fn(&mut Forge)| {
            let mut f = Forge::default();
            build(&mut f);
            r.add_mesh(gpu, &f.build(body, glow))
        };
        let (pistol, launcher, hook) = (forge(pistol), forge(launcher), forge(hook));
        let cord = forge(|f| {
            f.lit(Solid::loft(5, &[(0.0, 0.009, 0.009), (1.0, 0.009, 0.009)]), turn(90.0, 0.0, 0.0), 0.0, TURQUOISE);
        });
        Self { pistol, launcher, hook, cord, slash: r.add_mesh(gpu, &crescent(slash)) }
    }
}

/// Slim pistol pointing to +Z with the grip at the origin: white shell, gold filigree, turquoise core in an open frame.
fn pistol(f: &mut Forge) {
    let grip = turn(-14.0, 0.0, 0.0);
    f.lit(Solid::block(vec3(0.0135, 0.052, 0.021), vec2(0.9, 0.95)), at(0.0, -0.022, -0.008) * grip, 0.006, NAVY);
    f.lit(Solid::block(vec3(0.0155, 0.009, 0.024), vec2(0.95, 0.95)), at(0.0, -0.074, -0.022) * grip, 0.004, GOLD);
    // Receiver, barrel shroud and the fin on top.
    f.lit(Solid::block(vec3(0.0165, 0.019, 0.066), vec2(0.8, 0.9)), at(0.0, 0.052, 0.036), 0.006, WHITE);
    let shroud = [(0.0, 0.017, 0.021), (0.07, 0.0145, 0.018), (0.118, 0.010, 0.0125)];
    f.lit(Solid::loft(6, &shroud), at(0.0, 0.052, 0.104) * turn(90.0, 0.0, 0.0), 0.004, WHITE);
    f.lit(Solid::loft(6, &[(0.0, 0.0125, 0.0145), (0.012, 0.0125, 0.0145)]), at(0.0, 0.052, 0.222) * turn(90.0, 0.0, 0.0), 0.003, GOLD);
    f.lit(Solid::loft(6, &[(0.0, 0.0185, 0.0225), (0.012, 0.018, 0.022)]), at(0.0, 0.052, 0.102) * turn(90.0, 0.0, 0.0), 0.003, GOLD);
    let fin = Solid::blade(&[(0.0, 0.03, -0.012, 0.006), (0.06, 0.036, 0.0, 0.006), (0.12, 0.022, 0.006, 0.003)]);
    f.lit(fin, at(0.0, 0.052, -0.03) * turn(90.0, 180.0, 0.0) * turn(0.0, 180.0, 0.0), 0.002, GOLD);
    // Swept-back tail, like a small wing.
    f.pair(Solid::blade(&[(0.0, -0.012, 0.012, 0.004), (0.045, -0.006, 0.012, 0.003), (0.085, 0.01, 0.014, 0.0015)]), at(0.014, 0.06, 0.0) * turn(-68.0, -14.0, 0.0), 0.0012, GOLD);
    // Core: glowing slot on both sides and an underslung crystal.
    f.glow(Solid::block(vec3(0.0175, 0.0065, 0.036), Vec2::ONE), at(0.0, 0.053, 0.044), 0.002);
    f.glow(Solid::gem(6, 0.0115, 0.036, 0.022), at(0.0, 0.028, 0.098) * turn(90.0, 0.0, 0.0), 0.002);
    f.glow(Solid::loft(6, &[(0.0, 0.0075, 0.009), (0.004, 0.0075, 0.009)]), at(0.0, 0.052, 0.233) * turn(90.0, 0.0, 0.0), 0.0);
    // Trigger guard.
    f.lit(Solid::arc(0.021, 0.005, 0.007, 8, FRAC_PI_2, FRAC_PI_2 * 3.0), at(0.0, 0.034, 0.038) * turn(0.0, 90.0, 0.0), 0.0012, GOLD);
}

/// Compact spool strapped to the forearm, pointing to +Z.
fn launcher(f: &mut Forge) {
    f.lit(Solid::block(vec3(0.024, 0.012, 0.062), vec2(0.75, 0.85)), at(0.0, 0.006, 0.0), 0.005, WHITE);
    f.lit(Solid::arc(0.021, 0.008, 0.026, 10, 0.0, TAU), at(0.0, 0.022, -0.018) * turn(0.0, 90.0, 0.0), 0.002, GOLD);
    f.glow(Solid::loft(8, &[(-0.011, 0.014, 0.014), (0.011, 0.014, 0.014)]), at(0.0, 0.022, -0.018) * turn(0.0, 0.0, 90.0), 0.002);
    f.lit(Solid::loft(6, &[(0.0, 0.0115, 0.0115), (0.04, 0.009, 0.009)]), at(0.0, 0.02, 0.045) * turn(90.0, 0.0, 0.0), 0.002, GOLD);
    f.lit(Solid::arc(0.040, 0.007, 0.020, 10, 0.0, TAU), at(0.0, -0.034, 0.02), 0.002, NAVY);
}

/// Three-pronged hook with a crystal tip; the rope ties at the origin.
fn hook(f: &mut Forge) {
    f.lit(Solid::loft(6, &[(0.0, 0.007, 0.007), (0.03, 0.010, 0.010)]), turn(90.0, 0.0, 0.0), 0.002, GOLD);
    f.glow(Solid::gem(6, 0.009, 0.034, 0.010), at(0.0, 0.0, 0.036) * turn(90.0, 0.0, 0.0), 0.0015);
    for n in 0..3 {
        let around = turn(0.0, 0.0, n as f32 * 120.0);
        let prong = Solid::blade(&[(0.0, -0.005, 0.006, 0.0035), (0.026, 0.0, 0.010, 0.003), (0.040, -0.026, -0.018, 0.0015)]);
        f.lit(prong, around * at(0.0, 0.006, 0.024), 0.001, WHITE);
    }
}
