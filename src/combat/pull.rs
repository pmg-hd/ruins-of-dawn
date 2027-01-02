//! The hook in a fight: it brings one of the lighter ones to her, as one more link of the chain. `enemies::drag` knows on whom it holds and
//! flies him over. It needs time until it can be thrown again, and hardly less if she only ever does the same.
use super::{Combat, blows::{ROOM, wish}, moves::{Limb, Move}, rip::{can_stand, pose}, smooth};
use crate::{
    enemies::{
        Enemies,
        drag::{Catch, Grip, LANDING, TAUT},
        steer::{flat, turn_towards},
    },
    player::Player,
    types::*,
    world::physics::Physics,
};

/// Seconds until the hook is ready again. They only count while nobody is on the rope.
pub const RECHARGE: f32 = 7.0;
/// What it costs when it glances off.
const GLANCED: f32 = RECHARGE * 0.5;
/// What a blow takes off the wait if it is none of the last few kinds.
const FRESH: f32 = 0.45;
const FEW: usize = 4;
/// Flight of the hook: throwing it, and seconds for each metre.
const THROW: f32 = 0.07;
const METRE: f32 = 0.005;
/// This long before he lands the blow begins that was asked for.
const MEET: f32 = 0.18;
/// Seconds after his landing in which a blow still counts as one of those.
const CAUGHT: f32 = 0.5;
/// Until she has her balance back.
const SETTLE: f32 = 0.07;
const RETURN: f32 = 0.22;
/// A press a little early still counts. Within a blow it waits until that may be followed.
const EARLY: f32 = 0.22;
/// Half the angle in which she looks for somebody: around the push of the stick, and around the middle of the view.
const CONE: [f32; 2] = [1.15, 0.72];
/// Metres by which those who shoot from afar are preferred.
const SHOOTERS: f32 = 3.0;
/// Metres by which whoever is offered already goes before the others, so that the ring does not jump to and fro between two of them: hardly
/// any with a push of the stick, which says whom she means.
const STAY: [f32; 2] = [0.25, 0.9];
/// Ways that are looked at in one step.
const TRIES: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    Throw,
    Haul,
    /// Over, with the hook still on its way back.
    Return,
}

#[derive(Clone, Copy, Debug)]
struct Pull {
    part: Part,
    /// Seconds in this part, and since the throw.
    s: f32,
    t: f32,
    id: u32,
    /// Where the hook is, or goes.
    at: Vec3,
    /// Seconds of its flight, and from the bite until he lands.
    flight: f32,
    lands: f32,
    /// What she wants to do with him.
    next: Option<Limb>,
}

#[derive(Default)]
pub(super) struct Grab {
    pull: Option<Pull>,
    /// Seconds until it is ready again, and whether there were any in the last step.
    wait: f32,
    waited: bool,
    /// Time left for a press that came early.
    asked: f32,
    /// Whom it would take now.
    prey: Option<Catch>,
    /// Who has just been pulled over, and how long he still counts as that.
    caught: Option<(u32, f32)>,
    recent: [Option<Move>; FEW],
}

/// The rope, as far as it is drawn.
pub(super) struct Line {
    pub at: Vec3,
    pub age: f32,
    /// How far the hook is out, 0 at the launcher and 1 at its goal, and how much the rope hangs through.
    pub out: f32,
    pub slack: f32,
    pub strain: f32,
    /// It runs through both hands.
    pub in_hands: bool,
}

impl Grab {
    pub fn tick(&mut self, dt: f32) {
        if !self.busy() { self.wait = (self.wait - dt).max(0.0) }
        self.asked = (self.asked - dt).max(0.0);
        self.caught = self.caught.map(|(id, t)| (id, t - dt)).filter(|(_, t)| *t > 0.0);
    }
    /// Somebody is on the rope, or about to be.
    pub fn busy(&self) -> bool {
        self.pull.is_some_and(|p| p.part != Part::Return)
    }
    pub fn let_go(&mut self) {
        (self.pull, self.prey, self.caught, self.asked) = (None, None, None, 0.0);
    }
    /// Ready again at once.
    #[cfg(test)]
    pub fn rest(&mut self) {
        self.wait = 0.0;
    }
    /// As if it had found no hold.
    #[cfg(test)]
    pub fn glance_off(&mut self) {
        self.wait = GLANCED;
    }
    /// A blow has landed.
    pub fn note(&mut self, mv: Move) {
        if !self.recent.contains(&Some(mv)) { self.wait = (self.wait - FRESH).max(0.0) }
        self.recent.rotate_right(1);
        self.recent[0] = Some(mv);
    }
    /// What the left arm points at while the hook flies.
    pub fn aim(&self) -> Option<Vec3> {
        self.pull.filter(|p| p.part == Part::Throw).map(|p| p.at)
    }
    /// He has just been pulled over. Says so once.
    pub fn caught(&mut self, id: u32) -> bool {
        self.caught.take_if(|(who, _)| *who == id).is_some()
    }
    pub fn line(&self) -> Option<Line> {
        let p = self.pull?;
        let (out, slack, strain) = match p.part {
            Part::Throw => ((p.s / p.flight).min(1.0), 0.18, 0.0),
            Part::Haul => {
                let taut = smooth(p.s / TAUT);
                // Shorter all the time, so it never hangs through before he is there.
                (1.0, 0.18 * (1.0 - taut) + 0.3 * smooth((p.s - p.lands + 0.04) / 0.1), taut * (1.0 - smooth((p.s - p.lands + 0.1) / 0.1)))
            }
            Part::Return => (1.0 - smooth(p.s / RETURN), 0.4, 0.0),
        };
        Some(Line { at: p.at, age: p.t, out, slack, strain, in_hands: p.part == Part::Haul && p.s > 0.03 })
    }
}

