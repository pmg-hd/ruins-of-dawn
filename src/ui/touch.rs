//! Touch controls: one table shared by the hit tests in `input` and the drawing code.
use super::{icons, paint::Painter, theme};
use crate::{
    input::{Action, TouchView},
    types::*,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Corner {
    BottomRight,
    TopRight,
}
#[derive(Clone, Copy, Debug)]
pub struct TouchButton {
    pub action: Action,
    pub corner: Corner,
    /// From the corner towards the inside of the screen, in virtual pixels.
    pub offset: Vec2,
    pub radius: f32,
    /// Sliding the finger also turns the camera.
    pub drags: bool,
}
const fn button(action: Action, x: f32, y: f32, radius: f32, drags: bool) -> TouchButton {
    TouchButton {
        action,
        corner: Corner::BottomRight,
        offset: Vec2::new(x, y),
        radius,
        drags,
    }
}
const fn top(action: Action, x: f32, y: f32, radius: f32) -> TouchButton {
    TouchButton {
        action,
        corner: Corner::TopRight,
        offset: Vec2::new(x, y),
        radius,
        drags: false,
    }
}

/// Order matters: it is the bit order of `TouchView::down`. The buttons sit on two arcs around the
/// resting place of the right thumb, the most used ones closest to it.
pub const BUTTONS: [TouchButton; 11] = [
    button(Action::Jump, 104.0, 108.0, 56.0, false),
    button(Action::Fire, 96.0, 250.0, 50.0, true),
    button(Action::Aim, 206.0, 206.0, 42.0, true),
    button(Action::Dodge, 244.0, 92.0, 46.0, false),
    button(Action::Melee, 330.0, 172.0, 40.0, false),
    button(Action::Grapple, 304.0, 280.0, 40.0, false),
    button(Action::Interact, 206.0, 330.0, 44.0, false),
    button(Action::Heal, 88.0, 366.0, 36.0, false),
    button(Action::Crouch, 356.0, 72.0, 34.0, false),
    top(Action::Pause, 52.0, 52.0, 30.0),
    top(Action::Lamp, 132.0, 52.0, 30.0),
];

/// A thumb landing left of this fraction of the screen moves Kaia.
pub const STICK_ZONE: f32 = 0.42;
pub const STICK_RADIUS: f32 = 78.0;
/// Fingers are imprecise: buttons accept touches slightly outside their circle.
const SLOP: f32 = 8.0;

/// Room for camera cut-outs and rounded corners, which only wide phone screens have.
pub fn safe_margin(width: f32) -> f32 {
    if width > 1330.0 { 48.0 } else { 16.0 }
}
/// Centre of a button on a screen of that virtual width.
pub fn center(b: &TouchButton, width: f32) -> Vec2 {
    let x = width - safe_margin(width) - b.offset.x;
    match b.corner {
        Corner::BottomRight => vec2(x, 720.0 - 12.0 - b.offset.y),
        Corner::TopRight => vec2(x, b.offset.y),
    }
}
/// Button under a finger; the closest one when two overlap.
pub fn hit(pos: Vec2, width: f32) -> Option<usize> {
    let distance = |b: &TouchButton| center(b, width).distance(pos) - b.radius;
    (0..BUTTONS.len())
        .filter(|&i| distance(&BUTTONS[i]) <= SLOP)
        .min_by(|&a, &b| distance(&BUTTONS[a]).total_cmp(&distance(&BUTTONS[b])))
}
/// Horizontal span between the resting stick and the action buttons, free for subtitles.
pub fn free_span(width: f32) -> (f32, f32) {
    let left = safe_margin(width) + 150.0 + STICK_RADIUS + 16.0;
    let reach = |b: &TouchButton| center(b, width).x - b.radius;
    let right = BUTTONS
        .iter()
        .filter(|b| b.offset.y < 300.0 && b.corner == Corner::BottomRight)
        .map(reach);
    (left, right.fold(width, f32::min) - 16.0)
}
/// Right end of the prompt: above the thumb's arcs and left of the topmost button.
pub fn prompt_corner(width: f32) -> Vec2 {
    let top = BUTTONS.iter().filter(|b| b.corner == Corner::BottomRight);
    let highest = top
        .max_by(|a, b| a.offset.y.total_cmp(&b.offset.y))
        .unwrap_or(&BUTTONS[0]);
    let c = center(highest, width);
    vec2(c.x - highest.radius - 16.0, c.y - 56.0)
}
/// Keeps the floating stick fully on screen.
pub fn clamp_stick(pos: Vec2) -> Vec2 {
    let margin = STICK_RADIUS + 22.0;
    vec2(pos.x.max(margin), pos.y.clamp(margin, 720.0 - margin))
}

/// What the controls should highlight right now.
#[derive(Clone, Copy, Debug, Default)]
pub struct Context {
    /// Something can be used, climbed or grappled.
    pub prompt: Option<Action>,
    pub medkits: u32,
}

pub fn draw(p: &mut Painter, view: &TouchView, ctx: &Context, time: f32) {
    draw_stick(p, view);
    let width = p.w;
    for (i, b) in BUTTONS.iter().enumerate() {
        let pressed = view.down & (1 << i) != 0;
        let suggested = ctx.prompt == Some(b.action);
        let useful = match b.action {
            Action::Interact | Action::Grapple => suggested,
            Action::Heal => ctx.medkits > 0,
            _ => true,
        };
        let c = center(b, width);
        if suggested {
            let pulse = 0.5 + 0.5 * (time * 4.0).sin();
            p.glow(
                c,
                Vec2::splat(b.radius * 1.9),
                theme::GOLD.with_w(0.30 + 0.25 * pulse),
            );
        }
        let alpha = if pressed || suggested {
            1.0
        } else if useful {
            0.8
        } else {
            0.38
        };
        p.with_alpha(alpha, |p| {
            icons::touch_button(p, c, b.radius, b.action, pressed)
        });
    }
}

fn draw_stick(p: &mut Painter, view: &TouchView) {
    let resting = vec2(safe_margin(p.w) + 150.0, 720.0 - 158.0);
    let (center, knob, alpha) = match view.stick {
        Some((c, k)) => (c, c + (k - c).clamp_length_max(STICK_RADIUS), 1.0),
        None => (resting, resting, 0.45),
    };
    p.with_alpha(alpha, |p| {
        p.disc(center, STICK_RADIUS, theme::NIGHT.with_w(0.22));
        p.ring(center, STICK_RADIUS, 1.6, theme::IVORY.with_w(0.45));
        for quarter in 0..4 {
            let dir = Vec2::from_angle(quarter as f32 * std::f32::consts::FRAC_PI_2);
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
