//! In-game overlay: health, focus, collectables, objective, prompt, reticle and boss bar.
use super::{
    Hud,
    icons::{self, Icon, IconSet},
    paint::{Painter, Rect},
    text::{Align, Paragraph, Style, display, sans},
    theme::{self, approach, ease_back, ease_in_out, ease_out, ramp},
    touch::{self, Layout},
};
use crate::{
    enemies::tear::Armour,
    i18n::{t, tf},
    input::Action,
    types::*,
};
use std::f32::consts::{PI, TAU};

/// The gauges leave a gap at the bottom of the circle.
const GAUGE_START: f32 = PI * 0.75;
const GAUGE_SWEEP: f32 = PI * 1.5;
const OBJECTIVE_SECONDS: f32 = 7.0;
const COUNTER_SECONDS: f32 = 4.0;
const MAX_MEDKITS: u32 = 5;
const LOW_HEALTH: f32 = 0.3;

/// Keeps showing its last value while it fades out.
#[derive(Default)]
struct Lingering<T> {
    value: Option<T>,
    shown: f32,
}
impl<T: PartialEq> Lingering<T> {
    fn update(&mut self, now: Option<T>, rate: f32, dt: f32) {
        let present = now.is_some();
        if present && now != self.value {
            self.value = now;
            self.shown *= 0.3;
        }
        approach(&mut self.shown, if present { 1.0 } else { 0.0 }, rate, dt);
    }
}

/// Armour of a boss under its health bar: one small plate for each of its own. They split and fall when she tears them off.
#[derive(Default)]
struct Plates {
    now: Armour,
    shown: f32,
    /// Seconds since each one came off; those that were off when the fight came up do not fall again.
    fallen: [f32; 8],
}
impl Plates {
    const LONG: f32 = 1.1;
    fn update(&mut self, h: Option<Armour>, dt: f32) {
        self.fallen.iter_mut().for_each(|t| *t += dt);
        if let Some(a) = h {
            let fresh = self.shown < 0.01 || a.count != self.now.count;
            for k in 0..8 {
                let (off, was) = (a.torn >> k & 1 == 1, self.now.torn >> k & 1 == 1);
                if off && (fresh || !was) {
                    self.fallen[k] = if fresh { Self::LONG } else { 0.0 };
                }
            }
            self.now = a;
        }
        approach(&mut self.shown, f32::from(h.is_some()), 5.0, dt);
    }
    fn draw(&self, p: &mut Painter, c: Vec2, time: f32) {
        if self.shown < 0.01 {
            return;
        }
        // Heater shield, as two halves with a jagged seam between them.
        const R: f32 = 12.0;
        const RIGHT: [Vec2; 7] = [vec2(0.10, -0.92), vec2(0.82, -0.72), vec2(0.78, 0.18), vec2(0.0, 1.05), vec2(0.16, 0.45), vec2(-0.14, 0.05), vec2(0.18, -0.42)];
        const LEFT: [Vec2; 7] = [vec2(0.10, -0.92), vec2(0.18, -0.42), vec2(-0.14, 0.05), vec2(0.16, 0.45), vec2(0.0, 1.05), vec2(-0.78, 0.18), vec2(-0.82, -0.72)];
        let half = |p: &mut Painter, side: &[Vec2; 7], at: Vec2, turn: f32, size: f32, color: Vec4| {
            let spin = Vec2::from_angle(turn);
            let points = side.map(|v| at + spin.rotate(v) * size);
            p.fill(&points, color);
        };
        p.with_alpha(ease_out(self.shown), |p| {
            for k in 0..self.now.count as usize {
                let at = c + vec2((k as f32 - (self.now.count as f32 - 1.0) * 0.5) * 35.0, 0.0);
                let torn = self.now.torn >> k & 1 == 1;
                let loose = !torn && self.now.loose == Some(k as u8);
                // The empty place stays.
                half(p, &LEFT, at, 0.0, R + 2.6, theme::NIGHT.with_w(if torn { 0.55 } else { 0.9 }));
                half(p, &RIGHT, at, 0.0, R + 2.6, theme::NIGHT.with_w(if torn { 0.55 } else { 0.9 }));
                if !torn {
                    let shake = if loose { vec2((time * 47.0).sin(), (time * 39.0).cos()) * 0.9 } else { Vec2::ZERO };
                    let gap = if loose { 1.3 + 0.7 * (time * 9.0).sin() } else { 0.0 };
                    if loose {
                        p.glow(at, vec2(22.0, 22.0), theme::WARNING.with_w(0.45 + 0.2 * (time * 9.0).sin()));
                    }
                    half(p, &LEFT, at + shake - vec2(gap, 0.0), 0.0, R, theme::GOLD);
                    half(p, &RIGHT, at + shake + vec2(gap, 0.0), 0.0, R, theme::GOLD_BRIGHT);
                    continue;
                }
                p.polygon(&[vec2(-0.82, -0.72), vec2(0.10, -0.92), vec2(0.82, -0.72), vec2(0.78, 0.18), vec2(0.0, 1.05), vec2(-0.78, 0.18)].map(|v| at + v * (R - 1.5)), |_| theme::DANGER.with_w(0.28));
                let t = self.fallen[k];
                if t < Self::LONG {
                    let fade = 1.0 - ramp(t, 0.55, Self::LONG - 0.55);
                    let (x, y) = (26.0 * t, -34.0 * t + 120.0 * t * t);
                    p.glow(at, vec2(40.0, 30.0) * (1.0 + t), theme::IVORY.with_w(0.8 * (1.0 - ramp(t, 0.0, 0.35))));
                    half(p, &LEFT, at + vec2(-x, y), -3.4 * t, R, theme::GOLD.with_w(fade));
                    half(p, &RIGHT, at + vec2(x, y * 0.92), 4.0 * t, R, theme::GOLD_BRIGHT.with_w(fade));
                }
            }
        });
    }
}

/// Number that pops up when it changes.
struct Counter {
    value: u32,
    since: f32,
}
impl Default for Counter {
    fn default() -> Self {
        Self {
            value: 0,
            since: f32::MAX,
        }
    }
}
impl Counter {
    fn update(&mut self, value: u32, dt: f32) {
        self.since += dt;
        if value != self.value {
            // Going back to zero is a new game, not news.
            self.since = if value == 0 { f32::MAX } else { 0.0 };
            self.value = value;
        }
    }
    fn alpha(&self) -> f32 {
        1.0 - ramp(self.since, COUNTER_SECONDS, 0.6)
    }
    fn pop(&self) -> f32 {
        1.0 + 0.4 * (1.0 - ease_out(ramp(self.since, 0.0, 0.45)))
    }
}

