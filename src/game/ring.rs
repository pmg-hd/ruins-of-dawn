//! A round floor at the bottom of a well, only for tests: the place where the jaguar and its company can be fought without their level.
use super::{Game, STEP, hunter::{self, Skill}};
use crate::{
    audio::Audio,
    chapter::Chapter,
    enemies::jaguar::Mode,
    gpu::Gpu,
    render::{Quality, Renderer},
    types::*,
    ui::Screen,
    world::{SpawnKind, level::build::{Aabb, Builder, Encounter, Flag, Level, Mat}, level::shapes::{Buf, Frame3}, physics::Surface},
};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub(super) const RADIUS: f32 = 17.0;
const ZONE: u32 = 1;
pub(super) const WON: Flag = Flag::RoseWon;

/// The arena contract: `Level::boss`, `Level::pillars`, a spawn with its zone and an encounter that calls it.
pub(super) fn arena(cast: &[(SpawnKind, Vec3)], pillars: usize) -> Level {
    let mut b = Builder::default();
    b.level.chapter = Chapter::Roots;
    let mut floor = Buf::default();
    floor.lathe(Frame3::at(Vec3::ZERO), &[(RADIUS, -1.5), (RADIUS, 0.0), (0.0, 0.0)], 48, false);
    b.mesh_hull(&floor, Surface::Stone);
    b.buf(Mat::PavingDeep, Vec3::ZERO).append(&floor, Mat4::IDENTITY);
    for (r, w) in [(5.0, 0.16), (11.5, 0.16)] {
        let mut band = Buf::default();
        band.lathe(Frame3::at(Vec3::Y * 0.012), &[(r + w, 0.0), (r - w, 0.0)], 64, false);
        b.buf(Mat::Gold, Vec3::ZERO).append(&band, Mat4::IDENTITY);
    }
    // Wall of the well, open to the sky.
    for k in 0..40 {
        let a = k as f32 / 40.0 * TAU;
        let d = yaw_dir(a);
        let h = 2.6 + 1.6 * crate::world::terrain::hash(k, 4, 9);
        b.solid_at(Mat::StoneDeep, Frame3::yaw(d * (RADIUS + 0.7) + Vec3::Y * h, a), vec3(1.42, h + 0.4, 0.8));
        if k % 2 == 0 {
            crate::world::terrain::fern(&mut b, d * (RADIUS - 0.7), 0.7, 300 + k as u32);
        }
    }
    b.level.pillars = (0..pillars).map(|k| yaw_dir((k as f32 + 0.5) / pillars as f32 * TAU) * 9.6).collect();
    b.checkpoint(vec3(0.0, 0.0, -13.5), 0.0);
    b.level.boss = (Vec3::ZERO, RADIUS);
    for (kind, at) in cast {
        b.spawn(*kind, *at, PI, ZONE);
    }
    let zone = Aabb::new(vec3(-16.0, -1.0, -12.5), vec3(16.0, 6.0, 16.0));
    b.level.encounters.push(Encounter { zone, waves: vec![ZONE], seals: None, won: WON });
    b.finish()
}

