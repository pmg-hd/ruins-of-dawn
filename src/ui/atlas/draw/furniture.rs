//! Leather desk, brass fittings, destination index and the map tools.
//! All interactive rectangles come from Layout, including the small controls.
use super::*;
use std::f32::consts::TAU;

const LEATHER: Vec4 = vec4(0.039, 0.137, 0.157, 1.);
const SHADE: Vec4 = vec4(0.024, 0.064, 0.092, 1.);
const SEA: Vec4 = vec4(0.074, 0.259, 0.256, 1.);
const BRASS: Vec4 = vec4(0.76, 0.544, 0.25, 1.);

pub(super) fn table(p: &mut Painter, l: &Layout) {
    let m = l.map;
    let (w, h) = (p.w, p.h);
    let top = m.min.y;
    let bottom = m.max.y;
    // These four opaque strips also crop a sheet that has been zoomed and panned.
    p.gradient(Rect::new(0., 0., w, top), [LEATHER, LEATHER, SHADE, SHADE]);
    p.gradient(
        Rect::new(0., bottom, w, h - bottom),
        [SHADE, SHADE, LEATHER, LEATHER],
    );
    p.gradient(
        Rect::new(0., top, m.min.x, bottom - top),
        [LEATHER, SHADE, SHADE, LEATHER],
    );
    p.gradient(
        Rect::new(m.max.x, top, w - m.max.x, bottom - top),
        [SHADE, LEATHER, LEATHER, SHADE],
    );
    if let Some(card) = l.card.filter(|_| l.compact) {
        p.rect(
            Rect::new(m.min.x, bottom, m.size().x, card.min.y - bottom),
            SHADE,
        );
    }

    for rail in [
        Rect::new(0., 0., w, top),
        Rect::new(0., l.area.max.y, w, h - l.area.max.y),
    ] {
        p.sprite(rail, p.fonts.grain, GOLD.with_w(0.044));
    }
    // The extra desk on wide displays carries a pair of engraved sextant scales.
    let gutter = l.area.min.x;
    if gutter > 42. {
        let r = (gutter * 0.83).min(244.);
        for x in [0., w] {
            let c = vec2(x, l.area.center().y);
            let axis = if x == 0. { 1. } else { -1. };
            for radius in [0.64, 0.93, 1.] {
                p.ring(c, r * radius, 1., GOLD.with_w(0.28));
            }
            for i in -24i32..=24 {
                let direction = Vec2::from_angle(i as f32 * TAU / 96.) * axis;
                let scale = if i % 6 == 0 {
                    0.68
                } else if i % 3 == 0 {
                    0.84
                } else {
                    0.93
                };
                p.line(
                    c + direction * r * scale,
                    c + direction * r,
                    1.,
                    GOLD.with_w(0.28),
                );
            }
            p.star(c, r * 0.62, 0., GOLD.with_w(0.17));
            p.star(c, r * 0.42, TAU / 8., GOLD.with_w(0.135));
        }
    }
    for y in [l.area.min.y - 5., l.area.max.y + 5.] {
        p.fading_line(vec2(0., y), vec2(w, y), 1., BRASS.with_w(0.65));
    }
    // Inset shading on all four edges of the chart.
    let a = SHADE.with_w(0.51);
    let b = SHADE.with_w(0.);
    let (x, y) = (m.min.x, m.min.y);
    let (w, h) = (m.size().x, m.size().y);
    p.gradient(Rect::new(x, y, w, 23.), [a, a, b, b]);
    p.gradient(Rect::new(x, y + h - 28., w, 28.), [b, b, a, a]);
    p.gradient(Rect::new(x, y, 20., h), [a, b, b, a]);
    p.gradient(Rect::new(x + w - 20., y, 20., h), [b, a, a, b]);
    p.rounded_outline(m, 1., 3.2, BRASS);
    p.rounded_outline(m.grow(1.), 1., 1.1, GOLD);
    p.rounded_outline(m.grow(-5.), 1., 1., GOLD.with_w(0.68));
    corners(p, m, 27., GOLD, LEATHER);
}

