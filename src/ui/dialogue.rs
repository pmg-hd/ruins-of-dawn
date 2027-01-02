//! Subtitles with a typewriter effect, and tutorial hints. Both queue i18n keys.
//!
//! The speaker comes from the key: `say.kaia.*` shows `ui.speaker.kaia`. Keys without a known speaker
//! belong to Kaia, who does most of the talking.
use super::{
    icons::{Icon, IconSet},
    paint::{Painter, Rect},
    text::{Align, Paragraph, display, sans},
    theme::{self, ease_out, ramp},
};
use crate::{i18n, input::Action, types::*};
use std::collections::VecDeque;

const CHARS_PER_SECOND: f32 = 40.0;
const CHARS_PER_TICK: usize = 3;
const FADE: f32 = 0.25;
const HINT_FADE: f32 = 0.45;

/// Name shown above a line, as an i18n key.
fn speaker(key: &str) -> &'static str {
    const KNOWN: [(&str, &str); 3] = [
        ("kaia", "ui.speaker.kaia"),
        ("colossus", "ui.speaker.colossus"),
        ("voice", "ui.speaker.voice"),
    ];
    let id = key.split('.').nth(1).unwrap_or_default();
    KNOWN
        .iter()
        .find(|(n, _)| *n == id)
        .map_or("ui.speaker.kaia", |(_, k)| k)
}

#[derive(Default)]
pub struct Dialogue {
    queue: VecDeque<&'static str>,
    line: Option<&'static str>,
    age: f32,
}
impl Dialogue {
    pub fn say(&mut self, key: &'static str) {
        let last = self.queue.back().copied().or(self.line);
        if last != Some(key) {
            self.queue.push_back(key);
        }
    }
    pub fn clear(&mut self) {
        *self = Self::default();
    }
    fn typing_time(key: &str) -> f32 {
        i18n::t(key).chars().count() as f32 / CHARS_PER_SECOND
    }
    /// Seconds the finished line stays, longer for longer lines.
    fn reading_time(key: &str) -> f32 {
        1.5 + Self::typing_time(key) * 0.9
    }
    /// Kaia's mouth is moving.
    pub fn talking(&self) -> bool {
        self.speech().is_some()
    }
    /// Localised line and fractional character position of the typewriter.
    pub fn speech(&self) -> Option<(&str, f32)> {
        let key = self.line?;
        if speaker(key) != "ui.speaker.kaia" || self.age >= Self::typing_time(key) {
            return None;
        }
        Some((i18n::t(key), self.age * CHARS_PER_SECOND))
    }
    pub fn update(&mut self, dt: f32, ev: &mut Vec<Event>) {
        let Some(key) = self.line else {
            self.line = self.queue.pop_front();
            self.age = 0.0;
            return;
        };
        let ticks = |age: f32| (age * CHARS_PER_SECOND) as usize / CHARS_PER_TICK;
        let before = ticks(self.age);
        self.age += dt;
        if self.age < Self::typing_time(key) && ticks(self.age) != before {
            ev.push(Event::Sfx(Sfx::DialogueTick, Vec3::ZERO));
        }
        if self.age > Self::typing_time(key) + Self::reading_time(key) + FADE {
            self.line = None;
        }
    }