/// The hook in a fight: a picture of it that fills up again like a clock, and glints once when it is ready.
#[derive(Default)]
struct Recharge {
    level: f32,
    shown: f32,
    /// Seconds left of the glint, and until it goes.
    glint: f32,
    stay: f32,
}
impl Recharge {
    const GLINT: f32 = 0.55;
    /// It stays this long in a fight, even if there is nobody to throw it at any more.
    const LINGER: f32 = 1.4;
    /// Without a level it is ready, and nobody is there. After the fight it goes as it is.
    fn update(&mut self, level: Option<f32>, fight: bool, dt: f32) {
        self.glint = (self.glint - dt).max(0.0);
        self.stay = if !fight { 0.0 } else if level.is_some() { Self::LINGER } else { (self.stay - dt).max(0.0) };
        if fight {
            let now = level.unwrap_or(1.0);
            if now >= 1.0 && self.level < 1.0 && self.shown > 0.1 {
                (self.glint, self.stay) = (Self::GLINT, Self::LINGER);
            }
            if now < 1.0 { self.glint = 0.0 }
            self.level = now;
        }
        approach(&mut self.shown, f32::from(self.stay > 0.0), 9.0, dt);
    }
    fn draw(&self, p: &mut Painter, c: Vec2) {
        if self.shown < 0.02 {
            return;
        }
        const R: f32 = 19.0;
        let full = self.level >= 1.0;
        let glint = self.glint / Self::GLINT;
        p.with_alpha(self.shown, |p| {
            p.glow(c, Vec2::splat(R * 1.9), theme::ABYSS.with_w(0.6));
            p.disc(c, R, theme::NIGHT.with_w(0.82));
            p.ring(c, R, 3.4, theme::MIST.with_w(0.28));
            let start = -PI * 0.5;
            p.arc(c, R, start, start + TAU * self.level.clamp(0.0, 1.0), 3.4, |_| if full { theme::GOLD_BRIGHT } else { theme::AETHER });
            let color = if full { theme::GOLD_BRIGHT } else { theme::MIST };
            p.with_alpha(if full { 1.0 } else { 0.6 }, |p| icons::pictogram(p, c, R * 0.72, Action::Grapple, color));
            if glint > 0.0 {
                p.glow(c, Vec2::splat(R * (1.4 + 1.6 * (1.0 - glint))), theme::GOLD_BRIGHT.with_w(0.8 * glint));
                p.ring(c, R + 15.0 * (1.0 - glint), 2.2 * glint, theme::IVORY.with_w(glint));
                p.star(c + vec2(0.66, -0.66) * R, 11.0 * (PI * glint).sin(), 0.6 * glint, theme::IVORY);
            }
        });
    }
}

/// Eased copies of the values in `Hud`.
#[derive(Default)]
pub struct HudState {
    /// It has seen the game. Until then nothing may ease from zero, or a healthy Kaia seems to recover.
    pub started: bool,
    time: f32,
    pub hp: f32,
    /// Trails behind `hp` to show how much a hit took.
    hp_lag: f32,
    focus: f32,
    heat: f32,
    medkits: Counter,
    gems: Counter,
    secrets: Counter,
    loads: Counter,
    /// The blunderbuss is out: its loads stay on screen.
    lead: f32,
    objective: &'static str,
    objective_age: f32,
    prompt: Lingering<&'static str>,
    lock: f32,
    reticle: f32,
    cover: f32,
    fight: f32,
    boss: Lingering<&'static str>,
    boss_hp: f32,
    boss_lag: f32,
    boss_phase: u8,
    boss_phase_age: f32,
    plates: Plates,
    hook: Recharge,
}

impl HudState {
    pub fn update(&mut self, dt: f32, h: &Hud) {
        if !self.started {
            *self = Self::starting(h);
        }
        self.time += dt;
        approach(&mut self.hp, h.hp, 12.0, dt);
        let lag = if h.hp > self.hp_lag { 12.0 } else { 2.2 };
        approach(&mut self.hp_lag, h.hp, lag, dt);
        approach(&mut self.focus, h.focus, 10.0, dt);
        approach(&mut self.heat, h.heat, 16.0, dt);
        approach(
            &mut self.reticle,
            if h.reticle { 1.0 } else { 0.0 },
            14.0,
            dt,
        );
        approach(
            &mut self.lock,
            if h.lock.is_some() { 1.0 } else { 0.0 },
            12.0,
            dt,
        );
        approach(&mut self.cover, h.cover, 5.0, dt);
        approach(&mut self.fight, if h.fight { 1.0 } else { 0.0 }, 5.0, dt);
        self.medkits.update(h.medkits, dt);
        self.gems.update(h.gems, dt);
        self.secrets.update(h.secrets, dt);
        self.loads.update(h.arms.loads, dt);
        approach(&mut self.lead, (h.arms.weapon == Weapon::Blunderbuss) as u8 as f32, 9.0, dt);
        self.prompt.update(h.prompt, 14.0, dt);
        self.objective_age += dt;
        if self.objective != h.objective {
            self.objective = h.objective;
            self.objective_age = 0.0;
        }
        self.update_boss(dt, h);
        self.plates.update(h.armour, dt);
        self.hook.update(h.hook, h.fight, dt);
    }
    fn update_boss(&mut self, dt: f32, h: &Hud) {
        let (name, hp, phase) = h
            .boss
            .map_or((None, 0.0, 0), |(n, hp, phase)| (Some(n), hp, phase));
        if name.is_some() && self.boss.shown < 0.01 {
            // The bar fills up while it appears.
            (self.boss_hp, self.boss_lag, self.boss_phase) = (0.0, 0.0, phase);
        }
        self.boss.update(name, 5.0, dt);
        let (fall, trail) = if hp > self.boss_hp {
            (3.0, 3.0)
        } else {
            (14.0, 1.8)
        };
        approach(&mut self.boss_hp, hp, fall, dt);
        approach(&mut self.boss_lag, hp, trail, dt);
        self.boss_phase_age += dt;
        if name.is_some() && phase != self.boss_phase {
            self.boss_phase = phase;
            self.boss_phase_age = 0.0;
        }
    }
    /// What she brings along into the first frame; everything else appears as usual.
    pub fn starting(h: &Hud) -> Self {
        let still = |value| Counter {
            value,
            ..Default::default()
        };
        Self {
            started: true,
            hp: h.hp,
            hp_lag: h.hp,
            focus: h.focus,
            medkits: still(h.medkits),
            gems: still(h.gems),
            secrets: still(h.secrets),
            loads: still(h.arms.loads),
            lead: (h.arms.weapon == Weapon::Blunderbuss) as u8 as f32,
            ..Default::default()
        }
    }
    /// State that has finished easing, for screenshots taken without the frames before them.
    pub fn settled(h: &Hud, time: f32) -> Self {
        let shown = |on: bool| if on { 1.0 } else { 0.0 };
        let (boss, boss_hp, phase) = h
            .boss
            .map_or((None, 0.0, 1), |(n, hp, phase)| (Some(n), hp, phase));
        Self {
            time,
            heat: h.heat,
            objective: h.objective,
            objective_age: 2.0,
            prompt: Lingering {
                value: h.prompt,
                shown: shown(h.prompt.is_some()),
            },
            plates: Plates { now: h.armour.unwrap_or_default(), shown: shown(h.armour.is_some()), fallen: [Plates::LONG; 8] },
            lock: shown(h.lock.is_some()),
            reticle: shown(h.reticle),
            cover: h.cover,
            fight: shown(h.fight),
            boss: Lingering {
                value: boss,
                shown: shown(boss.is_some()),
            },
            boss_hp,
            boss_lag: boss_hp,
            boss_phase: phase,
            boss_phase_age: 10.0,
            hook: Recharge { level: h.hook.unwrap_or_default(), shown: shown(h.hook.is_some()), glint: 0.0, stay: Recharge::LINGER },
            ..Self::starting(h)
        }
    }
    /// The objective toast returns when play resumes, as a reminder.
    pub fn remind_objective(&mut self) {
        self.objective_age = self.objective_age.min(OBJECTIVE_SECONDS - 3.0).max(0.6);
    }