/// Folded brass mounts on the chart and on the smaller photo.
pub(super) fn corners(p: &mut Painter, r: Rect, length: f32, rim: Vec4, fill: Vec4) {
    for sx in [-1., 1.] {
        for sy in [-1., 1.] {
            let corner = r.center() - r.size() * vec2(sx, sy) * 0.5;
            let at = |x, y| corner + vec2(x * sx, y * sy);
            let shape = [corner, at(length, 0.), at(0., length)];
            p.fill(&shape, fill);
            p.stroke(&shape, true, 1.35, |_| rim);
            p.disc(at(length * 0.26, length * 0.26), length * 0.084, rim);
        }
    }
}

pub(super) fn index(p: &mut Painter, l: &Layout, r: Rect, s: &Settings, a: &Atlas) {
    let n = s.passport.index();
    p.gradient(r, [LEATHER, LEATHER, SHADE, SHADE]);
    p.sprite(r, p.fonts.grain, GOLD.with_w(0.035));
    let focussed = a.mode == Focus::List;
    for (i, place) in PLACES.iter().enumerate() {
        let row = l.row(r, i);
        let y = row.center().y;
        let chosen = n == i;
        let hover = a.hover == Some(Hit::Pin(i));
        let ink = if chosen || hover { GOLD_BRIGHT } else { IVORY };
        let c = vec2(row.min.x + 25., y);
        if i != 0 {
            p.line(
                row.min + Vec2::X * 10.,
                vec2(row.max.x - 10., row.min.y),
                1.,
                GOLD.with_w(0.19),
            );
        }
        if chosen || hover {
            let lit = if chosen { TEAL } else { SEA };
            p.gradient(row, [lit, SEA, LEATHER, lit]);
            if chosen {
                p.rect(Rect::new(row.min.x, row.min.y, 3., row.size().y), GOLD);
                p.fill(
                    &[
                        vec2(row.min.x + 2., y - 6.),
                        vec2(row.min.x + 8., y),
                        vec2(row.min.x + 2., y + 6.),
                    ],
                    GOLD,
                );
            }
        }
        let radius = if chosen || hover { 16. } else { 14.5 };
        p.disc(c, radius + 1., SHADE);
        if let Some(chapter) = place.chapter {
            p.medallion(c, radius, p.fonts.pictures[chapter as usize], 16. / 9.);
        }
        p.ring(
            c,
            radius + 0.5,
            1.35,
            if chosen || hover {
                GOLD_BRIGHT
            } else {
                GOLD_DEEP
            },
        );
        let mut room = row.size().x - 58.;
        if let Some(chapter) = place.chapter {
            if s.passport.cleared(chapter) {
                let (found, all) = expeditions::suns(s, chapter);
                let tone = if found == all { GOLD_BRIGHT } else { IVORY };
                let q = c + vec2(10., 10.);
                p.disc(q, 7., RED);
                p.ring(q, 7., 1., GOLD);
                check(p, q, 7.5);
                let count = format!("{found}/{all}");
                let end = vec2(row.max.x - 8., y);
                let style = sans(15.5).color(tone);
                p.text(end, Align::Right, &style, &count);
                let width = p.fonts.width(&style, &count);
                sun(p, end - Vec2::X * (width + 11.), 6.5, tone);
                room -= width + 22.;
            }
            if s.resumable(chapter) {
                let q = c + vec2(9., -10.);
                p.fill(
                    &[q + vec2(-4., -6.), q + vec2(6., -6.), q + vec2(6., 6.)],
                    GOLD_BRIGHT,
                );
            }
        }
        let title = place.text("title");
        let style = sans(17.5).color(ink).fit(p.fonts, &title, room);
        p.text(vec2(row.min.x + 49., y), Align::Left, &style, &title);
    }
    p.rounded_outline(
        r,
        2.,
        if focussed { 2. } else { 1. },
        if focussed { GOLD_BRIGHT } else { BRASS },
    );
}

