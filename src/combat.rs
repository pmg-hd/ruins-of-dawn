//! Aether pistols, lock-on, melee, perfect dodge and focus burst.
use crate::{
    dualsense::Feel,
    character::Kaia,
    enemies::{
        Enemies,
        forge::{Forge, Paint, Solid, at, turn},
        models::{crescent, slash_texture},
        raiders::{self, BELL},
        steer::{angle_diff, flat, turn_towards, visible},
    },
    gpu::Gpu,
    player::Player,
    render::Renderer,
    types::*,
    world::physics::Physics,
};
use std::f32::consts::{FRAC_PI_2, TAU};

pub mod rip;
use rip::Rip;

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
/// Aiming again this soon after letting go moves the lock to the next target.
const DOUBLE_TAP: f32 = 0.35;
/// Accumulated look, in radians, that counts as a flick. A thumb that aims drifts further than a mouse.
const FLICK: f32 = 0.13;
const FLICK_TOUCH: f32 = 0.26;

const PERFECT_WINDOW: f32 = 0.38;
const PERFECT_FOCUS: f32 = 0.34;
const PERFECT_SLOWMO: f32 = 1.0;
/// Focus burst: real seconds of slow motion and the simulated seconds that fit in them.
const BURST_SLOWMO: f32 = 3.4;
const BURST_TIME: f32 = BURST_SLOWMO * 0.35;
const BURST_CADENCE: f32 = 0.05;
const BURST_DAMAGE: f32 = 1.4;

/// The blunderbuss: seconds between two loads, its balls, half the angle of their fan, and the damage of one at each distance.
const RELOAD: f32 = 1.15;
const BALLS: usize = 9;
const FAN: f32 = 0.105;
const LEAD_NEAR: (f32, f32) = (5.0, 17.0);
const LEAD_FAR: (f32, f32) = (20.0, 3.0);
/// Powder.
const FLASH: Vec3 = Vec3::new(1.0, 0.70, 0.32);

struct Kick {
    contact: f32,
    /// Earliest moment the next kick can start.
    chain: f32,
    end: f32,
    damage: f32,
    reach: f32,
}
pub const CHAIN_TIME: f32 = 1.65;

fn arc_width(step:usize)->f32{[1.2, 1.2, 2.2, 1.35, 1.1, 1.0][step]}
const COUNTER: usize = 3;
const SWEEP: usize = 4;
const FLYING: usize = 5;
// The first four are stationary strikes. The last two have continuous contact.
const COMBO: [Kick; 6] = [
    Kick { contact: 0.17, chain: 0.32, end: 0.44, damage: 18.0, reach: 1.7 },
    Kick { contact: 0.23, chain: 0.40, end: 0.50, damage: 20.0, reach: 1.8 },
    Kick { contact: 0.38, chain: 0.54, end: 0.54, damage: 44.0, reach: 2.1 },
    Kick { contact: 0.15, chain: 0.34, end: 0.49, damage: 48.0, reach: 2.0 },
    Kick { contact: 0.08, chain: 0.24, end: 0.39, damage: 22.0, reach: 1.2 },
    Kick { contact: 0.10, chain: 0.43, end: 0.34, damage: 36.0, reach: 1.45 },
];

/// How far from the surface of an enemy she still steps in to connect.
const STEP_IN: f32 = 3.4;
/// Within this the step of a kick is sure to connect; the second value applies while `near` is already on, so that it does not flicker.
const KICKABLE: [f32; 2] = [2.4, 2.7];

