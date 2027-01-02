//! Touch controls: where the buttons are, when each one is there, and how they look.
//!
//! `Layout` is shared by `thumbs`, which turns fingers into presses, and by the drawing code. The minimal layout has
//! ten places that never move. Each one only appears while it is useful, see `wanted`.
use super::{
    hud, icons,
    paint::Painter,
    settings::StickView,
    text::{Align, sans},
    theme::{self, approach, ease_in_out, ramp},
};
use crate::{
    i18n::t,
    input::{Action, TouchView},
    player::HURT_FALL,
    types::*,
};
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Corner {
    BottomRight,
    TopRight,
    TopLeft,
}
/// One place of a layout.
#[derive(Clone, Copy, Debug)]
pub struct TouchButton {
    pub action: Action,
    pub corner: Corner,
    /// From the corner towards the inside of the screen, in virtual pixels.
    pub offset: Vec2,
    pub radius: f32,
    /// How far a finger that holds the button slides before it also turns the camera; `None` = never.
    pub slack: Option<f32>,
}
const fn button(action: Action, x: f32, y: f32, radius: f32, slack: Option<f32>) -> TouchButton {
    TouchButton {
        action,
        corner: Corner::BottomRight,
        offset: Vec2::new(x, y),
        radius,
        slack,
    }
}
const fn top(action: Action, corner: Corner, x: f32, y: f32, radius: f32) -> TouchButton {
    TouchButton {
        action,
        corner,
        offset: Vec2::new(x, y),
        radius,
        slack: None,
    }
}

/// Every action has its own button, always on screen.
pub const FULL: [TouchButton; 15] = [
    button(Action::Jump, 104.0, 108.0, 56.0, None),
    button(Action::Fire, 96.0, 250.0, 50.0, Some(0.0)),
    button(Action::Aim, 308.0, 384.0, 42.0, Some(0.0)),
    button(Action::Dodge, 244.0, 92.0, 46.0, None),
    button(Action::Melee, 330.0, 172.0, 40.0, None),
    button(Action::Grapple, 304.0, 280.0, 40.0, None),
    button(Action::Interact, 206.0, 330.0, 44.0, None),
    button(Action::Heal, 88.0, 366.0, 36.0, None),
    button(Action::Crouch, 88.0, 441.0, 34.0, None),
    button(Action::SwapWeapon, 182.0, 420.0, 34.0, None),
    top(Action::Pause, Corner::TopRight, 52.0, 52.0, 30.0),
    top(Action::Lamp, Corner::TopRight, 132.0, 52.0, 30.0),
    button(Action::Guard, 206.0, 206.0, 42.0, None),
    button(Action::Slide, 356.0, 72.0, 39.0, None),
    button(Action::Kick, 404.0, 236.0, 40.0, None),
];
/// Order: `JUMP`, `DODGE`, `ATTACK`, `CONTEXT`, `HEAL`, `GAUGE`, `PAUSE`, `SWAP`, `GUARD`, `SWEEP`, `KICK`.
pub const MINIMAL: [TouchButton; 11] = [
    button(Action::Jump, 112.0, 112.0, 62.0, Some(14.0)),
    button(Action::Dodge, 262.0, 88.0, 50.0, Some(14.0)),
    button(Action::Fire, 96.0, 268.0, 56.0, Some(0.0)),
    button(Action::Interact, 240.0, 240.0, 48.0, Some(SLIDE)),
    button(Action::Heal, 96.0, 412.0, 40.0, Some(SLIDE)),
    // The health gauge of the HUD.
    top(Action::Heal, Corner::TopLeft, 58.0, 64.0, 44.0),
    top(Action::Pause, Corner::TopRight, 52.0, 52.0, 36.0),
    button(Action::SwapWeapon, 330.0, 344.0, 36.0, Some(SLIDE)),
    button(Action::Guard, 358.0, 228.0, 44.0, None),
    button(Action::Slide, 378.0, 92.0, 41.0, None),
    button(Action::Kick, 212.0, 362.0, 42.0, None),
];
pub const JUMP: usize = 0;
pub const DODGE: usize = 1;
pub const ATTACK: usize = 2;
pub const CONTEXT: usize = 3;
pub const HEAL: usize = 4;
pub const GAUGE: usize = 5;
pub const PAUSE: usize = 6;
pub const SWAP: usize = 7;
pub const GUARD: usize = 8;
pub const SWEEP: usize = 9;
pub const KICK: usize = 10;
pub const SLOTS: usize = FULL.len();