pub(super) struct Ring {
    pub gpu: Gpu,
    pub r: Renderer,
    pub g: Game,
    audio: Audio,
    held: Input,
    pub tick: usize,
    /// Who plays instead of the hunter.
    pub driver: Option<fn(&Game, usize) -> hunter::Orders>,
}
impl Ring {
    pub fn new(level: Level, size: (u32, u32), q: Quality) -> Self {
        let gpu = Gpu::new(None, size).expect("offscreen GPU");
        let mut r = Renderer::new(&gpu, q);
        let mut g = Game::with_level(&gpu, &mut r, level);
        g.ui.screen = Screen::Play;
        Self { gpu, r, g, audio: Audio::new(None), held: Input::default(), tick: 0, driver: None }
    }
    /// One step with the buttons that the orders ask for.
    pub fn play(&mut self, o: hunter::Orders) {
        let g = &self.g;
        let cam = yaw_dir(g.cam.yaw);
        let right = cam.cross(Vec3::Y);
        let look = o.sight.map_or(Vec2::ZERO, |at| {
            let d = (at - g.cam.cam.eye).normalize();
            let aim = (g.cam.cam.target - g.cam.cam.eye).normalize();
            vec2(d.dot(right).atan2(d.dot(cam)).clamp(-0.11, 0.11), (d.y.asin() - aim.y.asin()).clamp(-0.06, 0.06))
        });
        let btn = |on: bool, old: Btn| Btn { held: on, pressed: on && !old.held, released: !on && old.held };
        let h = &self.held;
        let i = Input {
            mv: vec2(o.wish.dot(right), o.wish.dot(cam)),
            look,
            fire: btn(o.fire || o.close, h.fire),
            aim: btn(o.fire, h.aim),
            guard: btn(o.guard, h.guard),
            melee: btn(o.melee, h.melee),
            kick: btn(o.kick, h.kick),
            lamp: btn(o.lamp, h.lamp),
            grapple: btn(o.grapple, h.grapple),
            jump: btn(o.jump, h.jump),
            dodge: btn(o.dodge, h.dodge),
            slide: btn(o.slide, h.slide),
            heal: btn(g.player.hp < 0.45 && g.player.medkits > 0 && self.tick.is_multiple_of(60), h.heal),
            ..Default::default()
        };
        self.g.update(STEP, &i, &mut self.audio);
        self.held = i;
        self.tick += 1;
    }
    /// Plays like the hunter until `done`, for at most that many seconds.
    pub fn fight(&mut self, skill: Skill, limit: f32, mut each: impl FnMut(&mut Self), done: impl Fn(&Game) -> bool) -> Option<f32> {
        let from = self.tick;
        for _ in 0..(limit / STEP) as usize {
            let o = self.driver.map(|d| d(&self.g, self.tick)).or_else(|| hunter::hunt(&self.g, self.tick, skill)).unwrap_or_else(|| hunter::Orders {
                wish: if self.g.player.pos.z < -11.0 { Vec3::Z } else { Vec3::ZERO },
                // She watches it go.
                sight: self.g.enemies.jaguar.as_ref().and_then(|b| b.spirit.as_ref()).map(|s| s.pos + Vec3::Y * 0.8),
                ..Default::default()
            });
            self.play(o);
            each(self);
            if done(&self.g) {
                return Some((self.tick - from) as f32 * STEP);
            }
        }
        None
    }
}

fn jaguar() -> Level {
    arena(&[(SpawnKind::Jaguar, vec3(0.0, 0.0, 6.0))], 5)
}

#[test]
fn the_jaguar_is_beaten_with_the_buttons_of_a_player() {
    for skill in [Skill::ALL, Skill { hook: false, ..Skill::ALL }] {
        let mut ring = Ring::new(jaguar(), (64, 64), Quality::Lowest);
        let (mut modes, mut least, mut hurt, mut rubble) = (vec![], 1.0f32, 0u32, 0u32);
        let mut phases = [0.0f32; 4];
        let t = ring.fight(skill, 240.0, |r| {
            let b = r.g.enemies.jaguar.as_ref().unwrap();
            if !modes.contains(&b.mode) { modes.push(b.mode) }
            phases[b.phase as usize] += STEP;
            if r.g.player.hp < least - 0.001 { hurt += 1 }
            least = r.g.player.hp;
            rubble = rubble.max(b.rubble().count_ones());
        }, |g| g.world.achieved(WON) || g.player.hp <= 0.0);
        println!("{skill:?}: {t:?} s, phases {phases:.0?}, hp {least:.2}, hurt {hurt} times, {rubble} pillars, stats {:?}", ring.g.stats);
        println!("{modes:?}");
        assert!(ring.g.world.achieved(WON), "{skill:?}: she fell, or it still stands after {t:?}");
        for m in [Mode::Pounce, Mode::Claws, Mode::Surge, Mode::Brace, Mode::Down, Mode::Hide, Mode::Reared, Mode::Dying] {
            assert!(modes.contains(&m), "{skill:?} never saw {m:?}");
        }
        assert!(skill.hook || rubble > 0, "no pillar fell");
        assert!((60.0..200.0).contains(&t.unwrap()), "{t:?}");
        // The living one walks away in its own time.
        ring.fight(skill, 14.0, |_| {}, |_| false);
        assert!(ring.g.enemies.jaguar.as_ref().unwrap().mode == Mode::Gone && !ring.g.enemies.in_combat());
    }
}

