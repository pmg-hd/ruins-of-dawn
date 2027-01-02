//! The travel desk. Window and hit geometry come from the same Layout.
use super::super::{
    icons::{Icon, IconSet},
    text::{Align, Paragraph, Style, display, sans},
    theme::*,
};
use super::*;
use crate::{i18n::tf, input::Action};

const INK: Vec4 = vec4(0.125, 0.16, 0.2, 1.0);
const PAPER: Vec4 = vec4(0.96, 0.90, 0.76, 1.0);
const TEAL: Vec4 = vec4(0.08, 0.31, 0.32, 1.0);
const RED: Vec4 = vec4(0.70, 0.22, 0.14, 1.0);
const GREY: Vec4 = vec4(0.36, 0.39, 0.40, 1.0);

fn label(p: &mut Painter, c: Vec2, style: Style, text: &str, width: f32) {
    p.text(c, Align::Center, &style.fit(p.fonts, text, width), text);
}
fn button(p: &mut Painter, rect: Rect, text: &str, lit: bool) {
    let (fill, stroke, ink) = if lit { (GOLD, GOLD_BRIGHT, ABYSS) } else { (NIGHT, GOLD_DEEP, IVORY) };
    let r = rect.grow(-2.0);
    p.rounded(r, 5.0, |_| fill);
    p.rounded_outline(r, 5.0, 1.3, stroke);
    label(p, r.center(), sans(19.0).color(ink), text, r.size().x - 16.0);
}
fn paragraph(p: &mut Painter, icons: &IconSet, r: Rect, text: &str, style: Style) {
    let mut style = style;
    loop {
        let copy = Paragraph::new(p.fonts, icons, text, style, r.size().x);
        if copy.height() <= r.size().y || style.size <= 13.0 {
            p.paragraph(r.center() - vec2(0.0, copy.height() / 2.0), Align::Center, &copy, usize::MAX, icons);
            return;
        }
        style.size -= 1.0;
    }
}
fn sun(p: &mut Painter, c: Vec2, r: f32, color: Vec4) {
    for i in 0..8 {
        let axis = Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_4);
        p.line(c + axis * r * 0.64, c + axis * r, 1.8, color);
    }
    p.disc(c, r * 0.45, color);
}
fn pin(p: &mut Painter, c: Vec2, d: &Destination, s: &Settings, radius: f32, paper: bool) {
    let clear = d.chapter.is_some_and(|ch| s.passport.cleared(ch));
    let active = d.chapter.is_some_and(|ch| s.resumable(ch));
    let color = if d.chapter.is_none() {
        GREY
    } else if clear {
        RED
    } else {
        TEAL
    };
    if paper {
        p.disc(c + vec2(1.0, 2.0), radius + 2.0, INK.with_w(0.32));
    }
    p.disc(c, radius + 1.5, if d.chapter.is_none() { MIST } else { GOLD_BRIGHT });
    p.disc(c, radius, color);
    if clear {
        p.ring(c, radius * 0.78, 1.1, PAPER);
        p.stroke(
            &[vec2(-0.44, -0.01), vec2(-0.14, 0.31), vec2(0.48, -0.36)].map(|v| c + v * radius),
            false,
            2.2,
            |_| IVORY,
        );
    } else if d.chapter.is_some() {
        p.star(c, radius * 0.78, 0.0, GOLD_BRIGHT);
    } else {
        p.line(c - Vec2::X * radius * 0.46, c + Vec2::X * radius * 0.46, 2.2, IVORY);
    }
    if active {
        let q = c + vec2(1.0, -1.0) * radius;
        p.fill(&[q, q - Vec2::X * radius, q + Vec2::Y * radius], GOLD);
    }
    if d.chapter.is_some_and(|ch| {
        let (n, m) = expeditions::suns(s, ch);
        n == m && m > 0
    }) {
        let q = c + vec2(0.8, 0.8) * radius;
        p.disc(q, radius * 0.68, NIGHT);
        sun(p, q, radius * 0.57, GOLD_BRIGHT);
    }
}

impl Ui {
    pub(crate) fn atlas_texture(&self) -> TexId {
        self.tex
    }