impl Combat {
    /// Whom the hook would bring to her now.
    pub fn prey(&self) -> Option<Vec3> {
        self.grab.prey.filter(|c| c.grip == Grip::Holds && self.grab.wait <= 0.0 && !self.grab.busy()).map(|c| c.at)
    }
    /// Somebody is on the rope.
    pub fn reeling(&self) -> bool {
        self.grab.busy()
    }
    #[cfg(test)]
    pub(super) fn line_is_in(&self) -> bool {
        self.grab.pull.is_none()
    }
    /// 0..1: how far it is from being ready again. Nothing when it is.
    pub fn hook_recharge(&self) -> Option<f32> {
        (self.grab.wait > 0.0).then(|| 1.0 - self.grab.wait / RECHARGE)
    }

    /// `taken`: the button belongs to something else right now.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn reel_in(&mut self, dt: f32, i: &Input, taken: bool, p: &mut Player, cam: &Camera, e: &mut Enemies, ph: &Physics, ev: &mut Vec<Event>) {
        if let Some(mut pull) = self.grab.pull {
            (pull.s, pull.t) = (pull.s + dt, pull.t + dt);
            self.grab.pull = Some(pull);
            self.go_on_pulling(pull, dt, i, p, e, ph, ev);
            if self.grab.busy() { return self.grab.prey = None }
        }
        let fights = e.in_combat();
        // Whether time or a blow has done the last bit of it.
        if std::mem::replace(&mut self.grab.waited, self.grab.wait > 0.0) && self.grab.wait <= 0.0 && fights { ev.push(Event::Sfx(Sfx::Tick, p.chest())) }
        let ready = matches!(p.state, MoveState::Ground | MoveState::Land | MoveState::Guard | MoveState::Cover | MoveState::Melee) && p.on_ground() && p.hands_free() && can_stand(p, ph);
        // A ring that she could swing from comes first.
        let ring = p.grapple_at.is_some() && p.can_throw();
        if taken || ring || !fights || self.grab.wait > 0.0 || !ready {
            (self.grab.prey, self.grab.asked) = (None, if ready && !taken && !ring { self.grab.asked } else { 0.0 });
            return;
        }
        self.grab.prey = choose(i, p, cam, e, ph, self.grab.prey.map(|c| c.id));
        if self.prey().is_some() { self.hint_once(64, "combat.hint_pull", ev) }
        if i.melee.pressed || i.kick.pressed { self.grab.asked = 0.0 }
        if i.grapple.pressed {
            self.grab.asked = EARLY;
            // With nobody to throw it at, the blow that she has asked for still comes.
            if self.grab.prey.is_some() { self.flow.unasked() }
        }
        if self.grab.asked <= 0.0 { return }
        match self.flow.now.filter(|_| p.state == MoveState::Melee) {
            Some(m) if !m.may_be_followed() => return self.grab.asked = EARLY,
            _ => {}
        }
        let Some(c) = self.grab.prey else { return };
        if !self.take_stand(p, ph, pose::THROW) { return }
        let flight = THROW + METRE * c.at.distance(p.pos);
        self.grab.pull = Some(Pull { part: Part::Throw, s: 0.0, t: 0.0, id: c.id, at: c.at, flight, lands: 0.0, next: None });
        self.grab.asked = 0.0;
        self.hold_count(dt);
        ev.push(Event::Sfx(Sfx::Grapple, p.chest()));
    }

    #[allow(clippy::too_many_arguments)]
    fn go_on_pulling(&mut self, mut pull: Pull, dt: f32, i: &Input, p: &mut Player, e: &mut Enemies, ph: &Physics, ev: &mut Vec<Event>) {
        if pull.part == Part::Return {
            if pull.s >= RETURN { self.grab.pull = None }
            return;
        }
        // The chain waits for her, but a throw that comes to nothing does not renew it.
        self.flow.hold(dt);
        if pull.part == Part::Throw { self.hold_count(dt) }
        if p.state == MoveState::Haul && i.guard.pressed { p.state = MoveState::Ground }
        if p.state != MoveState::Haul {
            e.cut_loose(pull.id);
            return self.roll_up(pull);
        }
        if i.melee.pressed || i.kick.pressed { pull.next = Some(if i.kick.pressed { Limb::Foot } else { Limb::Fist }) }
        let way = flat(pull.at - p.pos).normalize_or(yaw_dir(p.yaw));
        p.yaw = turn_towards(p.yaw, dir_yaw(way), 20.0 * dt);
        match pull.part {
            Part::Throw => {
                if let Some(t) = e.targets().into_iter().find(|t| t.id == pull.id) { pull.at = t.pos }
                if pull.s < pull.flight { return self.grab.pull = Some(pull) }
                let free = e.way_to(pull.id, p.pos, ph);
                match (e.grip(pull.id, p.pos), free) {
                    (Some(Grip::Holds), Some(free)) => {
                        e.snatch(pull.id, free, ph, ev);
                        (pull.part, pull.s, pull.lands) = (Part::Haul, 0.0, TAUT + free.time());
                        p.anim.combo = pose::HEAVE[0];
                        p.vel = -way * 0.9;
                        self.grab.wait = RECHARGE;
                        self.count_link(ev);
                        ev.extend([Event::Sfx(Sfx::Climb, p.chest()), Event::HitStop(0.03)]);
                        self.grab.pull = Some(pull);
                    }
                    (Some(Grip::Slips), _) => {
                        // It comes back from where it has struck.
                        pull.at = e.glance(pull.id, pull.at, -way, ph, ev);
                        self.grab.wait = GLANCED;
                        self.let_her_go(pull, p);
                    }
                    // He has fallen meanwhile, or something has come between them: it has cost her nothing.
                    _ => self.let_her_go(pull, p),
                }
            }
            _ => {
                match e.on_the_hook(pull.id) {
                    Some(at) => pull.at = at - way * 0.25,
                    // Somebody has shot him off the rope, or he is there.
                    None if pull.s + dt < pull.lands => return self.let_her_go(pull, p),
                    None => {}
                }
                let here = e.targets().into_iter().find(|t| t.id == pull.id);
                if let Some(limb) = pull.next.filter(|_| pull.s >= pull.lands - MEET && here.is_some()) {
                    self.let_her_go(pull, p);
                    let gap = (LANDING - here.map_or(0.0, |t| t.radius) - ROOM).max(0.0);
                    self.meet_him(limb, pull.id, dir_yaw(way), gap, p, ev);
                } else if pull.s >= pull.lands + SETTLE {
                    self.grab.caught = here.map(|t| (t.id, CAUGHT - SETTLE));
                    self.let_her_go(pull, p);
                } else {
                    self.grab.pull = Some(pull);
                }
            }
        }
    }
    fn let_her_go(&mut self, pull: Pull, p: &mut Player) {
        p.state = if p.on_ground() { MoveState::Ground } else { MoveState::Fall };
        self.roll_up(pull);
    }
    fn roll_up(&mut self, pull: Pull) {
        self.grab.pull = Some(Pull { part: Part::Return, s: 0.0, ..pull });
    }
}