    /// `max` is the widest a line may be; the block grows upwards from `bottom`, its middle.
    /// `size` is relative to the usual letters.
    pub fn draw(&self, p: &mut Painter, icons: &IconSet, bottom: Vec2, max: f32, size: f32) {
        let Some(key) = self.line else { return };
        let end = Self::typing_time(key) + Self::reading_time(key);
        let alpha = ramp(self.age, 0.0, 0.15) * (1.0 - ramp(self.age, end, FADE));
        let style = sans(23.0 * size).shadow(0.85);
        let text = Paragraph::balanced(p.fonts, icons, i18n::t(key), style, max);
        let name = i18n::t(speaker(key));
        let name_style = display(20.0 * size)
            .color(theme::GOLD)
            .tracking(0.12)
            .shadow(0.8);
        let top = bottom.y - text.height();
        p.with_alpha(alpha, |p| {
            let width = text.width().max(220.0);
            let middle = vec2(bottom.x, (top - 34.0 * size + bottom.y) * 0.5);
            p.glow(
                middle,
                vec2(width * 0.95 + 110.0, text.height() + 100.0),
                theme::ABYSS.with_w(0.85),
            );
            let head = vec2(bottom.x, top - 18.0 * size);
            p.text(head, Align::Center, &name_style, name);
            let reach = p.fonts.width(&name_style, name) * 0.5 + 18.0;
            for side in [-1.0, 1.0] {
                let start = head + vec2(side * reach, 0.0);
                p.star(start, 6.0, 0.0, theme::GOLD);
                let tail = start + vec2(side * 74.0, 0.0);
                p.stroke(&[start + vec2(side * 9.0, 0.0), tail], false, 1.2, |t| {
                    theme::GOLD.with_w(0.8 * (1.0 - t))
                });
            }
            let visible = (self.age * CHARS_PER_SECOND) as usize;
            p.paragraph(vec2(bottom.x, top), Align::Center, &text, visible, icons);
        });
    }
}

/// Hints that read differently where only the useful buttons are on screen: there they name what the player sees.
pub(super) const TOUCH_HINTS: [(&str, &str); 14] = [
    ("hint.dive", "hint.touch.dive"),
    ("hint.move", "hint.touch.move"),
    ("hint.grapple", "hint.touch.grapple"),
    ("hint.push", "hint.touch.push"),
    ("hint.slippery", "hint.touch.slippery"),
    ("hint.shoot", "hint.touch.shoot"),
    ("hint.dodge", "hint.touch.dodge"),
    ("combat.hint_focus", "hint.touch.focus"),
    ("combat.hint_heat", "hint.touch.heat"),
    ("combat.hint_guard", "hint.touch.guard"),
    ("combat.hint_cover", "hint.touch.cover"),
    ("combat.hint_blunderbuss", "hint.touch.blunderbuss"),
    ("combat.hint_tear", "hint.touch.tear"),
    ("combat.hint_pull", "hint.touch.pull"),
];
pub fn touch_hint(key: &'static str) -> &'static str {
    let own = TOUCH_HINTS.iter().find(|(k, _)| *k == key);
    own.map_or(key, |(_, k)| k)
}

/// Controls a hint is about, from the last part of its key (`hint.grapple`, `combat.hint_dodge`).
fn hint_controls(key: &str) -> &'static [Icon] {
    use {Action::*, Icon::*};
    let topic = key.rsplit('.').next().unwrap_or_default();
    match topic.trim_start_matches("hint_") {
        "move" => &[Move, Look],
        // These say in words where to touch.
        _ if key.starts_with("hint.touch.") => &[],
        "dive" => &[Do(Crouch), Do(Jump)],
        "shimmy" => &[Move],
        "ledge" | "ledge_jump" | "pole" | "vines" => &[Do(Jump)],
        "push" | "slippery" => &[Do(Interact)],
        "shoot" => &[Do(Aim), Do(Fire)],
        "focus" => &[Do(Aim), Do(Melee)],
        "heat" => &[Do(Melee)],
        "tear" | "pull" => &[Do(Grapple)],
        "blunderbuss" => &[Do(SecondWeapon)],
        name => Icon::NAMES
            .iter()
            .find(|(n, _)| *n == name)
            .map_or(&[], |(_, i)| std::slice::from_ref(i)),
    }
}

