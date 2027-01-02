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
const INK: Vec4 = vec4(0.032, 0.116, 0.153, 1.);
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
        let height = p.h - 84.;
        let view = vec2(p.w.min(height * 2.34), height);
        let gutter = (p.w - view.x) * 0.5;
        let follow = if still { 0.5 } else { (0.42 + 0.16 * ease_in_out(progress)) * pull };
        let mut map = flight_sheet(view, a.at, end, pull, follow);
        map.min.x += gutter;
        map.max.x += gutter;
        let sheet = map.size();
        chart::draw(&mut p, map);
        if wrap.x != 0. {
            p.with_offset(-wrap * sheet, |p| chart::draw(p, map));
            // The two painted edges meet at a fold in the chart.
            let x = if wrap.x > 0. { map.min.x } else { map.max.x };
            let shade = INK.with_w(0.57);
            let clear = INK.with_w(0.);
            p.gradient(Rect::new(x - 24., 0., 24., view.y), [clear, shade, shade, clear]);
            p.gradient(Rect::new(x, 0., 19., view.y), [shade, clear, clear, shade]);
            p.line(vec2(x, 0.), vec2(x, view.y), 1.25, PAPER.with_w(0.26));
        }
        let (start, finish) = (map.min + a.at * sheet, map.min + end * sheet);
        let side = if finish.y < start.y { -1. } else { 1. };
        if !same {
            route(&mut p, start, finish, if arrived { 1. } else { progress });
            target(&mut p, start, INK);
            label(&mut p, start, vec2(0., -side), &a.text("region"), gutter);
        }
        target(&mut p, finish, RED);
        // Northern landmarks rise above the pin. Put the name outside
        // the arc so it cannot cover the observatory or mountain pass.
        let offset = if b.at.y < 0.31 { vec2((finish.x - start.x).signum(), 0.85) } else { vec2(0., side) };
        p.with_alpha(pull, |p| label(p, finish, offset, &place, gutter));
        if travel && !arrived {
            let (at, heading) = course(start, finish, progress);
            let bank = (PI * ramp(progress, 0.65, 0.29)).sin();
            plane(&mut p, at, heading, seconds, bank);
        }
        if same || arrived {
            let stamp = if still {
                1.
            } else if same {
                ramp(seconds, 0., 0.19)
            } else {
                ramp(progress, 0.94, 0.06)
            };
            seal(&mut p, finish, stamp);
        }
        let status = if arrived {
            tf("ui.arrival", &[("place", &place)])
        } else if same {
            place
        } else {
            tf("ui.loading", &[("place", &place)])
        };
        if gutter > 0. {
            let grain = p.fonts.grain;
            for x in [0., p.w - gutter] {
                let panel = Rect::new(x, 0., gutter, height);
                p.rect(panel, INK);
                p.sprite(panel, grain, theme::GOLD.with_w(0.036));
                let edge = if x == 0. { gutter } else { x };
                p.line(vec2(edge, 0.), vec2(edge, height), 2., theme::GOLD_DEEP);
                if gutter > 54. {
                    p.star(panel.center(), 12., 0., theme::GOLD);
                }
            }
        }
        footer(&mut p, &status, ready && !arrived);
        p.finish();
        f
    }
}

/// Preserve the painted proportions and leave room for the two captions,
/// even for a long northbound crossing on a wide phone.
fn flight_sheet(view: Vec2, from: Vec2, to: Vec2, pull: f32, follow: f32) -> Rect {
    let width = view.x.max(view.y * 1.25) * 1.12;
    let north = to.y < 0.18;
    let cap = if north { (view.y - 94.) / from.y } else { (view.y - 164.) / (from.y - to.y).abs().max(0.01) };
    let height = (width / 1.25).min(cap).max(view.y);
    let zoom = if from == to { 1.45 } else { 1. + 0.62 * (1. - pull) };
    let size = vec2(width, height) * zoom;
    let mut min = view * 0.5 - from.lerp(to, follow) * size;
    let top = 80. - from.y.min(to.y) * size.y;
    let bottom = view.y - 80. - from.y.max(to.y) * size.y;
    let overscan = view.y * (1. - pull);
    min.y = min.y.clamp(top - overscan, bottom + overscan);
    min.y = min.y.clamp(view.y - size.y, 0.);
    if north {
        min.y *= 1. - pull;
    }
    if (0.0..=1.0).contains(&to.x) {
        min.x = min.x.clamp(view.x - size.x, 0.);
    }
    Rect { min, max: min + size }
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

fn label(p: &mut Painter, c: Vec2, offset: Vec2, name: &str, gutter: f32) {
    let style = sans(20.).tracking(0.04).fit(p.fonts, name, 212.);
    let width = p.fonts.width(&style, name) + 32.;
    let inset = width * 0.5 + gutter + 8.;
    let mut at = c + offset * vec2(width * 0.5 + 44., 55.);
    at.x = at.x.clamp(inset, p.w - inset);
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
    let dark = theme::ABYSS;
    p.gradient(bar, [INK, INK, dark, dark]);
    p.sprite(bar, p.fonts.grain, theme::GOLD.with_w(0.045));
    p.line(bar.min, bar.min + Vec2::X * p.w, 2.5, theme::GOLD);
    let ledge = bar.min + Vec2::Y * 6.;
    p.line(ledge, ledge + Vec2::X * p.w, 1., theme::GOLD_DEEP);
    let style = display(31.).color(PAPER).fit(p.fonts, status, p.w - 392.);
    let half = p.fonts.width(&style, status) * 0.5;
    for sign in [-1., 1.] {
        let dir = Vec2::X * sign;
        let point = bar.center() + dir * (half + 17.);
        p.star(point, 6., 0., theme::GOLD);
        let span = (p.w * 0.5 - half - 218.).min(165.);
        if span > 18. {
            p.fading_line(point + dir * 9., point + dir * span, 1.2, theme::GOLD);
        }
    }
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

#[test]
fn the_full_route_stays_on_the_sheet_after_pullback() {
    for w in [960., 1280., 1560., 2240.] {
        let view = vec2(w, 636.);
        let from = destination(Chapter::Prologue).at;
        for chapter in Chapter::ALL {
            let mut to = destination(chapter).at;
            to.x -= (to.x - from.x).round();
            for follow in [0.42, 0.5, 0.58] {
                let map = flight_sheet(view, from, to, 1., follow);
                if chapter == Chapter::Orrery {
                    assert_eq!(map.min.y, 0., "the northern island is cropped");
                }
                let start = map.min + map.size() * from;
                let end = map.min + map.size() * to;
                for c in [start, end] {
                    assert!(c.x >= 126. && c.x <= w - 126., "{chapter:?}, {w}, {c}");
                    assert!(c.y >= 75. && c.y <= view.y - 75., "{chapter:?}, {w}, {c}");
                }
                for i in 0..=30 {
                    let (c, _) = course(start, end, i as f32 / 30.);
                    assert!(Rect::new(0., 0., view.x, view.y).grow(-32.).contains(c), "{chapter:?}, {w}, {c}");
                }
            }
        }
    }
}