#[test]
fn she_falls_tries_again_and_finds_everything_in_its_place() {
    let mut ring = Ring::new(jaguar(), (64, 64), Quality::Lowest);
    let solid = |g: &Game| g.world.pillars.iter().filter(|p| g.ph.ray(**p + vec3(0.0, 1.5, -3.0), Vec3::Z, 3.0).is_some()).count();
    assert_eq!(solid(&ring.g), 5);
    // Into the second phase, and a pillar goes down.
    let pillars = Skill { hook: false, ..Skill::ALL };
    ring.fight(pillars, 120.0, |_| {}, |g| g.enemies.rubble() != 0).expect("no pillar fell");
    ring.play(Default::default());
    assert!(solid(&ring.g) < 5, "the stone of a fallen pillar is still there");
    // She stops playing: it must end her.
    for _ in 0..(90.0 / STEP) as usize {
        ring.play(Default::default());
        if ring.g.player.hp <= 0.0 { break }
    }
    assert!(ring.g.player.hp <= 0.0, "nobody survives standing still");
    for _ in 0..(8.0 / STEP) as usize {
        ring.play(Default::default());
    }
    assert!(ring.g.player.hp > 0.9 && ring.g.player.pos.z < -12.0, "{:?}", ring.g.player.pos);
    let b = ring.g.enemies.jaguar.as_ref().unwrap();
    assert_eq!((b.mode, b.phase, b.rubble()), (Mode::Dormant, 1, 0));
    assert_eq!(solid(&ring.g), 5);
    assert!(ring.fight(Skill::ALL, 240.0, |_| {}, |g| g.world.achieved(WON)).is_some(), "the second attempt");
}

#[test]
fn a_mixed_company_is_beaten_and_takes_its_turns() {
    use SpawnKind::{Cub, Warrior};
    let cast = [(Warrior, vec3(-3.0, 0.0, 4.0)), (Warrior, vec3(3.0, 0.0, 4.5)), (Warrior, vec3(0.0, 0.0, 8.0)), (Cub, vec3(6.0, 0.0, 2.0)), (Cub, vec3(-6.0, 0.0, 2.0)), (Cub, vec3(0.0, 0.0, 3.0))];
    let mut ring = Ring::new(arena(&cast, 4), (64, 64), Quality::Lowest);
    let mut least = 1.0f32;
    let t = ring.fight(Skill::ALL, 120.0, |r| least = least.min(r.g.player.hp), |g| g.world.achieved(WON) || g.player.hp <= 0.0);
    println!("company: {t:?} s, least hp {least:.2}, {:?}", ring.g.stats);
    assert!(ring.g.world.achieved(WON), "{t:?}");
    assert!(t.unwrap() > 12.0, "a crowd that falls in {t:?} s is no crowd");
}

