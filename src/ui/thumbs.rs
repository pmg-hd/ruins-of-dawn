//! Fingers on the game screen: which one moves Kaia, which one looks around, and what pressing a button means.
//!
//! Nobody feels a button on glass, so three rules keep thumbs safe:
//! 1. A finger keeps the meaning it had when it landed, whatever the buttons do meanwhile.
//! 2. A place stays empty for a moment before it offers something else (`touch::SETTLE`).
//! 3. Where camera drags start all the time, a button acts when the finger lifts, and only if it did not slide.
use super::touch::{self, Buttons, Does, Layout, SLOTS, Situation, Want};
use crate::{input::Action, types::*};

/// An attack touch shorter than this kicks an enemy at hand.
const TAP: f32 = 0.16;
/// The context button does not wait longer than this for the finger to lift: grabbing a block and pushing it is one movement.
const HOLD: f32 = 0.35;
/// The lock survives this long after firing, so that the thumb can jump or dodge and come back.
const LINGER: f32 = 0.9;
/// The fight buttons stay for a while after the last enemy.
const FIGHT_LASTS: f32 = 2.5;
/// Once she holds on again, a second nervous tap must not throw her off the ledge.
const CALM_DOWN: f32 = 0.3;
/// She stands up this long after leaving the tall grass.
const EXPOSED: f32 = 0.6;
/// The palm and the grip of the phone touch this strip along the short edges.
const PALM: f32 = 16.0;
/// Room between the thumb and the edge of the screen, and the shortest useful push of the stick.
const EDGE: f32 = 8.0;
const SHORT_REACH: f32 = 36.0;

