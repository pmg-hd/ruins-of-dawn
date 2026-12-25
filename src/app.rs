//! Main loop: SDL3 window, events, timing and screenshot mode.
use crate::{audio::Audio, game::{Game, Request}, gpu::Gpu, i18n::{self, Lang, t}, input::{InputState, TouchView}, render::{Quality, Renderer}, types::*, ui::Screen};
use sdl3::event::{Event as Sdl, WindowEvent};
use std::{path::PathBuf, sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed}, time::{Duration, Instant, SystemTime, UNIX_EPOCH}};

#[derive(Debug, Clone)]
pub struct Options {
    pub size: (u32, u32),
    /// Simulates without a window and saves a PNG.
    pub shot: Option<PathBuf>,
    /// Frames simulated before the screenshot, or before quitting when windowed.
    pub frames: Option<u32>,
    /// Starts playing from that checkpoint.
    pub warp: Option<u32>,
    /// Scripted input, see `Script`.
    pub script: Script,
    /// Screenshot every N frames: `out.png` -> `out_0001.png`.
    pub every: Option<u32>,
    pub quality: Option<Quality>,
    /// Prints the player state every 15 frames.
    pub trace: bool,
    /// Defaults to the system language.
    pub lang: Option<Lang>,
}
impl Default for Options {
    fn default() -> Self { Self { size: (1280, 720), shot: None, frames: None, warp: None, script: Script::default(), every: None, quality: None, trace: false, lang: None } }
}
impl Options {
    pub fn from_args(mut args: impl Iterator<Item = String>) -> Result<Self, String> {
        let mut o = Self::default();
        while let Some(a) = args.next() {
            let mut val = || args.next().ok_or(format!("missing value for {a}"));
            let num = |s: String| s.parse::<u32>().map_err(|_| format!("invalid number: {s}"));
            match a.as_str() {
                "--shot" => o.shot = Some(val()?.into()),
                "--frames" => o.frames = Some(num(val()?)?),
                "--every" => o.every = Some(num(val()?)?.max(1)),
                "--warp" => o.warp = Some(num(val()?)?),
                "--script" => o.script = Script::parse(&val()?)?,
                "--trace" => o.trace = true,
                "--lang" => { let v = val()?; o.lang = Some(Lang::from_code(&v).ok_or(format!("unknown language: {v}"))?) }
                "--quality" => o.quality = Some(match val()?.as_str() { "low" => Quality::Low, "medium" => Quality::Medium, "high" => Quality::High, q => return Err(format!("unknown quality: {q}")) }),
                "--size" => { let v = val()?; let (w, h) = v.split_once('x').ok_or("--size: use WIDTHxHEIGHT")?; o.size = (num(w.into())?, num(h.into())?) }
                _ => return Err(format!("unknown option: {a}")),
            }
        }
        Ok(o)
    }
}

/// `START-END:ACTION[=x,y]` separated by `;`, in frames. E.g. `0-90:mv=0,1;40:jump;60-80:look=0.02,0`.
/// A button stays held for the whole range; `pressed` only on the first frame.
#[derive(Debug, Clone, Default)] pub struct Script(Vec<(u32, u32, String, Vec2)>);
const BUTTONS: [&str; 15] = ["jump", "interact", "grapple", "dodge", "fire", "aim", "melee", "heal", "walk", "crouch", "lamp", "pause", "confirm", "back", "none"];
impl Script {
    pub fn parse(s: &str) -> Result<Self, String> {
        let mut v = vec![];
        for part in s.split(';').map(str::trim).filter(|p| !p.is_empty()) {
            let bad = || format!("invalid script: {part}");
            let (range, act) = part.split_once(':').ok_or_else(bad)?;
            let (a, b) = range.split_once('-').unwrap_or((range, range));
            let (name, val) = act.split_once('=').unwrap_or((act, "0,0"));
            let (x, y) = val.split_once(',').ok_or_else(bad)?;
            if !["mv", "look", "nav"].contains(&name) && !BUTTONS.contains(&name) { return Err(format!("unknown action: {name}")) }
            v.push((a.parse().map_err(|_| bad())?, b.parse().map_err(|_| bad())?, name.into(), vec2(x.parse().map_err(|_| bad())?, y.parse().map_err(|_| bad())?)));
        }
        Ok(Self(v))
    }
    pub fn is_empty(&self) -> bool { self.0.is_empty() }
    pub fn at(&self, n: u32) -> Input {
        let mut i = Input::default();
        for (a, b, name, v) in &self.0 {
            if n < *a || n > *b + 1 { continue }
            let on = n <= *b;
            let btn = Btn { held: on, pressed: n == *a, released: n == *b + 1 };
            match name.as_str() {
                "mv" if on => i.mv = *v, "look" if on => i.look = *v, "nav" if on => i.nav = *v,
                "jump" => i.jump = btn, "interact" => i.interact = btn, "grapple" => i.grapple = btn, "dodge" => i.dodge = btn, "fire" => i.fire = btn,
                "aim" => i.aim = btn, "melee" => i.melee = btn, "heal" => i.heal = btn, "walk" => i.walk = btn, "crouch" => i.crouch = btn, "lamp" => i.lamp = btn,
                "pause" => i.pause = btn, "confirm" => i.confirm = btn, "back" => i.back = btn, _ => {}
            }
        }
        i
    }
}