    pub fn draw(&self, p: &mut Painter, h: &Hud, icons: &IconSet, layout: Layout) {
        if !self.started {
            return Self::starting(h).draw(p, h, icons, layout);
        }
        let left = touch::safe_margin(p.w);
        self.draw_cover(p, corner(p, icons.device, layout));
        self.draw_vitals(p, vec2(left + 58.0, 64.0), h);
        self.draw_agility(p, vec2(left + 122.0, 108.0), h, icons);
        self.draw_objective(p, vec2(left + 18.0, 138.0), icons);
        if let Some(at) = h.prey {
            draw_grapple_mark(p, at / p.scale(), 0.72, icons, self.time);
        }
        if icons.device != Device::Touch {
            self.hook.draw(p, vec2(left + 40.0, 234.0));
        }
        self.draw_reticle(p, h);
        self.draw_boss(p);
        self.draw_prompt(p, icons, layout);
        if h.can_release && icons.device != Device::Touch {
            let below = if self.prompt.value.is_some() { 54. } else { 0. };
            pill(p, Some((icons, Icon::Do(Action::Slide))), t("ui.touch.drop"),
                (vec2(p.w * 0.5 + 132., p.h * 0.5 + 40. + below), Align::Left), (220., 48.));
        }
    }

    pub(super) fn draw_at_home(&self,p:&mut Painter,h:&Hud,icons:&IconSet,layout:Layout){
        // Only contextual controls matter in free play. Keep the pool clear of
        // expedition life, ammo and oxygen gauges.
        let left=touch::safe_margin(p.w);
        self.draw_agility(p,vec2(left+18.,41.),h,icons);
        self.draw_reticle(p,h);
        if self.prompt.value==h.prompt { self.draw_prompt(p,icons,layout); }
    }

    /// A flake, a sun or a drop: cold, heat or soaked clothes cost her strength. It only shows once she feels it.
    fn draw_comfort(&self, p: &mut Painter, at: Vec2, h: &Hud) {
        let strain = ramp(h.strain.abs(), 0.16, 0.14);
        let wet = ramp(h.damp, 0.34, 0.14) * (1.0 - strain);
        let axis = |k: usize, n: usize| Vec2::from_angle(k as f32 / n as f32 * std::f32::consts::TAU);
        let bed = |p: &mut Painter| {
            p.disc(at, 13.5, theme::NIGHT.with_w(0.78));
        };
        if strain > 0.0 {
            p.with_alpha(strain, |p| {
                bed(p);
                // The ring closes as it gets worse.
                let cold = h.strain > 0.0;
                let ink = if cold { vec4(0.62, 0.88, 1.0, 1.0) } else { vec4(1.0, 0.68, 0.30, 1.0) };
                p.ring(at, 13.0, 1.0 + 1.6 * h.strain.abs(), ink);
                if cold {
                    for k in 0..6 {
                        let d = axis(k, 6);
                        p.capsule(at, at + d * 8.5, 1.6, ink);
                        for side in [-0.9, 0.9] {
                            p.capsule(at + d * 5.0, at + d * 5.0 + Vec2::from_angle(side).rotate(d) * 3.2, 1.3, ink);
                        }
                    }
                } else {
                    p.disc(at, 4.2, ink);
                    for k in 0..8 {
                        p.capsule(at + axis(k, 8) * 6.2, at + axis(k, 8) * 9.0, 1.7, ink);
                    }
                }
            });
        }
        if wet > 0.0 {
            p.with_alpha(wet, |p| {
                bed(p);
                let ink = vec4(0.50, 0.80, 0.96, 1.0);
                p.disc(at + vec2(0.0, 2.6), 4.9, ink);
                p.fill(&[at + vec2(0.0, -8.5), at + vec2(4.6, 1.0), at + vec2(-4.6, 1.0)], ink);
            });
        }
    }