    pub(in crate::ui) fn draw_atlas(&self, p: &mut Painter, icons: &IconSet) {
        let (s, a) = (&self.settings, &self.atlas);
        let (w, h) = (p.w, p.h);
        p.rect(Rect::new(0.0, 0.0, w, h), ABYSS);
        if !s.passport.unlocked() {
            label(p, vec2(w, h) * 0.5, display(30.0), t("ui.locked"), w);
            return;
        }
        let l = Layout::new(w, h, self.phone || icons.device == Device::Touch, s, a);
        let n = s.passport.index();
        let d = &PLACES[n];
        if let Some(result) = a.finish.filter(|_| !a.save_error) {
            finish(p, l.area, d, result, a.restart, s);
            return;
        }
        let sheet = l.sheet(&s.passport);
        let map = l.map;
        chart::draw(p, sheet);
        // Crop the magnified sheet at the desk edges before drawing its furniture.
        for border in [
            Rect::new(0.0, 0.0, w, map.min.y),
            Rect::new(0.0, map.max.y, w, h - map.max.y),
            Rect::new(0.0, 0.0, map.min.x, h),
            Rect::new(map.max.x, 0.0, w - map.max.x, h),
        ] {
            p.rect(border, ABYSS);
        }
        p.rounded_outline(map, 1.5, 2.2, GOLD);
        p.rounded_outline(map.grow(-5.0), 1.0, 1.0, INK.with_w(0.6));
        let at = |d: &Destination| sheet.min + sheet.size() * d.at;
        for (idx, place) in PLACES.iter().enumerate() {
            let c = at(place);
            if !map.grow(-23.0).contains(c) {
                continue;
            }
            if n == idx {
                let pulse = if s.reduced_motion { 0.0 } else { (self.time * 3.0).sin() * 1.6 };
                p.ring(c, 25.0 + pulse, 2.2, INK);
                p.ring(c, 27.0 + pulse, 2.2, GOLD_BRIGHT);
            }
            pin(
                p,
                c,
                place,
                s,
                if n == idx {
                    19.0
                } else if place.chapter.is_some() {
                    15.5
                } else {
                    11.5
                },
                true,
            );
        }
        // Only the focussed pin needs a flag. No itinerary or numbering is implied.
        let c = at(d);
        if map.grow(-23.0).contains(c) {
            let name = d.text("region");
            let width = (p.fonts.width(&sans(18.0), &name) + 34.0).min(map.size().x - 20.0);
            let x = c.x.clamp(map.min.x + width * 0.5 + 6.0, map.max.x - width * 0.5 - 6.0);
            let y = c.y + if c.y > map.max.y - 77.0 { -52.0 } else { 52.0 };
            let flag = Rect::centered(vec2(x, y), width, 34.0);
            p.rounded(flag, 4.0, |_| INK);
            p.rounded_outline(flag, 4.0, 1.4, GOLD);
            label(p, flag.center(), sans(18.0).color(GOLD_BRIGHT), &name, width - 16.0);
        }
        if let Some(r) = l.list {
            p.rect(r, NIGHT);
            for (i, place) in PLACES.iter().enumerate() {
                let row = l.row(r, i);
                let y = row.center().y;
                let color = if i == n {
                    GOLD_BRIGHT
                } else if place.chapter.is_some() {
                    IVORY
                } else {
                    MIST.with_w(0.78)
                };
                if i == n {
                    p.rect(row, TEAL.with_w(0.74));
                    p.rect(Rect::new(row.min.x, row.min.y, 3.0, row.size().y), GOLD);
                }
                pin(p, vec2(row.min.x + 22.0, y), place, s, 9.0, false);
                // Suns only count where she has been, so an unknown place keeps its secret.
                let mut room = row.size().x - 51.0;
                if let Some((n, all)) = place.chapter.filter(|c| s.passport.cleared(*c)).map(|c| expeditions::suns(s, c)) {
                    let tone = if n == all { GOLD } else { IVORY };
                    let count = format!("{n}/{all}");
                    let end = vec2(row.max.x - 10.0, y);
                    p.text(end, Align::Right, &sans(16.0).color(tone), &count);
                    sun(p, end - vec2(36.0, 0.0), 7.0, tone);
                    room -= 50.0;
                }
                let name = place.text("title");
                let style = sans(18.0).color(color).fit(p.fonts, &name, room);
                p.text(vec2(row.min.x + 42.0, y), Align::Left, &style, &name);
                if i != 0 {
                    p.line(row.min, row.min + Vec2::X * row.size().x, 1.0, MIST.with_w(0.12));
                }
            }
            p.rounded_outline(
                r,
                1.5,
                if a.mode == Focus::List { 2.3 } else { 1.0 },
                if a.mode == Focus::List { GOLD_BRIGHT } else { GOLD_DEEP },
            );
        }
        if let Some(r) = l.card {
            self.draw_destination(p, icons, &l, r, d);
        }
        let left = l.tools[0].max.x;
        let span = l.tools[1].min.x - left;
        let title = vec2(left + span * 0.5, 40.0);
        label(p, title, display(31.0).color(GOLD_BRIGHT), t("ui.map"), span - 60.0);
        for side in [-1.0, 1.0] {
            p.star(title + Vec2::X * side * (span * 0.5 - 17.0), 7.0, 0.0, GOLD);
        }
        for (idx, r) in l.tools.iter().copied().enumerate() {
            let lit = a.mode == Focus::Tools && a.tool == idx;
            let color = if lit { ABYSS } else { GOLD };
            let c = r.center();
            let text = match TOOLS[idx] {
                Hit::Toggle => "ui.destinations",
                Hit::Journal => "ui.journal",
                Hit::Options => "ui.menu.options",
                Hit::Back => {
                    if a.card || a.mode != Focus::Map || a.list {
                        "ui.back"
                    } else {
                        "ui.close_map"
                    }
                }
                _ => "",
            };
            button(p, r, if idx < 2 || text.is_empty() { "" } else { t(text) }, lit);
            if idx < 2 {
                if idx == 0 {
                    for line in [-6.0, 0.0, 6.0] {
                        let at = vec2(r.min.x + 16.0, c.y + line);
                        p.line(at, at + Vec2::X * 18.0, 1.8, color);
                    }
                } else {
                    let spine = vec2(r.min.x + 25., c.y);
                    for sign in [-1., 1.] {
                        let leaf = [vec2(0.,-7.),vec2(5.*sign,-10.),vec2(12.*sign,-10.),
                            vec2(12.*sign,7.),vec2(5.*sign,7.),vec2(0.,10.)];
                        p.stroke(&leaf.map(|v| spine+v), true, 1.65, |_| color);
                        p.line(spine+vec2(3.*sign,-3.),spine+vec2(9.*sign,-5.),1.35,color);
                    }
                }
                label(
                    p,
                    c + Vec2::X * 17.0,
                    sans(18.0).color(if lit { ABYSS } else { IVORY }),
                    t(text),
                    r.size().x - 56.0,
                );
            } else if idx >= 4 {
                if idx != 4 {
                    p.line(c - Vec2::Y * 10.0, c + Vec2::Y * 10.0, 2.0, color);
                }
                p.line(c - Vec2::X * 10.0, c + Vec2::X * 10.0, 2.0, color);
                if idx == 5 {
                    p.ring(c, 7.0, 1.7, color);
                }
            }
        }
        let y = h - 34.0;
        let mut x = l.area.min.x;
        if icons.device != Device::Touch {
            let primary = if a.card { "ui.footer" } else { "ui.map_select" };
            for (action, text) in
                [(Action::NextTab, t("ui.map_tools")), (Action::Confirm, t(primary)), (Action::Back, t("ui.back"))]
            {
                if a.card && action == Action::Confirm {
                    let hint = Paragraph::new(p.fonts, icons, text, sans(17.0).color(MIST), 420.0);
                    p.paragraph(vec2(x, y - hint.height() * 0.5), Align::Left, &hint, usize::MAX, icons);
                    break;
                }
                let icon = Icon::Do(action);
                icons.draw(p, icon, vec2(x, y), 22.0);
                x += icons.width(p.fonts, icon, 22.0) + 8.0;
                let style = sans(17.0).color(MIST);
                p.text(vec2(x, y), Align::Left, &style, text);
                x += p.fonts.width(&style, text) + 24.0;
            }
        } else if !a.card {
            let name = format!("{}  ·  {}", d.text("title"), t(d.status(s)));
            let style = sans(20.0).color(GOLD_BRIGHT).fit(p.fonts, &name, l.tools[4].min.x - x - 12.0);
            p.text(vec2(x, y), Align::Left, &style, &name);
        }
        if a.journal {
            self.draw_journal_page(p, icons, l.area, d);
        }
        if a.save_error || a.failed.is_some() {
            p.rect(Rect::new(0.0, 0.0, w, h), ABYSS.with_w(0.93));
            let msg = if a.save_error {
                t("ui.save_error").to_owned()
            } else {
                tf("ui.error", &[("place", &d.text("region"))])
            };
            paragraph(p, icons, Rect::centered(l.area.center() - Vec2::Y * 44.0, 550.0, 110.0), &msg, sans(23.0));
            let (retry, back) = error_buttons(l.area);
            button(p, retry, t("ui.retry"), true);
            button(p, back, t("ui.back"), false);
        }
        if let Some((start, _)) = a.stamp {
            p.rect(Rect::new(0.0, 0.0, w, h), ABYSS.with_w(0.74));
            let pos = vec2(w, h) * 0.5;
            let scale = if s.reduced_motion { 1.0 } else { ease_back(ramp(self.time - start, 0.0, 0.18)) };
            pin(p, pos, d, s, scale * 54.0, false);
            label(
                p,
                pos + Vec2::Y * 95.0,
                display(28.0),
                &tf("ui.arrival", &[("place", &d.text("region"))]),
                w - 70.0,
            );
        }
    }

