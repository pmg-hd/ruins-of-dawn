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
use std::f32::consts::{PI, TAU};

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
}
impl Ring {
    pub fn new(level: Level, size: (u32, u32), q: Quality) -> Self {
        let gpu = Gpu::new(None, size).expect("offscreen GPU");
        let mut r = Renderer::new(&gpu, q);
        let mut g = Game::with_level(&gpu, &mut r, level);
        g.ui.screen = Screen::Play;
        Self { gpu, r, g, audio: Audio::new(None), held: Input::default(), tick: 0 }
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
            fire: btn(o.fire, h.fire),
            aim: btn(o.fire, h.aim),
            guard: btn(o.guard, h.guard),
            melee: btn(o.melee, h.melee),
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
            let o = hunter::hunt(&self.g, self.tick, skill).unwrap_or_else(|| hunter::Orders {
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

/// Pictures of a whole fight: `RING=folder cargo test --lib game::ring::film -- --ignored`. `RING_EVERY` is the time between two.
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
        _ => jaguar(),
    };
    let skill = Skill { hook: std::env::var_os("PILLARS").is_none(), ..Skill::ALL };
    let mut ring = Ring::new(level, (1280, 720), if low { Quality::Lowest } else { Quality::High });
    ring.r.measure = true;
    let tex = ring.gpu.offscreen();
    let mut n = 0;
    ring.fight(skill, 200.0, |r| {
        if r.tick.is_multiple_of((every / STEP) as usize) {
            let f = r.g.frame((1280, 720), &crate::input::TouchView::default(), Device::Gamepad);
            let now = std::time::Instant::now();
            r.r.render(&r.gpu, &tex.create_view(&Default::default()), &f);
            r.gpu.save_png(&tex, &out.join(format!("{n:03}.png"))).unwrap();
            let sum = |k: usize| r.r.load.iter().map(|v| v[k] as u32).sum::<u32>();
            let what = r.g.enemies.jaguar.as_ref().map(|b| (b.mode, b.phase, b.t));
            println!("{n:03} {what:?} {} draws {} tris, frame {:.1?}", sum(0), sum(1), now.elapsed());
            n += 1;
        }
    }, |g| g.player.hp <= 0.0 || g.enemies.jaguar.as_ref().map_or(g.world.achieved(WON), |b| b.mode == Mode::Gone));
}
