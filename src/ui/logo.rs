//! Animated title: a small first line, the last word in large letters and a rising sun behind it.
use super::{
    font::Face,
    paint::{Painter, Rect},
    text::{Align, Style, display},
    theme::{self, ease_in_out, ease_out, ramp},
};
use crate::types::*;
use std::f32::consts::PI;

/// Tip of the longest rays, in sun radii.
const RAY_REACH: f32 = 1.3;
const LETTER_DELAY: f32 = 0.11;
/// Time between two glints.
const GLINT_PERIOD: f32 = 7.0;
/// Seconds until every part is in place.
pub const DURATION: f32 = 2.2;

/// Draws the logo centred on `c`, at most `max` wide. `age` drives the animation.
pub fn draw(p: &mut Painter, c: Vec2, max: f32, title: &str, age: f32) {
    let title = title.to_uppercase();
    let (small, big) = title.rsplit_once(' ').unwrap_or(("", &title));
    let big_style = display(132.0).tracking(0.05).fit(p.fonts, big, max);
    let k = big_style.size / 132.0;
    let baseline = vec2(c.x, c.y + 62.0 * k);
    // The sun passes outside both ends of the first line, unless that would push it off the screen.
    let (sun_center, rise, gap) = (baseline - vec2(0.0, 48.0 * k), 84.0 * k, 24.0 * k);
    let small_style = display(34.0 * k.max(0.8)).tracking(0.30);
    let wanted = (p.fonts.width(&small_style, small) * 0.5 + gap).hypot(rise);
    let radius = wanted.min((sun_center.y - 12.0) / RAY_REACH);
    let inside = 2.0 * ((radius * radius - rise * rise).max(0.0).sqrt() - gap);
    let small_style = small_style.fit(p.fonts, small, inside.max(max * 0.4));

    let glow = ease_out(ramp(age, 0.0, 1.2));
    p.glow(
        c + vec2(0.0, 10.0),
        vec2(max * 0.95, 300.0 * k),
        theme::ABYSS.with_w(0.6 * glow),
    );
    sun(p, sun_center, radius, age);
    letters(p, baseline, &big_style, big, age);

    let intro = ease_out(ramp(age, 0.9, 0.8));
    p.with_alpha(intro, |p| {
        let y = c.y - 66.0 * k - (1.0 - intro) * 10.0;
        p.text(vec2(c.x, y), Align::Center, &small_style.shadow(0.8), small);
    });
    rule(
        p,
        vec2(c.x, baseline.y + 30.0 * k),
        max * 0.92,
        ramp(age, 1.0, 1.0),
    );
}

fn sun(p: &mut Painter, c: Vec2, r: f32, age: f32) {
    let rise = ease_out(ramp(age, 0.1, 1.5));
    let c = c + vec2(0.0, (1.0 - rise) * 40.0);
    p.with_alpha(rise, |p| {
        p.glow(
            c - vec2(0.0, r * 0.35),
            vec2(r * 1.9, r * 1.5),
            theme::GOLD.with_w(0.42),
        );
        let gold = |t: f32| theme::GOLD.with_w(0.95 * (t * PI).sin().powf(0.6));
        p.arc(c, r, -PI, 0.0, 2.0, gold);
        p.arc(c, r * 0.93, -PI, 0.0, 1.0, gold);
        for i in 1..24 {
            let t = i as f32 / 24.0;
            let long = i % 2 == 1;
            // The rays breathe slowly, each at its own pace.
            let breath = 1.0 + 0.05 * (age * 0.8 + i as f32 * 2.4).sin();
            let (from, to) = (
                r * 1.05,
                r * if long { RAY_REACH / 1.05 } else { 1.13 } * breath * (0.7 + 0.3 * rise),
            );
            let dir = Vec2::from_angle(-PI * t);
            let color = theme::GOLD.with_w((t * PI).sin().powf(0.7));
            let points = [c + dir * from, c + dir * to];
            p.ribbon(
                &points,
                false,
                |t| 2.4 * (1.0 - t),
                |t| color.with_w(color.w * (1.0 - 0.6 * t)),
            );
        }
        p.star(c - vec2(0.0, r), r * 0.15, 0.0, theme::GOLD_BRIGHT);
    });
}

fn letters(p: &mut Painter, baseline: Vec2, s: &Style, word: &str, age: f32) {
    let mut x = baseline.x - p.fonts.width(s, word) * 0.5;
    let cap = p.fonts.cap_height(Face::Display) * s.size;
    let glint_x = x - 200.0 + ((age - DURATION).max(0.0) % GLINT_PERIOD) * 900.0;
    let mut chars = word.chars().enumerate().peekable();
    while let Some((i, letter)) = chars.next() {
        let show = ease_out(ramp(age, 0.35 + i as f32 * LETTER_DELAY, 0.7));
        let pen = vec2(x, baseline.y + (1.0 - show) * 26.0);
        x += (p
            .fonts
            .advance(s.face, letter, chars.peek().map(|(_, c)| *c))
            + s.tracking)
            * s.size;
        let Some(g) = p.fonts.glyph(s.face, s.size, letter).copied() else {
            continue;
        };
        let min = pen + g.min * s.size;
        let r = Rect {
            min,
            max: min + g.size * s.size,
        };
        p.with_alpha(show, |p| {
            for (offset, alpha) in [(vec2(0.0, 5.0), 0.35), (vec2(0.0, 2.0), 0.6)] {
                let shadow = Rect {
                    min: r.min + offset,
                    max: r.max + offset,
                };
                p.sprite(shadow, g.sprite, theme::ABYSS.with_w(alpha));
            }
            p.shaded_sprite(r, g.sprite, |v| {
                let down = 1.0 - (pen.y - v.y) / cap;
                let metal = theme::mix(Vec4::ONE, theme::GOLD, ease_in_out(down) * 0.85);
                let glint = 1.0 - ((v.x - glint_x + (v.y - pen.y) * 0.4).abs() / 70.0).min(1.0);
                theme::mix(metal, Vec4::ONE, glint)
            });
        });
    }
}

/// Gold line with a star in the middle, drawn outwards.
pub fn rule(p: &mut Painter, c: Vec2, width: f32, progress: f32) {
    let reach = width * 0.5 * ease_out(progress);
    if reach < 1.0 {
        return;
    }
    for side in [-1.0, 1.0] {
        let points = [vec2(16.0, 0.0), vec2(reach * 0.6, 0.0), vec2(reach, 0.0)]
            .map(|v| c + v * vec2(side, 1.0));
        p.stroke(&points, false, 1.5, |t| {
            theme::GOLD.with_w(0.95 * (1.0 - t * t))
        });
        p.diamond(c + vec2(side * reach * 0.34, 0.0), 3.4, theme::GOLD);
    }
    p.star(c, 11.0 * ease_out(progress), 0.0, theme::GOLD_BRIGHT);
}