/// A yard with low and tall cover, and three waves of everybody who is made of stone.
fn yard() -> Level {
    use SpawnKind::*;
    let mut b = Builder::default();
    b.level.chapter = Chapter::Roots;
    let mut floor = Buf::default();
    floor.lathe(Frame3::at(Vec3::ZERO), &[(RADIUS, -1.5), (RADIUS, 0.0), (0.0, 0.0)], 48, false);
    b.mesh_hull(&floor, Surface::Stone);
    b.buf(Mat::PavingDeep, Vec3::ZERO).append(&floor, Mat4::IDENTITY);
    for k in 0..40 {
        let a = k as f32 / 40.0 * TAU;
        let d = yaw_dir(a);
        b.solid_at(Mat::StoneDeep, Frame3::yaw(d * (RADIUS + 0.7) + Vec3::Y * 3.0, a), vec3(1.42, 3.4, 0.8));
    }
    for (x, z, yaw, long, tall) in [(-5.0, -5.0, 0.2, 3.4, false), (5.0, -4.0, -0.3, 3.0, false), (0.0, 2.0, 0.0, 2.6, true), (-7.0, 4.0, 0.9, 3.0, false), (7.0, 5.0, -0.8, 2.6, true)] {
        b.ruined_cover(Mat::StoneDeep, vec3(x, 0.0, z), yaw, long, tall, (x * 3.0 + z) as i32);
    }
    for (x, z, tall) in [(1.0, 8.5, false), (-3.0, -0.5, false), (10.0, 0.0, true)] {
        b.rock_cover(vec3(x, 0.0, z), 0.3, 2.6, tall, (x + z) as i32);
    }
    b.checkpoint(vec3(0.0, 0.0, -13.5), 0.0);
    b.level.boss = (Vec3::ZERO, RADIUS);
    let at = |x: f32, z: f32| vec3(x, 0.0, z);
    for x in [-8.0, 8.0] { b.item(Pickup::Medkit, vec3(x, 0.55, 0.0)) }
    b.horde(Aabb::new(vec3(-16.0, -1.0, -12.5), vec3(16.0, 6.0, 16.0)), &[
        (1, &[(Sentinel, at(-4.0, 6.0)), (Sentinel, at(4.0, 7.0)), (Archer, at(0.0, 12.0)), (Stalker, at(9.0, 8.0))]),
        (2, &[(Warrior, at(-3.0, 9.0)), (Warrior, at(3.0, 9.0)), (Stalker, at(-10.0, 4.0)), (Archer, at(8.0, 11.0))]),
        (3, &[(Brute, at(0.0, 10.0)), (Stalker, at(-9.0, 6.0)), (Spider, at(8.0, 2.0)), (Spider, at(-8.0, 9.0)), (Archer, at(-5.0, 12.0))]),
    ], None, WON);
    b.finish()
}
/// Keeps moving, turns aside what comes, kicks who is open and shoots the rest: no more than what the game teaches.
fn spar(g: &Game, tick: usize) -> hunter::Orders {
    let p = &g.player;
    let mut o = hunter::Orders { guard: g.enemies.incoming(&g.ph).is_some_and(|(_, left)| left < crate::player::PARRY * 0.75), ..Default::default() };
    let out = p.pos.with_y(0.0);
    o.wish = (Vec3::Y.cross(out.normalize_or(Vec3::X)) - out.normalize_or_zero() * (out.length() - 8.0) * 0.4).normalize_or_zero();
    for m in &g.enemies.hazards.markers {
        let d = (p.pos - m.center).with_y(0.0);
        if d.length() < m.radius + 0.7 { o.wish = d.normalize_or(Vec3::X) }
    }
    // Aside when a shot is about to leave, or a blow comes that she is late for.
    let arrow = g.enemies.guardians.iter().any(|k| k.drawing().is_some_and(|left| left < 0.12)) || g.enemies.hazards.bolts.iter().any(|b| b.pos.distance(p.chest()) < 3.5);
    o.dodge = arrow && !o.guard && tick.is_multiple_of(4);
    let sees = |t: &Target| { let d = t.pos - p.chest(); g.ph.ray(p.chest(), d, d.length() - 0.2).is_none() };
    let foe = g.enemies.targets().into_iter().filter(sees).min_by(|a, b| a.pos.distance_squared(p.pos).total_cmp(&b.pos.distance_squared(p.pos)));
    if let Some(t) = foe {
        let to = (t.pos - p.pos).with_y(0.0);
        o.sight = Some(t.pos);
        let strong = g.combat.can_burst(p.state) || g.combat.counter > 0.0;
        o.melee = !o.guard && tick.is_multiple_of(8) && (to.length() < 2.2 || strong);
        o.fire = !o.guard && !o.melee;
    } else if p.pos.z < -11.0 {
        o.wish = Vec3::Z;
    }
    o
}

#[test]
fn three_waves_between_walls_are_a_long_fight_that_can_be_won() {
    let mut ring = Ring::new(yard(), (64, 64), Quality::Lowest);
    let (mut least, mut ducked, mut most, mut pots) = (1.0f32, 0, 0, 0);
    while !ring.g.world.achieved(WON) && ring.g.player.hp > 0.0 && ring.tick < (240.0 / STEP) as usize {
        let o = spar(&ring.g, ring.tick);
        let hp = ring.g.player.hp;
        ring.play(o);
        if ring.g.player.hp < hp - 0.001 {
            let near: Vec<_> = ring.g.enemies.guardians.iter().filter(|k| matches!(k.mode, crate::enemies::guardian::Mode::Strike)).map(|k| (k.kind, k.attack)).collect();
            println!("{:5.1} s: {hp:.2} to {:.2}, {near:?}, {:?}", ring.tick as f32 * STEP, ring.g.player.hp, ring.g.player.state);
        }
        least = least.min(ring.g.player.hp);
        ducked += ring.g.enemies.guardians.iter().filter(|k| k.ducking()).count();
        most = most.max(ring.g.enemies.alive());
        pots = pots.max(ring.g.enemies.hazards.pots.len());
    }
    let t = ring.tick as f32 * STEP;
    println!("yard: {t:.0} s, least hp {least:.2}, {most} at once, {ducked} steps behind cover, {pots} pots, {:?}", ring.g.stats);
    assert!(ring.g.world.achieved(WON), "after {t:.0} s with {:.2} left", ring.g.player.hp);
    assert!(t > 40.0 && most >= 5 && ducked > 30, "{t:.0} s, {most} at once, {ducked}");
}