fn tool(p: &mut Painter, r: Rect, hit: Hit, a: &Atlas, focus: bool, expanded: bool) {
    let c = r.center();
    let hover = a.hover == Some(hit);
    let lit = focus || hover;
    let edge = if lit { GOLD_BRIGHT } else { GOLD.with_w(0.48) };
    let ink = if focus {
        SHADE
    } else if lit {
        GOLD_BRIGHT
    } else {
        IVORY
    };
    let metal = if focus { SHADE } else { GOLD };
    let panel = r.grow(-3.);
    if focus {
        p.gradient(panel, [GOLD_BRIGHT, GOLD_BRIGHT, GOLD, GOLD]);
    } else if hover || hit == Hit::Toggle && expanded {
        p.rounded(panel, 3., |_| SEA);
    }
    if lit || hit == Hit::Toggle || hit == Hit::Journal {
        p.rounded_outline(panel, 3., 1.2, edge);
    }
    let (key, offset) = match hit {
        Hit::Toggle => {
            for dy in [-7., 0., 7.] {
                let at = vec2(r.min.x + 17., c.y + dy);
                p.diamond(at, 2., metal);
                p.line(at + Vec2::X * 5.5, at + Vec2::X * 22., 1.75, metal);
            }
            ("ui.destinations", 16.)
        }
        Hit::Journal => {
            let badge = vec2(r.min.x + 27., c.y);
            p.disc(badge, 18., SEA);
            p.medallion(badge, 17.5, p.fonts.portrait, 1.);
            p.ring(badge, 18., 1.3, metal);
            ("ui.journal", 20.)
        }
        Hit::Options => ("ui.menu.options", 0.),
        Hit::Back => (
            if a.card || a.mode != Focus::Map || a.list {
                "ui.back"
            } else {
                "ui.close_map"
            },
            0.,
        ),
        Hit::Zoom(_) | Hit::Center => {
            if hit == Hit::Center {
                p.ring(c, 8., 1.6, metal);
                for dir in [Vec2::X, Vec2::Y, -Vec2::X, -Vec2::Y] {
                    p.line(c + dir * 5., c + dir * 13., 1.8, metal);
                }
                p.disc(c, 1.8, metal);
            } else {
                p.line(c - Vec2::X * 9., c + Vec2::X * 9., 2., metal);
                if hit == Hit::Zoom(1) {
                    p.line(c - Vec2::Y * 9., c + Vec2::Y * 9., 2., metal);
                }
            }
            return;
        }
        _ => unreachable!(),
    };
    label(
        p,
        c + Vec2::X * offset,
        sans(18.).color(ink),
        t(key),
        r.size().x - 20. - 2. * offset,
    );
}

pub(super) fn heading(p: &mut Painter, l: &Layout, a: &Atlas) {
    let title = t("ui.map");
    let span = l.tools[2].min.x - l.tools[1].max.x;
    let center = vec2(l.area.center().x, l.tools[0].center().y);
    let style = display(33.)
        .color(GOLD_BRIGHT)
        .fit(p.fonts, title, span - 42.);
    let half = p.fonts.width(&style, title) * 0.5;
    p.text(center, Align::Center, &style, title);
    for side in [-1., 1.] {
        let axis = Vec2::X * side;
        let star = center + axis * (half + 12.);
        p.star(star, 6., 0., GOLD);
        if span * 0.5 - half > 40. {
            p.fading_line(
                star + axis * 7.,
                center + axis * (span * 0.5 - 10.),
                1.2,
                GOLD,
            );
        }
    }
    let bar = Rect {
        min: l.tools[4].min,
        max: l.tools[6].max,
    }
    .grow(-3.);
    p.rounded(bar, 4., |_| LEATHER);
    p.rounded_outline(bar, 4., 1., GOLD.with_w(0.46));
    for i in [4, 5] {
        let c = l.tools[i].center() + Vec2::X * 28.5;
        p.line(c - Vec2::Y * 12., c + Vec2::Y * 12., 1., GOLD.with_w(0.35));
    }
    for (idx, r) in l.tools.iter().copied().enumerate() {
        tool(
            p,
            r,
            TOOLS[idx],
            a,
            a.mode == Focus::Tools && a.tool == idx,
            l.list.is_some(),
        );
    }
}