#[derive(Default)]
pub struct Hints {
    queue: VecDeque<&'static str>,
    line: Option<&'static str>,
    age: f32,
}
impl Hints {
    pub fn show(&mut self, key: &'static str) {
        if self.line == Some(key) || self.queue.contains(&key) { return }
        // Switch lessons as soon as the guardians close the distance. Keep
        // regular story and traversal hints in their original order.
        if matches!(key, "combat.hint_guard" | "hint.touch.guard")
            && let Some(current @ ("hint.shoot" | "hint.touch.shoot" | "combat.hint_pull" | "hint.touch.pull")) = self.line {
            self.age = self.age.max(Self::lifetime(current) - HINT_FADE);
            self.queue.push_front(key);
        } else {
            self.queue.push_back(key);
        }
    }
    /// Forgets a hint that still waits, and lets it fade if it is on screen.
    pub fn retract(&mut self, key: &'static str) {
        self.queue.retain(|k| *k != key);
        if self.line == Some(key) {
            self.age = self.age.max(Self::lifetime(key) - HINT_FADE);
        }
    }
    pub fn clear(&mut self) {
        *self = Self::default();
    }
    pub fn showing(&self) -> bool {
        self.line.is_some()
    }
    /// The hint on screen is about this control.
    pub fn names(&self, a: Action) -> bool {
        let inline = |k: &str| {
            Icon::NAMES
                .iter()
                .any(|(n, i)| *i == Icon::Do(a) && i18n::t(k).contains(&format!("{{{n}}}")))
        };
        self.line
            .is_some_and(|k| hint_controls(k).contains(&Icon::Do(a)) || inline(k))
    }
    fn lifetime(key: &str) -> f32 {
        4.0 + i18n::t(key).chars().count() as f32 * 0.045
    }
    pub fn update(&mut self, dt: f32) {
        match self.line {
            Some(key) if self.age < Self::lifetime(key) => self.age += dt,
            _ => {
                self.line = self.queue.pop_front();
                self.age = 0.0;
            }
        }
    }
    /// `size` is what the letters may grow to; they stay smaller beside a long row of controls.
    pub fn draw(&self, p: &mut Painter, icons: &IconSet, y: f32, span: (f32, f32), size: f32) {
        let Some(key) = self.line else { return };
        let show = ease_out(ramp(self.age, 0.0, HINT_FADE));
        let alpha = show * (1.0 - ramp(self.age, Self::lifetime(key) - HINT_FADE, HINT_FADE));
        // Diving is a toggle on the D-pad so the same thumb can steer.
        let key = match (key, icons.device) {
            ("hint.dive" | "hint.touch.dive", Device::Gamepad) => "hint.pad.dive",
            ("hint.dive", Device::Touch) if icons.minimal => "hint.touch.dive",
            ("hint.touch.dive", Device::KeyboardMouse) => "hint.dive",
            _ => key,
        };
        let raw = i18n::t(key);
        // Texts that name their controls inline do not need them repeated on the side.
        let mut controls = if raw.contains('{') {
            vec![]
        } else {
            hint_controls(key).to_vec()
        };
        if icons.minimal {
            controls.retain(|c| *c != Icon::Do(Action::Aim));
        }
        const ICON: f32 = 34.0;
        let widths: Vec<f32> = controls
            .iter()
            .map(|i| icons.width(p.fonts, *i, ICON) + 8.0)
            .collect();
        let side = if controls.is_empty() {
            0.0
        } else {
            widths.iter().sum::<f32>() + 28.0
        };
        let max = (p.w - 540.0).clamp(420.0, 760.0);
        let room = ((max - 100.0).min(span.1 - span.0) - side).max(240.0);
        let style = sans(20.0 * size.min(room / 320.0).max(1.0));
        let text = Paragraph::balanced(p.fonts, icons, raw, style, room);
        let size = vec2(side + text.width() + 100.0, text.height().max(ICON) + 30.0);
        // The transparent ends of the ribbon can overlap the HUD, the
        // contents cannot. Keep short hints centred whenever they fit.
        let half = (size.x - 100.0) * 0.5;
        let x = (p.w * 0.5).max(span.0 + half).min(span.1 - half);
        let r = Rect::new(x - size.x * 0.5, y, size.x, size.y);
        p.with_alpha(alpha, |p| {
            p.with_offset(vec2(0.0, (show - 1.0) * 14.0), |p| {
                ribbon_panel(p, r);
                p.star(vec2(x, r.min.y), 9.0, 0.0, theme::GOLD);
                let middle = r.center().y;
                let mut x = r.min.x + 50.0;
                for (icon, width) in controls.iter().zip(&widths) {
                    icons.draw(p, *icon, vec2(x, middle), ICON);
                    x += width;
                }
                if side > 0.0 {
                    let (a, b) = (vec2(x + 5.0, r.min.y + 10.0), vec2(x + 5.0, r.max.y - 10.0));
                    p.fading_line(a, b, 1.2, theme::GOLD.with_w(0.8));
                }
                let start = vec2(
                    r.min.x + 50.0 + side + text.width() * 0.5,
                    middle - text.height() * 0.5,
                );
                p.paragraph(start, Align::Center, &text, usize::MAX, icons);
            });
        });
    }
}

