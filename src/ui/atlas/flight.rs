//! The loading frame depends only on the last committed landing, the ticket
//! and elapsed presentation time. It never advances or writes the run.
use super::{chart, destination};
use super::super::{
    Ui, paint::{Painter, Rect}, text::{Align, display, sans},
    theme::{self, ease_back, ease_in_out, ramp},
};
use crate::{chapter::Chapter, i18n::{t, tf}, types::*};
use std::f32::consts::PI;

const RED: Vec4 = vec4(0.73, 0.16, 0.11, 1.);
const INK: Vec4 = theme::NIGHT;
const PAPER: Vec4 = theme::GOLD_BRIGHT;

impl Ui {
    pub(crate) fn flight_frame(&self, size: (u32, u32), to: Chapter, seconds: f32, ready: bool) -> UiFrame {
        let aspect = size.0.max(1) as f32 / size.1.max(1) as f32;
        let mut f = UiFrame::default();
        let mut p = Painter::new(&mut f, &self.fonts, self.tex, aspect, size.1);
        // Every flight starts at Kaia's house, which stands in Aethra.
        let from = Chapter::Prologue;
        let (a, b) = (destination(from), destination(to));
        let place = b.text("region");
        let same = from == to;
        let still = self.settings.reduced_motion;
        let travel = !same && !still;
        let pull = if travel { ease_in_out(ramp(seconds, 0., 0.3)) } else { 1. };
        let progress = if travel { ramp(seconds, 0.3, 1.8) } else { 1. };
        let arrived = ready && progress >= 0.94;

        // Unroll a second copy only when crossing the fold at 180 degrees.
        let wrap = Vec2::X * (b.at.x - a.at.x).round();
        let end = b.at - wrap;
        let view = vec2(p.w, p.h - 84.);
        let zoom = if same { 1.8 } else { 1.22 + 0.72 * (1. - pull) };
        let sheet = vec2(view.x.max(view.y), view.y.max(view.x / 1.8)) * zoom;
        let follow = if still { 0.5 } else { (0.42 + 0.16 * ease_in_out(progress)) * pull };
        let focus = a.at.lerp(end, follow);
        let mut corner = view * 0.5 - focus * sheet;
        corner.y = corner.y.clamp(view.y - sheet.y, 0.);
        if wrap.x == 0. { corner.x = corner.x.clamp(view.x - sheet.x, 0.); }
        let map = Rect { min: corner, max: corner + sheet };
        chart::draw(&mut p, map);
        if wrap.x != 0. {
            p.with_offset(-wrap * sheet, |p| chart::draw(p, map));
        }
        let (start, finish) = (corner + a.at * sheet, corner + end * sheet);
        let side = if finish.y < start.y { -1. } else { 1. };
        if !same {
            route(&mut p, start, finish, if arrived { 1. } else { progress });
            target(&mut p, start, INK);
            label(&mut p, start, -side, &a.text("region"));
        }
        target(&mut p, finish, RED);
        p.with_alpha(pull, |p| label(p, finish, side, &place));
        if travel && !arrived {
            let (at, heading) = course(start, finish, progress);
            let bank = (PI * ramp(progress, 0.65, 0.29)).sin();
            plane(&mut p, at, heading, seconds, bank);
        }
        if same || arrived {
            let stamp = if still { 1. } else if same { ramp(seconds, 0., 0.19) }
                else { ramp(progress, 0.94, 0.06) };
            seal(&mut p, finish, stamp);
        }
        let status = if arrived { tf("ui.arrival", &[("place", &place)]) }
            else if same { place } else { tf("ui.loading", &[("place", &place)]) };
        footer(&mut p, &status, ready && !arrived);
        p.finish();
        f
    }
}

/// A quadratic arc and its tangent in screen space. Bend towards the top
/// of the sheet on both the outward and the return journey.
fn course(a: Vec2, b: Vec2, t: f32) -> (Vec2, Vec2) {
    let delta = b - a;
    let normal = delta.perp() * if delta.x > 0. { -0.68 } else { 0.68 };
    let pos = a.lerp(b, t) + normal * (t * (1. - t));
    let tangent = (delta + normal * (1. - 2. * t)).normalize_or(Vec2::X);
    (pos, tangent)
}