    fn draw_destination(&self, p: &mut Painter, icons: &IconSet, l: &Layout, r: Rect, d: &Destination) {
        let (s, a) = (&self.settings, &self.atlas);
        let playable = d.chapter.is_some();
        let clear = d.chapter.is_some_and(|c| s.passport.cleared(c));
        let resume = d.chapter.is_some_and(|c| s.resumable(c));
        let compact = l.compact;
        let paper = if playable { PAPER } else { vec4(0.82, 0.82, 0.80, 1.0) };
        let dark = if playable { TEAL } else { GREY };
        let shade = paper * vec4(0.9, 0.89, 0.86, 1.0);
        p.gradient(r, [paper, paper, shade, paper]);
        p.rounded_outline(r.grow(-6.0), 2.0, 1.2, dark.with_w(0.57));
        let x = if compact { r.min.x + 167.0 } else { r.center().x };
        let y = r.min.y;
        let pos = |dy| vec2(x, y + dy);
        let width = 288.0;
        label(p, pos(34.0), display(26.0).color(INK), &d.text("title"), width);
        label(p, pos(65.0), sans(17.0).tracking(0.11).color(dark), &d.text("region").to_uppercase(), width);
        let teaser = if compact {
            Rect::new(r.min.x + 335.0, y + 12.0, r.size().x - 608.0, 92.0)
        } else {
            Rect::centered(pos(117.0), width, 74.0)
        };
        paragraph(p, icons, teaser, &d.text("teaser"), sans(18.0).color(INK));
        let photo = Rect::centered(pos(if compact { 163.0 } else { 242.0 }), 270.0, 151.875);
        p.rect(photo.grow(5.0), IVORY);
        p.rounded_outline(photo.grow(5.0), 1., 1., dark.with_w(0.45));
        if let Some(ch) = d.chapter {
            p.sprite(photo, p.fonts.pictures[ch as usize], Vec4::ONE);
        } else {
            p.rect(photo, GREY);
            p.ring(photo.center(), 46.0, 1.0, MIST);
            p.ring(photo.center(), 41.0, 1.0, MIST);
            p.star(photo.center(), 36.0, std::f32::consts::FRAC_PI_4, MIST);
            p.star(photo.center(), 52.0, 0.0, IVORY);
        }
        let data = if compact { vec2(teaser.center().x, y + 130.0) } else { pos(342.0) };
        let span = teaser.size().x;
        if let Some(ch) = d.chapter {
            let (count, total) = expeditions::suns(s, ch);
            let relic = if s.has_relic(ch) { d.text("relic") } else { t("ui.unknown").to_owned() };
            let best =
                s.passport.entries.get(&ch).and_then(|e| e.best).map(hud::play_time).unwrap_or_else(|| "—".into());
            let lines = [
                format!("{} · {}", t("ui.relic"), relic),
                tf("ui.suns", &[("found", &count.to_string()), ("total", &total.to_string())]),
                tf("ui.best", &[("time", &best)]),
            ];
            for (k, line) in lines.iter().enumerate() {
                let q = data + Vec2::Y * k as f32 * 31.0;
                let mark = q - Vec2::X * (span * 0.5 - 14.);
                let ink = if k == 1 && count == total { RED } else { dark };
                match k {
                    0 => {
                        p.diamond(mark, 8., ink);
                        if !s.has_relic(ch) { p.diamond(mark, 5., paper); }
                    }
                    1 => sun(p, mark, 9., ink),
                    _ => {
                        p.ring(mark, 7., 1.7, ink);
                        p.stroke(&[mark - Vec2::Y*5., mark, mark+vec2(4.,2.)], false, 1.5, |_| ink);
                    }
                }
                let style = sans(17.).color(INK).fit(p.fonts, line, span - 39.);
                p.text(mark + Vec2::X*19., Align::Left, &style, line);
            }
        }
        let status = if compact { vec2(r.max.x - 135.0, y + 73.0) } else { pos(439.0) };
        let status_text = if clear && resume {
            format!("{} · {}", t("ui.cleared"), t("ui.active"))
        } else {
            t(d.status(s)).to_owned()
        };
        label(
            p,
            status,
            sans(17.0).color(if clear { RED } else { dark }),
            &status_text,
            if compact { 226.0 } else { width },
        );
        let primary = l.button(r, false);
        let key = if !playable {
            "ui.unavailable"
        } else if !a.card {
            "ui.map_select"
        } else if resume {
            "ui.resume"
        } else if clear {
            "ui.revisit"
        } else {
            "ui.travel"
        };
        if playable {
            button(p, primary, t(key), a.card && !a.restart);
            if a.card && resume {
                button(p, l.button(r, true), t("ui.start_over"), a.restart);
            }
        } else {
            p.rounded(primary.grow(-2.0), 4.0, |_| GREY);
            label(p, primary.center(), sans(18.0), t("ui.travel"), 210.0);
        }
        if !compact && !(a.card && resume) {
            let bottom = pos(537.0);
            p.fading_line(bottom - Vec2::X * 92.0, bottom + Vec2::X * 92.0, 1.0, dark);
            p.diamond(bottom, 9.0, paper);
            p.star(bottom, 8.0, 0.0, dark);
        }
    }