/// How far the hook flies at something that can be torn off, and how close to the middle of the view that has to be.
const RIP_RANGE: f32 = 26.0;
const FOE_VIEW: f32 = 0.35;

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
    /// A ball of the blunderbuss.
    lead: bool,
    hand: usize,
    end: Vec3,
    t: f32,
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
    blunderbuss: MeshId,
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
    /// The pistols are in her hands, not in the holsters. The animation decides: see `Animator::armed`.
    pub armed: bool,
    /// A kick would land now. On touch screens it decides what a tap on the attack button does.
    pub near: bool,

    /// What can be shot besides enemies, and the place the hook could pull at now. `Game` fills them in.
    pub marks: Vec<Target>,
    /// Middle and radius of what can be broken, while there is nobody to fight: the crosshair helps a little.
    pub loose: Vec<(Vec3, f32)>,
    pub hook: Option<Vec3>,
    /// The hook has just pulled there.
    pub tugged: Option<Vec3>,

    armory: Armory,
    next_shot: f32,
    since_shot: f32,
    hold: f32,
    /// Trigger pulled in cover: the shot comes as soon as she has leaned out.
    pulled: bool,
    /// Hand of the last shot: 0 = left.
    hand: usize,
    flash: [f32; 2],
    /// Origin and direction of the last shot of each hand, if the pistol was still in the holster.
    early: [Option<(Vec3, Vec3)>; 2],
    tracers: Vec<Tracer>,
    blind: f32,
    flick: f32,
    flick_ready: bool,
    since_aim: f32,
    /// Target locked before the aim button was released.
    last_locked: Option<u32>,
    melee: Option<Melee>,
    buffer: f32,
    swept: Vec<u32>,
    pub counter: f32,
    /// Opponent whose weapon was just turned aside.
    parried: Option<u32>,
    pub chain: u16,
    pub chain_time: f32,
    crescents: Vec<Crescent>,
    dodge_t: f32,
    rewarded: bool,
    burst: f32,
    rip: Option<Rip>,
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
        self.choose(i, p, ev);
        self.kick(dt, i, p, cam, e, ph, ev);
        self.tear_off(dt, i, p, cam, e, ph, ev);
        self.take_aim(dt, i, p, cam, e, ph);
        self.shoot(i, p, e, ph, ev);
        p.anim.fired = self.fired;
    }

    fn tick(&mut self, dt: f32, p: &Player) {
        self.time += dt;
        self.counter = (self.counter - dt).max(0.0);
        if self.counter == 0.0 { self.parried = None }
        self.buffer = (self.buffer - dt).max(0.0);
        self.chain_time = (self.chain_time - dt).max(0.0);
        if self.chain_time == 0.0 { self.chain = 0; }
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
        (self.aim, self.locked, self.melee, self.rip, self.prompt) = (None, None, None, None, None);
        (self.hold, self.near) = (0.0, false);
    }

    /// Stone bodies are solid: slides the player out of them without crossing walls.
    fn keep_apart(&self, p: &mut Player, e: &Enemies, ph: &Physics) {
        let on_foot = matches!(p.state, MoveState::Ground | MoveState::Land | MoveState::Melee | MoveState::Haul | MoveState::Guard | MoveState::Cover | MoveState::AirKick | MoveState::Slide | MoveState::Dodge | MoveState::Hurt | MoveState::Fall | MoveState::Jump);
        let push = e.push_out(p.pos, 0.3).clamp_length_max(0.14);
        if on_foot && push.length() > 1e-3 {
            p.pos = ph.move_capsule(p.pos, 0.3, if p.crouching { crate::player::CROUCH_HEIGHT } else { crate::player::HEIGHT }, push, p.on_ground()).pos;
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
    /// Aiming and striking at once would release the focus burst.
    pub fn can_burst(&self, s: MoveState) -> bool {
        self.counter == 0.0 && self.focus >= 1.0 && self.burst <= 0.0 && can_shoot(s)
    }
    fn start_burst(&mut self, i: &Input, p: &Player, ev: &mut Vec<Event>) {
        if !(self.can_burst(p.state) && i.aim.held && i.melee.pressed) {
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

    pub fn reset_actions(&mut self) {
        self.lower();
        self.chain = 0;
        self.chain_time = 0.0;
        self.counter = 0.0;
        self.parried = None;
        self.buffer = 0.0;
        self.swept.clear();
        self.crescents.clear();
        self.tracers.clear();
        self.flash = [0.0; 2];
        self.burst = 0.0;
        self.rewarded = false;
    }

    pub fn receive(&mut self, p: &mut Player, enemies: &mut Enemies, amount: f32, from: Vec3, melee: Option<u32>, ev: &mut Vec<Event>) {
        if p.invulnerable > 0.0 || p.hp <= 0.0 || amount <= 0.0 { return }
        if melee.is_none() && p.shielded(from) { return }
        // The off hand covers the opening of a counter against a second
        // frontal blade. Shots, attacks from behind and the recovery are open.
        let covered = p.state == MoveState::Melee && p.on_ground() && (from - p.pos).dot(yaw_dir(p.yaw)) > 0.0
            && self.melee.is_some_and(|m| m.step == COUNTER && m.t <= COMBO[COUNTER].contact);
        if let Some(id) = melee && let Some(perfect) = (if covered { Some(false) } else { p.intercept(from) }) {
            let dir = flat(from - p.pos).normalize_or(yaw_dir(p.yaw));
            let at = p.chest() + dir * 0.42 + Vec3::Y * 0.12;
            ev.extend([
                Event::Burst(Burst::Sparkle, at, -dir),
                Event::Sfx(Sfx::EnemyHit, at),
                Event::Rumble(if perfect { 0.65 } else { 0.25 }, 0.12),
            ]);
            if perfect {
                enemies.parried(id, dir);
                self.counter = 0.82;
                self.parried = Some(id);
                self.gain_focus(0.25, ev);
                ev.extend([Event::SlowMo(0.46), Event::Shake(0.14), Event::Sfx(Sfx::Gem, at), Event::Burst(Burst::Magic, at, dir)]);
            }
            return;
        }
        p.hurt(amount, from, ev);
        self.chain = 0;
        self.chain_time = 0.0;
        self.counter = 0.0;
        self.parried = None;
        self.buffer = 0.0;
    }

    /// One buffered press per link. Direction is sampled again at each step, so
    /// a second opponent can be picked mid-combo without moving the camera.
    #[allow(clippy::too_many_arguments)]
    fn kick(&mut self, dt: f32, i: &Input, p: &mut Player, cam: &Camera, e: &Enemies, ph: &Physics, ev: &mut Vec<Event>) {
        use MoveState::*;
        let wish = kick_wish(i, p, cam);
        let on_foot = matches!(p.state, Ground | Land | Melee | Guard | Slide | Cover);
        self.near = on_foot && kick_target(p, wish, e, ph, KICKABLE[self.near as usize], None).is_some();
        if self.hinted & 16 == 0 && on_foot && e.closing_in(p.pos, ph) { self.hint_once(16, "combat.hint_guard", ev); }
        if p.prompt == Some("prompt.cover") { self.hint_once(32, "combat.hint_cover", ev) }
        let pressed = i.melee.pressed && self.burst <= 0.0;
        if pressed { self.buffer = 0.17 }
        if p.state != Melee { self.melee = None }
        if let Some(mut m) = self.melee {
            m.t += dt;
            m.queued |= pressed;
            self.buffer = 0.0;
            let k = &COMBO[m.step];
            p.yaw = turn_towards(p.yaw, m.yaw, 16.0 * dt);
            if m.t >= k.contact && !m.landed {
                m.landed = true;
                self.connect(m.step, m.yaw, p, e, ph, ev);
            }
            self.melee = Some(m);
            if m.queued && m.t >= k.chain && p.on_ground() {
                self.start_kick(if m.step >= 2 { 0 } else { m.step + 1 }, wish, p, e, ph, ev);
            } else if m.t >= k.end {
                self.melee = None;
                p.state = if p.on_ground() { Ground } else { Fall };
            }
            return;
        }

        if !matches!(p.state, Slide | AirKick) { self.swept.clear(); }
        if matches!(p.state, Slide | AirKick) {
            let step = if p.state == Slide { SWEEP } else { FLYING };
            let k = &COMBO[step];
            // A moving heel may cross several enemies, but never damages one twice.
            if (k.contact..k.end).contains(&p.t) {
                if p.t - dt < k.contact { ev.push(Event::Sfx(Sfx::MeleeSwing, p.chest())); }
                self.connect(step, p.yaw, p, e, ph, ev);
            }
            if pressed { self.buffer = if step == SWEEP { 0.34 } else { 0.40 }; }
        }
        if self.buffer <= 0.0 || i.guard.pressed || i.jump.pressed || i.slide.pressed || i.dodge.pressed { return }
        if p.can_air_kick() {
            let dir = kick_target(p, wish, e, ph, STEP_IN, None).map_or(wish, |t| flat(t.pos - p.pos).normalize_or(wish));
            self.swept.clear();
            self.buffer = 0.0;
            p.air_kick(dir);
        } else if p.can_strike() || (p.state == Slide && p.t >= 0.24 && p.on_ground()) {
            if p.crouching && !ph.capsule_free(p.pos, crate::player::RADIUS * 0.9, crate::player::HEIGHT) { return }
            p.crouching = false;
            let step = if self.counter > 0.0 { COUNTER } else { 0 };
            // A neutral counter returns to the attacker even after recoil.
            // Giving a direction lets the player choose a different threat.
            if i.mv.length() > 0.3 { self.parried = None; }
            self.counter = 0.0;
            self.start_kick(step, wish, p, e, ph, ev);
            self.parried = None;
        }
    }

    fn start_kick(&mut self, step: usize, wish: Vec3, p: &mut Player, e: &Enemies, ph: &Physics, ev: &mut Vec<Event>) {
        // Steps in just enough to connect. The player brakes at 14 m/s2, hence the root.
        let (dir, gap) = kick_target(p, wish, e, ph, STEP_IN, self.parried).map_or((wish, 0.35), |t| {
            let d = flat(t.pos - p.pos);
            (d.normalize_or(wish), (d.length() - t.radius - 0.75).clamp(0.0, 2.2))
        });
        self.buffer = 0.0;
        self.swept.clear();
        p.state = MoveState::Melee;
        p.anim.combo = step as u8;
        p.vel = dir * (28.0 * gap).sqrt();
        self.melee = Some(Melee { step, t: 0.0, landed: false, queued: false, yaw: dir_yaw(dir) });
        ev.push(Event::Sfx(Sfx::MeleeSwing, p.chest()));
    }

    /// Non-hostile practice props use the same contact frame, reach and arc
    /// as the live combo. A buffered button or a missed swing has no impact.
    pub(crate) fn contact(&self, at:Vec3, half:f32) -> Option<Vec3> {
        let hit = self.crescents.last().filter(|c| c.t == 0.0)?;
        let delta = at - hit.center;
        let front = yaw_dir(hit.yaw);
        let near = delta.y.abs() < 0.846 && flat(delta).length() - half < COMBO[hit.step].reach;
        (near && angle_diff(hit.yaw,dir_yaw(flat(delta))).abs() < arc_width(hit.step))
            .then_some(front * (1.28 + COMBO[hit.step].damage * 0.027))
    }

    fn connect(&mut self, step: usize, yaw: f32, p: &Player, e: &Enemies, ph: &Physics, ev: &mut Vec<Event>) {
        let k = &COMBO[step];
        let moving = matches!(step, SWEEP | FLYING);
        let center = p.pos + Vec3::Y * [0.95, 1.15, 0.9, 1.26, 0.24, 0.79][step];
        if !moving || (p.t - k.contact) < crate::game::STEP {
            self.crescents.push(Crescent { center, yaw, step, t: 0.0 });
        }
        let front = yaw_dir(yaw);
        let width = arc_width(step);
        let mut hits = 0;
        for t in e.targets() {
            let d = flat(t.pos - p.pos);
            let vertical = if moving { (center.y - t.pos.y).abs() < 0.78 + t.radius } else { level_with(p, &t) };
            if !vertical || d.length() - t.radius >= k.reach || angle_diff(yaw, dir_yaw(d)).abs() >= width
                || (moving && self.swept.contains(&t.id)) || !visible(ph, center, t.pos) { continue }
            if moving { self.swept.push(t.id) }
            hits += 1;
            let dir = d.normalize_or(front);
            let at = t.pos - dir * t.radius * 0.8;
            ev.push(Event::HitEnemy { id: t.id, amount: k.damage, at, dir });
            ev.push(Event::Burst(Burst::Slash, at, front));
        }
        if hits > 0 {
            self.chain = self.chain.saturating_add(hits);
            self.chain_time = CHAIN_TIME;
            let heavy = matches!(step, 2 | COUNTER | FLYING);
            ev.extend([
                Event::Sfx(Sfx::MeleeHit, center + front), Event::SlowMo(if heavy { 0.12 } else { 0.05 }),
                Event::Shake(if heavy { 0.29 } else { 0.12 }), Event::Rumble(0.4, 0.1),
            ]);
            self.gain_focus(0.07, ev);
        }
    }

    // ---------- Aim ----------

    fn in_sight(&self, e: &Enemies) -> Vec<Target> {
        let mut all = e.targets();
        all.extend_from_slice(&self.marks);
        all
    }

    fn take_aim(&mut self, dt: f32, i: &Input, p: &Player, cam: &Camera, e: &Enemies, ph: &Physics) {
        if let Some(r) = self.rip.filter(Rip::busy) {
            self.aim = r.aim();
            return;
        }
        if !can_shoot(p.state) {
            self.aim = None;
            if !matches!(p.state, MoveState::Dodge | MoveState::Melee | MoveState::Guard | MoveState::AirKick | MoveState::Slide | MoveState::Hurt) {
                self.locked = None;
            }
            return;
        }
        let view = View::new(cam, p);
        let targets = self.in_sight(e);
        if i.aim.held {
            self.update_lock(dt, i, &view, &targets, e, ph);
            self.last_locked = self.locked;
            self.since_aim = 0.0;
        } else {
            self.locked = None;
            self.since_aim += dt;
            if self.since_aim > DOUBLE_TAP {
                self.last_locked = None;
            }
        }
        if p.agility.sprint_input(i.sprint) && !i.fire.held { self.hold = 0.0; }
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
        let current = self.locked;
        if current.is_none() {
            // A quick second tap skips the previous target: an alternative to the flick on touch screens.
            let previous = self.last_locked.filter(|_| i.aim.pressed);
            self.locked = ranked(previous).or_else(|| ranked(None));
            self.blind = 0.0;
        } else if self.boss_reveals_weak_point(e, targets) {
            self.locked = ranked(None).or(current);
        }
        let limit = if i.device == Device::Touch { FLICK_TOUCH } else { FLICK };
        self.flick = self.flick * (-dt * 9.0).exp() + i.look.x;
        if self.flick.abs() < limit * 0.4 {
            self.flick_ready = true;
        }
        if self.flick.abs() > limit && self.flick_ready {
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
        let pot = self.loose.iter().filter(|(p, r)| view.angle(*p) < MAGNET * 0.5 + r * 0.6 / p.distance(view.eye).max(1.0))
            // It stands in its own way.
            .filter(|(p, r)| ph.ray(view.chest, (p - view.chest).normalize_or(Vec3::Z), LOCK_RANGE).is_some_and(|h| h.point.distance(*p) < r + 0.05))
            .min_by(|a, b| view.angle(a.0).total_cmp(&view.angle(b.0)));
        if let Some((p, _)) = pot {
            return *p;
        }
        let skip = (view.chest - view.eye).dot(view.dir).max(0.0) + 0.6;
        let from = view.eye + view.dir * skip;
        let reach = ph.ray(from, view.dir, RANGE).map_or(RANGE, |h| h.t.max(1.5));
        from + view.dir * reach
    }

    // ---------- Weapons ----------

    /// Numbers pick a weapon; the touch button swaps them.
    fn choose(&mut self, i: &Input, p: &mut Player, ev: &mut Vec<Event>) {
        if !p.arms.blunderbuss {
            return;
        }
        let other = if p.arms.weapon == Weapon::Pistols { Weapon::Blunderbuss } else { Weapon::Pistols };
        let wish = if i.first.pressed { Weapon::Pistols } else if i.second.pressed { Weapon::Blunderbuss } else if i.swap.pressed { other } else { return };
        self.take_out(wish, p, ev);
    }
    fn take_out(&mut self, wish: Weapon, p: &mut Player, ev: &mut Vec<Event>) {
        if wish == p.arms.weapon {
            return;
        }
        if wish == Weapon::Blunderbuss && p.arms.loads == 0 {
            return self.hint_once(8, "combat.hint_empty", ev);
        }
        p.arms.weapon = wish;
        self.next_shot = self.next_shot.max(0.3);
        // She shows what she has taken out.
        self.hold = HOLD;
        ev.push(Event::Sfx(Sfx::LedgeGrab, p.chest()));
    }
    /// The blunderbuss is in her hands, or would be if she took aim. Time slows down for the pistols alone.
    pub fn long(&self, p: &Player) -> bool {
        p.arms.weapon == Weapon::Blunderbuss && self.burst <= 0.0
    }
    /// What the arc at the crosshair shows: the heat of the pistols, or how much of the next load is still missing.
    pub fn gauge(&self, p: &Player) -> f32 {
        if self.long(p) { (self.next_shot / RELOAD).clamp(0.0, 1.0) * 0.9 } else { self.heat }
    }

    /// What the trigger of a gamepad should feel like.
    pub fn feel(&self, p: &Player) -> Feel {
        let long = self.long(p);
        // The pistols follow so fast that the trigger stays ready between two shots.
        let ready = if long { self.next_shot <= 0.0 && p.arms.loads > 0 } else { !self.overheated };
        Feel { weapon: if long { Weapon::Blunderbuss } else { Weapon::Pistols }, ready, jammed: !long && self.overheated, hp: p.hp }
    }

    fn blast(&mut self, aim: Vec3, p: &mut Player, e: &Enemies, ph: &Physics, ev: &mut Vec<Event>) {
        p.arms.loads -= 1;
        (self.next_shot, self.since_shot, self.fired) = (RELOAD, 0.0, true);
        self.hand = 1;
        self.flash[1] = 1.0;
        let to = (aim - p.chest()).normalize_or(yaw_dir(p.yaw));
        let from = p.chest() + Vec3::Y * 0.12 + to * 0.45;
        let dir = (aim - from).normalize_or(to);
        self.early[1] = (!self.armed).then_some((from, dir));
        let (right, up) = (dir.cross(Vec3::Y).normalize_or(Vec3::X), Vec3::Y);
        let targets = self.in_sight(e);
        let mut hits: Vec<(u32, f32, Vec3)> = vec![];
        for k in 0..BALLS {
            // One in the middle and the others around it.
            let a = k as f32 * TAU / (BALLS - 1) as f32;
            let r = if k == BALLS - 1 { 0.0 } else { FAN * if k % 2 == 0 { 1.0 } else { 0.5 } };
            let way = (dir + right * (a.cos() * r) + up * (a.sin() * r * 0.6)).normalize();
            let shot = trace(from, way, &targets, ph);
            self.tracers.push(Tracer { lead: true, hand: 1, end: shot.end, t: 0.0 });
            if let Some(id) = shot.target {
                let far = ((shot.end.distance(from) - LEAD_NEAR.0) / (LEAD_FAR.0 - LEAD_NEAR.0)).clamp(0.0, 1.0);
                let amount = LEAD_NEAR.1 + (LEAD_FAR.1 - LEAD_NEAR.1) * far;
                match hits.iter_mut().find(|h| h.0 == id) {
                    Some(h) => h.1 += amount,
                    None => hits.push((id, amount, shot.end)),
                }
            } else if let Some(n) = shot.wall {
                ev.push(Event::Burst(Burst::Impact, shot.end, n));
            }
        }
        // As one blow: whoever gets most of it reels.
        for (id, amount, at) in hits {
            ev.push(Event::HitEnemy { id, amount, at, dir });
            ev.push(Event::Burst(Burst::Impact, at, -dir));
            self.gain_focus(0.05, ev);
        }
        ev.extend([Event::Sfx(Sfx::Blunderbuss, from), Event::Burst(Burst::Dust, from + dir * 0.4, dir), Event::Shake(0.16), Event::Rumble(0.7, 0.16)]);
        if p.arms.loads == 0 {
            self.hint_once(8, "combat.hint_empty", ev);
        }
    }

    // ---------- Shots ----------

    fn shoot(&mut self, i: &Input, p: &mut Player, e: &Enemies, ph: &Physics, ev: &mut Vec<Event>) {
        self.pulled = p.state == MoveState::Cover && self.aim.is_some() && (self.pulled || i.fire.pressed);
        let Some(aim) = self.aim.filter(|_| (i.fire.held || self.pulled) && !self.hauling()) else { return };
        if self.next_shot > 0.0 || self.overheated || !can_shoot(p.state) || !p.clear_to_fire() {
            return;
        }
        let pressed = i.fire.pressed || std::mem::take(&mut self.pulled);
        if self.long(p) {
            // Its loads are few: held down it only goes off at somebody.
            if !pressed && self.locked.is_none() {
                return;
            }
            if p.arms.loads > 0 {
                return self.blast(aim, p, e, ph, ev);
            }
            // Nothing left in it: back to the pistols, which never fail her.
            return self.take_out(Weapon::Pistols, p, ev);
        }
        let burst = self.burst > 0.0;
        self.next_shot = if burst { BURST_CADENCE } else { CADENCE };
        self.since_shot = 0.0;
        self.fired = true;
        // `anim` alternates the recoil the same way, starting with the right arm.
        self.hand = 1 - self.hand;
        self.flash[self.hand] = 1.0;
        let side = if self.hand == 0 { 1.0 } else { -1.0 };
        let to = (aim - p.chest()).normalize_or(yaw_dir(p.yaw));
        let from = p.chest() + Vec3::Y * 0.2 + Vec3::Y.cross(to).normalize_or(Vec3::X) * 0.14 * side + to * 0.35;
        ev.push(Event::Sfx(Sfx::Shot, from));
        ev.push(Event::Rumble(0.12, 0.05));

        let dir = (aim - from).normalize_or(to);
        self.early[self.hand] = (!self.armed).then_some((from, dir));
        let shot = trace(from, dir, &self.in_sight(e), ph);
        self.tracers.push(Tracer { lead: false, hand: self.hand, end: shot.end, t: 0.0 });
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

/// Where she would kick: the way the player pushes, or else the way she faces.
fn kick_wish(i: &Input, p: &Player, cam: &Camera) -> Vec3 {
    let fwd = flat(cam.target - cam.eye).normalize_or(yaw_dir(p.yaw));
    let stick = fwd * i.mv.y + fwd.cross(Vec3::Y) * i.mv.x;
    if stick.length() > 0.3 { stick.normalize() } else { yaw_dir(p.yaw) }
}
/// Favour the direction of the stick, then the shortest step into reach.
fn kick_target(p: &Player, wish: Vec3, e: &Enemies, ph: &Physics, reach: f32, preferred: Option<u32>) -> Option<Target> {
    let away = |t: &Target| flat(t.pos - p.pos);
    let cost = |t: &Target| {
        if preferred == Some(t.id) { return -1.0 }
        let d = away(t);
        d.length() - t.radius + 1.65 * (1.0 - wish.dot(d.normalize_or_zero()))
    };
    e.targets().into_iter().filter(|t| level_with(p, t) && away(t).length() - t.radius < reach)
        .filter(|t| angle_diff(dir_yaw(wish), dir_yaw(away(t))).abs() < 1.7 && visible(ph, p.chest(), t.pos))
        .min_by(|a, b| cost(a).total_cmp(&cost(b)))
}
/// Neither too high nor too low for a kick.
fn level_with(p: &Player, t: &Target) -> bool {
    (t.pos.y - p.chest().y).abs() < 1.1 + t.radius
}

fn can_shoot(s: MoveState) -> bool {
    matches!(s, MoveState::Ground | MoveState::Cover | MoveState::Jump | MoveState::Fall | MoveState::Land)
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
        let long = self.long(p);
        for (h, g) in guns.iter().enumerate() {
            f.draws.push(Draw::new(self.armory.pistol, *g));
            if !long {
                self.draw_muzzle(h, self.barrel(h, *g), f);
            }
        }
        let big = self.blunderbuss(k, p);
        if p.arms.blunderbuss {
            f.draws.push(Draw::new(self.armory.blunderbuss, big));
            if long {
                self.draw_blast(big, f);
            }
        }
        for t in &self.tracers {
            let from = if t.lead { big.transform_point3(BELL) } else { self.barrel(t.hand, guns[t.hand]).transform_point3(MUZZLE) };
            draw_tracer(t, from, f);
        }
        self.draw_grapple(k, p, f);
        for c in &self.crescents {
            self.draw_crescent(c, f);
        }
        if self.burst > 0.0 {
            self.draw_aura(p, f);
        }
    }

    /// The rope is in her hands, or on its way.
    fn hauling(&self) -> bool {
        self.rip.is_some_and(|r| r.busy())
    }
    fn drawn(&self) -> bool {
        self.armed
    }

    fn pistol(&self, k: &Kaia, p: &Player, h: usize) -> Mat4 {
        let side = if h == 0 { 1.0 } else { -1.0 };
        if !self.drawn() || self.long(p) || (self.hauling() && (h == 0 || p.state == MoveState::Haul)) {
            // The left pistol sits diagonally behind the belt. The right
            // follows the slope of the case on the outside of the thigh.
            let mount = if h == 0 {
                turn(90.0, 242.0, -76.0) * at(0.0, -0.052, -0.056)
            } else {
                turn(6.0, 0.0, 0.0) * turn(90.0, 169.0, 0.0) * at(0.0, -0.052, -0.054)
            };
            return holster(k, p, h, side) * mount;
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

    /// Where flash and tracer start. The first shot leaves before her arm is up, so then that is the place it was traced from.
    fn barrel(&self, h: usize, gun: Mat4) -> Mat4 {
        self.early[h].map_or(gun, |(from, dir)| Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::Z, dir), from) * Mat4::from_translation(-MUZZLE))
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
            f.lights.push(PointLight { pos: at, color: AETHER * 0.55 * k, radius: 3.0 });
        }
        if hot > 0.0 {
            let at = gun.transform_point3(vec3(0.0, 0.06, 0.09));
            f.particles.push(Particle { pos: at, size: 0.09, rot: 0.0, color: vec4(1.0, 0.4, 0.2, 0.5 * hot + 0.2), sprite: Sprite::Soft, additive: true, stretch: Vec3::ZERO });
        }
    }

    /// In both hands, or across her back.
    fn blunderbuss(&self, k: &Kaia, p: &Player) -> Mat4 {
        if !self.drawn() || !self.long(p) || self.hauling() {
            return bone(k, "upperChest", p, vec3(0.0, 1.2, 0.0)) * at(0.10, -0.12, -0.155) * turn(0.0, 0.0, 38.0) * turn(-90.0, 0.0, 0.0) * turn(0.0, 0.0, 90.0);
        }
        let hand = bone(k, "rightHand", p, vec3(-0.12, 1.25, 0.35));
        let grip = Mat4::from_cols(Vec4::NEG_Y, Vec4::Z, Vec4::NEG_X, Vec4::W);
        let (_, rot, pos) = (hand * at(-0.078, -0.02, 0.0) * grip).to_scale_rotation_translation();
        let to = self.aim.map_or(rot * Vec3::Z, |a| (a - pos).normalize_or(Vec3::Z));
        let near = (rot * Vec3::Z).dot(to) > 0.6;
        let kick = self.flash[1] * self.flash[1];
        let rot = if near { Quat::from_rotation_arc((rot * Vec3::Z).normalize_or(to), to) * rot } else { rot } * Quat::from_rotation_x(-0.30 * kick);
        Mat4::from_rotation_translation(rot, pos - rot * Vec3::Z * 0.06 * kick)
    }
    fn draw_blast(&self, gun: Mat4, f: &mut Frame) {
        let k = self.flash[1];
        if k <= 0.0 {
            return;
        }
        let at = gun.transform_point3(BELL);
        let dir = gun.transform_vector3(Vec3::Z);
        let mut push = |sprite, size, alpha, stretch| {
            f.particles.push(Particle { pos: at, size, rot: self.time * 30.0, color: FLASH.lerp(Vec3::ONE, 0.4).extend(alpha), sprite, additive: true, stretch });
        };
        push(Sprite::Star, 0.25 + 0.5 * k, k, Vec3::ZERO);
        push(Sprite::Soft, 0.6 * k, 0.9 * k, Vec3::ZERO);
        push(Sprite::Spark, 0.16 * k, k, dir * (0.7 * k + 0.1));
        f.lights.push(PointLight { pos: at, color: FLASH * 1.3 * k, radius: 5.0 });
    }

    fn draw_crescent(&self, c: &Crescent, f: &mut Frame) {
        let k = c.t / 0.22;
        // Rising, roundhouse, heel, counter, low sweep and flying kick.
        let (tilt, spin, size) = [(-62.0f32, 0.3f32, 1.08), (30.0, 1.0, 1.25), (-20.0, -1.0, 1.5),
            (27.0, -1.0, 1.26), (4.0, 1.0, 1.18), (-35.0, 1.0, 1.18)][c.step];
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
        f.lights.push(PointLight { pos: p.chest(), color: AETHER * 0.5 * k, radius: 4.5 });
    }

    // ---------- Grapple ----------

    fn draw_grapple(&self, k: &Kaia, p: &Player, f: &mut Frame) {
        let arm = bone(k, "leftLowerArm", p, vec3(0.3, 1.1, 0.1));
        // On top of the forearm, hook towards the hand.
        let base = arm * at(0.13, 0.031, 0.0) * turn(0.0, 90.0, 0.0);
        f.draws.push(Draw::new(self.armory.launcher, base));
        let muzzle = base.transform_point3(vec3(0.0, 0.02, 0.09));
        let (end, t, flight, slack) = match (p.rope, self.rip) {
            (Some(at), _) => (at, self.rope_t, (self.rope_t / 0.2).min(1.0), 0.12 * (-self.rope_t * 2.0).exp() + 0.012),
            (None, Some(r)) => { let (out, slack) = r.rope(); (r.at(), r.age(), out, slack) }
            _ => {
                f.draws.push(Draw::new(self.armory.hook, base * at(0.0, 0.02, 0.09)));
                return;
            }
        };
        // While she hauls, it runs over the left palm and the right one.
        let palm = |name: &str, side: f32| bone(k, name, p, vec3(0.1 * side, 1.15, 0.35)).transform_point3(vec3(0.075 * side, -0.03, 0.0));
        let held = self.rip.filter(|r| p.rope.is_none() && r.in_hands()).map(|_| [palm("leftHand", 1.0), palm("rightHand", -1.0)]);
        let start = p.anim.hands.filter(|_| p.rope.is_some()).map_or(held.map_or(muzzle, |h| h[1]), |h| h[1]);
        let tip = start.lerp(end, flight);
        // Pulled taut it hums, and the strain shows in it.
        let strain = self.rip.filter(|_| p.rope.is_none()).map(|r| r.strain());
        let hum = (self.time * 90.0).sin() * 0.012 * strain.unwrap_or(0.0);
        self.draw_rope(start, tip, slack + hum, t, if strain.is_some() { 1.7 } else { 1.0 }, f);
        if let Some([left, right]) = held {
            self.draw_rope(muzzle, left, 0.10, t, 1.0, f);
            self.draw_rope(left, right, 0.04, t, 1.0, f);
        } else if start != muzzle {
            self.draw_rope(muzzle, start, 0.05, t, 1.0, f);
        }
        let dir = (tip - start).normalize_or(Vec3::Y);
        f.draws.push(Draw::new(self.armory.hook, Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::Z, dir), tip)));
        f.particles.push(Particle { pos: tip, size: 0.22, rot: self.time * 2.0, color: AETHER.extend(0.8), sprite: Sprite::Star, additive: true, stretch: Vec3::ZERO });
    }

    /// Rope with some sag and a ripple that dies out after the throw.
    fn draw_rope(&self, a: Vec3, b: Vec3, slack: f32, t: f32, thick: f32, f: &mut Frame) {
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
            let xf = Mat4::from_scale_rotation_translation(vec3(thick, thick, d.length()), Quat::from_rotation_arc(Vec3::Z, d.normalize_or(Vec3::Z)), p);
            f.draws.push(Draw::new(self.armory.cord, xf));
        }
    }
}

/// Bone matrix, or a rough place on the body while the character is not posed yet.
fn bone(k: &Kaia, name: &str, p: &Player, fallback: Vec3) -> Mat4 {
    let m = k.bone(name);
    if m == Mat4::IDENTITY { Mat4::from_rotation_translation(p.rot(), p.pos + p.rot() * fallback) } else { m }
}
/// Mouth of each holster. Fall back to the thigh for older models.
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
    let color = if t.lead { FLASH } else { AETHER };
    push(from, to, 0.012, color, 0.35 * fade);
    push(tail, head - tail, 0.026_f32.max(len * 0.0012), color.lerp(Vec3::ONE, 0.5), 0.95);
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
        let (pistol, launcher, hook, blunderbuss) = (forge(pistol), forge(launcher), forge(hook), forge(raiders::blunderbuss));
        let cord = forge(|f| {
            f.lit(Solid::loft(5, &[(0.0, 0.009, 0.009), (1.0, 0.009, 0.009)]), turn(90.0, 0.0, 0.0), 0.0, TURQUOISE);
        });
        Self { pistol, blunderbuss, launcher, hook, cord, slash: r.add_mesh(gpu, &crescent(slash)) }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        game::STEP,
        world::{Spawn, SpawnKind, physics::Surface},
    };
    use std::f32::consts::PI;

    /// Player at the origin looking to +Z on a flat floor, with sleeping or awake guardians in front.
    struct Range {
        c: Combat,
        p: Player,
        e: Enemies,
        ph: Physics,
        cam: Camera,
    }
    impl Range {
        fn new(spawns: &[(SpawnKind, f32, f32)]) -> Self {
            let mut ph = Physics::new();
            ph.add_box(vec3(0.0, -1.0, 0.0), vec3(40.0, 1.0, 40.0), Quat::IDENTITY, Surface::Stone);
            ph.step(STEP);
            let mut e = Enemies::default();
            let spawns: Vec<Spawn> = spawns.iter().map(|&(kind, x, z)| Spawn { kind, pos: vec3(x, 0.0, z), yaw: PI, zone: 1 }).collect();
            e.populate(&spawns);
            let mut r = Self {
                c: Combat { flick_ready: true, ..Default::default() },
                p: Player::new(Vec3::ZERO, 0.0),
                e,
                ph,
                cam: Camera { eye: vec3(0.0, 1.8, -3.5), target: vec3(0.0, 1.3, 6.0), ..Default::default() },
            };
            // Long enough to assemble, too short to reach the player.
            let mut wake = vec![Event::Trigger(1)];
            for _ in 0..80 {
                r.e.simulate(STEP, Vec3::ZERO, None, &r.ph, &mut wake);
                wake.clear();
            }
            r
        }
        fn step(&mut self, i: &Input) -> Vec<Event> {
            let mut ev = vec![];
            self.c.update(STEP, i, &mut self.p, &self.cam, &mut self.e, &self.ph, &mut ev);
            ev
        }
        fn play(&mut self, i: &Input) -> Vec<Event> {
            let mut ev = self.step(i);
            self.p.update(STEP, i, 0.0, self.c.aim, &mut crate::world::World::default(), &mut self.ph, &mut ev);
            ev
        }

        fn spar(&mut self, i: &Input) -> Vec<Event> {
            let mut ev = self.play(i);
            self.e.simulate(STEP, self.p.pos, None, &self.ph, &mut ev);
            for event in ev.clone() {
                if let Event::HurtPlayer { amount, from, melee } = event {
                    self.c.receive(&mut self.p, &mut self.e, amount, from, melee, &mut ev);
                }
            }
            ev
        }

        fn run(&mut self, frames: usize, i: &Input) -> Vec<Event> {
            (0..frames).flat_map(|_| self.step(i)).collect()
        }
    }
    const HELD: Btn = Btn { held: true, pressed: false, released: false };
    const TAP: Btn = Btn { held: true, pressed: true, released: false };

    fn hits(ev: &[Event]) -> Vec<(u32, f32)> {
        ev.iter().filter_map(|e| if let Event::HitEnemy { id, amount, .. } = e { Some((*id, *amount)) } else { None }).collect()
    }

    #[test]
    fn the_blunderbuss_has_to_be_won_and_loaded() {
        let mut r = Range::new(&[(SpawnKind::Archer, 0.0, 5.0)]);
        let second = Input { second: TAP, ..Default::default() };
        r.step(&second);
        assert_eq!(r.p.arms.weapon, Weapon::Pistols, "she does not have it yet");
        r.p.arms = Arsenal::won(2);
        r.step(&second);
        assert_eq!(r.p.arms.weapon, Weapon::Blunderbuss);
        let i = Input { aim: HELD, fire: HELD, ..Default::default() };
        let ev = r.run((3.5 / STEP) as usize, &i);
        let blasts = ev.iter().filter(|e| matches!(e, Event::Sfx(Sfx::Blunderbuss, _))).count();
        assert_eq!((blasts, r.p.arms.loads), (2, 0), "two loads, two shots");
        assert_eq!(r.p.arms.weapon, Weapon::Pistols, "back to the pistols when it is empty");
        assert!(ev.iter().any(|e| matches!(e, Event::Sfx(Sfx::Shot, _))), "which go on firing");
        r.step(&second);
        assert_eq!(r.p.arms.weapon, Weapon::Pistols, "nothing to take out");
        r.p.arms.fill(2);
        r.step(&Input { swap: TAP, ..Default::default() });
        assert_eq!(r.p.arms.weapon, Weapon::Blunderbuss);
        r.step(&Input { first: TAP, ..Default::default() });
        assert_eq!(r.p.arms.weapon, Weapon::Pistols);
        r.p.arms.fill(100);
        assert_eq!(r.p.arms.loads, Arsenal::MOST);
    }

    #[test]
    fn the_blunderbuss_wastes_no_loads_on_the_air() {
        let mut r = Range::new(&[]);
        r.p.arms = Arsenal { weapon: Weapon::Blunderbuss, ..Arsenal::won(5) };
        let held = Input { aim: HELD, fire: HELD, ..Default::default() };
        r.run(200, &held);
        assert_eq!(r.p.arms.loads, 5);
        r.step(&Input { fire: TAP, ..held });
        assert_eq!(r.p.arms.loads, 4, "but she may shoot at whatever she likes");
    }

    #[test]
    fn the_blunderbuss_is_for_short_distances() {
        let damage = |z: f32| {
            let mut r = Range::new(&[(SpawnKind::Archer, 0.0, z)]);
            r.p.arms = Arsenal { weapon: Weapon::Blunderbuss, ..Arsenal::won(8) };
            let i = Input { aim: HELD, fire: HELD, ..Default::default() };
            let ev = r.run((0.8 / STEP) as usize, &i);
            hits(&ev).iter().map(|h| h.1).sum::<f32>()
        };
        let (near, far) = (damage(4.0), damage(17.0));
        println!("near {near}, far {far}");
        assert!(near > 60.0 && far < near * 0.3, "near {near}, far {far}");
    }

    #[test]
    fn locked_shots_alternate_hands_and_hit() {
        let mut r = Range::new(&[(SpawnKind::Archer, 3.0, 14.0)]);
        let i = Input { aim: HELD, fire: HELD, ..Default::default() };
        let mut hands = vec![];
        let mut ev = vec![];
        for _ in 0..60 {
            ev.extend(r.step(&i));
            if r.c.fired {
                hands.push(r.c.hand);
            }
        }
        assert_eq!(r.c.locked, Some(r.e.targets()[0].id));
        assert!((6..=8).contains(&hands.len()), "{} shots per second", hands.len());
        assert!(hands.windows(2).all(|w| w[0] != w[1]));
        assert_eq!(hits(&ev).len(), hands.len());
    }

    #[test]
    fn walls_stop_shots_and_locks() {
        let mut r = Range::new(&[(SpawnKind::Archer, 0.0, 14.0)]);
        r.ph.add_box(vec3(0.0, 3.0, 5.0), vec3(8.0, 3.0, 0.3), Quat::IDENTITY, Surface::Stone);
        r.ph.step(STEP);
        let ev = r.run(60, &Input { aim: HELD, fire: HELD, ..Default::default() });
        assert_eq!(r.c.locked, None);
        assert!(hits(&ev).is_empty());
        assert!(ev.iter().any(|e| matches!(e, Event::Burst(Burst::Impact, at, _) if (at.z - 4.7).abs() < 0.05)));
    }

    #[test]
    fn overheats_then_rearms() {
        let mut r = Range::new(&[]);
        let fire = Input { fire: HELD, ..Default::default() };
        let limit = (0..600).find(|_| {
            r.step(&fire);
            r.c.overheated
        });
        assert!(limit.is_some_and(|n| n > 90), "{limit:?}");
        assert!(!r.run(30, &fire).iter().any(|e| matches!(e, Event::Sfx(Sfx::Shot, _))));
        r.run(90, &Input::default());
        assert!(!r.c.overheated && r.c.heat < 0.3);
        r.step(&fire);
        assert!(r.c.fired);
    }

    #[test]
    fn flick_and_double_tap_switch_the_target() {
        let mut r = Range::new(&[(SpawnKind::Archer, -3.0, 13.0), (SpawnKind::Archer, 0.5, 13.0), (SpawnKind::Archer, 4.0, 13.0)]);
        // The camera looks to +Z, so -X is on the right of the screen.
        let at = |r: &Range| r.e.targets().iter().find(|t| Some(t.id) == r.c.locked).map_or(99.0, |t| t.pos.x);
        let aim = Input { aim: HELD, ..Default::default() };
        r.run(5, &aim);
        let first = at(&r);
        assert!((first - 0.5).abs() < 1.0, "{first}");
        r.run(4, &Input { look: vec2(0.06, 0.0), ..aim });
        assert!(at(&r) < -2.0, "{}", at(&r));
        r.run(60, &aim);
        assert!(at(&r) < -2.0, "a single flick moves once");
        r.run(6, &Input::default());
        assert_eq!(r.c.locked, None);
        r.run(1, &Input { aim: TAP, ..Default::default() });
        assert!(at(&r) > -2.0 && at(&r) < 98.0, "{}", at(&r));
    }

    /// On touch screens firing also aims, so lifting and pressing the attack button must not look for another target.
    #[test]
    fn a_thumb_that_fires_again_keeps_its_target() {
        let mut r = Range::new(&[(SpawnKind::Archer, -3.0, 13.0), (SpawnKind::Archer, 0.5, 13.0)]);
        let fire = Input { aim: HELD, fire: HELD, device: Device::Touch, ..Default::default() };
        r.run(5, &fire);
        let first = r.c.locked;
        assert!(first.is_some());
        for _ in 0..3 {
            r.run(5, &Input { device: Device::Touch, ..Default::default() });
            r.run(7, &fire);
            assert_eq!(r.c.locked, first);
        }
    }
    #[test]
    fn a_flick_needs_more_with_a_thumb() {
        for (device, turn, moves) in [(Device::KeyboardMouse, 0.2, true), (Device::Touch, 0.2, false), (Device::Touch, 0.35, true)] {
            let mut r = Range::new(&[(SpawnKind::Archer, -3.0, 13.0), (SpawnKind::Archer, 0.5, 13.0)]);
            let aim = Input { aim: HELD, device, ..Default::default() };
            r.run(5, &aim);
            let first = r.c.locked;
            r.run(4, &Input { look: vec2(turn / 4.0, 0.0), ..aim });
            assert_eq!(r.c.locked != first, moves, "{device:?} {turn}");
        }
    }

    /// The attack button of touch screens promises a kick exactly when `near` is on.
    #[test]
    fn a_kick_lands_whenever_one_is_offered() {
        let mut offered = 0;
        for (kind, z) in [(SpawnKind::Sentinel, 9.0), (SpawnKind::Brute, 9.0), (SpawnKind::Archer, 9.0), (SpawnKind::Colossus, 12.0)] {
            for (gap, around) in [(0.8, 0.0), (1.6, 0.0), (2.3, 0.0), (2.6, 0.0), (3.2, 0.0), (1.5, 1.4), (1.5, 3.0), (2.3, -1.2)] {
                let mut r = Range::new(&[(kind, 0.0, z)]);
                let Some(t) = r.e.targets().first().copied() else { continue };
                r.p.pos = (t.pos - Vec3::Z * (gap + t.radius)).with_y(0.0);
                r.p.yaw = around;
                r.step(&Input::default());
                let near = r.c.near;
                assert!(!near || (gap < 2.7 && around < 1.7), "{kind:?} {gap} {around}");
                offered += near as u32;
                let mut ev = r.step(&Input { melee: TAP, ..Default::default() });
                for _ in 0..20 {
                    // What `Player` does with the speed of a kick.
                    r.p.pos += r.p.vel * STEP;
                    r.p.vel -= r.p.vel.clamp_length_max(14.0 * STEP);
                    ev.extend(r.step(&Input::default()));
                }
                assert!(!near || !hits(&ev).is_empty(), "{kind:?} at {gap} m, turned {around}");
            }
        }
        assert!(offered >= 12, "{offered}");
        let mut r = Range::new(&[(SpawnKind::Sentinel, 0.0, 9.0)]);
        r.p.pos = (r.e.targets()[0].pos - Vec3::Z * 1.5).with_y(0.0) + Vec3::Y * 3.0;
        r.step(&Input::default());
        assert!(!r.c.near, "far above it");
        r.p.pos.y = 0.0;
        r.p.state = MoveState::Jump;
        r.step(&Input::default());
        assert!(!r.c.near, "in the air");
    }

    #[test]
    fn combo_connects_three_times_with_growing_damage() {
        let mut r = Range::new(&[(SpawnKind::Sentinel, 0.0, 9.0)]);
        let target = r.e.targets()[0].pos;
        r.p.pos = (target - Vec3::Z * 1.5).with_y(0.0);
        let mut ev = vec![];
        let mut steps = vec![];
        for n in 0..100 {
            ev.extend(r.step(&Input { melee: if n % 12 == 0 && n < 60 { TAP } else { Btn::default() }, ..Default::default() }));
            if r.p.state == MoveState::Melee {
                steps.push(r.p.anim.combo);
            }
        }
        steps.dedup();
        assert_eq!(steps[..3], [0, 1, 2]);
        let damage: Vec<f32> = hits(&ev).iter().map(|h| h.1).collect();
        assert!(damage.len() >= 3 && damage[0] < damage[1] && damage[1] < damage[2], "{damage:?}");
        assert!(ev.iter().any(|e| matches!(e, Event::SlowMo(_))));
    }

    #[test]
    fn a_sentinel_can_be_parried_then_countered_mid_swing() {
        let setup = || Range::new(&[(SpawnKind::Sentinel, 0.0, 6.0)]);
        let mut first = setup();
        let impact = (0..360).find(|_| {
            first.spar(&Input::default()).iter().any(|e| matches!(e, Event::HurtPlayer { melee: Some(_), .. }))
        }).expect("sentinel must get a clean hit");
        assert!(first.p.hp < 1.0 && impact >= 6);
        let mut r = setup();
        for n in 0..=impact {
            r.spar(&Input { guard: if n == impact - 6 { TAP } else { Btn::default() }, ..Default::default() });
        }
        assert!(r.c.counter > 0.8 && r.c.focus >= 0.25 && r.p.hp == 1.0);
        let mut swings = vec![];
        for n in 0..45 {
            r.spar(&Input { melee: if n == 3 || n == 19 { TAP } else { Btn::default() }, ..Default::default() });
            if r.p.state == MoveState::Melee { swings.push(r.p.anim.combo) }
        }
        swings.dedup();
        assert_eq!(swings, vec![COUNTER as u8, 0]);
        assert!(r.c.counter == 0.0 && r.c.chain >= 1 && r.p.hp == 1.0);
    }

    #[test]
    fn counter_tracks_the_parried_rival_but_can_be_redirected() {
        for redirect in [false, true] {
            let mut r = Range::new(&[(SpawnKind::Sentinel, -1.05, 8.5), (SpawnKind::Sentinel, 0.72, 8.0)]);
            let rivals = r.e.targets();
            let left = rivals.iter().find(|t| t.pos.x < 0.0).unwrap();
            let right = rivals.iter().find(|t| t.pos.x > 0.0).unwrap();
            r.p.pos.z = right.pos.z - 1.35;
            let mut ev = r.play(&Input { guard: TAP, ..Default::default() });
            r.c.receive(&mut r.p, &mut r.e, 0.25, left.pos, Some(left.id), &mut ev);
            r.play(&Input { melee: TAP, mv: if redirect { vec2(-0.75, 0.75) } else { Vec2::ZERO }, ..Default::default() });
            let strike = r.c.melee.unwrap();
            assert_eq!(strike.step, COUNTER);
            assert_eq!(strike.yaw > 0.0, redirect);
            r.c.receive(&mut r.p, &mut r.e, 0.25, right.pos, Some(right.id), &mut ev);
            assert_eq!(r.p.hp, 1.0);
            for _ in 0..13 { ev.extend(r.play(&Input::default())); }
            let target = if redirect { right } else { left };
            assert!(hits(&ev).contains(&(target.id, COMBO[COUNTER].damage)));
            r.c.receive(&mut r.p, &mut r.e, 0.25, right.pos, Some(right.id), &mut ev);
            assert!(r.p.hp < 1.0 && r.c.chain == 0);
        }
    }

    #[test]
    fn a_guard_costs_stamina_and_leaves_projectiles_and_the_back_exposed() {
        for (attack, front, blocks) in [(Some(1), true, true), (None, true, false), (Some(1), false, false)] {
            let mut r = Range::new(&[]);
            let mut ev = r.play(&Input { guard: TAP, ..Default::default() });
            for _ in 0..25 { r.play(&Input { guard: HELD, ..Default::default() }); }
            r.c.chain = 2;
            r.c.receive(&mut r.p, &mut r.e, 0.4, if front { Vec3::Z } else { -Vec3::Z }, attack, &mut ev);
            assert_eq!(r.c.counter, 0.0);
            assert_eq!(r.p.hp == 1.0, blocks);
            assert_eq!(r.c.chain == 2, blocks);
            if blocks {
                let now = r.p.agility.stamina;
                assert!(now < 0.8);
                for _ in 0..90 { r.play(&Input { guard: HELD, ..Default::default() }); }
                assert_eq!(now, r.p.agility.stamina);
            }
        }
    }

    #[test]
    fn a_sweep_hits_once_per_enemy_and_queues_a_follow_up() {
        let mut r = Range::new(&[(SpawnKind::Sentinel, -0.62, 8.0), (SpawnKind::Sentinel, 0.62, 8.0)]);
        let z = r.e.targets()[0].pos.z;
        r.p.pos.z = z - 3.5;
        let mut ev = r.play(&Input { slide: TAP, ..Default::default() });
        for n in 0..34 {
            ev.extend(r.play(&Input { melee: if n == 6 { TAP } else { Btn::default() }, ..Default::default() }));
        }
        let landed = hits(&ev);
        let swept: Vec<_> = landed.iter().filter(|h| h.1 == COMBO[SWEEP].damage).collect();
        assert_eq!(swept.len(), 2, "{landed:?}");
        assert_ne!(swept[0].0, swept[1].0);
        assert!(landed.iter().any(|h| h.1 == COMBO[0].damage), "{landed:?}");
        assert_eq!(r.c.chain as usize, landed.len());
        assert!(!r.p.crouching);
        r.run(105, &Input::default());
        assert_eq!(r.c.chain, 0);
    }

    #[test]
    fn a_flying_kick_has_one_contact_and_never_gives_a_second_jump() {
        let mut r = Range::new(&[(SpawnKind::Sentinel, 0.0, 9.0)]);
        r.p.pos.z = r.e.targets()[0].pos.z - 2.8;
        r.play(&Input { jump: TAP, ..Default::default() });
        let mut ev = vec![];
        let mut launches = 0;
        for n in 0..80 {
            let air = r.p.state == MoveState::AirKick;
            ev.extend(r.play(&Input { jump: HELD, melee: if n % 5 == 0 { TAP } else { Btn::default() }, ..Default::default() }));
            if !air && r.p.state == MoveState::AirKick { launches += 1 }
        }
        let landed = hits(&ev);
        assert_eq!(launches, 1);
        assert!(r.p.on_ground());
        assert_eq!(landed.iter().filter(|h| h.1 == COMBO[FLYING].damage).count(), 1, "{landed:?}");
    }

    #[test]
    fn teach_guard_before_the_first_swing_but_never_for_a_shot() {
        for (kind, melee) in [(SpawnKind::Gunner, false), (SpawnKind::Archer, false), (SpawnKind::Sentinel, true), (SpawnKind::Hound, true)] {
            let mut r = Range::new(&[(kind, 0.0, 4.8)]);
            let mut hints = 0;
            for _ in 0..90 {
                let ev = r.spar(&Input::default());
                hints += ev.iter().filter(|e| matches!(e, Event::Hint("combat.hint_guard"))).count();
                if r.e.incoming(&r.ph).is_some() { break }
            }
            assert_eq!(hints, usize::from(melee), "{kind:?}");
        }
    }

    #[test]
    fn melee_cannot_connect_or_lock_through_a_wall() {
        let mut r = Range::new(&[(SpawnKind::Sentinel, 0.0, 9.0)]);
        let z = r.e.targets()[0].pos.z;
        r.p.pos.z = z - 1.55;
        r.ph.add_box(vec3(0.0, 1.5, z - 0.8), vec3(2.0, 1.5, 0.08), Quat::IDENTITY, Surface::Stone);
        r.ph.step(STEP);
        let mut ev = r.play(&Input { melee: TAP, ..Default::default() });
        assert!(!r.c.near);
        for _ in 0..90 { ev.extend(r.spar(&Input::default())); }
        assert!(hits(&ev).is_empty());
        assert!(!ev.iter().any(|e| matches!(e, Event::Hint("combat.hint_guard"))));
        assert_eq!(r.p.hp, 1.0);
    }

    #[test]
    fn kick_misses_far_enemies() {
        let mut r = Range::new(&[(SpawnKind::Archer, 0.0, 14.0)]);
        let ev = r.run(40, &Input { melee: TAP, ..Default::default() });
        assert!(hits(&ev).is_empty());
    }

    #[test]
    fn focus_burst_needs_full_focus_and_does_not_overheat() {
        let mut r = Range::new(&[(SpawnKind::Brute, 0.0, 14.0)]);
        let go = Input { aim: HELD, melee: TAP, fire: HELD, ..Default::default() };
        r.c.focus = 0.9;
        r.step(&go);
        assert_eq!(r.c.burst, 0.0);
        r.p.state = MoveState::Ground;
        r.run(60, &Input::default());
        r.p.state = MoveState::Ground;
        r.c.focus = 1.0;
        let ev = r.step(&go);
        assert!(ev.iter().any(|e| matches!(e, Event::SlowMo(t) if *t > 3.0)));
        let shots = r.run((BURST_TIME / STEP) as usize - 2, &Input { aim: HELD, fire: HELD, ..Default::default() });
        let count = shots.iter().filter(|e| matches!(e, Event::Sfx(Sfx::Shot, _))).count();
        assert!(count >= 17, "{count}");
        assert!(r.c.heat < 0.01 && !r.c.overheated);
        r.run(5, &Input::default());
        assert!(r.c.focus < 0.05);
    }

    /// Dodging right before the blade lands is rewarded once; walking is not.
    #[test]
    fn perfect_dodge_gives_focus_once() {
        let mut r = Range::new(&[(SpawnKind::Sentinel, 0.0, 5.0)]);
        let mut rewards = 0;
        let mut dodge = 0.0;
        for _ in 0..600 {
            let mut ev = r.step(&Input::default());
            rewards += ev.iter().filter(|e| matches!(e, Event::SlowMo(_))).count();
            r.e.simulate(STEP, r.p.pos, None, &r.ph, &mut ev);
            // The blow has just been emitted: she was already rolling.
            dodge = if ev.iter().any(|e| matches!(e, Event::HurtPlayer { .. })) { 0.2 } else { dodge - STEP };
            r.p.state = if dodge > 0.0 { MoveState::Dodge } else { MoveState::Ground };
            if rewards > 0 {
                break;
            }
        }
        assert_eq!(rewards, 1);
        assert!((r.c.focus - PERFECT_FOCUS).abs() < 1e-3);
    }

    /// The colossus on its knees with loose plates, seven metres in front of her, and the hook offered.
    fn offered() -> Range {
        let mut r = Range::new(&[(SpawnKind::Colossus, 0.0, 7.0)]);
        for _ in 0..(5.0 / STEP) as u32 {
            r.e.simulate(STEP, Vec3::ZERO, Some((Vec3::ZERO, 20.0)), &r.ph, &mut vec![]);
        }
        kneel(&mut r);
        assert!((0..200).any(|_| {
            r.spar(&Input::default());
            r.c.prompt == Some("combat.prompt_yank")
        }));
        r
    }
    fn kneel(r: &mut Range) {
        use crate::enemies::colossus::Mode;
        let b = r.e.boss.as_mut().unwrap();
        (b.phase, b.mode, b.t) = (3, Mode::Overload, 0.0);
        r.p.pos = flat(b.pos) - Vec3::Z * 7.0;
        (r.cam.eye, r.cam.target) = (r.p.pos + vec3(0.0, 1.8, -3.5), flat(b.pos) + Vec3::Y * 2.0);
        r.p.hp = 1.0;
    }
    fn torn(r: &Range) -> u32 {
        r.e.armour().map_or(0, |a| a.off())
    }

    #[test]
    fn one_press_tears_a_plate_off_and_who_heaves_along_is_through_sooner() {
        let tear = |again: bool, hold: bool| {
            let mut r = offered();
            r.spar(&Input { grapple: TAP, ..Default::default() });
            assert!(r.p.state == MoveState::Haul && r.c.prompt.is_none(), "{:?} {:?}", r.p.state, r.c.prompt);
            let mut log = vec![];
            let steps = (0..240).find(|n| {
                let grapple = if again && n % 9 == 0 { TAP } else if hold { HELD } else { Btn::default() };
                log.extend(r.spar(&Input { grapple, ..Default::default() }));
                if torn(&r) == 0 {
                    assert!(r.p.state == MoveState::Haul && r.c.prompt.is_none(), "{:?}", r.p.state);
                }
                torn(&r) == 1
            });
            let count = |s: Sfx| log.iter().filter(|e| matches!(e, Event::Sfx(x, _) if *x == s)).count();
            assert_eq!((count(Sfx::HookBite), count(Sfx::PlateBend), count(Sfx::PlateTear)), (1, 1, 1));
            assert!(log.iter().any(|e| matches!(e, Event::SlowMo(_))));
            steps.expect("it never gives way") as f32 * STEP
        };
        let (lazy, held, eager) = (tear(false, false), tear(false, true), tear(true, false));
        assert!(eager < held && held < lazy && (0.5..1.0).contains(&eager) && lazy < 1.4, "{eager} {held} {lazy}");
    }

    #[test]
    fn after_the_last_plate_the_hook_is_not_offered_again() {
        let mut r = offered();
        let mut presses = 0;
        for _ in 0..(40.0 / STEP) as u32 {
            r.p.hp = 1.0;
            let grapple = if r.c.prompt.is_some() { TAP } else { Btn::default() };
            presses += u32::from(grapple.pressed);
            r.spar(&Input { grapple, ..Default::default() });
            if torn(&r) == 2 && r.c.rip.is_none() {
                assert!(r.c.prompt.is_none());
                kneel(&mut r);
            }
        }
        assert_eq!((torn(&r), presses), (2, 2));
        assert!(r.c.rip.is_none() && r.p.state != MoveState::Haul, "{:?}", r.p.state);
    }

    #[test]
    fn a_blow_a_dodge_or_a_jump_takes_the_rope_out_of_her_hands() {
        for way in 0..3 {
            let mut r = offered();
            r.spar(&Input { grapple: TAP, ..Default::default() });
            (0..22).for_each(|_| drop(r.spar(&Input::default())));
            assert!(r.p.state == MoveState::Haul && r.c.focus_point().is_some());
            let ahead = r.p.pos + Vec3::Z;
            match way {
                0 => r.c.receive(&mut r.p, &mut r.e, 0.1, ahead, None, &mut vec![]),
                1 => drop(r.spar(&Input { dodge: TAP, mv: Vec2::NEG_Y, ..Default::default() })),
                _ => drop(r.spar(&Input { jump: TAP, ..Default::default() })),
            }
            assert!(r.p.state != MoveState::Haul, "{way}: {:?}", r.p.state);
            r.spar(&Input::default());
            assert!(r.c.focus_point().is_none() && torn(&r) == 0, "{way}");
            // And nothing keeps her from trying again.
            kneel(&mut r);
            assert!((0..400).any(|_| {
                let grapple = if r.c.prompt.is_some() && r.p.state == MoveState::Ground { TAP } else { Btn::default() };
                r.spar(&Input { grapple, ..Default::default() });
                torn(&r) == 1
            }), "{way}");
        }
    }

    /// Every phase falls with nothing but aim, fire and the offered grapple, in a reasonable time.
    #[test]
    fn colossus_can_be_beaten_with_player_inputs() {
        let mut r = Range::new(&[(SpawnKind::Colossus, 0.0, 9.0)]);
        let id = r.e.boss().map(|b| b.0);
        assert_eq!(id, Some("enemy.colossus"));
        let (mut phases, mut yanks, mut blows, mut closest) = (vec![], 0, 0, f32::MAX);
        let end = (0..(240.0 / STEP) as u32).find(|_| {
            let grapple = if r.c.prompt.is_some() { TAP } else { Btn::default() };
            yanks += r.c.prompt.is_some() as u32;
            r.p.hp = 1.0;
            // The camera orbits to keep the boss in view, as the real one does while aiming.
            let front = flat(r.e.boss.as_ref().map_or(Vec3::Z, |b| b.pos)).normalize_or(Vec3::Z);
            (r.cam.eye, r.cam.target) = (Vec3::Y * 1.8 - front * 3.5, Vec3::Y * 2.0 + front * 6.0);
            let mut ev = r.step(&Input { aim: HELD, fire: if r.c.heat < 0.9 { HELD } else { Btn::default() }, grapple, ..Default::default() });
            r.e.simulate(STEP, r.p.pos, Some((Vec3::ZERO, 20.0)), &r.ph, &mut ev);
            blows += ev.iter().filter(|e| matches!(e, Event::HurtPlayer { .. })).count();
            phases.extend(r.e.boss().map(|b| b.2));
            closest = r.e.boss.as_ref().map_or(closest, |b| closest.min(flat(b.pos - r.p.pos).length()));
            r.e.alive() == 0
        });
        phases.dedup();
        assert_eq!(phases, [1, 2, 3]);
        assert!(closest > 3.0, "stands on top of the player: {closest} m");
        assert!(yanks >= 1 && blows > 0, "{yanks} yanks, {blows} blows");
        let seconds = end.expect("still standing") as f32 * STEP;
        assert!((45.0..200.0).contains(&seconds), "{seconds} s");
    }

    #[test]
    fn small_targets_win_over_the_body_around_them() {
        let ph = Physics::new();
        let target = |id, radius, z| Target { id, pos: vec3(0.0, 0.0, z), radius, boss: false, hp: 1.0 };
        let all = [target(1, 1.5, 10.0), target(2, 0.4, 9.4)];
        assert_eq!(trace(Vec3::ZERO, Vec3::Z, &all, &ph).target, Some(2));
        assert_eq!(trace(vec3(1.0, 0.0, 0.0), Vec3::Z, &all, &ph).target, Some(1));
        assert_eq!(trace(Vec3::ZERO, Vec3::X, &all, &ph).target, None);
    }
}