/// Dark band that dissolves sideways between two gold rules.
pub fn ribbon_panel(p: &mut Painter, r: Rect) {
    let (solid, clear) = (theme::NIGHT.with_w(0.9), theme::NIGHT.with_w(0.0));
    let fade = (r.size().x * 0.22).min(90.0);
    let (a, b) = (r.min.x + fade, r.max.x - fade);
    let (y, h) = (r.min.y, r.size().y);
    p.gradient(Rect::new(r.min.x, y, fade, h), [clear, solid, solid, clear]);
    p.rect(Rect::new(a, y, b - a, h), solid);
    p.gradient(Rect::new(b, y, fade, h), [solid, clear, clear, solid]);
    for y in [r.min.y, r.max.y] {
        p.fading_line(
            vec2(r.min.x, y),
            vec2(r.max.x, y),
            1.4,
            theme::GOLD.with_w(0.9),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::{super::touch, *};

    #[test]
    fn lines_queue_and_finish() {
        let mut d = Dialogue::default();
        let mut ev = vec![];
        d.say("game.title");
        d.say("game.title");
        d.say("ui.credits");
        d.update(0.016, &mut ev);
        assert!(d.talking());
        for _ in 0..60 * 4 {
            d.update(1.0 / 60.0, &mut ev);
        }
        assert_eq!(d.line, Some("ui.credits"), "the repeated line is dropped");
        assert!(
            ev.iter()
                .any(|e| matches!(e, Event::Sfx(Sfx::DialogueTick, _)))
        );
        for _ in 0..60 * 4 {
            d.update(1.0 / 60.0, &mut ev);
        }
        assert!(d.line.is_none() && !d.talking());
    }

    #[test]
    fn speakers_come_from_the_key() {
        assert_eq!(speaker("say.colossus.wake"), "ui.speaker.colossus");
        assert_eq!(speaker("say.intro"), "ui.speaker.kaia");
    }

    #[test]
    fn speech_follows_kaia_only_while_the_line_types() {
        let mut d = Dialogue { line: Some("say.colossus.wake"), ..Default::default() };
        assert!(d.speech().is_none());
        d.line = Some("say.abyss");
        d.age = 2.5 / CHARS_PER_SECOND;
        assert_eq!(d.speech(), Some((i18n::t("say.abyss"), 2.5)));
        d.age = Dialogue::typing_time("say.abyss");
        assert!(d.speech().is_none());
    }

    #[test]
    fn guard_replaces_the_shooting_lesson_in_reach() {
        for (aim, guard) in [("hint.shoot", "combat.hint_guard"), ("hint.touch.shoot", "hint.touch.guard"), ("combat.hint_pull", "combat.hint_guard"), ("hint.touch.pull", "hint.touch.guard")] {
            let mut h = Hints::default();
            h.show(aim);
            h.update(0.01);
            h.show(guard);
            for _ in 0..38 { h.update(1.0 / 60.0); }
            assert_eq!(h.line, Some(guard));
        }
    }

    #[test]
    fn hints_show_the_controls_they_teach() {
        assert_eq!(hint_controls("hint.move"), [Icon::Move, Icon::Look]);
        assert_eq!(
            hint_controls("combat.hint_dodge"),
            [Icon::Do(Action::Dodge)]
        );
        assert_eq!(hint_controls("combat.hint_heat"), [Icon::Do(Action::Melee)]);
        assert!(hint_controls("hint.nothing").is_empty());
    }

    /// With only the useful buttons on screen, a hint must not show a control that is not there.
    #[test]
    fn touch_hints_only_name_what_is_on_screen() {
        for (_, key) in TOUCH_HINTS {
            let inline = i18n::t(key).split('{').skip(1);
            let inline = inline.filter_map(|s| Icon::from_name(s.split('}').next()?));
            for icon in hint_controls(key).iter().copied().chain(inline) {
                let there = match icon {
                    Icon::Do(a) => {
                        touch::MINIMAL.iter().any(|b| b.action == a) || a == Action::Grapple
                    }
                    Icon::Move | Icon::Look => key == "hint.touch.move",
                };
                assert!(there, "{key}: {icon:?}");
            }
        }
        assert!(hint_controls("hint.touch.slippery").is_empty());
        assert!(hint_controls("hint.touch.focus").is_empty());
    }

    /// Everything that may pop up without being asked for. It names a button and what it does, once, when she can use it for the first time.
    /// What to do with a place, a riddle or an enemy is for the player to find out: see the thirteenth pillar in docs/campaign/Pillars.md.
    /// Before adding a line here, let the world say it: with light, a sound, a movement.
    const TAUGHT: [&str; 22] = [
        // The prologue.
        "hint.move",
        "hint.jump",
        "hint.ledge",
        "hint.ledge_jump",
        "hint.shimmy",
        "hint.slippery",
        "hint.vines",
        "hint.grapple",
        "hint.pole",
        "hint.push",
        "hint.shoot",
        "hint.dodge",
        // New abilities, wherever they come up first.
        "hint.dive",
        "stealth.crouch",
        "combat.hint_guard",
        "combat.hint_cover",
        "combat.hint_heat",
        "combat.hint_dodge",
        "combat.hint_focus",
        "combat.hint_blunderbuss",
        "combat.hint_pull",
        // The one exception: what hangs loose on a giant can be torn off.
        "combat.hint_tear",
    ];

    #[test]
    fn nothing_tells_her_what_to_do_unless_she_asks() {
        use crate::{chapter::Chapter, world::{UseKind, level::{self, build::Action}}};
        let mut asked = vec![];
        for chapter in Chapter::ALL {
            let level = level::build(chapter);
            asked.extend(level.usables.iter().filter_map(|u| match u.kind { UseKind::Inscription(k) => Some(k), _ => None }));
            for t in &level.triggers {
                if let Action::Hint(k) = t.act {
                    assert!(TAUGHT.contains(&k), "{chapter:?}: {k} comes up by itself");
                }
            }
        }
        // Every text of this kind is one of those, its version for other controls, or something she reads.
        let other = |k: &str| k == "hint.pad.dive" || TOUCH_HINTS.iter().any(|(own, touch)| *touch == k && TAUGHT.contains(own));
        let odd: Vec<_> = i18n::keys()
            .filter(|k| ["hint.", "combat.hint", "stealth."].iter().any(|p| k.starts_with(p)))
            .filter(|k| !TAUGHT.contains(k) && !other(k) && !asked.contains(k))
            .collect();
        assert!(odd.is_empty(), "nobody asked for {odd:?}");
    }
}