    fn draw_journal_page(&self, p: &mut Painter, icons: &IconSet, area: Rect, d: &Destination) {
        let (s, a) = (&self.settings, &self.atlas);
        let c = area.center();
        p.rect(Rect::new(0.0, 0.0, p.w, p.h), ABYSS.with_w(0.95));
        let page = Rect::centered(c, 802.0, 544.0);
        p.rect(page, PAPER);
        p.rounded_outline(page.grow(-9.0), 1.0, 1.3, GOLD_DEEP);
        label(
            p,
            c - Vec2::Y * 222.0,
            display(31.0).color(INK),
            t(if a.gallery { "ui.gallery" } else { "ui.journal" }),
            660.0,
        );
        let entry = d.chapter.and_then(|ch| s.passport.entries.get(&ch));
        let stamp = entry.and_then(|e| e.stamp.as_deref());
        let known = d.chapter.is_some_and(|ch| s.has_relic(ch));
        let title = if !a.gallery {
            d.text("title")
        } else if known {
            d.text("relic")
        } else {
            t("ui.unknown").to_owned()
        };
        label(p, c - Vec2::Y * 168.0, display(24.0).color(TEAL), &title, 680.0);
        let center = c - vec2(0.0, 58.0);
        if a.gallery {
            artifact(p, center, d.chapter.filter(|_| known));
        } else if let Some(ch) = d.chapter {
            p.sprite(Rect::centered(center, 284.0, 159.75), p.fonts.pictures[ch as usize], Vec4::ONE);
        } else {
            p.star(center, 62.0, 0.0, GOLD_DEEP);
        }
        let status = if let Some(date) = stamp {
            format!("{}  {}", t("ui.cleared"), date)
        } else {
            t(d.status(s)).to_owned()
        };
        label(p, c + Vec2::Y * 51.0, sans(19.0).color(RED), &status, 680.0);
        let copy = if let Some(ch) = d.chapter.filter(|_| known) {
            t(ch.ending()[1]).to_owned()
        } else {
            d.text("teaser")
        };
        paragraph(p, icons, Rect::centered(c + Vec2::Y * 110.0, 680.0, 78.0), &copy, sans(18.0).color(INK));
        if d.chapter.is_some_and(|ch| {
            let (n, m) = expeditions::suns(s, ch);
            n == m
        }) {
            let q = c + Vec2::Y * 165.0;
            sun(p, q - Vec2::X * 172.0, 11.0, RED);
            label(p, q, sans(17.0).color(TEAL), t("ui.all_suns"), 316.0);
        }
        let (back, gallery) = journal_buttons(area);
        button(p, back, t("ui.back"), false);
        button(p, gallery, t(if a.gallery { "ui.journal" } else { "ui.gallery" }), true);
    }
}