    fn draw_agility(&self, p: &mut Painter, origin: Vec2, h: &Hud, icons: &IconSet) {
        if let Some(air) = h.air {
            let color = if air < 0.22 { theme::DANGER } else { vec4(0.39, 0.94, 1.0, 1.0) };
            let length = if h.depth > 0.0 { 252. } else { 181. };
            p.capsule(origin, origin + vec2(length, 0.), 23.0, theme::NIGHT.with_w(0.8));
            if h.depth > 0.0 {
                let at = origin + vec2(192., 0.);
                let ink = vec4(0.60, 0.96, 1.0, 1.0);
                for side in [-1., 1.] {
                    p.capsule(at + vec2(side * 5., 1.), at - vec2(0., 4.), 2.5, ink);
                }
                p.capsule(at + vec2(0., 5.), at - vec2(0., 3.), 2.5, ink);
                p.text(origin + vec2(252., 0.), Align::Right, &sans(16.).color(ink), &format!("{:.1} m", h.depth.max(0.1)));
            }
            p.text(origin, Align::Left, &sans(16.).color(color), t("ui.hud.air"));
            let start = origin + vec2(46., 0.);
            p.capsule(start, start + vec2(130., 0.), 7., theme::MIST.with_w(0.3));
            if air > 0.0 {
                p.capsule(start, start + vec2(130. * air, 0.), 7., color);
            }
        } else if let Some((value, tired, sprint)) = h.stamina {
            let color = if tired { theme::DANGER } else if value < 0.25 { theme::WARNING } else { theme::GOLD_BRIGHT };
            let at = |t: f32| origin + vec2(24.0 + t * 141.0, 0.0);
            p.glow(origin + vec2(84.0, 0.0), vec2(133.0, 23.0), theme::ABYSS.with_w(0.55));
            p.capsule(origin + vec2(5.0, 0.0), at(1.0), 21.0, theme::NIGHT.with_w(0.78));
            icons::pictogram(p, origin + vec2(7.0, 0.0), 11.0, Action::Sprint, if sprint || tired { color } else { theme::MIST });
            p.capsule(at(0.0), at(1.0), 6.5, theme::MIST.with_w(0.32));
            if value > 0.0 {
                p.capsule(at(0.0), at(value), 6.5, color);
                p.glow(at(value), vec2(10.0, 9.0), color.with_w(0.6));
            }
            for tick in 1..5 {
                let c = at(tick as f32 * 0.2);
                p.line(c + vec2(1.0, -4.0), c + vec2(-1.0, 4.0), 1.7, theme::NIGHT);
            }
            if tired {
                p.diamond(at(crate::player::RECOVER_AT), 4.6, theme::IVORY);
                // On narrow screens the tutorial starts right beside the bar.
                let text = t("ui.hud.exhausted");
                let label = sans(17.0).color(theme::GOLD_BRIGHT).shadow(1.0);
                if p.w >= 1280.0 {
                    p.text(at(1.0) + vec2(20.0, 0.0), Align::Left, &label, text);
                } else {
                    p.text(at(0.5) - vec2(0.0, 21.0), Align::Center, &label, text);
                }
            }
        }
        self.draw_comfort(p, origin - vec2(27.0, 0.0), h);
        if let Some((at, left)) = h.incoming {
            // The two wings close on the shield when the timing window opens.
            let ready = left <= crate::player::PARRY;
            let open = ramp(left, crate::player::PARRY, 0.28);
            let color = if ready { theme::GOLD_BRIGHT } else { theme::IVORY };
            p.with_alpha(1.0 - ramp(left, 0.38, 0.1), |p| {
                if ready { p.glow(at, Vec2::splat(45.0), theme::GOLD.with_w(0.8)); }
                p.disc(at, 18.0, theme::ABYSS.with_w(0.86));
                p.ring(at, 17.0, if ready { 2.5 } else { 1.2 }, color);
                icons::pictogram(p, at, 17.5, Action::Guard, color);
                for side in [-1.0, 1.0] {
                    let tip = at + vec2(21.0 + 15.0 * open, 0.0) * side;
                    let tail = tip + vec2(7.0 * side, 0.0);
                    for y in [-7.0, 7.0] {
                        p.capsule(tip, tail + vec2(0.0, y), 5.0, theme::ABYSS.with_w(0.65));
                        p.capsule(tip, tail + vec2(0.0, y), 2.7, color);
                    }
                }
            });
        }
        let left = origin + vec2(-100.0, 174.0);
        if h.chain >= 2 {
            let ttl = h.chain_time;
            p.with_alpha((ttl * 4.0).min(1.0), |p| {
                let c = left + vec2(54.0, 0.0);
                p.glow(c, vec2(126.0, 54.0), theme::ABYSS.with_w(0.76));
                let pop = 1.0 + 0.24 * ramp(ttl, crate::combat::CHAIN_TIME - 0.20, 0.20);
                let count = format!("{}×", h.chain);
                let style = display(34.0 * pop).color(theme::GOLD_BRIGHT).shadow(0.96);
                let at = left + vec2(8.0 + p.fonts.width(&style, &count), 2.0);
                p.text(left, Align::Left, &style, &count);
                p.text(at, Align::Left, &sans(17.0).shadow(0.98), t("ui.hud.combo"));
                let start = left + vec2(0.0, 23.0);
                p.capsule(start, start + vec2(109.0, 0.0), 3.5, theme::NIGHT);
                p.capsule(start, start + vec2(109.0 * ttl / crate::combat::CHAIN_TIME, 0.0), 3.5, theme::GOLD);
                // What the count has earned her: a fist and a boot that fill with light.
                let ready = h.earned >= 1.0;
                let glow = if ready { 0.75 + 0.25 * (self.time * 7.0).sin() } else { 0.0 };
                for (k, action) in [Action::Melee, Action::Kick].into_iter().enumerate() {
                    let c = vec2(at.x + p.fonts.width(&sans(17.0), t("ui.hud.combo")) + 23.0 + 31.0 * k as f32, left.y + 1.0);
                    if ready { p.glow(c, Vec2::splat(28.0), theme::GOLD.with_w(0.6 * glow)) }
                    let part = ((h.earned * 2.0) - k as f32).clamp(0.0, 1.0);
                    let color = if ready { theme::GOLD_BRIGHT } else { theme::MIST.lerp(theme::GOLD, part) };
                    p.with_alpha(0.35 + 0.65 * part, |p| icons::pictogram(p, c, 13.5, action, color));
                }
            });
        }
        if h.counter > 0.0 {
            let button = if icons.minimal { Action::Fire } else { Action::Melee };
            p.with_alpha((h.counter * 7.0).min(1.0), |p| {
                pill(p, Some((icons, Icon::Do(button))), t("ui.hud.counter"), (left + vec2(0.0, 64.0), Align::Left), (226.0, 46.0));
            });
        }
    }