/// A thumb landing left of this fraction of the screen moves Kaia.
pub const STICK_ZONE: f32 = 0.42;
pub const STICK_RADIUS: f32 = 78.0;
/// Fingers are imprecise: buttons accept touches slightly outside their circle.
const SLOP: f32 = 8.0;
/// A place stays empty this long before it offers something else, so that a thumb on its way presses what it saw.
pub const SETTLE: f32 = 0.18;
/// From here on a slide is a camera drag and no longer a tap.
pub const SLIDE: f32 = 24.0;
/// Seconds that a new button shows its name.
const NAMED: f32 = 2.5;
/// Below this Kaia is offered a medkit; each one gives back a half.
const HEAL_BELOW: f32 = 0.55;

/// The buttons as the player wants them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    /// All the buttons of `FULL`, always.
    pub full: bool,
    /// Relative to the tables. The buttons grow away from their corner, so that they keep apart.
    pub size: f32,
}
impl Default for Layout {
    fn default() -> Self {
        Self {
            full: false,
            size: 1.0,
        }
    }
}
impl Layout {
    pub fn table(self) -> impl ExactSizeIterator<Item = TouchButton> {
        let table: &[TouchButton] = if self.full { &FULL } else { &MINIMAL };
        table.iter().map(move |b| self.sized(b))
    }
    /// Except for the gauge, which belongs to the HUD.
    fn sized(self, b: &TouchButton) -> TouchButton {
        let size = if b.corner == Corner::TopLeft {
            1.0
        } else {
            self.size
        };
        TouchButton {
            offset: b.offset * size,
            radius: b.radius * size,
            ..*b
        }
    }
    pub fn slack(self, at: usize) -> Option<f32> {
        self.table().nth(at).and_then(|b| b.slack)
    }
    /// Button under a finger, among those that are there; the closest one when two overlap.
    pub fn hit(self, pos: Vec2, width: f32, buttons: &Buttons) -> Option<usize> {
        let ready = |i: usize| buttons[i].now.is_some_and(|n| self.full || n.age >= SETTLE);
        let distances = self
            .table()
            .map(|b| center(&b, width).distance(pos) - b.radius);
        distances
            .enumerate()
            .filter(|&(i, d)| ready(i) && d <= SLOP)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }
    /// Horizontal span between the resting stick and the action buttons, free for subtitles.
    pub fn free_span(self, width: f32) -> (f32, f32) {
        let left = safe_margin(width) + 150.0 + STICK_RADIUS + 16.0;
        let right = self
            .table()
            .filter(|b| b.offset.y < 300.0 && b.corner == Corner::BottomRight)
            .map(|b| center(&b, width).x - b.radius);
        (left, right.fold(width, f32::min) - 16.0)
    }
    /// Where the buttons of the top right corner begin.
    pub fn top_span(self, width: f32) -> f32 {
        let top = self.table().filter(|b| b.corner == Corner::TopRight);
        top.map(|b| center(&b, width).x - b.radius)
            .fold(width, f32::min)
    }
    /// Right end of the prompt in the full layout: above the thumb's arcs and left of the topmost button.
    pub fn prompt_corner(self, width: f32) -> Vec2 {
        let top = FULL.iter().filter(|b| b.corner == Corner::BottomRight);
        let highest = top.max_by(|a, b| a.offset.y.total_cmp(&b.offset.y));
        let highest = self.sized(highest.unwrap_or(&FULL[0]));
        let c = center(&highest, width);
        vec2(c.x - highest.radius - 16.0, c.y - 56.0)
    }
    /// Middle of the label over the jump button of the minimal layout.
    pub fn jump_label(self, width: f32) -> Vec2 {
        let jump = self.sized(&MINIMAL[JUMP]);
        center(&jump, width) - vec2(0.0, jump.radius + 28.0)
    }
}
/// Room for camera cut-outs and rounded corners, which only wide phone screens have.
pub fn safe_margin(width: f32) -> f32 {
    if width > 1330.0 { 48.0 } else { 16.0 }
}
/// Centre of a button on a screen of that virtual width.
pub fn center(b: &TouchButton, width: f32) -> Vec2 {
    let margin = safe_margin(width);
    let right = width - margin - b.offset.x;
    match b.corner {
        Corner::BottomRight => vec2(right, 720.0 - 12.0 - b.offset.y),
        Corner::TopRight => vec2(right, b.offset.y),
        Corner::TopLeft => vec2(margin + b.offset.x, b.offset.y),
    }
}

// ---------- When each button is there ----------