/// What a finger just did to the controls.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cue {
    Press(Action),
    Release(Action),
    /// Pressed and released at once.
    Pulse(Action),
    /// Two at once.
    Both(Action, Action),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Act {
    /// Presses while the finger is down.
    Hold,
    /// Presses when the finger lifts, unless it slid.
    Lift,
    /// Next to an enemy: a tap kicks, anything longer fires.
    Undecided,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Role {
    Stick,
    Look,
    /// Probably the hand that holds the phone, until it slides inwards.
    Edge {
        left: bool,
    },
    Button {
        at: usize,
        want: Want,
        act: Act,
    },
}
#[derive(Clone, Copy, Debug)]
struct Finger {
    id: u64,
    role: Role,
    start: Vec2,
    pos: Vec2,
    age: f32,
    /// It moved far enough to turn the camera.
    sliding: bool,
}

#[derive(Default)]
pub struct Thumbs {
    fingers: Vec<Finger>,
    /// Centre of the floating stick; it follows a thumb that drifts away.
    stick: Vec2,
    sprint: bool,
    drag: Vec2,
    buttons: Buttons,
    layout: Layout,
    /// From the last `Situation`.
    state: MoveState,
    near: bool,
    /// The aim button of the full layout is a switch.
    aim_on: bool,
    crouch_on: bool,
    fight: f32,
    linger: f32,
    deaf: f32,
    exposed: f32,
}

impl Thumbs {
    fn role(&self, pos: Vec2, width: f32) -> Role {
        let at = self.layout.hit(pos, width, &self.buttons);
        let left = pos.x < width * touch::STICK_ZONE;
        if !self.layout.full && (pos.x < PALM || pos.x > width - PALM) {
            return Role::Edge { left };
        }
        if let Some((at, want)) = at.and_then(|i| Some((i, self.buttons[i].now?.want))) {
            let calm = self.layout.full || at != touch::JUMP || self.deaf <= 0.0;
            if calm {
                let act = self.act(at, want);
                return Role::Button { at, want, act };
            }
        }
        if left && self.stick().is_none() && at.is_none() {
            Role::Stick
        } else {
            Role::Look
        }
    }
    fn act(&self, at: usize, want: Want) -> Act {
        let steady = matches!(
            self.state,
            MoveState::Ground
                | MoveState::Land
                | MoveState::Push
                | MoveState::PoleSwing
                | MoveState::GrappleSwing
        );
        match (at, want.does) {
            _ if self.layout.full => Act::Hold,
            (touch::HEAL | touch::GAUGE, _) | (_, Does::Drop) => Act::Lift,
            // In a jump there is no time to wait for the finger.
            (touch::CONTEXT, _) if steady => Act::Lift,
            (_, Does::Attack) if self.near && !self.firing() => Act::Undecided,
            _ => Act::Hold,
        }
    }

    pub fn down(&mut self, id: u64, pos: Vec2, width: f32) -> Option<Cue> {
        self.fingers.retain(|f| f.id != id);
        let role = self.role(pos, width);
        let at_once = |at: usize| self.layout.slack(at) == Some(0.0);
        let mut finger = Finger {
            id,
            role,
            start: pos,
            pos,
            age: 0.0,
            sliding: matches!(role, Role::Button { at, .. } if at_once(at)),
        };
        let slips = !self.layout.full && self.state == MoveState::LedgeSlip;
        let other = match role {
            Role::Button { want, .. } => want.does == Does::Press(Action::Pause),
            role => matches!(role, Role::Edge { .. }),
        };
        if slips && pos.x >= width * touch::STICK_ZONE && !other {
            finger.role = Role::Look;
            self.fingers.push(finger);
            return Some(Cue::Pulse(Action::Jump));
        }
        self.fingers.push(finger);
        match role {
            Role::Stick => {
                self.stick = pos;
                self.sprint = false;
                None
            }
            Role::Look => {
                self.linger = 0.0;
                None
            }
            Role::Edge { .. } => None,
            Role::Button { want, act, .. } => {
                (act == Act::Hold).then(|| self.start(want)).flatten()
            }
        }
    }
    /// A button starts to act.
    fn start(&mut self, want: Want) -> Option<Cue> {
        match want.does {
            Does::Press(a) => {
                match a {
                    Action::Aim => (self.aim_on, self.linger) = (!self.aim_on, 0.0),
                    Action::Jump | Action::Dodge => self.crouch_on = false,
                    Action::Slide | Action::Guard => (self.crouch_on, self.linger) = (false, 0.0),
                    // Striking while she aims lets the focus loose, so the shots before it must not count as aiming.
                    Action::Melee | Action::Kick => self.linger = 0.0,
                    _ => {}
                }
                Some(Cue::Press(a))
            }
            Does::Attack => {
                self.crouch_on = false;
                Some(Cue::Press(Action::Fire))
            }
            Does::Burst => {
                // The burst is released by aiming and striking at once.
                self.linger = LINGER;
                Some(Cue::Pulse(Action::Melee))
            }
            Does::Finish => {
                self.linger = 0.0;
                Some(Cue::Both(Action::Melee, Action::Kick))
            }
            Does::Crouch => {
                (self.crouch_on, self.exposed) = (!self.crouch_on, 0.0);
                None
            }
            Does::Drop => Some(Cue::Press(if self.state == MoveState::GrappleSwing { Action::Slide } else { Action::Dodge })),
        }
    }
    /// Presses a button and releases it at once.
    fn tap(&mut self, want: Want) -> Option<Cue> {
        match self.start(want)? {
            Cue::Press(a) => Some(Cue::Pulse(a)),
            cue => Some(cue),
        }
    }

    pub fn moved(&mut self, id: u64, pos: Vec2) -> Option<Cue> {
        let stick_free = self.stick().is_none();
        let f = self.fingers.iter_mut().find(|f| f.id == id)?;
        let delta = pos - f.pos;
        f.pos = pos;
        let slid = pos.distance(f.start);
        match f.role {
            Role::Look => self.drag += delta,
            Role::Stick => {
                let away = pos - self.stick;
                // Leave a second ring beyond the ordinary run. Pulling back
                // below the first ring releases it without lifting the thumb.
                if away.length() < touch::STICK_RADIUS * 0.86 {
                    self.sprint = false;
                    f.start = self.stick;
                } else if pos.distance(f.start) >= touch::STICK_RADIUS * 1.38 {
                    // Pushing beyond the ring leaves the aim assist after
                    // a shot. A held trigger or explicit aim still wins.
                    if !self.sprint { self.linger = 0.0; }
                    self.sprint = true;
                }
                self.stick += away - away.clamp_length_max(touch::STICK_RADIUS);
            }
            Role::Edge { left } => {
                let inwards = if left {
                    pos.x - f.start.x
                } else {
                    f.start.x - pos.x
                };
                if inwards > touch::SLIDE {
                    f.role = if left && stick_free {
                        self.stick = pos;
                        Role::Stick
                    } else {
                        Role::Look
                    };
                }
            }
            Role::Button { at, want, act } => {
                // The pixels before the threshold are not added: the view must not jump.
                if f.sliding {
                    self.drag += delta;
                }
                match act {
                    // The gauge lies where the left thumb lands to walk.
                    Act::Lift if slid > touch::SLIDE => {
                        f.role = if at == touch::GAUGE && stick_free {
                            self.stick = f.start;
                            Role::Stick
                        } else {
                            Role::Look
                        };
                    }
                    Act::Lift => {}
                    Act::Undecided if slid > touch::SLIDE => {
                        f.role = Role::Button {
                            at,
                            want,
                            act: Act::Hold,
                        };
                        return self.start(want);
                    }
                    Act::Undecided | Act::Hold => {
                        let slack = self.layout.slack(at);
                        f.sliding |= slack.is_some_and(|s| slid > s);
                    }
                }
            }
        }
        None
    }

    /// `cancelled`: the system took the finger away, the player did not lift it.
    pub fn up(&mut self, id: u64, cancelled: bool) -> Option<Cue> {
        let i = self.fingers.iter().position(|f| f.id == id)?;
        let f = self.fingers.remove(i);
        if f.role == Role::Stick { self.sprint = false; }
        let Role::Button { at, want, act } = f.role else {
            return None;
        };
        let still_held = |f: &Finger| matches!(f.role, Role::Button { want: w, act: Act::Hold, .. } if w.does == want.does);
        match act {
            Act::Hold if self.fingers.iter().any(still_held) => None,
            Act::Hold => match want.does {
                Does::Press(Action::Fire) | Does::Attack => {
                    self.linger = LINGER;
                    Some(Cue::Release(Action::Fire))
                }
                Does::Press(a) => Some(Cue::Release(a)),
                _ => None,
            },
            _ if cancelled => None,
            Act::Undecided => {
                self.crouch_on = false;
                self.linger = 0.0;
                Some(Cue::Pulse(Action::Melee))
            }
            Act::Lift => {
                let offered = self.buttons[at].now.is_some_and(|n| n.want == want);
                offered.then(|| self.tap(want)).flatten()
            }
        }
    }

    /// Once per frame. `now` is what the game last said, `None` outside of play.
    pub fn update(&mut self, dt: f32, now: Option<&Situation>) -> Option<Cue> {
        for t in [&mut self.fight, &mut self.linger, &mut self.deaf] {
            *t = (*t - dt).max(0.0);
        }
        self.offer(dt, now);
        self.fingers.iter_mut().for_each(|f| f.age += dt);
        let offer = self.buttons[touch::CONTEXT].now;
        for f in &mut self.fingers {
            let Role::Button { at, want, act } = f.role else {
                continue;
            };
            if act == Act::Undecided && f.age >= TAP {
                f.role = Role::Button {
                    at,
                    want,
                    act: Act::Hold,
                };
                return self.start(want);
            }
            // The offer must have been there all the time that the finger was.
            let offered = offer.is_some_and(|n| n.want == want && n.age >= f.age);
            if act == Act::Lift && at == touch::CONTEXT && f.age >= HOLD && offered {
                f.role = Role::Look;
                return self.tap(want);
            }
        }
        None
    }
    /// Brings the buttons up to date.
    fn offer(&mut self, dt: f32, now: Option<&Situation>) {
        let Some(s) = now else {
            self.buttons = Buttons::default();
            return;
        };
        if self.layout != s.layout {
            *self = Self {
                layout: s.layout,
                ..Self::default()
            };
        }
        if s.fight {
            self.fight = FIGHT_LASTS;
        }
        if self.state == MoveState::LedgeSlip && s.state != MoveState::LedgeSlip {
            self.deaf = CALM_DOWN;
        }
        (self.state, self.near) = (s.state, s.near);
        self.exposed = if s.hide { 0.0 } else { self.exposed + dt };
        self.crouch_on &=
            matches!(s.state, MoveState::Ground | MoveState::Land) && self.exposed < EXPOSED;
        let want = if s.layout.full {
            touch::everything()
        } else {
            let fight = self.fight > 0.0;
            touch::wanted(&Situation { fight, ..*s }, self.crouch_on, self.push().length() >= 0.48)
        };
        for (slot, want) in self.buttons.iter_mut().zip(want) {
            slot.update(dt, want);
        }
    }

    fn firing(&self) -> bool {
        self.fingers.iter().any(|f| match f.role {
            Role::Button { want, act, .. } => {
                act == Act::Hold && matches!(want.does, Does::Attack | Does::Press(Action::Fire))
            }
            _ => false,
        })
    }
    /// Firing implies aiming, and aiming outlasts it for a moment: thumbs are scarce.
    pub fn aiming(&self) -> bool {
        self.aim_on || self.linger > 0.0 || self.firing()
    }
    pub fn sprinting(&self) -> bool { self.sprint && self.stick().is_some() }
    pub fn crouching(&self) -> bool {
        self.crouch_on
    }
    /// Centre of the stick and thumb.
    pub fn stick(&self) -> Option<(Vec2, Vec2)> {
        let held = self.fingers.iter().find(|f| f.role == Role::Stick);
        held.map(|f| (self.stick, f.pos))
    }
    /// Push of the stick, x right and y down, about 1 at full reach.
    pub fn push(&self) -> Vec2 {
        self.stick().map_or(Vec2::ZERO, |(c, thumb)| {
            let d = thumb - c;
            let dir = d.normalize_or_zero();
            // Close to an edge there is less glass for the thumb, so a shorter push is enough that way.
            let room = |towards: f32, glass: f32| {
                if towards > 0.01 {
                    glass / towards
                } else {
                    f32::MAX
                }
            };
            let free = room(-dir.x, c.x - EDGE)
                .min(room(-dir.y, c.y - EDGE))
                .min(room(dir.y, 720.0 - EDGE - c.y));
            d / free.clamp(SHORT_REACH, touch::STICK_RADIUS)
        })
    }
    /// Pixels the camera fingers moved since the last call.
    pub fn take_drag(&mut self) -> Vec2 {
        std::mem::take(&mut self.drag)
    }
    pub fn layout(&self) -> Layout {
        self.layout
    }
    pub fn near(&self) -> bool {
        self.near && !self.layout.full
    }
    /// The buttons as they should be drawn.
    pub fn buttons(&self) -> Buttons {
        let mut out = self.buttons;
        for f in &self.fingers {
            if let Role::Button { at, want, .. } = f.role {
                out[at].down |= out[at].now.is_some_and(|n| n.want == want);
            }
        }
        if self.layout.full {
            let aim = touch::FULL.iter().position(|b| b.action == Action::Aim);
            aim.into_iter().for_each(|i| out[i].down = self.aim_on);
        }
        out
    }
}

const _: () = assert!(touch::MINIMAL.len() <= SLOTS);

#[cfg(test)]
mod tests {
    use super::*;
    use touch::{
        ATTACK, CONTEXT, DODGE, GAUGE, HEAL, JUMP, PAUSE,
        tests::{ALL, CALM},
    };

    const DT: f32 = 1.0 / 60.0;
    const W: f32 = 1560.0;
    const RING: Situation = Situation {
        grapple: true,
        ..CALM
    };
    const FIGHT: Situation = Situation {
        fight: true,
        ..CALM
    };
    const CLOSE: Situation = Situation {
        near: true,
        ..FIGHT
    };

    fn at(slot: usize) -> Vec2 {
        touch::center(&touch::MINIMAL[slot], W)
    }
    /// Thumbs after `s` lasted long enough for every button to settle.
    fn during(s: Situation) -> Thumbs {
        let mut t = Thumbs::default();
        wait(&mut t, 0.5, &s);
        t
    }
    fn wait(t: &mut Thumbs, seconds: f32, s: &Situation) -> Vec<Cue> {
        (0..(seconds / DT).round() as u32)
            .filter_map(|_| t.update(DT, Some(s)))
            .collect()
    }
    use Cue::*;

    #[test]
    fn a_button_that_appears_under_a_dragging_finger_does_nothing() {
        let mut t = during(CALM);
        assert_eq!(t.down(1, at(CONTEXT), W), None);
        wait(&mut t, 0.5, &RING);
        assert_eq!(t.moved(1, at(CONTEXT) + 3.0), None);
        assert_eq!(t.take_drag(), Vec2::splat(3.0));
        assert_eq!(t.up(1, false), None);
        assert_eq!(t.down(1, at(CONTEXT), W), None, "acts when it lifts");
        assert_eq!(t.up(1, false), Some(Pulse(Action::Grapple)));
    }

    #[test]
    fn a_new_button_takes_no_touch_at_first() {
        let mut t = during(CALM);
        wait(&mut t, 0.1, &RING);
        t.down(1, at(CONTEXT), W);
        assert_eq!(t.up(1, false), None);
        wait(&mut t, 0.1, &RING);
        t.down(1, at(CONTEXT), W);
        assert_eq!(t.up(1, false), Some(Pulse(Action::Grapple)));

        // Dodge and Let go share their place and their action, and still leave the gap.
        let mut t = during(FIGHT);
        let hang = Situation {
            state: MoveState::LedgeHang,
            floor: 2.0,
            ..FIGHT
        };
        wait(&mut t, 0.1, &hang);
        assert_eq!(t.down(1, at(DODGE), W), None);
        assert_eq!(t.up(1, false), None);
        wait(&mut t, 0.1, &hang);
        assert_eq!(t.down(1, at(DODGE), W), None);
        assert_eq!(t.up(1, false), Some(Pulse(Action::Dodge)));
    }

    #[test]
    fn looking_around_from_where_let_go_is_drops_nobody() {
        let hang = Situation {
            state: MoveState::LedgeHang,
            floor: 2.0,
            ..CALM
        };
        let mut t = during(hang);
        assert_eq!(t.down(1, at(DODGE), W), None);
        t.moved(1, at(DODGE) - vec2(30.0, 0.0));
        t.moved(1, at(DODGE) - vec2(90.0, 0.0));
        assert_eq!(wait(&mut t, 1.0, &hang), []);
        assert_eq!(t.take_drag(), vec2(-60.0, 0.0));
        assert_eq!(t.up(1, false), None);
        // In a fight the same place dodges at once.
        let mut t = during(FIGHT);
        assert_eq!(t.down(1, at(DODGE), W), Some(Press(Action::Dodge)));
        assert_eq!(t.up(1, false), Some(Release(Action::Dodge)));
    }

    #[test]
    fn the_context_button_is_a_tap_and_instant_in_a_jump() {
        for state in [MoveState::Ground, MoveState::GrappleSwing] {
            let mut t = during(Situation { state, ..RING });
            t.down(1, at(CONTEXT), W);
            assert_eq!(t.moved(1, at(CONTEXT) + vec2(10.0, 0.0)), None);
            assert_eq!(t.take_drag(), Vec2::ZERO);
            t.moved(1, at(CONTEXT) + vec2(30.0, 0.0));
            t.moved(1, at(CONTEXT) + vec2(35.0, 0.0));
            assert_eq!(
                t.take_drag(),
                vec2(5.0, 0.0),
                "from here on it is the camera"
            );
            assert_eq!(t.up(1, false), None);
        }

        let mut t = during(RING);
        t.down(1, at(CONTEXT), W);
        wait(
            &mut t,
            0.1,
            &Situation {
                prompt: Some("prompt.lever"),
                ..RING
            },
        );
        assert_eq!(t.up(1, false), None, "it offers something else by now");
        let mut t = during(RING);
        t.down(1, at(CONTEXT), W);
        assert_eq!(t.up(1, true), None, "taken away by the system");

        let mut t = during(Situation {
            state: MoveState::Jump,
            ..RING
        });
        assert_eq!(t.down(1, at(CONTEXT), W), Some(Press(Action::Grapple)));
        assert_eq!(t.up(1, false), Some(Release(Action::Grapple)));
    }

    #[test]
    fn holding_the_context_button_does_not_wait_for_the_finger() {
        let block = Situation {
            prompt: Some("prompt.push"),
            ..CALM
        };
        let pushing = Situation {
            state: MoveState::Push,
            prompt: Some("prompt.release_block"),
            ..CALM
        };
        let mut t = during(block);
        t.down(1, at(CONTEXT), W);
        assert_eq!(wait(&mut t, 0.3, &block), []);
        assert_eq!(wait(&mut t, 0.1, &block), [Pulse(Action::Interact)]);
        assert_eq!(wait(&mut t, 2.0, &pushing), [], "only once");
        t.moved(1, at(CONTEXT) + vec2(9.0, 0.0));
        assert_eq!(t.take_drag().x, 9.0, "from here on it is the camera");
        assert_eq!(t.up(1, false), None);
        // Something else took the place under the resting finger.
        let mut t = during(block);
        t.down(1, at(CONTEXT), W);
        wait(&mut t, 0.1, &RING);
        assert_eq!(wait(&mut t, 1.0, &block), []);
    }

    #[test]
    fn attack_fires_or_kicks() {
        let mut t = during(FIGHT);
        assert_eq!(t.down(1, at(ATTACK), W), Some(Press(Action::Fire)));
        assert!(t.aiming());
        t.moved(1, at(ATTACK) - vec2(12.0, 0.0));
        assert_eq!(t.take_drag().x, -12.0, "the same thumb aims");
        assert_eq!(t.up(1, false), Some(Release(Action::Fire)));

        let mut t = during(CLOSE);
        for _ in 0..3 {
            assert_eq!(t.down(1, at(ATTACK), W), None);
            assert_eq!(wait(&mut t, 0.1, &CLOSE), []);
            assert!(!t.aiming());
            assert_eq!(t.up(1, false), Some(Pulse(Action::Melee)));
        }
        t.down(1, at(ATTACK), W);
        assert_eq!(wait(&mut t, 0.3, &CLOSE), [Press(Action::Fire)]);
        assert_eq!(t.up(1, false), Some(Release(Action::Fire)));
        t.down(1, at(ATTACK), W);
        assert_eq!(
            t.moved(1, at(ATTACK) + vec2(30.0, 0.0)),
            Some(Press(Action::Fire)),
            "a slide aims at once"
        );
        assert_eq!(wait(&mut t, 0.3, &CLOSE), []);
        // The enemy comes close while she fires: nothing changes under the thumb.
        let mut t = during(FIGHT);
        t.down(1, at(ATTACK), W);
        wait(&mut t, 0.05, &CLOSE);
        assert_eq!(t.up(1, false), Some(Release(Action::Fire)));
    }

    #[test]
    fn the_lock_outlasts_the_shot() {
        let mut t = during(FIGHT);
        t.down(1, at(ATTACK), W);
        t.up(1, false);
        wait(&mut t, 0.8, &FIGHT);
        assert!(t.aiming());
        assert_eq!(t.down(1, at(JUMP), W), Some(Press(Action::Jump)));
        assert!(t.aiming(), "jumping keeps it");
        t.up(1, false);
        t.down(1, vec2(900.0, 300.0), W);
        assert!(!t.aiming(), "looking around ends it");
        t.up(1, false);
        t.down(1, at(ATTACK), W);
        t.up(1, false);
        wait(&mut t, 1.0, &FIGHT);
        assert!(!t.aiming());
    }

    #[test]
    fn a_sprint_after_a_shot_immediately_drops_only_automatic_aim() {
        let mut t = during(FIGHT);
        let start = vec2(215.0, 552.0);
        t.down(1, start, W);
        t.down(2, at(ATTACK), W);
        t.up(2, false);
        t.moved(1, start - Vec2::Y * touch::STICK_RADIUS);
        assert!(t.aiming());
        t.moved(1, start - Vec2::Y * 120.0);
        assert!(!t.aiming() && t.sprinting());
        t.down(2, at(ATTACK), W);
        assert!(t.aiming());
        t.up(2, false);
        let center = t.stick().unwrap().0;
        t.moved(1, center);
        t.aim_on = true;
        t.moved(1, center - Vec2::Y * 120.0);
        assert!(t.aiming() && t.sprinting());
    }

    #[test]
    fn the_burst_aims_and_strikes_at_once() {
        let mut t = during(Situation {
            burst: true,
            ..FIGHT
        });
        t.down(1, at(CONTEXT), W);
        assert!(!t.aiming());
        assert_eq!(t.up(1, false), Some(Pulse(Action::Melee)));
        assert!(t.aiming());
    }

    /// Aiming and striking at once is the burst, so a kick right after a shot must not aim any more.
    #[test]
    fn a_kick_is_never_a_burst() {
        for wait_for in [0.0, 0.1, 0.7] {
            let mut t = during(CLOSE);
            t.down(1, at(ATTACK), W);
            wait(&mut t, 0.4, &CLOSE);
            t.up(1, false);
            wait(&mut t, wait_for, &CLOSE);
            assert!(t.aiming());
            t.down(1, at(ATTACK), W);
            wait(&mut t, 0.05, &CLOSE);
            assert_eq!(t.up(1, false), Some(Pulse(Action::Melee)));
            assert!(!t.aiming(), "{wait_for}");
        }
        let mut t = during(Situation {
            layout: ALL,
            ..CLOSE
        });
        let button = |a| {
            let of = |b: &&touch::TouchButton| b.action == a;
            touch::center(touch::FULL.iter().find(of).expect("a button"), W)
        };
        t.down(1, button(Action::Fire), W);
        t.up(1, false);
        assert!(t.aiming());
        t.down(1, button(Action::Melee), W);
        assert!(!t.aiming());
        t.down(2, button(Action::Aim), W);
        assert!(t.aiming(), "on purpose it still works");
    }

    #[test]
    fn a_second_finger_does_not_stop_the_first() {
        for s in [FIGHT, CLOSE] {
            let mut t = during(s);
            t.down(1, at(ATTACK), W);
            wait(&mut t, 0.3, &s);
            assert_eq!(t.down(2, at(ATTACK), W), Some(Press(Action::Fire)));
            assert_eq!(t.up(2, false), None);
            assert!(t.aiming());
            assert_eq!(t.up(1, false), Some(Release(Action::Fire)));
        }
    }

    #[test]
    fn slipping_makes_the_whole_right_side_hold_on() {
        let slip = Situation {
            state: MoveState::LedgeSlip,
            ..CALM
        };
        let hang = Situation {
            state: MoveState::LedgeHang,
            floor: 9.0,
            ..CALM
        };
        // A frame that runs two steps may go straight on to the shimmy.
        let shimmy = Situation {
            state: MoveState::LedgeShimmy,
            ..hang
        };
        for (pos, hang) in [
            (vec2(700.0, 100.0), hang),
            (vec2(1100.0, 650.0), hang),
            (at(JUMP), hang),
            (at(CONTEXT), hang),
            (at(JUMP), shimmy),
        ] {
            let mut t = during(slip);
            assert_eq!(t.down(1, pos, W), Some(Pulse(Action::Jump)), "{pos}");
            t.up(1, false);
            wait(&mut t, 0.1, &hang);
            assert_eq!(t.down(1, at(JUMP), W), None, "a second nervous tap");
            t.up(1, false);
            wait(&mut t, 0.3, &hang);
            assert_eq!(t.down(1, at(JUMP), W), Some(Press(Action::Jump)));
        }
        let mut t = during(slip);
        assert_eq!(t.down(1, at(PAUSE), W), Some(Press(Action::Pause)));
        assert_eq!(
            t.down(2, vec2(300.0, 500.0), W),
            None,
            "the left thumb still moves"
        );
        assert!(t.stick().is_some());
    }

    #[test]
    fn healing_is_a_tap_on_the_button_or_the_gauge() {
        for slot in [HEAL, GAUGE] {
            let mut t = during(Situation { hp: 0.4, ..CALM });
            assert_eq!(t.down(1, at(slot), W), None);
            assert_eq!(t.up(1, false), Some(Pulse(Action::Heal)));
        }
        let mut t = during(CALM);
        t.down(1, at(GAUGE), W);
        assert!(
            t.stick().is_some(),
            "with full health the gauge is not a button"
        );
    }

    #[test]
    fn walking_from_the_gauge_costs_no_medkit() {
        let hurt = Situation { hp: 0.9, ..CALM };
        let mut t = during(hurt);
        t.down(1, at(GAUGE), W);
        t.moved(1, at(GAUGE) + vec2(20.0, 0.0));
        assert_eq!(t.push(), Vec2::ZERO, "still a tap");
        t.moved(1, at(GAUGE) + vec2(78.0, 0.0));
        assert!(t.push().x > 0.99);
        assert_eq!((t.up(1, false), t.take_drag()), (None, Vec2::ZERO));
        // The other thumb is walking already.
        t.down(1, vec2(300.0, 500.0), W);
        t.down(2, at(GAUGE), W);
        t.moved(2, at(GAUGE) + vec2(60.0, 0.0));
        t.moved(2, at(GAUGE) + vec2(70.0, 0.0));
        assert_eq!((t.push(), t.take_drag().x), (Vec2::ZERO, 10.0));
        assert_eq!(t.up(2, false), None);
    }

    #[test]
    fn landing_never_moves_her_and_edges_are_no_limit() {
        for start in [vec2(20.0, 700.0), vec2(300.0, 10.0), vec2(60.0, 360.0)] {
            let mut t = during(CALM);
            t.down(1, start, W);
            assert_eq!(t.push(), Vec2::ZERO, "{start}");
        }
        let push = |from: Vec2, to: Vec2| {
            let mut t = during(CALM);
            t.down(1, from, W);
            t.moved(1, to);
            t.push()
        };
        let left = push(vec2(60.0, 360.0), vec2(8.0, 360.0));
        assert!(left.x <= -0.99 && left.y == 0.0, "{left}");
        // The direction stays true where one side is shorter than the other.
        let slanted = push(vec2(50.0, 360.0), vec2(30.0, 320.0));
        assert!((slanted.x / slanted.y - 0.5).abs() < 1e-3, "{slanted}");
        assert!((push(vec2(300.0, 400.0), vec2(300.0, 322.0)).y + 1.0).abs() < 1e-3);
    }

    #[test]
    fn the_grip_of_the_phone_is_no_touch() {
        for x in [10.0, W - 10.0] {
            let mut t = during(CALM);
            t.down(1, vec2(x, 400.0), W);
            t.moved(1, vec2(x, 300.0));
            assert!(t.stick().is_none() && t.take_drag() == Vec2::ZERO);
            let mut t = during(Situation {
                layout: ALL,
                ..CALM
            });
            t.down(1, vec2(x, 400.0), W);
            t.moved(1, vec2(x, 300.0));
            assert!(t.stick().is_some() || t.take_drag() != Vec2::ZERO);
        }
    }

    #[test]
    fn a_thumb_that_slides_in_from_the_edge_works() {
        let mut t = during(CALM);
        t.down(1, vec2(4.0, 400.0), W);
        t.moved(1, vec2(30.0, 400.0));
        assert_eq!(t.push(), Vec2::ZERO, "a palm that rolls in moves nobody");
        t.moved(1, vec2(200.0, 400.0));
        assert!(t.push().x > 0.99);
        t.down(2, vec2(W - 8.0, 400.0), W);
        t.moved(2, vec2(W - 40.0, 400.0));
        assert_eq!(t.take_drag(), Vec2::ZERO);
        t.moved(2, vec2(W - 240.0, 400.0));
        assert_eq!(t.take_drag().x, -200.0);
    }

    #[test]
    fn hiding_ends_by_itself() {
        let grass = Situation { hide: true, ..CALM };
        let hidden = || {
            let mut t = during(grass);
            t.down(1, at(CONTEXT), W);
            assert_eq!(t.up(1, false), None);
            assert!(t.crouching());
            wait(&mut t, 0.3, &grass);
            t
        };
        let mut t = hidden();
        t.down(1, at(CONTEXT), W);
        t.up(1, false);
        assert!(!t.crouching(), "the same button stands her up");
        let mut t = hidden();
        wait(&mut t, 0.4, &CALM);
        assert!(t.crouching(), "a gap between two plants");
        wait(&mut t, 0.4, &CALM);
        assert!(!t.crouching());
        let mut t = hidden();
        t.down(1, at(JUMP), W);
        assert!(!t.crouching());
        let mut t = hidden();
        wait(
            &mut t,
            DT,
            &Situation {
                state: MoveState::Fall,
                ..grass
            },
        );
        assert!(!t.crouching());
    }

    #[test]
    fn the_fight_buttons_stay_a_moment() {
        let mut t = during(FIGHT);
        wait(&mut t, 2.0, &CALM);
        assert_eq!(t.down(1, at(ATTACK), W), Some(Press(Action::Fire)));
        t.up(1, false);
        wait(&mut t, 1.0, &CALM);
        assert_eq!(t.down(1, at(ATTACK), W), None);
    }
}