    fn draw_vitals(&self, p: &mut Painter, c: Vec2, h: &Hud) {
        const R: f32 = 40.0;
        p.glow(c, Vec2::splat(R * 2.0), theme::ABYSS.with_w(0.5));
        p.disc(c, R - 13.0, theme::NIGHT.with_w(0.62));
        let color = theme::health_color(self.hp);
        let danger = if self.hp < LOW_HEALTH {
            0.5 + 0.5 * (self.time * 6.0).sin()
        } else {
            0.0
        };
        if danger > 0.0 {
            p.glow(c, Vec2::splat(R * 1.9), theme::DANGER.with_w(0.5 * danger));
        }
        let at = |v: f32| GAUGE_START + GAUGE_SWEEP * v.clamp(0.0, 1.0);
        p.arc(c, R, at(0.0), at(1.0), 8.0, |_| theme::NIGHT.with_w(0.78));
        p.arc(c, R, at(self.hp), at(self.hp_lag), 5.0, |_| {
            theme::IVORY.with_w(0.75)
        });
        let deep = theme::mix(color, theme::NIGHT, 0.25);
        p.arc(c, R, at(0.0), at(self.hp), 5.0, |t| {
            theme::mix(deep, color, t)
        });
        p.arc(c, R + 5.6, at(0.0), at(1.0), 1.1, |_| {
            theme::GOLD.with_w(0.85)
        });
        for end in [0.0, 1.0] {
            p.diamond(c + Vec2::from_angle(at(end)) * (R + 5.6), 3.2, theme::GOLD);
        }
        self.draw_focus(p, c, R - 9.0);
        icons::heart(p, c + vec2(0.0, 1.0), 12.0 * (1.0 + 0.12 * danger), color);
        p.star(c + vec2(0.0, R + 1.0), 7.0, 0.0, theme::GOLD);
        self.draw_counters(p, c + vec2(R + 24.0, -16.0), h.secrets_total);
    }
    fn draw_focus(&self, p: &mut Painter, c: Vec2, r: f32) {
        let end = GAUGE_START + GAUGE_SWEEP * self.focus.clamp(0.0, 1.0);
        p.arc(c, r, GAUGE_START, GAUGE_START + GAUGE_SWEEP, 2.6, |_| {
            theme::AETHER.with_w(0.18)
        });
        p.arc(c, r, GAUGE_START, end, 2.6, |_| theme::AETHER);
        if self.focus > 0.98 {
            let pulse = 0.5 + 0.5 * (self.time * 3.0).sin();
            p.arc(c, r, GAUGE_START, end, 7.0, |_| {
                theme::AETHER.with_w(0.14 + 0.16 * pulse)
            });
        }
    }
    fn draw_counters(&self, p: &mut Painter, origin: Vec2, total: u32) {
        for i in 0..MAX_MEDKITS {
            let full = i < self.medkits.value;
            let pop = if i + 1 == self.medkits.value {
                self.medkits.pop()
            } else {
                1.0
            };
            p.with_alpha(if full { 0.95 } else { 0.55 }, |p| {
                icons::medkit(
                    p,
                    origin + vec2(8.0 + i as f32 * 25.0, 0.0),
                    9.0 * pop,
                    full,
                );
            });
        }
        let style = sans(20.0).shadow(0.8);
        let mut x = origin.x + 8.0;
        let y = origin.y + 31.0;
        let secrets = format!("{}/{}", self.secrets.value, total);
        type Draw = fn(&mut Painter, Vec2, f32);
        let rows: [(&Counter, f32, String, Draw); 3] = [
            (&self.loads, self.lead, self.loads.value.to_string(), icons::load),
            (&self.gems, 0.0, self.gems.value.to_string(), icons::gem),
            (&self.secrets, 0.0, secrets, icons::secret),
        ];
        for (counter, least, text, icon) in rows {
            let alpha = counter.alpha().max(least);
            if alpha <= 0.01 {
                continue;
            }
            p.with_alpha(alpha, |p| {
                icon(p, vec2(x, y), 11.0 * counter.pop());
                p.text(vec2(x + 17.0, y), Align::Left, &style, &text);
            });
            x += 46.0 + p.fonts.width(&style, &text);
        }
    }

    fn draw_objective(&self, p: &mut Painter, at: Vec2, icons: &IconSet) {
        if self.objective.is_empty() {
            return;
        }
        let age = self.objective_age;
        let show = ease_out(ramp(age, 0.3, 0.5));
        // After the toast only a faint reminder stays.
        let rest = ease_in_out(ramp(age, OBJECTIVE_SECONDS, 1.2));
        let text = Paragraph::new(
            p.fonts,
            icons,
            t(self.objective),
            sans(19.0).shadow(0.8),
            300.0,
        );
        p.with_alpha(show * (1.0 - 0.1 * rest), |p| {
            p.with_offset(vec2((show - 1.0) * 30.0, 0.0), |p| {
                let bottom = at.y + 16.0 + text.height();
                // Dark plate that fades out to the right, or pale text gets lost before clouds and sunlit stone.
                let plate = Rect::new(at.x - 14.0, at.y - 18.0, 372.0, bottom - at.y + 30.0);
                let dark = 0.84 - 0.16 * rest;
                p.rounded(plate, 10.0, |v| {
                    let across = (v.x - plate.min.x) / plate.size().x;
                    theme::ABYSS.with_w(dark * (2.0 - 2.0 * across).min(1.0))
                });
                p.star(vec2(at.x, at.y), 9.0, 0.0, theme::GOLD);
                let label = display(17.0)
                    .color(theme::GOLD_BRIGHT)
                    .tracking(0.12)
                    .shadow(0.95);
                p.text(
                    vec2(at.x + 18.0, at.y),
                    Align::Left,
                    &label,
                    t("ui.hud.objective"),
                );
                p.line(
                    vec2(at.x, at.y + 14.0),
                    vec2(at.x, bottom),
                    1.2,
                    theme::GOLD.with_w(0.55),
                );
                p.paragraph(
                    vec2(at.x + 18.0, at.y + 14.0),
                    Align::Left,
                    &text,
                    usize::MAX,
                    icons,
                );
            });
        });
    }