/// What a button does when pressed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Does {
    Press(Action),
    /// A tap punches an enemy at hand; anything else aims and fires.
    Attack,
    /// Lets the full focus loose.
    Burst,
    /// Fists and feet at once: the finisher.
    Finish,
    /// Crouches in the tall grass, or stands up again.
    Crouch,
    /// Lets go of whatever she hangs from. For the game this is a dodge, but here it waits for the finger to lift.
    Drop,
}
/// What a place offers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Want {
    pub does: Does,
    pub icon: Action,
    /// i18n key of its name.
    pub label: Option<&'static str>,
}
#[derive(Clone, Copy, Debug)]
pub struct Shown {
    pub want: Want,
    /// Seconds since it appeared, or since it left.
    pub age: f32,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Slot {
    pub now: Option<Shown>,
    /// What was there before, while it fades out.
    pub gone: Option<Shown>,
    pub down: bool,
}
impl Slot {
    pub fn update(&mut self, dt: f32, want: Option<Want>) {
        if want == self.now.map(|n| n.want) {
            [&mut self.now, &mut self.gone]
                .into_iter()
                .flatten()
                .for_each(|s| s.age += dt);
        } else {
            self.gone = self.now.map(|n| Shown { age: 0.0, ..n });
            self.now = want.map(|want| Shown { want, age: 0.0 });
        }
    }
}
/// In the order of `Layout::table`; the minimal layout leaves the last ones empty.
pub type Buttons = [Slot; SLOTS];

/// What the buttons need to know about this frame, see `Game::situation`.
#[derive(Clone, Copy, Debug)]
pub struct Situation {
    pub layout: Layout,
    pub state: MoveState,
    pub prompt: Option<&'static str>,
    /// The rope could be thrown right now.
    pub grapple: bool,
    /// In a fight the hook would bring somebody over, or it needs some time until it can again.
    pub prey: bool,
    pub recharging: bool,
    pub burst: bool,
    /// She stands in grass that is tall enough to hide in.
    pub hide: bool,
    pub fight: bool,
    /// A punch would land.
    pub near: bool,
    /// The hit counter has earned her the finisher.
    pub finish: bool,
    pub hard_landing: bool,
    /// Metres from her feet to the floor below.
    pub floor: f32,
    pub hp: f32,
    pub medkits: u32,
    pub arms: Arsenal,
}

/// The full layout, where nothing ever changes.
pub fn everything() -> [Option<Want>; SLOTS] {
    FULL.map(|b| Some(press(b.action, None)))
}
fn press(action: Action, label: Option<&'static str>) -> Want {
    Want {
        does: Does::Press(action),
        icon: action,
        label,
    }
}

/// The buttons of the minimal layout that help right now, in the order of `MINIMAL`.
/// `crouched`: a tap on the context button made her crouch.
pub fn wanted(s: &Situation, crouched: bool, moving: bool) -> [Option<Want>; SLOTS] {
    use MoveState::*;
    let mut out = [None; SLOTS];
    out[JUMP] = Some(press(Action::Jump, None));
    out[PAUSE] = Some(press(Action::Pause, None));
    // While she slips any tap on the right side holds on: nothing may distract from it.
    if matches!(s.state, LedgeSlip | Dead | Victory | Lounge) {
        // In bed she can also turn over or go to sleep.
        if s.state == Lounge && let Some(turn @ ("home.ontofront" | "home.ontoback")) = s.prompt {
            out[CONTEXT] = Some(press(Action::Interact, Some(turn)));
            out[DODGE] = Some(press(Action::Crouch, Some("home.sleep")));
        }
        return out;
    }
    if s.state == Swim {
        out[JUMP] = Some(press(Action::Jump, Some("ui.touch.surface")));
        out[DODGE] = Some(press(Action::Crouch, Some("ui.touch.dive")));
    }
    let hands_free = matches!(
        s.state,
        Ground | Jump | Fall | Land | HardLand | Dodge | Melee | Haul | Hurt | Guard | Cover | Slide | AirKick
    );
    let holding = matches!(s.state, LedgeHang | LedgeShimmy | WallClimb | PoleSwing | GrappleSwing);
    if s.prompt == Some("prompt.lower") {
        out[SWEEP] = Some(press(Action::Slide, Some("prompt.lower")));
    } else if (moving || s.fight) && matches!(s.state, Ground | Land | Slide | Guard | Cover | Melee) {
        out[SWEEP] = Some(press(Action::Slide, Some("ui.touch.slide")));
    }
    if hands_free && s.fight {
        out[GUARD] = Some(press(Action::Guard, Some("ui.touch.guard")));
        out[ATTACK] = Some(Want {
            does: Does::Attack,
            icon: Action::Fire,
            label: Some("ui.touch.attack"),
        });
        out[KICK] = Some(press(Action::Kick, Some("ui.touch.kick")));
    }
    if hands_free && (s.fight || s.hard_landing) {
        out[DODGE] = Some(press(Action::Dodge, Some("ui.touch.dodge")));
    } else if holding && s.floor < HURT_FALL {
        out[DODGE] = Some(Want {
            does: Does::Drop,
            icon: Action::Crouch,
            label: Some("ui.touch.drop"),
        });
    }
    if hands_free && s.fight && s.arms.blunderbuss {
        // It shows what she would take out.
        out[SWAP] = Some(Want {
            does: Does::Press(Action::SwapWeapon),
            icon: other_weapon(s.arms.weapon),
            label: Some("ui.touch.swap"),
        });
    }
    out[CONTEXT] = context(s, crouched);
    if s.medkits > 0 && s.hp < 1.0 {
        out[GAUGE] = Some(press(Action::Heal, None));
        if s.hp <= HEAL_BELOW {
            out[HEAL] = Some(press(Action::Heal, Some("ui.touch.heal")));
        }
    }
    out
}
fn other_weapon(now: Weapon) -> Action {
    match now {
        Weapon::Pistols => Action::SecondWeapon,
        Weapon::Blunderbuss => Action::FirstWeapon,
    }
}
/// The one thing that the context button offers, the most pressing first.
fn context(s: &Situation, crouched: bool) -> Option<Want> {
    let on_foot = matches!(s.state, MoveState::Ground | MoveState::Land);
    let prompt = s.prompt.map(|key| (hud::thumb_action(key), key));
    match prompt {
        Some((Action::Grapple, key)) if key != "prompt.grapple" => {
            return Some(press(Action::Grapple, Some(key)));
        }
        Some((Action::Interact, key)) => return Some(press(Action::Interact, Some(key))),
        _ => {}
    }
    if s.finish && s.fight {
        return Some(Want { does: Does::Finish, icon: Action::Kick, label: Some("prompt.finisher") });
    }
    // Soon gone again, and she needs seconds until the next one. What follows has time until then.
    if s.prey && !s.grapple {
        return Some(press(Action::Grapple, Some("combat.prompt_pull")));
    }
    if s.burst && s.fight {
        return Some(Want {
            does: Does::Burst,
            icon: Action::Melee,
            label: Some("prompt.focus"),
        });
    }
    if on_foot && s.hide {
        return Some(Want {
            does: Does::Crouch,
            icon: Action::Crouch,
            label: Some(if crouched {
                "prompt.stand"
            } else {
                "prompt.hide"
            }),
        });
    }
    if s.grapple {
        return Some(press(Action::Grapple, Some("prompt.grapple")));
    }
    // Without a name: it fills up again before it is offered.
    (s.recharging && s.fight).then(|| press(Action::Grapple, None))
}

// ---------- Drawing ----------

/// What the drawing needs besides the buttons.
pub struct Context {
    /// Control of the current prompt.
    pub prompt: Option<Action>,
    pub medkits: u32,
    pub arms: Arsenal,
    /// Of the buttons, 0..1.
    pub opacity: f32,
    pub stick: StickView,
    /// The player has already moved with the thumb and needs no lesson.
    pub stick_known: bool,
    pub sprint: bool,
    pub slide_recharge: Option<f32>,
    pub hook_recharge: Option<f32>,
    /// The hook would bring somebody over.
    pub prey: bool,
    pub parry: bool,
}

/// Eased highlights.
#[derive(Default)]
pub struct Glow {
    /// Per button: the interface is talking about it.
    named: [f32; SLOTS],
    kick: f32,
}
impl Glow {
    /// `prompt` as in `Context`; `hinted` tells whether the hint on screen talks about a control.
    pub fn update(
        &mut self,
        dt: f32,
        view: &TouchView,
        prompt: Option<Action>,
        hinted: impl Fn(Action) -> bool,
    ) {
        for (i, b) in view.layout.table().enumerate() {
            let icon = view.buttons[i].now.map_or(b.action, |n| n.want.icon);
            let named = hinted(icon) || (i == JUMP && prompt == Some(Action::Jump));
            approach(&mut self.named[i], if named { 1.0 } else { 0.0 }, 12.0, dt);
        }
        approach(&mut self.kick, if view.near { 1.0 } else { 0.0 }, 18.0, dt);
    }
}

pub fn draw(p: &mut Painter, view: &TouchView, ctx: &Context, glow: &Glow, time: f32) {
    draw_stick(p, view, ctx, time);
    p.with_alpha(ctx.opacity, |p| {
        if view.layout.full {
            draw_all(p, view, ctx, time);
        } else {
            draw_useful(p, view, glow, ctx, time);
        }
    });
}

fn halo(p: &mut Painter, c: Vec2, radius: f32, strength: f32, time: f32) {
    let pulse = 0.5 + 0.5 * (time * 4.0).sin();
    let alpha = (0.30 + 0.25 * pulse) * strength;
    if alpha > 0.01 {
        p.glow(c, Vec2::splat(radius * 1.9), theme::GOLD.with_w(alpha));
    }
}

fn draw_all(p: &mut Painter, view: &TouchView, ctx: &Context, time: f32) {
    let width = p.w;
    for (i, b) in view.layout.table().enumerate() {
        if b.action == Action::SwapWeapon && !ctx.arms.blunderbuss {
            continue;
        }
        let icon = if b.action == Action::SwapWeapon { other_weapon(ctx.arms.weapon) } else { b.action };
        let pressed = view.buttons[i].down;
        let suggested = ctx.prompt == Some(b.action) || b.action == Action::Guard && ctx.parry || b.action == Action::Grapple && ctx.prey;
        let useful = match b.action {
            Action::Interact | Action::Grapple => suggested,
            Action::Heal => ctx.medkits > 0,
            Action::Slide => ctx.slide_recharge.is_none(),
            _ => true,
        };
        let c = center(&b, width);
        if suggested {
            halo(p, c, b.radius, 1.0, time);
        }
        let alpha = if pressed || suggested {
            1.0
        } else if useful {
            0.8
        } else {
            0.38
        };
        p.with_alpha(alpha, |p| {
            icons::touch_button(p, c, b.radius, icon, pressed)
        });
        match b.action {
            Action::Slide => recharge_ring(p, c, b.radius, ctx.slide_recharge),
            Action::Grapple => recharge_ring(p, c, b.radius, ctx.hook_recharge),
            _ => {}
        }
    }
}

/// Fills up like a clock.
fn recharge_ring(p: &mut Painter, c: Vec2, radius: f32, progress: Option<f32>) {
    let Some(progress) = progress else { return };
    let start = -TAU * 0.25;
    p.ring(c, radius + 3.0, 5.0, theme::ABYSS.with_w(0.65));
    p.arc(c, radius + 3.0, start, start + TAU * progress, 3.5, |_| theme::GOLD_BRIGHT);
}

fn draw_useful(p: &mut Painter, view: &TouchView, glow: &Glow, ctx: &Context, time: f32) {
    let width = p.w;
    for (i, b) in view.layout.table().enumerate() {
        let (slot, c) = (&view.buttons[i], center(&b, width));
        let named = glow.named[i];
        if let Some(old) = slot.gone.filter(|g| g.age < 0.15) {
            let fade = ease_in_out(1.0 - old.age / 0.15);
            p.with_alpha(fade * resting(i, 0.0), |p| face(p, i, &b, c, &old, false));
        }
        let Some(now) = slot.now else { continue };
        let show = ease_in_out(ramp(now.age, 0.05, SETTLE - 0.03));
        // The hook that is not ready yet has no name.
        let waits = i == CONTEXT && now.want.label.is_none();
        let suggested = if i == CONTEXT && !waits || i == GUARD && ctx.parry { 1.0 } else { named };
        halo(p, c, b.radius, suggested * show, time);
        let alpha = if slot.down { 1.0 } else if waits || i == SWEEP && ctx.slide_recharge.is_some() { 0.38 } else { resting(i, named) };
        p.with_alpha(show * alpha, |p| face(p, i, &b, c, &now, slot.down));
        if i == SWEEP {
            p.with_alpha(show, |p| recharge_ring(p, c, b.radius, ctx.slide_recharge));
        }
        if waits {
            p.with_alpha(show, |p| recharge_ring(p, c, b.radius, ctx.hook_recharge));
        }
        if i == ATTACK {
            p.with_alpha(show * glow.kick, |p| kick_badge(p, &b, c));
        }
    }
}
/// Opacity of an untouched button of the minimal layout.
fn resting(slot: usize, named: f32) -> f32 {
    match slot {
        JUMP => 0.6 + 0.35 * named,
        PAUSE => 0.6,
        CONTEXT => 0.95,
        _ => 0.8 + 0.2 * named,
    }
}
/// A button with its name.
fn face(p: &mut Painter, slot: usize, b: &TouchButton, c: Vec2, s: &Shown, down: bool) {
    // A faint shadow keeps the ivory lines readable over sunlit stone.
    if slot != GAUGE && slot != PAUSE {
        p.glow(c, Vec2::splat(b.radius * 1.45), theme::ABYSS.with_w(0.45));
    }
    match slot {
        GAUGE => return,
        PAUSE => return pause_mark(p, c),
        _ if matches!(s.want.does, Does::Burst | Does::Finish) => icons::burst_button(p, c, b.radius, down),
        _ => icons::touch_button(p, c, b.radius, s.want.icon, down),
    }
    let Some(label) = s.want.label else { return };
    if slot == CONTEXT {
        // Leave room on the left for the bracer icon.
        let (max, at) = (182.0, c + vec2(-22.0, -b.radius - 26.0));
        return hud::pill(p, None, t(label), (at, Align::Right), (max, 44.0));
    }
    // Nobody would guess what this one does in bed.
    let known = if label == "home.sleep" { 0.0 } else { ramp(s.age, NAMED - 0.4, 0.4) };
    p.with_alpha(1.0 - known, |p| {
        let (text, at) = (t(label), c - vec2(0.0, b.radius + 18.0));
        let style = sans(18.0).shadow(0.9);
        let style = style.fit(p.fonts, text, b.radius * 2.0 + 24.0);
        let reach = vec2(p.fonts.width(&style, text) * 0.5 + 24.0, 24.0);
        // Twice, because pale stone in the sun needs it.
        for _ in 0..2 {
            p.glow(at, reach, theme::ABYSS.with_w(0.75));
        }
        p.text(at, Align::Center, &style, text);
    });
}
fn pause_mark(p: &mut Painter, c: Vec2) {
    p.glow(c, Vec2::splat(40.0), theme::ABYSS.with_w(0.6));
    for x in [-6.0, 6.0] {
        p.capsule(c + vec2(x, -10.0), c + vec2(x, 10.0), 5.0, theme::IVORY);
    }
}
/// Shows that a tap would punch.
fn kick_badge(p: &mut Painter, b: &TouchButton, c: Vec2) {
    let at = c + Vec2::from_angle(-TAU * 0.375) * b.radius;
    p.glow(at, Vec2::splat(32.0), theme::GOLD.with_w(0.4));
    icons::touch_button(p, at, 19.0, Action::Melee, false);
}

/// Keeps the drawn stick fully on screen, wherever the thumb landed.
fn on_screen(pos: Vec2) -> Vec2 {
    let margin = STICK_RADIUS + 22.0;
    vec2(pos.x.max(margin), pos.y.clamp(margin, 720.0 - margin))
}
fn draw_stick(p: &mut Painter, view: &TouchView, ctx: &Context, time: f32) {
    let rest = vec2(safe_margin(p.w) + 150.0, 720.0 - 158.0);
    let held = view.stick.map(|(center, thumb)| {
        let c = on_screen(center);
        (c, c + (thumb - center).clamp_length_max(STICK_RADIUS))
    });
    match (ctx.stick, held) {
        (StickView::Always, Some((c, knob))) => stick(p, c, knob, 1.0),
        (StickView::Always, None) => stick(p, rest, rest, 0.45),
        (StickView::WhenTouched, Some((c, knob))) => stick(p, c, knob, 0.7),
        _ if ctx.stick_known => {}
        // The first time a ghost of the stick shows where the thumb goes and what it does.
        (_, Some((c, knob))) => stick(p, c, knob, 0.45),
        (_, None) => {
            let slide = 0.5 - 0.5 * (time * TAU / 2.0).cos();
            stick(p, rest, rest - vec2(0.0, 40.0 * slide), 0.4);
        }
    }
    if ctx.sprint && let Some((center, knob)) = held && center.distance(knob) > STICK_RADIUS * 0.6 {
        // The thumb hides the knob. Two small marks just ahead confirm sprint.
        let dir = (knob - center).normalize();
        let wing = dir.perp() * 10.0;
        p.with_alpha(ctx.opacity, |p| {
            for offset in [37.0, 46.0] {
                let tip = knob + dir * offset;
                let tail = tip - dir * 6.0;
                for side in [-wing, wing] {
                    p.capsule(tail + side, tip, 6.0, theme::NIGHT.with_w(0.72));
                    p.capsule(tail + side, tip, 3.2, theme::GOLD_BRIGHT);
                }
            }
        });
    }
}
fn stick(p: &mut Painter, center: Vec2, knob: Vec2, alpha: f32) {
    p.with_alpha(alpha, |p| {
        p.disc(center, STICK_RADIUS, theme::NIGHT.with_w(0.22));
        p.ring(center, STICK_RADIUS, 1.6, theme::IVORY.with_w(0.45));
        for quarter in 0..4 {
            let dir = Vec2::from_angle(quarter as f32 * TAU / 4.0);
            p.star(
                center + dir * (STICK_RADIUS - 13.0),
                6.0,
                0.0,
                theme::IVORY.with_w(0.6),
            );
        }
        p.glow(knob, Vec2::splat(46.0), theme::NIGHT.with_w(0.35));
        p.disc(knob, 29.0, theme::IVORY.with_w(0.82));
        p.ring(knob, 24.0, 1.2, theme::GOLD_DEEP.with_w(0.7));
    });
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use MoveState::*;

    const SOME: Layout = Layout {
        full: false,
        size: 1.0,
    };
    /// With all the buttons of the full layout.
    pub const ALL: Layout = Layout {
        full: true,
        size: 1.0,
    };
    /// Walking around with nothing to do.
    pub const CALM: Situation = Situation {
        layout: SOME,
        state: Ground,
        prompt: None,
        grapple: false,
        prey: false,
        recharging: false,
        burst: false,
        hide: false,
        fight: false,
        near: false,
        finish: false,
        hard_landing: false,
        floor: 0.0,
        hp: 1.0,
        medkits: 2,
        arms: Arsenal { weapon: Weapon::Pistols, blunderbuss: false, loads: 0 },
    };
    const STATES: [MoveState; 24] = [
        Lounge,
        Slide,
        Guard,
        AirKick,
        Ground,
        Jump,
        Fall,
        Land,
        HardLand,
        Dodge,
        LedgeHang,
        LedgeShimmy,
        LedgeClimb,
        LedgeSlip,
        WallClimb,
        PoleSwing,
        GrappleSwing,
        Push,
        Interact,
        Melee,
        Haul,
        Hurt,
        Dead,
        Victory,
    ];

    fn on(s: &Situation) -> Vec<usize> {
        let w = wanted(s, false, false);
        (0..SLOTS).filter(|&i| w[i].is_some()).collect()
    }

    #[test]
    fn a_calm_walk_needs_one_button() {
        assert_eq!(on(&CALM), [JUMP, PAUSE]);
        let hurt = Situation { hp: 0.9, ..CALM };
        assert_eq!(on(&hurt), [JUMP, GAUGE, PAUSE]);
        assert_eq!(on(&Situation { medkits: 0, ..hurt }), [JUMP, PAUSE]);
        assert_eq!(
            on(&Situation { hp: 0.5, ..CALM }),
            [JUMP, HEAL, GAUGE, PAUSE]
        );
    }

    #[test]
    fn every_state_shows_only_what_works_in_it() {
        for state in STATES {
            let calm = Situation {
                state,
                floor: 2.0,
                ..CALM
            };
            let fight = Situation {
                fight: true,
                ..calm
            };
            let free = matches!(
                state,
                Ground | Jump | Fall | Land | HardLand | Dodge | Melee | Haul | Hurt | Guard | Cover | Slide | AirKick
            );
            let holding = matches!(state, LedgeHang | LedgeShimmy | WallClimb | PoleSwing | GrappleSwing);
            assert_eq!(on(&calm).contains(&DODGE), holding, "{state:?}");
            assert_eq!(on(&fight).contains(&ATTACK), free, "{state:?}");
            assert_eq!(on(&fight).contains(&DODGE), free || holding, "{state:?}");
            for fight in [false, true] {
                let all = Situation {
                    fight,
                    hp: 0.2,
                    burst: true,
                    grapple: true,
                    hide: true,
                    ..calm
                };
                let drawn = on(&all).into_iter().filter(|i| ![GAUGE, PAUSE].contains(i));
                // A dedicated parry must remain available even when focus is full.
                assert_eq!(on(&all).contains(&GUARD), free && fight, "{state:?}");
                let can_slide = matches!(state, Ground | Land | Slide | Guard | Cover | Melee);
                assert_eq!(on(&all).contains(&SWEEP), can_slide && fight, "{state:?}");
                assert_eq!(wanted(&all, false, true)[SWEEP].is_some(), can_slide, "{state:?}");
                assert!(drawn.count() <= 5 + 2 * usize::from(fight) + usize::from(fight && can_slide), "{state:?}");
                assert!(on(&all).contains(&JUMP) && on(&all).contains(&PAUSE));
            }
        }
        let slip = Situation {
            state: LedgeSlip,
            hp: 0.2,
            fight: true,
            grapple: true,
            ..CALM
        };
        assert_eq!(on(&slip), [JUMP, PAUSE]);
    }

    #[test]
    fn letting_go_needs_a_floor() {
        let hang = |floor| {
            on(&Situation {
                state: LedgeHang,
                floor,
                ..CALM
            })
            .contains(&DODGE)
        };
        assert!(hang(1.0) && hang(5.4) && !hang(5.6) && !hang(40.0));
        let rope = Situation {
            state: GrappleSwing,
            floor: 1.0,
            ..CALM
        };
        assert!(on(&rope).contains(&DODGE));
        let landing = Situation {
            state: Fall,
            hard_landing: true,
            floor: 3.0,
            ..CALM
        };
        assert_eq!(on(&landing), [JUMP, DODGE, PAUSE]);
    }

    #[test]
    fn the_context_button_offers_the_most_pressing_thing() {
        let mut s = Situation {
            prompt: Some("combat.prompt_yank"),
            burst: true,
            fight: true,
            hide: true,
            grapple: true,
            ..CALM
        };
        let offer = |s: &Situation| wanted(s, false, false)[CONTEXT].map(|w| (w.does, w.label));
        let does = |s: &Situation| offer(s).map(|o| o.0);
        assert_eq!(does(&s), Some(Does::Press(Action::Grapple)));
        for key in [
            "prompt.release_block",
            "prompt.lever",
            "prompt.chest",
            "prompt.push",
        ] {
            s.prompt = Some(key);
            assert_eq!(offer(&s), Some((Does::Press(Action::Interact), Some(key))));
        }
        for key in [
            "prompt.climb",
            "prompt.launch",
            "prompt.release_rope",
            "prompt.recover",
        ] {
            s.prompt = Some(key);
            assert_eq!(hud::thumb_action(key), Action::Jump);
            assert_eq!(does(&s), Some(Does::Burst), "{key} belongs to Jump");
        }
        s.prompt = Some("prompt.grapple");
        assert_eq!(does(&s), Some(Does::Burst));
        s.burst = false;
        assert_eq!(offer(&s), Some((Does::Crouch, Some("prompt.hide"))));
        let up = wanted(&s, true, false)[CONTEXT].and_then(|w| w.label);
        assert_eq!(up, Some("prompt.stand"));
        s.hide = false;
        assert_eq!(does(&s), Some(Does::Press(Action::Grapple)));
        s.grapple = false;
        assert_eq!(does(&s), None, "a ring that cannot be reached is no offer");
        // Somebody whom the hook would bring over does not wait, and afterwards there is time for the rest.
        let pull = Some((Does::Press(Action::Grapple), Some("combat.prompt_pull")));
        (s.burst, s.hide, s.prey) = (true, true, true);
        assert_eq!(offer(&s), pull);
        s.finish = true;
        assert_eq!(does(&s), Some(Does::Finish));
        (s.finish, s.prey, s.recharging) = (false, false, true);
        assert_eq!(does(&s), Some(Does::Burst));
        (s.burst, s.hide) = (false, false);
        assert_eq!(offer(&s), Some((Does::Press(Action::Grapple), None)));
        s.fight = false;
        assert_eq!(does(&s), None);
    }

    #[test]
    fn buttons_stay_apart_and_on_screen() {
        use crate::ui::settings::TOUCH_SIZE;
        for width in [960.0, 1280.0, 1560.0, 1680.0] {
            for (full, size) in [false, true]
                .into_iter()
                .flat_map(|f| [TOUCH_SIZE.0, 1.0, TOUCH_SIZE.1].map(|s| (f, s)))
            {
                let table: Vec<_> = Layout { full, size }.table().collect();
                for (i, a) in table.iter().enumerate() {
                    let (c, r) = (center(a, width), a.radius);
                    let at = format!("{:?} x{size} at {width}", a.action);
                    let inside =
                        c.x - r >= 0.0 && c.x + r <= width && c.y - r >= 0.0 && c.y + r <= 720.0;
                    assert!(inside, "{at}");
                    let free = full || i == GAUGE || c.x - r - SLOP > width * STICK_ZONE;
                    assert!(free, "{at} covers the stick");
                    for b in &table[i + 1..] {
                        let gap = c.distance(center(b, width)) - r - b.radius;
                        let least = if full { 0.0 } else { 16.0 };
                        assert!(gap > least, "{at} and {:?}: {gap}", b.action);
                    }
                }
            }
        }
    }

    #[test]
    fn a_place_is_empty_before_it_changes() {
        let mut b = Buttons::default();
        let at = center(&MINIMAL[CONTEXT], 1560.0);
        let offer = |key| Some(press(Action::Interact, Some(key)));
        let ready = |b: &Buttons| SOME.hit(at, 1560.0, b) == Some(CONTEXT);
        b[CONTEXT].update(0.1, offer("prompt.push"));
        assert!(!ready(&b));
        b[CONTEXT].update(0.2, offer("prompt.push"));
        assert!(ready(&b));
        b[CONTEXT].update(0.016, offer("prompt.lever"));
        assert!(!ready(&b) && b[CONTEXT].gone.is_some());
        b[CONTEXT].update(0.2, offer("prompt.lever"));
        assert!(ready(&b));
        b[CONTEXT].update(0.016, None);
        assert!(!ready(&b));
    }
}