pub(super) fn journal_buttons(area: Rect) -> (Rect, Rect) {
    let at = area.center() + vec2(0.0, 212.0);
    (Rect::centered(at - Vec2::X * 128.0, 236.0, 50.0), Rect::centered(at + Vec2::X * 128.0, 236.0, 50.0))
}
pub(super) fn error_buttons(area: Rect) -> (Rect, Rect) {
    let at = area.center() + vec2(0.0, 50.0);
    (Rect::centered(at - Vec2::X * 111.0, 210.0, 50.0), Rect::centered(at + Vec2::X * 111.0, 210.0, 50.0))
}

/// Ink studies of the recovered relics.
fn artifact(p: &mut Painter, c: Vec2, ch: Option<Chapter>) {
    p.disc(c, 78.0, INK);
    p.ring(c, 73.0, 1.4, GOLD);
    match ch {
        None | Some(Chapter::Home) => p.diamond(c, 39.0, GREY),
        Some(Chapter::Prologue) => {
            for i in 0..12 {
                let v = Vec2::from_angle(i as f32 * std::f32::consts::PI / 6.0);
                p.line(c + v * 43.0, c + v * 56.0, 2.3, GOLD);
            }
            p.diamond(c, 40.0, GOLD);
            p.diamond(c, 33.0, TEAL);
            p.star(c, 30.0, 0.0, AETHER);
        }
        Some(Chapter::Court) => {
            for sign in [-1.0, 1.0] {
                p.fill(
                    &[
                        c + vec2(0.0, 20.0),
                        c + vec2(6.0 * sign, -12.0),
                        c + vec2(42.0 * sign, -35.0),
                        c + vec2(32.0 * sign, 1.0),
                    ],
                    GOLD,
                );
                p.line(c + vec2(0.0, 20.0), c + vec2(32.0 * sign, -24.0), 2.0, TEAL);
            }
            p.line(c + vec2(0.0, 18.0), c + vec2(0.0, 45.0), 3.2, GOLD);
        }
        Some(Chapter::Roots) => {
            for i in 0..3 {
                let a = i as f32 * std::f32::consts::TAU/3.;
                let d = vec2(a.sin(), -a.cos());
                let side = vec2(d.y, -d.x);
                p.line(c, c+d*36., 10., GOLD_DEEP);
                for j in -2..=2 {
                    let tip = d*47. + side*j as f32*5.;
                    p.line(c+d*26., c+tip, 3., GOLD);
                }
            }
        }
        Some(Chapter::Basalt) => {
            p.diamond(c, 46., GOLD_DEEP);
            p.diamond(c, 39., TEAL);
            p.fill(&[c-vec2(26.,0.), c-vec2(0.,33.), c+vec2(12.,-6.), c+vec2(-7.,12.)], AETHER);
            p.line(c+vec2(-7.,12.), c+vec2(26.,0.), 3., GOLD);
        }
        Some(Chapter::Orrery) => {
            for radius in [42., 34.] {
                for i in 0..32 {
                    let endpoint = |n: i32| {
                        let a = n as f32 * std::f32::consts::TAU / 32.;
                        c + vec2(a.cos(), a.sin()) * radius
                    };
                    p.line(endpoint(i), endpoint(i+1), 3., GOLD);
                }
            }
            p.star(c, 29., 0., GOLD_DEEP);
            p.diamond(c, 10., TEAL);
        }
        Some(Chapter::Lagoon) => {
            p.diamond(c, 45., GOLD_DEEP);
            p.diamond(c, 38., AETHER);
            p.fill(&[c+vec2(-12.,8.), c+vec2(21.,-26.), c+vec2(6.,11.), c+vec2(-19.,28.)], TEAL);
            p.diamond(c, 6., GOLD);
        }
        Some(Chapter::Keep) => {
            p.fill(&[c+vec2(-24.,27.),c+vec2(-12.,-12.),c+vec2(12.,-12.),c+vec2(24.,27.)],AETHER);
            for x in [-18.,0.,18.] {p.diamond(c+vec2(x,-21.),12.,GOLD);}
            p.fill(&[c+vec2(-30.,20.),c+vec2(30.,20.),c+vec2(30.,29.),c+vec2(-30.,29.)],GOLD_DEEP);
        }
        Some(Chapter::Mine) => {
            for (radius,color) in [(41.,GOLD_DEEP),(34.,GOLD),(26.,GOLD_DEEP)] {
                for i in 0..8 {
                    let edge = |j:f32| { let a=j*std::f32::consts::FRAC_PI_4; c+vec2(a.sin(),a.cos())*radius };
                    p.line(edge(i as f32),edge((i+1) as f32),6.,color);
                }
            }
            for x in [-12.,0.,12.] {p.line(c+vec2(x,-16.),c+vec2(x,16.),5.,TEAL);}
        }
        Some(Chapter::Pass) => {
            p.line(c-Vec2::Y*51., c-Vec2::Y*19., 6., GOLD_DEEP);
            p.line(c+Vec2::Y*19., c+Vec2::Y*46., 7., GOLD_DEEP);
            p.fill(&[c+vec2(-34.,30.),c+vec2(-16.,-26.),c+vec2(16.,-26.),c+vec2(34.,30.)],GOLD);
            for y in [5.,14.] { p.line(c+vec2(-21.,y),c+vec2(21.,y),3.,TEAL); }
            p.line(c+vec2(-38.,30.),c+vec2(38.,30.),7.,GOLD_DEEP);
        }
        Some(Chapter::Canopy) => {
            for sign in [-1., 1.] {
                let edge = [vec2(0., 43.), vec2(29., 9.), vec2(31., -11.), vec2(0., -48.)];
                p.fill(&edge.map(|v| c + v * vec2(sign, 1.)), if sign > 0. { GOLD } else { GOLD_DEEP });
                for y in [-12., 2., 16.] {
                    p.line(c + vec2(0., y+9.), c + vec2(sign * 17., y-5.), 3., TEAL);
                }
            }
            p.line(c - Vec2::Y*42., c + Vec2::Y*47., 4., TEAL);
        }
        Some(Chapter::Necropolis) => {
            let d = vec2(0.6, -0.8);
            let n = vec2(0.8, 0.6);
            p.line(c - d * 43., c + d * 58., 6., GOLD);
            p.line(c + d * 58. - n * 9., c + d * 58. + n * 9., 5., TEAL);
            for side in [-1., 1.] {
                p.line(c - d * 59., c - d * 32. + n * side * 10., 10., TEAL);
                p.line(c - d * 32. + n * side * 10., c - d * 12., 10., TEAL);
            }
            p.line(c - d * 56., c - d * 16., 4., GOLD);
            for k in 0..4 {
                sun(p, c + d * (4. + 12. * k as f32), 3.2, RED);
            }
        }
        Some(Chapter::Harbour) => {
            let page = Rect::centered(c, 76.0, 94.0);
            p.rect(page, PAPER);
            p.rounded_outline(page.grow(-5.0), 1.0, 1.0, GOLD_DEEP);
            for n in 0..5 {
                let from = page.min + vec2(13.0, 14.0 + n as f32 * 9.0);
                p.line(from, from + Vec2::X * 48.0, 1.6, GOLD_DEEP);
            }
            sun(p, c + vec2(15.0, 23.0), 13.0, RED);
        }
    }
}