    fn draw_reticle(&self, p: &mut Painter, h: &Hud) {
        match h.lock {
            Some((pos, hp)) => {
                self.draw_lock(p, pos / p.scale(), hp);
                self.draw_heat(p, pos / p.scale());
            }
            None if self.reticle > 0.02 => {
                let c = vec2(p.w, p.h) * 0.5;
                p.with_alpha(self.reticle, |p| {
                    draw_crosshair(p, c, 1.0 + self.heat * 0.7)
                });
                self.draw_heat(p, c);
            }
            None => {}
        }
    }
    fn draw_lock(&self, p: &mut Painter, c: Vec2, hp: f32) {
        let r = 27.0 + 26.0 * (1.0 - self.lock);
        let spin = self.time * 0.7;
        p.with_alpha(self.lock, |p| {
            p.ring(c, r, 5.0, theme::ABYSS.with_w(0.35));
            p.ring(c, r, 1.2, theme::IVORY.with_w(0.5));
            let start = -PI * 0.5;
            p.arc(c, r, start, start + TAU * hp.clamp(0.0, 1.0), 3.2, |_| {
                theme::DANGER
            });
            for i in 0..4 {
                let dir = Vec2::from_angle(spin + i as f32 * PI * 0.5);
                let side = dir.perp();
                let tip = c + dir * (r + 5.0);
                p.fill(
                    &[
                        tip,
                        tip + dir * 9.0 + side * 5.0,
                        tip + dir * 9.0 - side * 5.0,
                    ],
                    theme::GOLD,
                );
            }
            p.star(c, 7.0, 0.0, theme::IVORY.with_w(0.9));
        });
    }
    /// Pistol heat, only while there is some.
    fn draw_heat(&self, p: &mut Painter, c: Vec2) {
        if self.heat < 0.03 {
            return;
        }
        // Red is kept for the overheated state, when the pistols refuse to fire.
        let over = self.heat > 0.95;
        let blink = if over {
            0.6 + 0.4 * (self.time * 22.0).sin()
        } else {
            1.0
        };
        let warm = theme::mix(theme::IVORY, theme::WARNING, ramp(self.heat, 0.3, 0.5));
        let color = if over { theme::DANGER } else { warm }.with_w(blink);
        let (r, from, to) = (46.0, PI * 0.28, -PI * 0.28);
        p.with_alpha(ramp(self.heat, 0.03, 0.1), |p| {
            p.arc(c, r, from, to, 6.0, |_| theme::ABYSS.with_w(0.45));
            p.arc(
                c,
                r,
                from,
                from + (to - from) * self.heat.min(1.0),
                3.4,
                |_| color,
            );
        });
    }

    fn draw_boss(&self, p: &mut Painter) {
        let Some(name) = self.boss.value.filter(|_| self.boss.shown > 0.01) else {
            return;
        };
        let show = self.boss.shown;
        let width = (p.w - 620.0).clamp(340.0, 620.0) * (0.55 + 0.45 * show);
        let c = vec2(p.w * 0.5, 66.0);
        p.with_alpha(show, |p| {
            p.glow(
                c - vec2(0.0, 14.0),
                vec2(width * 0.7, 66.0),
                theme::ABYSS.with_w(0.5),
            );
            let style = display(23.0)
                .tracking(0.16)
                .shadow(0.8)
                .fit(p.fonts, t(name), width);
            p.text(c - vec2(0.0, 27.0), Align::Center, &style, t(name));
            let bar = Rect::centered(c, width, 9.0);
            p.rounded(bar.grow(2.0), 6.0, |_| theme::NIGHT.with_w(0.85));
            let part = |v: f32| Rect {
                max: vec2(bar.min.x + width * v.clamp(0.0, 1.0), bar.max.y),
                ..bar
            };
            if self.boss_lag > 0.005 {
                p.rounded(part(self.boss_lag), 4.5, |_| theme::IVORY.with_w(0.8));
            }
            if self.boss_hp > 0.005 {
                let flash = 1.0 - ramp(self.boss_phase_age, 0.0, 0.8);
                let hot = theme::mix(theme::DANGER, theme::IVORY, flash);
                let warm = theme::mix(theme::WARNING, theme::IVORY, flash);
                p.rounded(part(self.boss_hp), 4.5, |v| {
                    theme::mix(hot, warm, (v.x - bar.min.x) / width)
                });
            }
            p.rounded_outline(bar.grow(3.0), 7.0, 1.2, theme::GOLD.with_w(0.9));
            for side in [-1.0, 1.0] {
                p.star(
                    c + vec2(side * (width * 0.5 + 14.0), 0.0),
                    10.0,
                    0.0,
                    theme::GOLD,
                );
            }
            self.draw_phases(p, c + vec2(0.0, 19.0));
            self.plates.draw(p, c + vec2(0.0, 50.0), self.time);
        });
    }
    /// One diamond per phase; spent ones are hollow.
    fn draw_phases(&self, p: &mut Painter, c: Vec2) {
        let phases = if self.boss.value == Some("enemy.captain") { 2 } else { super::BOSS_PHASES };
        for i in 0..phases {
            let at = c + vec2((i as f32 - (phases - 1) as f32 * 0.5) * 22.0, 0.0);
            let current = i + 1 == self.boss_phase.clamp(1, phases);
            let pop = if current {
                ease_back(ramp(self.boss_phase_age, 0.0, 0.5))
            } else {
                1.0
            };
            p.diamond(at, 6.5 * pop, theme::NIGHT.with_w(0.9));
            if i + 1 >= self.boss_phase {
                p.diamond(
                    at,
                    4.6 * pop,
                    if current {
                        theme::GOLD_BRIGHT
                    } else {
                        theme::GOLD_DEEP
                    },
                );
            } else {
                p.diamond(at, 2.0, theme::MIST.with_w(0.7));
            }
        }
    }