/// Like her blows: whoever the stick points at, or else whoever is closest to the middle of the view. Somebody whom the hook cannot move is
/// only taken if there is nobody else. `last` is the one it was a moment ago.
fn choose(i: &Input, p: &Player, cam: &Camera, e: &Enemies, ph: &Physics, last: Option<u32>) -> Option<Catch> {
    let (stick, pushed) = wish(i, p, cam);
    let front = if pushed { stick } else { flat(cam.target - cam.eye).normalize_or(stick) };
    let cost = |c: &Catch| {
        let d = flat(c.at - p.pos);
        d.length() * 0.6 + 6.0 * (1.0 - front.dot(d.normalize_or(front))) - if c.shooter { SHOOTERS } else { 0.0 } - if last == Some(c.id) { STAY[usize::from(!pushed)] } else { 0.0 }
    };
    let mut all = e.catches(p.pos, p.chest(), ph);
    all.retain(|c| front.angle_between(flat(c.at - p.pos).normalize_or(front)) < CONE[usize::from(!pushed)]);
    all.sort_by(|a, b| cost(a).total_cmp(&cost(b)).then(a.id.cmp(&b.id)));
    let held = all.iter().filter(|c| c.grip == Grip::Holds).take(TRIES).find(|c| e.way_to(c.id, p.pos, ph).is_some());
    held.or_else(|| all.iter().find(|c| c.grip == Grip::Slips)).copied()
}