fn route(p: &mut Painter, a: Vec2, b: Vec2, progress: f32) {
    let n = (a.distance(b) / 21.).ceil().max(1.);
    for i in 0..n as usize {
        let t = i as f32 / n;
        if t >= progress { break }
        let from = course(a, b, t).0;
        let to = course(a, b, progress.min(t + 0.61 / n)).0;
        p.line(from, to, 6., PAPER.with_w(0.9));
        p.line(from, to, 3.8, RED);
    }
}

fn target(p: &mut Painter, c: Vec2, color: Vec4) {
    p.disc(c, 11., PAPER);
    p.ring(c, 11., 2., color);
    p.disc(c, 6., color);
}

fn label(p: &mut Painter, c: Vec2, side: f32, name: &str) {
    let style = sans(20.).tracking(0.04).fit(p.fonts, name, 212.);
    let width = p.fonts.width(&style, name) + 32.;
    let at = c + vec2(0., side * 55.);
    let r = Rect::centered(at, width, 35.);
    p.rounded(r, 5., |_| INK.with_w(0.94));
    p.rounded_outline(r, 5., 1.5, theme::GOLD);
    p.text(at, Align::Center, &style, name);
}

fn seal(p: &mut Painter, c: Vec2, t: f32) {
    let r = 28. * (1.6 - 0.6 * ease_back(t));
    p.with_alpha(t, |p| {
        p.disc(c, r, PAPER.with_w(0.82));
        p.ring(c, r, 3., RED);
        p.ring(c, r - 5., 1.5, RED);
        p.star(c, r - 7., -0.25, RED);
        p.diamond(c, 4., PAPER);
    });
}

fn plane(p: &mut Painter, c: Vec2, dir: Vec2, seconds: f32, bank: f32) {
    let at = |x: f32, y: f32| c + dir * x + dir.perp() * y;
    let width = 34. - 11. * bank;
    p.glow(c + vec2(3., 7.), vec2(49., 42.), theme::ABYSS.with_w(0.46));
    for side in [-1., 1.] {
        let tip = width * side;
        let wing = [at(11., 0.), at(7., tip * 0.91), at(4., tip), at(-2., tip),
            at(-5., tip * 0.87), at(-5., 0.)];
        let tail = [at(-15., 0.), at(-22., side * 13.), at(-27., side * 13.), at(-26., 0.)];
        p.fill(&wing, PAPER.lerp(theme::GOLD_DEEP, bank * (0.5 + 0.5 * side)));
        p.stroke(&wing, true, 2., |_| INK);
        p.line(at(-4., tip * 0.72), at(7., tip * 0.72), 4., RED);
        p.fill(&tail, RED);
        p.stroke(&tail, true, 1.5, |_| INK);
    }
    let body = [at(-27., -2.), at(4., -7.), at(18., -6.), at(23., -3.),
        at(23., 3.), at(18., 6.), at(4., 7.), at(-27., 2.)];
    p.fill(&body, RED);
    p.stroke(&body, true, 2., |_| INK);
    p.line(at(-23., 0.), at(-7., 0.), 2., PAPER);
    p.capsule(at(-4., 0.), at(6., 0.), 9., INK);
    p.line(at(0., -2.), at(5., -2.), 2., theme::AETHER);
    p.line(at(16., -5.), at(16., 5.), 4., PAPER);
    let blade = 15. * (seconds * 47.).cos();
    p.line(at(25., -blade), at(25., blade), 3., INK);
    p.disc(at(25., 0.), 3., RED);
}

fn footer(p: &mut Painter, status: &str, skip: bool) {
    let bar = Rect::new(0., p.h - 84., p.w, 84.);
    p.rect(bar, INK);
    p.line(bar.min, bar.min + Vec2::X * p.w, 3., theme::GOLD);
    let style = display(31.).color(PAPER).fit(p.fonts, status, p.w - 392.);
    p.text(bar.center(), Align::Center, &style, status);
    if skip {
        let at = vec2(p.w - 118., bar.center().y);
        p.rounded_outline(Rect::centered(at, 146., 48.), 8., 1.5, theme::GOLD);
        p.text(at - Vec2::X * 12., Align::Center, &sans(20.), t("ui.skip"));
        for x in [38., 44.] {
            let v = at + Vec2::X * x;
            p.stroke(&[v - vec2(4., 6.), v, v - vec2(4., -6.)], false, 2., |_| theme::GOLD);
        }
    }
}