    /// The sides of the screen darken like leaves around the eyes while nobody can see her. A fight matters more.
    fn draw_cover(&self, p: &mut Painter, right: f32) {
        let show = ((self.cover - 0.3) / 0.4).clamp(0.0, 1.0) * (1.0 - 0.65 * self.fight);
        if show < 0.02 {
            return;
        }
        const LEAVES: Vec4 = vec4(0.03, 0.13, 0.10, 0.75);
        for x in [0.0, p.w] {
            p.glow(
                vec2(x, p.h * 0.5),
                vec2(210.0, p.h * 0.85),
                LEAVES.with_w(LEAVES.w * show),
            );
        }
        p.with_alpha(show, |p| {
            let (style, label) = (sans(19.0).color(theme::HEALTH), t("ui.hud.hidden"));
            let width = p.fonts.width(&style, label) + 66.0;
            let r = Rect::new(right - width, 36.0, width, 40.0);
            p.glow(
                r.center(),
                vec2(width * 0.75, 44.0),
                theme::ABYSS.with_w(0.5),
            );
            p.rounded(r, 20.0, |_| LEAVES.with_w(0.88));
            p.rounded_outline(r.grow(-3.0), 17.0, 1.1, theme::HEALTH.with_w(0.65));
            let icon = vec2(r.min.x + 28.0, r.center().y);
            icons::leaf(p, icon, 13.0, theme::HEALTH);
            p.text(
                vec2(r.min.x + 48.0, r.center().y),
                Align::Left,
                &style,
                label,
            );
        });
    }

    /// Beside Kaia so that it never covers her; on touch screens above the buttons it refers to.
    fn draw_prompt(&self, p: &mut Painter, icons: &IconSet, layout: Layout) {
        let Some(key) = self.prompt.value.filter(|_| self.prompt.shown > 0.02) else {
            return;
        };
        let show = self.prompt.shown;
        if icons.minimal {
            // The other prompts are the label of the context button.
            if thumb_action(key) == Action::Jump {
                let at = (layout.jump_label(p.w), Align::Center);
                p.with_alpha(show, |p| pill(p, None, t(key), at, (144.0, 44.0)));
            }
            return;
        }
        let (at, side) = if icons.device == Device::Touch {
            (layout.prompt_corner(p.w), Align::Right)
        } else {
            (vec2(p.w * 0.5 + 132.0, p.h * 0.5 + 40.0), Align::Left)
        };
        p.with_alpha(show, |p| {
            p.with_offset(vec2(0.0, (1.0 - show) * 12.0), |p| {
                prompt_pill(p, icons, key, at, side)
            });
        });
    }
}

/// Right end of what is shown in the top right corner; on a touch screen the buttons there come first.
fn corner(p: &Painter, device: Device, layout: Layout) -> f32 {
    if device == Device::Touch {
        layout.top_span(p.w) - 14.0
    } else {
        p.w - touch::safe_margin(p.w) - 8.0
    }
}

/// Counts frames over half a second at a time, so that the number can be read.
#[derive(Default)]
pub struct Fps {
    frames: u32,
    time: f32,
    shown: f32,
    /// What takes the time, in milliseconds.
    work: String,
}
impl Fps {
    pub fn update(&mut self, dt: f32) {
        (self.frames, self.time) = (self.frames + 1, self.time + dt);
        if self.time >= 0.5 {
            *self = Self {
                shown: self.frames as f32 / self.time,
                work: std::mem::take(&mut self.work),
                ..Default::default()
            };
        }
    }
    /// `cpu`: of the game itself. `gpu`: shadows, scene and the rest.
    pub fn explain(&mut self, cpu: f32, gpu: Option<[f32; 3]>) {
        // Together with the number of frames, so that both can be read.
        if self.frames == 0 || self.work.is_empty() {
            self.work = format!("CPU {cpu:.0} ms");
            if let Some([shadows, scene, rest]) = gpu {
                self.work += &format!("  GPU {:.0} ms ({shadows:.0} + {scene:.0} + {rest:.0})", shadows + scene + rest);
            }
        }
    }
    pub fn draw(&self, p: &mut Painter, device: Device, layout: Layout) {
        if self.shown == 0.0 {
            return;
        }
        let text = format!("{}  {}", self.work, tf("ui.fps", &[("n", &format!("{:.0}", self.shown))]));
        let at = vec2(corner(p, device, layout), 18.0);
        p.text(at, Align::Right, &sans(16.0).shadow(0.95), &text);
    }
}

/// The control that performs the prompted action. Prompts name it in their text (`{jump} Climb`) or in the
/// last part of their key (`prompt.grapple`); anything else is a plain interaction.
pub fn prompt_action(key: &str) -> Action {
    let named = |name: &str| match Icon::from_name(name) {
        Some(Icon::Do(a)) => Some(a),
        _ if matches!(name, "climb" | "launch" | "leap" | "release_rope") => Some(Action::Jump),
        _ if name == "lower" => Some(Action::Slide),
        _ if matches!(name, "prompt_yank" | "prompt_collar" | "prompt_buckler" | "prompt_pull" | "hook") => Some(Action::Grapple),
        _ => None,
    };
    let in_text = t(key)
        .split('{')
        .skip(1)
        .find_map(|s| named(s.split('}').next()?));
    in_text
        .or_else(|| key.rsplit('.').next().and_then(named))
        .unwrap_or(Action::Interact)
}

/// The same on a touch screen with only the useful buttons, where any tap holds on and jump says so.
pub fn thumb_action(key: &str) -> Action {
    if key == "prompt.recover" {
        Action::Jump
    } else {
        prompt_action(key)
    }
}

const PROMPT_STYLE: Style = sans(21.0);
/// `at` is the middle of its left or right end.
fn prompt_pill(p: &mut Painter, icons: &IconSet, key: &str, at: Vec2, side: Align) {
    // The icon leads the pill, so a token inside the text would repeat it.
    let raw = t(key);
    let label = match (raw.find('{'), raw.find('}')) {
        (Some(a), Some(b)) if a < b => format!("{}{}", &raw[..a], &raw[b + 1..]),
        _ => raw.to_owned(),
    };
    let label = label.split_whitespace().collect::<Vec<_>>().join(" ");
    let icon = Icon::Do(prompt_action(key));
    let max = icons.width(p.fonts, icon, PROMPT_ICON) + 300.0;
    pill(p, Some((icons, icon)), &label, (at, side), (max, 48.0));
}
const PROMPT_ICON: f32 = 34.0;
/// Rounded label, with or without the icon of a control. `side` says which point of it is at `at`; `max` is its largest width.
pub(super) fn pill(
    p: &mut Painter,
    icon: Option<(&IconSet, Icon)>,
    label: &str,
    (at, side): (Vec2, Align),
    (max, height): (f32, f32),
) {
    let icon_w = icon.map_or(0.0, |(set, i)| set.width(p.fonts, i, PROMPT_ICON));
    let (before, after) = if icon.is_some() {
        (26.0 + icon_w, 24.0)
    } else {
        (20.0, 20.0)
    };
    let style = PROMPT_STYLE.fit(p.fonts, label, max - before - after);
    let width = before + p.fonts.width(&style, label) + after;
    let left = match side {
        Align::Left => at.x,
        Align::Center => at.x - width * 0.5,
        Align::Right => at.x - width,
    };
    let r = Rect::new(left, at.y - height * 0.5, width, height);
    let c = r.center();
    p.glow(c, vec2(width * 0.7, height + 4.0), theme::ABYSS.with_w(0.4));
    p.rounded(r, height * 0.5, |_| theme::NIGHT.with_w(0.8));
    p.rounded_outline(
        r.grow(-3.0),
        height * 0.5 - 3.0,
        1.1,
        theme::GOLD.with_w(0.7),
    );
    if let Some((set, i)) = icon {
        set.draw(p, i, vec2(r.min.x + 13.0, c.y), PROMPT_ICON);
    }
    p.text(vec2(r.min.x + before, c.y), Align::Left, &style, label);
}