fn crowd(count: usize) -> Level {
    use SpawnKind::{Sentinel, Thug, Warrior};
    let cast: Vec<_> = (0..count).map(|k| ([Sentinel, Warrior, Sentinel, Thug, Sentinel][k % 5], yaw_dir(k as f32 / count as f32 * TAU) * 6.5)).collect();
    arena(&cast, 0)
}

/// How a fight with nothing but arms, legs and perhaps the hook went.
#[derive(Debug, Default)]
struct Bout {
    /// Seconds it took, if she won.
    won: Option<f32>,
    /// Her lowest health, and how often she was hurt.
    least: f32,
    hurt: u32,
    /// The longest chain, and all the hits together.
    chain: u16,
    hits: u32,
    pulls: u32,
    /// What she did.
    moves: std::collections::BTreeSet<String>,
}
fn brawl(level: Level, from: usize, sloppy: bool, hook: bool) -> Bout {
    let mut ring = Ring::new(level, (64, 64), Quality::Lowest);
    let mut b = Bout { least: 1.0, ..Default::default() };
    for n in 0..(120.0 / STEP) as usize {
        let (hp, chain, rope) = (ring.g.player.hp, ring.g.combat.chain, ring.g.combat.reeling());
        let o = hunter::brawl(&ring.g, from + n, sloppy, hook).unwrap_or_else(|| {
            // Nobody is close: to the middle, where they come to her.
            let back = -ring.g.player.pos.with_y(0.0);
            hunter::Orders { wish: if back.length() > 6.0 { back.normalize() } else { Vec3::ZERO }, ..Default::default() }
        });
        ring.play(o);
        let g = &ring.g;
        (b.least, b.chain) = (b.least.min(g.player.hp), b.chain.max(g.combat.chain));
        b.hurt += u32::from(g.player.hp < hp - 0.001);
        b.hits += u32::from(g.combat.chain.saturating_sub(chain));
        b.pulls += u32::from(g.combat.reeling() && !rope);
        if g.player.state == MoveState::Melee { b.moves.insert(format!("{:?}", crate::combat::Move::of(g.player.anim.combo))); }
        if g.player.hp <= 0.0 { break }
        if g.world.achieved(WON) { b.won = Some(n as f32 * STEP); break }
    }
    println!("sloppy {sloppy}, hook {hook}: {b:?}, {:?}", ring.g.stats);
    b
}

#[test]
fn eight_are_beaten_with_fists_and_feet() {
    for hook in [false, true] {
        let b = brawl(crowd(8), 0, false, hook);
        assert!(b.won.is_some_and(|t| t > 18.0), "a crowd that falls in {:?} s is no crowd", b.won);
        assert!(b.chain >= 15 && b.moves.len() >= 14, "{b:?}");
        assert_eq!(b.pulls > 0, hook);
    }
}

/// Missing every other warning costs her blood, but she need not be perfect. The hook does not spare her that.
#[test]
fn a_crowd_forgives_some_mistakes() {
    for (level, from, hook) in [(crowd(8), 0, false), (company(), 111, true)] {
        let b = brawl(level, from, true, hook);
        assert!(b.won.is_some() && (0.05..0.95).contains(&b.least), "{b:?}");
    }
}

/// On a gamepad the fist and the hand that uses things share a button. Next to a wall that would give cover the one on the rope goes first.
#[test]
fn the_shared_button_strikes_while_somebody_is_on_the_rope() {
    let mut ring = Ring::new(arena(&[(SpawnKind::Gunner, Vec3::ZERO)], 0), (64, 64), Quality::Lowest);
    let mut thrown = false;
    for n in 0..(40.0 / STEP) as usize {
        let mut o = hunter::brawl(&ring.g, n, false, true).unwrap_or(hunter::Orders { wish: Vec3::Z, ..Default::default() });
        (o.melee, o.kick, o.fire) = (false, false, false);
        ring.play(o);
        ring.g.player.hp = 1.0;
        thrown = ring.g.combat.reeling();
        if thrown { break }
    }
    assert!(thrown && ring.g.combat.chain == 0);
    ring.g.player.prompt = Some("prompt.cover");
    let both = Btn { held: true, pressed: true, released: false };
    let i = ring.g.sort_hands(&Input { melee: both, interact: both, ..Default::default() });
    assert!(i.melee.pressed && !i.interact.pressed);
}