/// Goes to logcat on Android and to stderr elsewhere.
fn log(msg: &str) { sdl3::log::log(msg) }

/// Shows the error to the user even without a console.
pub fn fatal(msg: &str) {
    log(&format!("fatal: {msg}"));
    let _ = sdl3::messagebox::show_simple_message_box(sdl3::messagebox::MessageBoxFlag::ERROR, t("game.title"), msg, None);
}

fn trace(g: &Game, n: u32) {
    let p = &g.player;
    println!("{n:5} {:?} pos {:.2} {:.2} {:.2} yaw {:.2} hp {:.2} cp {} enemies {} {:?}", p.state, p.pos.x, p.pos.y, p.pos.z, p.yaw, p.hp, g.checkpoint, g.enemies.alive(), g.ui.screen);
}

fn headless(o: &Options, path: &std::path::Path) -> Result<(), String> {
    let gpu = Gpu::new(None, o.size)?;
    let mut r = Renderer::new(&gpu, o.quality.unwrap_or(Quality::High));
    let mut g = Game::new(&gpu, &mut r);
    let mut audio = Audio::new(None);
    if let Some(w) = o.warp { g.ui.screen = Screen::Play; g.warp(w) }
    let tex = gpu.offscreen();
    let view = tex.create_view(&Default::default());
    let shoot = |g: &mut Game, r: &mut Renderer, p: &std::path::Path| { r.render(&gpu, &view, &g.frame(o.size, &TouchView::default(), Device::KeyboardMouse)); gpu.save_png(&tex, p) };
    let total = o.frames.unwrap_or(60);
    let mut k = 0;
    for n in 0..total {
        g.update(crate::game::STEP + 1e-6, &o.script.at(n), &mut audio);
        if o.trace && n % 15 == 0 { trace(&g, n) }
        if o.every.is_some_and(|e| n % e == e - 1) { k += 1; shoot(&mut g, &mut r, &path.with_file_name(format!("{}_{k:04}.png", path.file_stem().unwrap_or_default().to_string_lossy())))? }
    }
    if o.trace { trace(&g, total) }
    shoot(&mut g, &mut r, path)
}

/// Logged once reached: `tools/test_android.sh` waits for it.
const STARTUP_FRAMES: u32 = 20;
/// The same after returning from another app, for `tools/test_android_lifecycle.sh`.
const RETURN_FRAMES: u32 = 3;

/// Whether another app covers the game, and how often one did.
static AWAY: AtomicBool = AtomicBool::new(false);
static TIMES_AWAY: AtomicU32 = AtomicU32::new(0);
/// SDL tells this only to watchers, never through the event queue. The next poll after it blocks until the player returns.
fn watch_for_leaving(e: Sdl) {
    match e {
        Sdl::AppWillEnterBackground { .. } => { AWAY.store(true, Relaxed); TIMES_AWAY.fetch_add(1, Relaxed); }
        Sdl::AppDidEnterForeground { .. } => AWAY.store(false, Relaxed),
        _ => {}
    }
}

fn now() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs()) }