fn draw_crosshair(p: &mut Painter, c: Vec2, spread: f32) {
    p.disc(c, 3.4, theme::ABYSS.with_w(0.45));
    p.disc(c, 2.0, theme::IVORY);
    for i in 0..4 {
        let dir = Vec2::from_angle(i as f32 * PI * 0.5 + PI * 0.25);
        let (a, b) = (c + dir * 13.0 * spread, c + dir * (13.0 * spread + 8.0));
        p.capsule(a, b, 4.6, theme::ABYSS.with_w(0.4));
        p.capsule(a, b, 2.2, theme::IVORY);
    }
}

/// Ring over the point the grapple would catch now. In a fight it is a small one.
pub fn draw_grapple_mark(p: &mut Painter, c: Vec2, size: f32, icons: &IconSet, time: f32) {
    let beat = 0.5 + 0.5 * (time * 4.0).sin();
    let r = (21.0 + 2.5 * beat) * size;
    p.glow(c, Vec2::splat(r * 2.2), theme::AETHER.with_w(0.35));
    p.ring(c, r, 5.0, theme::ABYSS.with_w(0.4));
    p.ring(c, r, 2.2, theme::AETHER);
    for i in 0..4 {
        p.diamond(
            c + Vec2::from_angle(i as f32 * PI * 0.5) * (r + 6.0 * size),
            3.6 * size,
            theme::GOLD_BRIGHT,
        );
    }
    let (icon, h) = (Icon::Do(Action::Grapple), 27.0 * size);
    let w = icons.width(p.fonts, icon, h);
    icons.draw(p, icon, c - vec2(w * 0.5, 0.0), h);
}

/// "12:07", for the ending.
pub fn play_time(seconds: f32) -> String {
    let s = seconds.max(0.0) as u32;
    tf(
        "ui.stats.clock",
        &[
            ("m", &(s / 60).to_string()),
            ("s", &format!("{:02}", s % 60)),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hook_glints_when_it_is_ready_and_only_then() {
        const DT: f32 = 1.0 / 60.0;
        let run = |r: &mut Recharge, level: Option<f32>, fight: bool, seconds: f32| {
            (0..(seconds / DT) as usize).filter(|_| { r.update(level, fight, DT); r.glint > 0.0 }).count()
        };
        // At the beginning of a level there is nothing to tell.
        let mut r = Recharge::default();
        assert!(run(&mut r, None, false, 2.0) == 0 && r.shown < 0.01);
        assert!(run(&mut r, None, true, 2.0) == 0 && r.shown < 0.01);
        // The first one in reach, the throw, the wait, and ready again with nobody there.
        assert!(run(&mut r, Some(1.0), true, 1.0) == 0 && r.shown > 0.9);
        assert!(run(&mut r, Some(0.4), true, 1.0) == 0 && r.shown > 0.9);
        assert!(run(&mut r, None, true, 1.0) > 20 && r.shown > 0.9);
        assert!(run(&mut r, None, true, 3.0) == 0 && r.shown < 0.01);
        // Thrown again at once: no glint on an empty one.
        run(&mut r, Some(0.9), true, 1.0);
        assert!(run(&mut r, Some(1.0), true, 0.1) > 0 && run(&mut r, Some(0.0), true, 1.0) == 0);
        // Somebody steps behind a pillar and out again.
        run(&mut r, Some(1.0), true, 1.0);
        for k in 0..40 {
            assert!(run(&mut r, (k % 2 == 0).then_some(1.0), true, 0.2) == 0 && r.shown > 0.9, "it flickers");
        }
        // The fight ends in the middle of the wait.
        run(&mut r, Some(0.4), true, 1.0);
        assert!(run(&mut r, None, false, 2.0) == 0 && r.shown < 0.01 && r.level < 1.0);
    }
    #[test]
    fn prompts_pick_their_control() {
        assert_eq!(prompt_action("prompt.grapple"), Action::Grapple);
        for key in ["prompt.hook", "combat.prompt_yank", "combat.prompt_collar", "combat.prompt_buckler", "combat.prompt_pull"] {
            assert_eq!(prompt_action(key), Action::Grapple, "{key}");
        }
        assert_eq!(prompt_action("prompt.climb.jump"), Action::Jump);
        assert_eq!(prompt_action("prompt.push"), Action::Interact);
        assert_eq!(prompt_action("prompt.launch"), Action::Jump);
        assert_eq!(prompt_action("prompt.release_block"), Action::Interact);
    }

    #[test]
    fn values_ease_towards_the_game() {
        let mut s = HudState::default();
        let h = Hud {
            hp: 0.5,
            medkits: 2,
            gems: 3,
            boss: Some(("enemy.boss", 0.8, 1)),
            ..Default::default()
        };
        s.update(1.0 / 60.0, &Hud { hp: 0.5, ..h });
        assert_eq!((s.hp, s.medkits.alpha()), (0.5, 0.0), "no news at first");
        s.update(1.0 / 60.0, &Hud { hp: 1.0, ..h });
        assert!(s.hp > 0.5 && s.hp < 0.9);
        for _ in 0..240 {
            s.update(1.0 / 60.0, &h);
        }
        assert!((s.hp - 0.5).abs() < 0.01 && (s.boss_hp - 0.8).abs() < 0.02);
        s.update(1.0 / 60.0, &Hud { boss: None, ..h });
        assert_eq!(
            s.boss.value,
            Some("enemy.boss"),
            "the bar keeps its name while it fades"
        );
    }
}