/// Ten of them, three with guns or bows who keep away from her fists.
fn company() -> Level {
    use SpawnKind::{Archer, Gunner, Sentinel, Thug};
    let cast: Vec<_> = (0..10).map(|k| ([Sentinel, Thug, Archer, Sentinel, Sentinel, Gunner, Sentinel, Thug, Archer, Sentinel][k], yaw_dir(k as f32 / 10.0 * TAU) * if k % 3 == 2 { 11.0 } else { 6.5 })).collect();
    arena(&cast, 0)
}

/// The hook is there to play with, not to be done sooner: on the average it changes neither the length of a fight nor the work much.
/// No fight is like the other, so `BOUTS=16` and more say how much.
#[test]
fn the_hook_makes_the_fight_richer_and_not_shorter() {
    let bouts: usize = std::env::var("BOUTS").ok().and_then(|s| s.parse().ok()).unwrap_or(6);
    let sum = |hook: bool| {
        (0..bouts).fold((0.0, 0, 0), |(t, hits, pulls), k| {
            let b = brawl(if k % 2 == 0 { crowd(10) } else { company() }, k * 37, k % 4 > 1, hook);
            (t + b.won.unwrap_or(120.0), hits + b.hits, pulls + b.pulls)
        })
    };
    let (without, with) = (sum(false), sum(true));
    println!("seconds, hits and pulls of {bouts} fights without {without:?} and with {with:?}");
    let (time, hits) = (with.0 / without.0, with.1 as f32 / without.1 as f32);
    assert!((0.8..1.2).contains(&time) && (0.85..1.15).contains(&hits), "{time} {hits}");
    assert!(without.2 == 0 && with.2 >= 8, "{with:?}");
}