/// Home, and the same expedition again.
pub(super) fn finish_buttons(area: Rect) -> [Rect; 2] {
    let c = area.center() + vec2(0., (area.size().y * 0.5 - 44.).min(247.));
    [-1., 1.].map(|side| Rect::centered(c + Vec2::X * side * 146., 274., 48.))
}

fn finish(p: &mut Painter, area: Rect, d: &Destination, result: Finish, repeat: bool, s: &Settings) {
    let Some(ch) = d.chapter else { return };
    let c = area.center();
    let half = (area.size().x * 0.46).min(436.);
    let h = (area.size().y * 0.5 - 44.).min(247.);
    let at = |x: f32, y: f32| c + vec2(x * half, y * h);
    let panel = Rect::centered(at(0., -0.09), half * 2., h * 1.86);
    let bg = Rect::centered(c, p.w.max(p.h * 16. / 9.), p.h.max(p.w * 9. / 16.));
    p.sprite(bg, p.fonts.pictures[ch as usize], Vec4::ONE);
    p.rect(bg, ABYSS.with_w(0.81));
    p.gradient(panel, [NIGHT, TEAL, NIGHT, ABYSS]);
    p.rounded_outline(panel, 3., 1.5, GOLD);
    p.rounded_outline(panel.grow(-7.), 2., 1., GOLD.with_w(0.35));
    label(
        p,
        at(0., -0.85),
        sans(16.).tracking(0.15).color(GOLD_BRIGHT),
        &t("ui.cleared").to_uppercase(),
        half * 1.7,
    );
    label(p, at(0., -0.65), display(39.).color(IVORY), &d.text("title"), half * 1.78);
    for side in [-1., 1.] {
        p.rect(Rect::centered(at(side * 0.54, -0.48), half * 0.72, 1.), GOLD.with_w(0.6));
        p.diamond(at(side * 0.16, -0.48), 3., GOLD);
    }
    label(p, at(0., -0.48), sans(15.).color(GOLD_BRIGHT), t("ui.stats.time"), half * 0.28);
    let stats = result.stats;
    label(p, at(0., -0.26), display(56.).color(IVORY), &hud::play_time(stats.seconds), half * 1.5);
    if let Some(best) = s.passport.entries.get(&ch).and_then(|e| e.best) {
        let msg = if result.record {
            t("ui.stats.record").to_owned()
        } else {
            tf("ui.best", &[("time", &hud::play_time(best))])
        };
        label(p, at(0., -0.065), sans(17.).color(GOLD_BRIGHT), &msg, half * 1.65);
    }
    let accuracy = if stats.shots == 0 {
        "—".to_string()
    } else {
        format!("{:.0}%", 100. * stats.hits.min(stats.shots) as f32 / stats.shots as f32)
    };
    let rows = [
        ("ui.stats.secrets", format!("{} / {}", result.secrets, expeditions::sun_ids(ch).len())),
        ("ui.stats.gems", result.gems.to_string()),
        ("ui.stats.deaths", stats.deaths.to_string()),
        ("ui.stats.kills", stats.kills.to_string()),
        ("ui.stats.shots", stats.shots.to_string()),
        ("ui.stats.accuracy", accuracy),
    ];
    let bounds = Rect::centered(at(0., 0.39), half * 1.86, h * 0.72);
    p.rect(bounds, PAPER);
    for i in [-1., 1.] {
        p.rect(Rect::centered(at(i * 0.31, 0.39), 1., h * 0.61), TEAL.with_w(0.25));
    }
    for (i, (key, value)) in rows.iter().enumerate() {
        let x = (i as f32 % 3. - 1.) * 0.62;
        let y = if i < 3 { 0.16 } else { 0.50 };
        label(p, at(x, y), sans(16.).color(TEAL), t(key), half * 0.55);
        label(p, at(x, y + 0.135), display(26.).color(INK), value, half * 0.56);
    }
    let [home, again] = finish_buttons(area);
    button(p, home, t("ui.go_home"), !repeat);
    button(p, again, t("ui.repeat"), repeat);
}