/// A leaf on the leather desk. The inner rule and the shadow at the
/// binding are shared by the loose card and the two journal pages.
pub(super) fn vellum(p: &mut Painter, r: Rect, paper: Vec4, left: bool) {
    let edge = paper * vec4(0.87, 0.8, 0.74, 1.);
    let bright = paper.lerp(IVORY, 0.54);
    let shade = paper.lerp(edge, 0.46);
    let t = if left {
        [paper, edge, edge, shade]
    } else {
        [edge, bright, shade, edge]
    };
    p.gradient(r, t);
    p.glow(r.center(), r.size() * 0.52, bright.with_w(0.83));
    p.sprite(r, p.fonts.grain, vec4(0.42, 0.23, 0.075, 0.134));
    let x = if left { r.max.x - 17. } else { r.min.x };
    let a = vec4(0.34, 0.16, 0.077, 0.29);
    let b = a.with_w(0.);
    let fold = Rect::new(x, r.min.y, 17., r.size().y);
    p.gradient(fold, if left { [b, a, a, b] } else { [a, b, b, a] });
    p.rounded_outline(r, 1., 1.3, GOLD);
    p.rounded_outline(r.grow(-6.), 2., 1., GOLD_DEEP.with_w(0.87));
    for side in [-1., 1.] {
        let mark = r.center()
            + vec2(if left { -1. } else { 1. }, side) * (r.size() * 0.5 - Vec2::splat(10.));
        p.diamond(mark, 3., GOLD_DEEP);
    }
}

/// The point of Kaia's bookmark stays in the margin, clear of the title.
pub(super) fn ribbon(p: &mut Painter, at: Vec2) {
    let edge = |x, y| at + vec2(x, y);
    let corners = [
        edge(-6., 0.),
        edge(6., 0.),
        edge(6., 28.),
        edge(0., 22.),
        edge(-6., 28.),
    ];
    p.with_offset(vec2(1.6, 1.8), |p| p.fill(&corners, INK.with_w(0.25)));
    p.fill(&corners, RED);
    p.line(edge(-4., 0.), edge(-4., 24.), 1., GOLD.with_w(0.83));
    p.diamond(edge(0., 10.), 2.3, GOLD_BRIGHT);
}

pub(super) fn action(p: &mut Painter, r: Rect, text: &str, active: bool, hover: bool) {
    let rect = r.grow(-2.);
    let c = rect.center();
    let (light, deep) = if active {
        (vec4(0.085, 0.4, 0.366, 1.), SEA)
    } else {
        (SEA, LEATHER)
    };
    let ink = if active || hover { GOLD_BRIGHT } else { IVORY };
    let rim = if active || hover { GOLD } else { BRASS };
    let over = if hover { 0.14 } else { 0. };
    p.with_offset(Vec2::Y * 2., |p| p.rounded(rect, 4., |_| INK.with_w(0.3)));
    p.rounded(rect, 4., |pos| {
        light
            .lerp(deep, ((pos.y - rect.min.y) / rect.size().y).clamp(0., 1.))
            .lerp(GOLD, over)
    });
    p.rounded_outline(rect, 4., 1.4, LEATHER);
    p.rounded_outline(rect.grow(-3.), 2., 1., rim.with_w(0.77));
    if active || hover {
        for side in [-1., 1.] {
            let q = c + Vec2::X * (rect.size().x * 0.5 - 18.) * side;
            p.diamond(q, 4., rim);
        }
    }
    label(p, c, sans(19.).color(ink), text, rect.size().x - 57.);
}

pub(super) fn photo(p: &mut Painter, rect: Rect, ch: Chapter, turn: Option<(usize, f32)>) {
    let mount = rect.grow(5.);
    p.with_offset(vec2(1.8, 2.4), |p| p.rect(mount, INK.with_w(0.23)));
    p.rect(mount, IVORY);
    p.rounded_outline(mount, 1., 1., GOLD_DEEP);
    p.sprite(rect, p.fonts.pictures[ch as usize], Vec4::ONE);
    if let Some((old, t)) = turn
        && let Some(ch) = PLACES[old].chapter
    {
        p.sprite(
            rect,
            p.fonts.pictures[ch as usize],
            Vec4::ONE.with_w(1. - t),
        );
    }
    corners(p, mount, 16., GOLD, TEAL);
}

pub(super) fn flourish(p: &mut Painter, c: Vec2, width: f32, color: Vec4) {
    for side in [-1., 1.] {
        let dx = Vec2::X * side;
        p.fading_line(c + dx * 15., c + dx * width * 0.5, 1.15, color);
        p.diamond(c + dx * 16., 2.8, color);
    }
    p.star(c, 8., 0., color);
    p.diamond(c, 2., PAPER);
}