/// Pictures of a whole fight: `RING=folder cargo test --lib game::ring::film -- --ignored`. `RING_EVERY` is the time between two.
/// With `RING_HOOK` only while she pulls somebody over, and what comes of it.
#[test]
#[ignore = "writes pictures"]
fn film() {
    let out = std::path::PathBuf::from(std::env::var("RING").unwrap_or_else(|_| "target/ring".into()));
    std::fs::create_dir_all(&out).unwrap();
    let every: f32 = std::env::var("RING_EVERY").ok().and_then(|s| s.parse().ok()).unwrap_or(4.0);
    let low = std::env::var_os("LOW").is_some();
    let level = match std::env::var("RING_CAST").as_deref() {
        Ok("pack") => {
            use SpawnKind::{Cub, Warrior};
            arena(&[(Warrior, vec3(-3.0, 0.0, 4.0)), (Warrior, vec3(3.0, 0.0, 4.5)), (Warrior, vec3(0.0, 0.0, 8.0)), (Cub, vec3(6.0, 0.0, 2.0)), (Cub, vec3(-6.0, 0.0, 2.0)), (Cub, vec3(0.0, 0.0, 3.0))], 4)
        }
        Ok("yard") => yard(),
        Ok("crowd") => crowd(8),
        Ok("one") => crowd(1),
        Ok("company") => company(),
        Ok("rose") => crate::world::level::build(Chapter::Orrery),
        _ => jaguar(),
    };
    let crowd = std::env::var("RING_CAST").as_deref() == Ok("yard");
    let rose = level.chapter == Chapter::Orrery;
    let fists = rose || matches!(std::env::var("RING_CAST").as_deref(), Ok("crowd" | "one" | "company"));
    let skill = Skill { hook: std::env::var_os("PILLARS").is_none(), ..Skill::ALL };
    let mut ring = Ring::new(level, (1280, 720), if low { Quality::Lowest } else { Quality::High });
    if rose { ring.g.player.respawn(vec3(99.0, 62.6, 160.0), -FRAC_PI_2) }
    ring.r.measure = true;
    if crowd { ring.driver = Some(spar) }
    let tex = ring.gpu.offscreen();
    let (mut n, mut pulled) = (0, usize::MAX / 2);
    let pulls = std::env::var_os("RING_HOOK").is_some();
    let each = |r: &mut Ring| {
        pulled = if r.g.combat.reeling() { 0 } else { pulled + 1 };
        if r.tick.is_multiple_of((every / STEP) as usize) && (!pulls || pulled < 50) {
            let mut f = r.g.frame((1280, 720), &crate::input::TouchView::default(), Device::Gamepad);
            if std::env::var_os("RING_SIDE").is_some() {
                // From her left and close, to see what the hands do.
                let p = &r.g.player;
                f.camera.target = p.pos + Vec3::Y + yaw_dir(p.yaw) * 0.5;
                f.camera.eye = f.camera.target + yaw_dir(p.yaw + FRAC_PI_2) * 2.6 + Vec3::Y * 0.3;
            }
            let now = std::time::Instant::now();
            r.r.render(&r.gpu, &tex.create_view(&Default::default()), &f);
            r.gpu.save_png(&tex, &out.join(format!("{n:03}.png"))).unwrap();
            let sum = |k: usize| r.r.load.iter().map(|v| v[k] as u32).sum::<u32>();
            let what = r.g.enemies.jaguar.as_ref().map(|b| (b.mode, b.phase, b.t));
            let what = what.map_or_else(|| format!("{:?} {:?} {}", r.g.player.state, crate::combat::Move::of(r.g.player.anim.combo), r.g.combat.chain), |w| format!("{w:?}"));
            println!("{n:03} {what} {} draws {} tris, frame {:.1?}", sum(0), sum(1), now.elapsed());
            n += 1;
        }
    };
    if fists {
        let mut each = each;
        // The wind rose of the orrery is a round like this one, higher up.
        let middle = if rose { vec3(84.0, 62.5, 160.0) } else { Vec3::ZERO };
        let most: f32 = std::env::var("RING_TIME").ok().and_then(|s| s.parse().ok()).unwrap_or(30.0);
        for k in 0..(most / STEP) as usize {
            let back = (middle - ring.g.player.pos).with_y(0.0);
            let wish = if back.length() > 8.0 { back.normalize() } else { Vec3::ZERO };
            let o = hunter::brawl(&ring.g, k, std::env::var_os("RING_SLOPPY").is_some(), skill.hook).unwrap_or_else(|| hunter::Orders { wish, ..Default::default() });
            ring.play(o);
            each(&mut ring);
            if ring.g.player.hp <= 0.0 || ring.g.world.achieved(WON) {
                return println!("over after {:.1} s with {:.2} left, {:?}", k as f32 * STEP, ring.g.player.hp, ring.g.stats);
            }
        }
        return;
    }
    ring.fight(skill, 200.0, each, |g| g.player.hp <= 0.0 || g.enemies.jaguar.as_ref().map_or(g.world.achieved(WON), |b| b.mode == Mode::Gone));
}