pub fn run(o: Options) -> Result<(), String> {
    if cfg!(target_os = "android") {
        // Panics would otherwise vanish: Android discards stderr.
        std::panic::set_hook(Box::new(|p| log(&format!("fatal: {p}"))));
    }
    i18n::set(o.lang.unwrap_or_else(|| if o.shot.is_some() { Lang::En } else { i18n::detect() }));
    if let Some(p) = &o.shot { return headless(&o, p) }
    // SDL overrides the orientation of the Android manifest: without this, a resizable window follows the phone into portrait.
    sdl3::hint::set("SDL_ORIENTATIONS", "LandscapeLeft LandscapeRight");
    let sdl = sdl3::init().map_err(|e| e.to_string())?;
    let video = sdl.video().map_err(|e| e.to_string())?;
    let android = cfg!(target_os = "android");
    let mut b = video.window(t("game.title"), o.size.0, o.size.1);
    b.position_centered().resizable().high_pixel_density();
    if android { b.fullscreen(); }
    let window = b.build().map_err(|e| e.to_string())?;
    let mut gpu = Gpu::new(Some(&window), window.size_in_pixels())?;
    let info = gpu.adapter.get_info();
    log(&format!("GPU: {} ({:?}), {}x{}", info.name, info.backend, gpu.size.0, gpu.size.1));
    let mut r = Renderer::new(&gpu, o.quality.unwrap_or(if android { Quality::Medium } else { Quality::High }));
    let mut g = Game::new(&gpu, &mut r);
    let mut audio = Audio::new(Some(&sdl));
    let mut input = InputState::new(Some(&sdl));
    if let Some(w) = o.warp { g.ui.screen = Screen::Play; g.warp(w) } else { g.reopen(now()) }
    let mut events = sdl.event_pump().map_err(|e| e.to_string())?;
    // SDL forgets its watchers when the last user of the event system goes away: this one stays.
    let event_system = sdl.event().map_err(|e| e.to_string())?;
    let watch = event_system.add_event_watch(watch_for_leaving);
    let started = Instant::now();
    let (mut last, mut n, mut active, mut full) = (Instant::now(), 0u32, true, android);
    let (mut returned, mut times_away) = (None, 0);
    'main: loop {
        for e in events.poll_iter() {
            match &e {
                // Android also quits a game that waits in the background; that one was saved on leaving.
                Sdl::Quit { .. } => { if active { g.leave(None) } break 'main }
                Sdl::Window { win_event: WindowEvent::PixelSizeChanged(w, h), .. } => gpu.resize(*w as u32, *h as u32),
                Sdl::Window { win_event: WindowEvent::FocusLost, .. } if g.ui.screen == Screen::Play && o.script.is_empty() => g.ui.screen = Screen::Pause,
                Sdl::KeyDown { keycode: Some(sdl3::keyboard::Keycode::F11), repeat: false, .. } => { full = !full; let _ = window_fullscreen(&window, full); }
                _ => {}
            }
            input.event(&e, gpu.size);
        }
        if times_away != TIMES_AWAY.load(Relaxed) {
            // From here on Android may end the process without telling: whatever matters is saved now.
            (times_away, active) = (TIMES_AWAY.load(Relaxed), false);
            g.leave(Some(now()));
            audio.suspend(true);
            gpu.drop_surface();
            log(&format!("left after {n} frames"));
        }
        if !active {
            if AWAY.load(Relaxed) { std::thread::sleep(Duration::from_millis(30)); continue }
            active = true;
            audio.suspend(false);
            (last, returned) = (Instant::now(), Some(n));
        }
        if let Err(e) = gpu.restore_surface(&window) {
            log(&format!("waiting for a window: {e}"));
            std::thread::sleep(Duration::from_millis(100));
            continue
        }
        let dt = last.elapsed().as_secs_f32(); last = Instant::now();
        let play = g.ui.screen == Screen::Play;
        sdl.mouse().set_relative_mouse_mode(&window, play && input.wants_mouse_capture());
        let real = input.poll(dt, play);
        let device = real.device;
        let i = if o.script.is_empty() { real } else { o.script.at(n) };
        for q in g.update(dt, &i, &mut audio) { match q { Request::Exit => break 'main, Request::Quality(q) => r.quality = q, Request::Rumble(s, t) => input.rumble(s, t) } }
        if o.trace && n % 15 == 0 { trace(&g, n) }
        if let Some(t) = gpu.acquire() {
            r.render(&gpu, &t.texture.create_view(&Default::default()), &g.frame(gpu.size, &input.touch(), device));
            gpu.queue.present(t);
        } else { std::thread::sleep(Duration::from_millis(8)) }
        n += 1;
        if returned.is_some_and(|r| n == r + RETURN_FRAMES) { log(&format!("back after {n} frames, {:?}", g.ui.screen)) }
        if n == STARTUP_FRAMES { log(&format!("{n} frames in {:.1} s", started.elapsed().as_secs_f32())) }
        if o.frames.is_some_and(|f| n >= f) { break }
    }
    log(&format!("frames: {n}"));
    gpu.drop_surface();
    if android {
        // MainActivity ends the process next. Taking everything apart first only costs time and gives the GPU driver a chance to crash.
        audio.suspend(true);
        std::mem::forget((events, watch, event_system, input, audio, g, r, gpu, window, video, sdl));
    }
    Ok(())
}

fn window_fullscreen(w: &sdl3::video::Window, on: bool) -> bool { unsafe { sdl3::sys::video::SDL_SetWindowFullscreen(w.raw(), on) } }

#[cfg(test)]
mod tests {
    use super::*;

    /// SDL calls the watchers with these events and keeps them out of the queue on Android.
    #[test]
    fn leaving_and_returning_are_noticed() {
        use sdl3::sys::events::*;
        let sdl = sdl3::init().expect("SDL without any device");
        let events = sdl.event().expect("events");
        let _watch = events.add_event_watch(watch_for_leaving);
        let send = |kind: SDL_EventType| {
            let mut e = SDL_Event { r#type: kind.0 };
            unsafe { SDL_PushEvent(&mut e) };
        };
        let before = TIMES_AWAY.load(Relaxed);
        send(SDL_EVENT_WILL_ENTER_BACKGROUND);
        assert!(AWAY.load(Relaxed) && TIMES_AWAY.load(Relaxed) == before + 1);
        send(SDL_EVENT_DID_ENTER_FOREGROUND);
        assert!(!AWAY.load(Relaxed));
    }
}