/// A body with a loose plate in front of her, in the phase and with the plates already off that are asked for.
fn with_loose_plate(who: &str, off: usize, size: (u32, u32), q: Quality) -> Ring {
    use crate::enemies::{colossus, simurgh};
    let cast = match who {
        "colossus" => (SpawnKind::Colossus, vec3(0.0, 0.0, 5.0)),
        "simurgh" => (SpawnKind::Simurgh, vec3(0.0, 7.0, 5.0)),
        "warrior" => (SpawnKind::Warrior, vec3(0.0, 0.0, 2.0)),
        _ => (SpawnKind::Jaguar, vec3(0.0, 0.0, 6.0)),
    };
    let mut ring = Ring::new(arena(&[cast], 5), size, q);
    let step = |r: &mut Ring, grapple: bool| {
        let e = &r.g.enemies;
        let boss = e.boss.as_ref().map(|b| b.pos + Vec3::Y * 2.0).or(e.bird.as_ref().map(|b| b.pos)).or(e.jaguar.as_ref().map(|b| b.pos + Vec3::Y * 1.4));
        let foe = boss.or(e.guardians.first().map(|g| g.center()));
        let far = foe.map_or(Vec3::ZERO, |at| (at - r.g.player.pos).with_y(0.0));
        let wish = if r.g.player.pos.z < -11.0 { Vec3::Z } else if grapple { Vec3::ZERO } else { far.normalize_or_zero() * ((far.length() - 7.5) / 2.0).clamp(-1.0, 1.0) };
        r.g.player.hp = 1.0;
        r.play(hunter::Orders { wish, sight: e.grapple_anchor().or(foe), grapple, ..Default::default() });
    };
    (0..(6.0 / STEP) as u32).for_each(|_| step(&mut ring, false));
    for n in 0..=off {
        let e = &mut ring.g.enemies;
        // At an arm's length of the rope, with the open ring behind her.
        let foe = e.boss.as_ref().map(|b| b.pos).or(e.bird.as_ref().map(|b| b.pos)).or(e.jaguar.as_ref().map(|b| b.pos)).or(e.guardians.first().map(|g| g.pos));
        let foe = foe.unwrap_or_default().with_y(0.0);
        ring.g.player.pos = foe + (-foe).normalize_or(Vec3::NEG_Z) * if e.guardians.is_empty() { 7.5 } else { 5.0 };
        ring.g.player.vel = Vec3::ZERO;
        if let Some(b) = &mut e.boss {
            (b.phase, b.mode, b.t) = (3, colossus::Mode::Overload, 0.0);
        }
        if let Some(b) = &mut e.bird {
            (b.mode, b.t) = (simurgh::Mode::Grounded, 0.0);
            b.pos.y = 0.9;
        }
        if let Some(b) = &mut e.jaguar {
            (b.phase, b.mode, b.t) = (2, Mode::Brace, 0.0);
        }
        let mut waited = 0;
        while ring.g.enemies.grapple_anchor().is_none() {
            step(&mut ring, false);
            waited += 1;
            assert!(waited < 600, "{who}: nothing to pull at");
        }
        if n < off {
            let off = |r: &Ring| r.g.enemies.armour().map_or(0, |a| a.off());
            let was = off(&ring);
            (0..240).for_each(|k| step(&mut ring, k == 2));
            assert_eq!(off(&ring), was + 1, "{who}");
        }
    }
    ring
}

/// Pictures of one tear from the throw to the plate on the floor, as the player sees it:
/// `RIP=folder RIP_WHO=colossus,simurgh,jaguar,warrior RIP_OFF=0 RIP_EVERY=5 RIP_LONG=3 cargo test --lib game::ring::tear -- --ignored`.
#[test]
#[ignore = "writes pictures"]
fn tear() {
    let var = |k: &str, or: &str| std::env::var(k).unwrap_or_else(|_| or.into());
    let out = std::path::PathBuf::from(var("RIP", "target/rip"));
    std::fs::create_dir_all(&out).unwrap();
    let every: usize = var("RIP_EVERY", "6").parse().unwrap();
    let size = (854, 480);
    for who in var("RIP_WHO", "colossus,simurgh,jaguar,warrior").split(',') {
        let q = if std::env::var_os("LOW").is_some() { Quality::Lowest } else { Quality::High };
        let mut ring = with_loose_plate(who, var("RIP_OFF", "0").parse().unwrap(), size, q);
        let tex = ring.gpu.offscreen();
        for n in 0..(var("RIP_LONG", "3").parse::<f32>().unwrap() / STEP) as usize {
            let at = ring.g.enemies.grapple_anchor();
            let o = hunter::Orders { sight: at.filter(|_| n < 30), grapple: n == 20 || n > 20 && std::env::var_os("RIP_HOLD").is_some(), ..Default::default() };
            ring.g.player.hp = 1.0;
            ring.play(o);
            ring.g.ui.hush();
            if n.is_multiple_of(every) {
                let f = ring.g.frame(size, &crate::input::TouchView::default(), Device::KeyboardMouse);
                ring.r.render(&ring.gpu, &tex.create_view(&Default::default()), &f);
                ring.gpu.save_png(&tex, &out.join(format!("{who}_{:03}.png", n / every))).unwrap();
                println!("{who} {n}: {} draws, {} particles, {} lights", f.draws.len(), f.particles.len(), f.lights.len());
            }
            if n > 20 && n.is_multiple_of(10) {
                println!("{who} {n} {:?} {:?} {:?}", ring.g.player.state, ring.g.player.anim.combo, ring.g.enemies.armour());
            }
        }
    }
}
