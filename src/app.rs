//! Main loop: SDL3 window, events, timing and screenshot mode.
use crate::character::Clothes;
use crate::{audio::Audio, chapter::Chapter, game::{Game, Request}, gpu::Gpu, i18n::{self, Lang, t}, journal, loading::{Splash, reached}, input::{InputState, TouchView}, render::{Quality, Renderer}, types::*, ui::{Placement, Screen, Settings}};
use sdl3::{event::{Event as Sdl, WindowEvent}, keyboard::{Keycode, Mod}, rect::Rect as Area, video::{Display, FullscreenType, WindowPos}};
use std::{path::PathBuf, sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed}, time::{Duration, Instant, SystemTime, UNIX_EPOCH}};
use crate::{game::Trip, render::AtlasPass, ui::Ui};

#[derive(Debug, Clone)]
pub struct Options {
    /// Size of the picture or of the window.
    pub size: Option<(u32, u32)>,
    /// Overrides the player's choice.
    pub fullscreen: Option<bool>,
    /// Simulates without a window and saves a PNG.
    pub shot: Option<PathBuf>,
    /// Frames simulated before the screenshot, or before quitting when windowed.
    pub frames: Option<u32>,
    /// Starts playing from that checkpoint.
    pub warp: Option<u32>,
    /// Starts with the captain's weapon.
    pub blunderbuss: bool,
    /// Starts with that chapter.
    pub chapter: Option<Chapter>,
    /// Fresh expedition with a temporary atlas and options, including after travel or device loss.
    pub playtest: bool,
    /// Scripted input, see `Script`.
    pub script: Script,
    /// Screenshot every N frames: `out.png` -> `out_0001.png`.
    pub every: Option<u32>,
    pub quality: Option<Quality>,
    /// Prints the player state every 15 frames.
    pub trace: bool,
    /// Defaults to the system language.
    pub lang: Option<Lang>,
    /// Takes the GPU away at that frame, to test the recovery.
    pub lose_gpu: Option<u32>,
    /// What she wears: `winter`, or `winter+hat`.
    pub outfit: Option<Clothes>,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            size: None,
            fullscreen: None,
            shot: None,
            frames: None,
            warp: None,
            blunderbuss: false,
            chapter: None,
            playtest: false,
            script: Script::default(),
            every: None,
            quality: None,
            trace: false,
            lang: None,
            lose_gpu: None,
            outfit: None,
        }
    }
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
                "--blunderbuss" => o.blunderbuss = true,
                "--warp" => o.warp = Some(num(val()?)?),
                "--chapter" | "--playtest" => {
                    if o.playtest || a == "--playtest" && o.chapter.is_some() {
                        return Err("choose one chapter for a playtest".into());
                    }
                    let v = val()?;
                    o.chapter = Some(Chapter::from_code(&v).ok_or(format!("unknown chapter: {v}"))?);
                    o.playtest = a == "--playtest";
                }
                "--script" => o.script = Script::parse(&val()?)?,
                "--lose-gpu" => o.lose_gpu = Some(num(val()?)?),
                "--trace" => o.trace = true,
                "--outfit" => { let v = val()?; o.outfit = Some(Clothes::from_key(&v).ok_or(format!("unknown outfit: {v}"))?) }
                "--lang" => { let v = val()?; o.lang = Some(Lang::from_code(&v).ok_or(format!("unknown language: {v}"))?) }
                "--quality" => o.quality = Some(match val()?.as_str() { "lowest" => Quality::Lowest, "low" => Quality::Low, "medium" => Quality::Medium, "high" => Quality::High, "ultra" => Quality::Ultra, q => return Err(format!("unknown quality: {q}")) }),
                "--size" => { let v = val()?; let (w, h) = v.split_once('x').ok_or("--size: use WIDTHxHEIGHT")?; o.size = Some((num(w.into())?.max(1), num(h.into())?.max(1))) }
                "--fullscreen" => o.fullscreen = Some(true),
                "--windowed" => o.fullscreen = Some(false),
                _ => return Err(format!("unknown option: {a}")),
            }
        }
        Ok(o)
    }
}

/// `START-END:ACTION[=x,y]` separated by `;`, in frames. E.g. `0-90:mv=0,1;40:jump;60-80:look=0.02,0`.
/// A button stays held for the whole range; `pressed` only on the first frame.
#[derive(Debug, Clone, Default)] pub struct Script(Vec<(u32, u32, String, Vec2)>);
const BUTTONS: [&str; 23] = ["jump", "interact", "grapple", "dodge", "fire", "aim", "melee", "kick", "guard", "slide", "sprint", "heal", "walk", "crouch", "lamp", "first", "second", "swap", "pause", "map", "confirm", "back", "none"];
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
                "aim" => i.aim = btn, "melee" => i.melee = btn, "kick" => i.kick = btn,
                "guard" => i.guard = btn, "slide" => i.slide = btn, "sprint" => i.sprint = btn, "heal" => i.heal = btn, "walk" => i.walk = btn, "crouch" => i.crouch = btn, "lamp" => i.lamp = btn, "first" => i.first = btn, "second" => i.second = btn, "swap" => i.swap = btn,
                "pause" => i.pause = btn, "map" => i.map = btn, "confirm" => i.confirm = btn, "back" => i.back = btn, _ => {}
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
    let details = format!("{}\n\n{msg}", t("ui.error.fatal"));
    let _ = sdl3::messagebox::show_simple_message_box(sdl3::messagebox::MessageBoxFlag::ERROR, t("game.title"), &details, None);
}

fn trace(g: &Game, n: u32) {
    let p = &g.player;
    println!("{n:5} {:?} pos {:.2} {:.2} {:.2} yaw {:.2} hp {:.2} cp {} enemies {} {:?}", p.state, p.pos.x, p.pos.y, p.pos.z, p.yaw, p.hp, g.checkpoint, g.enemies.alive(), g.ui.screen);
}

/// Enter through the same inventory, chapter card and return path as a first trip from the map.
fn playtest_trip(ui: &mut Ui, chapter: Chapter) -> Trip {
    if chapter == Chapter::Prologue { return Trip::NewGame }
    ui.return_to_map(Default::default(), true);
    if chapter == Chapter::Home { return Trip::Home }
    let run = ui.settings().departure(chapter, true).expect("the prologue opened the atlas");
    Trip::Expedition { run: Box::new(run), fresh: true }
}

fn start_at(o: &Options, g: &mut Game, headless: bool) {
    if o.playtest {
        let trip = playtest_trip(&mut g.ui, g.world.chapter());
        g.arrive(trip);
    }
    if let Some(w) = o.warp {
        g.ui.screen = Screen::Play;
        g.warp(w);
    } else if !headless && !o.playtest {
        if o.chapter.is_some() { g.start_here() } else { g.reopen(now()) }
    }
}

fn headless(o: &Options, path: &std::path::Path) -> Result<(), String> {
    let size = o.size.unwrap_or((1280, 720));
    let gpu = Gpu::new(None, size)?;
    let mut r = Renderer::new(&gpu, o.quality.unwrap_or(Quality::High));
    let mut g = Game::new(&gpu, &mut r, o.chapter.unwrap_or_default());
    let mut audio = Audio::new(None);
    if o.playtest {
        g.ui.adopt(Settings { session_only: true, ..g.ui.settings().clone() });
    }
    if let Some(clothes) = o.outfit { g.ui.adopt(Settings { clothes, ..g.ui.settings().clone() }) }
    start_at(o, &mut g, true);
    if o.blunderbuss { g.player.arms = Arsenal::won(Arsenal::FIRST) }
    let tex = gpu.offscreen();
    let view = tex.create_view(&Default::default());
    let shoot = |g: &mut Game, r: &mut Renderer, p: &std::path::Path| { r.render(&gpu, &view, &g.frame(size, &TouchView::default(), Device::KeyboardMouse)); gpu.save_png(&tex, p) };
    let total = o.frames.unwrap_or(60);
    let mut k = 0;
    for n in 0..total {
        g.update(crate::game::STEP, &o.script.at(n), &mut audio);
        g.fit_clothes(&gpu,&mut r);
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

const ANDROID: bool = cfg!(target_os = "android");
/// Above the picture, for grabbing the window.
const TITLE_BAR: i32 = 32;

/// Where a window can go: the saved place while its title bar can still be reached on some monitor, or else the middle of the first one.
/// `size` is wanted instead of the saved one. `areas` are the parts of the monitors that no task bar covers.
fn fit(saved: Option<Placement>, size: Option<(u32, u32)>, areas: &[Area]) -> Placement {
    let first = areas.first().copied().unwrap_or(Area::new(0, 0, 1280, 720));
    let reachable = |p: &Placement, a: &Area| {
        let (left, right) = (p.x.max(a.left()), (p.x + p.w as i32).min(a.right()));
        right - left >= 160 && p.y >= a.top() && p.y < a.bottom() - TITLE_BAR
    };
    let mut p = saved.unwrap_or_default();
    let area = areas.iter().find(|a| saved.is_some() && reachable(&p, a));
    let room = area.unwrap_or(&first);
    let (most_w, most_h) = (room.width(), room.height().saturating_sub(TITLE_BAR as u32));
    let (w, h) = size.or(saved.map(|p| (p.w, p.h))).unwrap_or_else(|| {
        // 16:9, with enough of the desktop around it to tell that it is a window.
        let h = (most_h as f32 * 0.8).min(most_w as f32 * 0.8 * 9.0 / 16.0);
        ((h * 16.0 / 9.0) as u32, h as u32)
    });
    (p.w, p.h) = (w.clamp(320, most_w.max(320)), h.clamp(180, most_h.max(180)));
    if size.is_some() { p.maximized = false }
    if area.is_none() {
        let c = room.center();
        p.x = c.x - p.w as i32 / 2;
        p.y = (c.y + (TITLE_BAR - p.h as i32) / 2).max(room.top() + TITLE_BAR);
    }
    p
}

/// The window on a PC; a phone only has its screen.
struct Window {
    sdl: sdl3::video::Window,
    video: sdl3::VideoSubsystem,
    /// What the player wants; the system may need a moment for it.
    fullscreen: bool,
    place: Placement,
    /// Place at the last `track`, and when that was.
    seen: (Option<Placement>, Instant),
    /// The monitors at that time.
    areas: Vec<Area>,
    /// When to look at the monitors again.
    check: Option<Instant>,
}
impl Window {
    fn open(video: sdl3::VideoSubsystem, fullscreen: bool, saved: Option<Placement>, size: Option<(u32, u32)>) -> Result<Self, String> {
        let areas = areas(&video);
        let place = fit(saved, size, &areas);
        let mut b = video.window(t("game.title"), place.w, place.h);
        // Full screen opens on the monitor of that place and goes back to it later.
        b.position(place.x, place.y).resizable().high_pixel_density();
        if fullscreen { b.fullscreen(); } else if place.maximized { b.maximized(); }
        let mut sdl = b.build().map_err(|e| e.to_string())?;
        if !ANDROID { let _ = sdl.set_minimum_size(480, 270); }
        Ok(Self { sdl, video, fullscreen, place, seen: (None, Instant::now()), areas, check: None })
    }
    fn set_fullscreen(&mut self, on: bool) {
        if self.fullscreen == on { return }
        let place = self.placement();
        (self.fullscreen, self.place) = (on, place);
        if let Err(e) = self.sdl.set_fullscreen(on) { log(&format!("full screen {on}: {e}")) }
        self.sdl.sync();
        self.check_soon();
        if on { return }
        if place.maximized { self.sdl.maximize(); } else { self.put(place) }
    }
    fn put(&mut self, p: Placement) {
        if self.sdl.size() != (p.w, p.h) { let _ = self.sdl.set_size(p.w, p.h); }
        if self.sdl.position() != (p.x, p.y) { self.sdl.set_position(WindowPos::Positioned(p.x), WindowPos::Positioned(p.y)); }
    }
    /// Notices new monitors and where the player puts the window. A maximized one may show its size before it says so: only what stays counts.
    fn track(&mut self) {
        if self.seen.1.elapsed() < Duration::from_millis(200) { return }
        // SDL has no event for a monitor that is only switched off.
        let areas = areas(&self.video);
        if areas != self.areas { self.areas = areas; self.check_soon() }
        let now = self.normal();
        if let Some(p) = now.filter(|_| now == self.seen.0) { self.place = p }
        else if !self.fullscreen && !self.sdl.is_minimized() { self.place.maximized = self.sdl.is_maximized() }
        self.seen = (now, Instant::now());
    }
    /// Where the window is, unless it is full screen, maximized or minimized.
    fn normal(&self) -> Option<Placement> {
        let ((x, y), (w, h)) = (self.sdl.position(), self.sdl.size());
        let normal = !self.fullscreen && !self.sdl.is_maximized() && !self.sdl.is_minimized();
        normal.then_some(Placement { x, y, w, h, maximized: false })
    }
    /// The place as a window, on the monitor where the game is now.
    fn placement(&self) -> Placement {
        let p = self.normal().unwrap_or(self.place);
        let middle = (p.x + p.w as i32 / 2, p.y + p.h as i32 / 2);
        let here = self.sdl.get_display().and_then(|d| Ok((d.get_bounds()?, d.get_usable_bounds()?)));
        match here {
            Ok((all, usable)) if self.fullscreen && !all.contains_point(middle) => fit(Some(p), None, &[usable]),
            _ => p,
        }
    }
    /// The system needs a moment for its own answer to the change, and a slow one must not look like a refusal.
    fn check_soon(&mut self) { self.check = Some(Instant::now() + Duration::from_secs(1)) }
    fn check_due(&mut self) -> bool { self.check.take_if(|at| Instant::now() >= *at).is_some() }
    /// After a change of the monitors or by the window manager. Returns whether the window is full screen if nobody here asked for it.
    fn settle(&mut self) -> Option<bool> {
        if self.sdl.is_minimized() { return None }
        let on = self.sdl.fullscreen_state() != FullscreenType::Off;
        if on != self.fullscreen { self.fullscreen = on; return Some(on) }
        if on {
            let screen = self.sdl.get_display().or_else(|_| self.video.get_primary_display()).and_then(|d| d.get_bounds());
            if let Ok(s) = screen && (self.sdl.position(), self.sdl.size()) != ((s.x(), s.y()), (s.width(), s.height())) {
                let _ = self.sdl.set_fullscreen(false);
                self.sdl.set_position(WindowPos::Positioned(s.x()), WindowPos::Positioned(s.y()));
                let _ = self.sdl.set_fullscreen(true);
            }
        } else if let Some(p) = self.normal() {
            self.put(fit(Some(p), None, &areas(&self.video)));
        }
        None
    }
    fn refresh(&self) -> f32 {
        self.sdl.get_display().and_then(|d| d.get_mode()).map_or(0.0, |m| m.refresh_rate)
    }
}
/// The usable parts of the monitors, the main one first.
fn areas(video: &sdl3::VideoSubsystem) -> Vec<Area> {
    let mut all = video.displays().unwrap_or_default();
    let main = video.get_primary_display().ok();
    all.sort_by_key(|d| Some(*d) != main);
    all.iter().filter_map(|d| d.get_usable_bounds().ok()).collect()
}
fn pixel_height(d: &Display) -> u32 {
    d.get_mode().map_or(0, |m| (m.h as f32 * m.pixel_density.max(1.0)) as u32)
}

/// Keeps a frame limit without occupying a core.
struct Pace { next: Instant }
impl Pace {
    fn wait(&mut self, fps: f32) {
        let now = Instant::now();
        if fps <= 0.0 { self.next = now; return }
        let step = Duration::from_secs_f32(1.0 / fps);
        self.next += step;
        // A late frame may catch up, but after a long one the beat starts again.
        if self.next + step < now { self.next = now }
        let rest = self.next.saturating_duration_since(now);
        unsafe { sdl3::sys::timer::SDL_DelayPrecise(rest.as_nanos() as u64) }
    }
}
/// Frames per second to wait for; 0 = none.
fn beat(limit: u32, vsync: bool, refresh: f32, focused: bool) -> f32 {
    const BEHIND: f32 = 30.0;
    let limit = limit as f32;
    if !focused && (limit == 0.0 || limit > BEHIND) { return BEHIND }
    // Two beats that nearly agree drop a frame now and then. Where the monitor sets this one already, the limit is only a safeguard.
    // A phone changes its rate without telling: there the limit is just faster than any screen of that rate.
    if ANDROID { limit * 1.002 } else if vsync && (limit - refresh).abs() < 1.5 { limit * 1.05 } else { limit }
}

/// Alt+Enter or F11. Neither the menu nor the game may take that Enter for theirs.
fn wants_fullscreen(key: Option<Keycode>, keymod: Mod) -> bool {
    match key {
        Some(Keycode::Return | Keycode::KpEnter) => keymod.intersects(Mod::LALTMOD | Mod::RALTMOD),
        key => key == Some(Keycode::F11),
    }
}

type Loaded = (Gpu, Renderer, Game);

struct Flight {
    ui: Ui,
    pass: AtlasPass,
}

impl Flight {
    /// Consume the scene before spawning its replacement, retaining only the map.
    fn new(game: Game, renderer: Renderer) -> Option<Self> {
        let pass = renderer.into_atlas(game.ui.atlas_texture())?;
        Some(Self { ui: game.ui, pass })
    }
}

/// Opens the GPU and loads everything that lives there, while the window stays alive. `None`: the player did not want to wait.
fn load(window: &Window, events: &mut sdl3::EventPump, unfocused: &mut Option<Instant>, settings: Settings, chapter: Chapter) -> Result<Option<Loaded>, String> {
    let start = Instant::now();
    let mut gpu = Gpu::new(Some(&window.sdl), window.sdl.size_in_pixels())?;
    gpu.tallest = window.video.displays().unwrap_or_default().iter().map(pixel_height).max().unwrap_or(0);
    let info = gpu.adapter.get_info();
    log(&format!("GPU: {} ({:?}, {} {}), {}x{}, open in {:.1} s", info.name, info.backend, info.driver, info.driver_info, gpu.size.0, gpu.size.1, start.elapsed().as_secs_f32()));
    fill(gpu, window, events, unfocused, settings, chapter, None, None)
}
/// Loads a chapter with the GPU that is already open.
fn fill(mut gpu: Gpu, window: &Window, events: &mut sdl3::EventPump, unfocused: &mut Option<Instant>,
        settings: Settings, chapter: Chapter, mut flight: Option<Flight>, mut input: Option<&mut InputState>) -> Result<Option<Loaded>, String> {
    let start = Instant::now();
    let mut times_away = TIMES_AWAY.load(Relaxed);
    let vsync = settings.video.vsync;
    // Only a real flight takes time of its own; the way home does not wait.
    let duration = if flight.is_none() || chapter == Chapter::Prologue || settings.reduced_motion { 0.35 } else { 2.1 };
    let mut splash = flight.is_none().then(|| Splash::new(&gpu));
    let worker = gpu.sibling();
    let serial = gpu.takes_turns();
    let mut draw = |gpu: &mut Gpu, flight: &mut Option<Flight>, elapsed, ready| {
        if let Some(t) = gpu.acquire() {
            let view = t.texture.create_view(&Default::default());
            if let Some(f) = flight {
                let frame = f.ui.flight_frame(gpu.size, chapter, elapsed, ready);
                f.pass.draw(gpu, &view, &frame);
            } else if let Some(s) = &mut splash {
                s.draw(gpu, &view);
            }
            gpu.present(t);
            return true
        }
        false
    };
    if serial { draw(&mut gpu, &mut flight, 0., false); }
    if serial && flight.is_none() {
        let (r, g) = prepare(&worker, settings, chapter);
        gpu.set_vsync(vsync);
        return Ok(Some((gpu, r, g)));
    }
    let work = std::thread::Builder::new().name("loading".into()).stack_size(16 << 20).spawn(move || prepare(&worker, settings, chapter)).map_err(|e| e.to_string())?;
    let (mut quit, mut pictures, mut resize) = (false, 0, None);
    let flying = flight.is_some();
    let mut animation_start = (!serial).then_some(start);
    let mut skip = false;
    let mut tick = |ready: bool| {
        for e in events.poll_iter() {
            if let Some(i) = &mut input {
                i.event(&e, gpu.size);
                skip |= matches!(e, Sdl::MouseButtonDown { mouse_btn: sdl3::mouse::MouseButton::Left, .. } | Sdl::FingerDown { .. });
            }
            match e {
                Sdl::Quit { .. } => quit = true,
                Sdl::Window { win_event: WindowEvent::PixelSizeChanged(w, h), .. } => resize = Some((w as u32, h as u32)),
                Sdl::Window { win_event: WindowEvent::FocusLost, .. } => *unfocused = Some(Instant::now()),
                Sdl::Window { win_event: WindowEvent::FocusGained, .. } => *unfocused = None,
                _ => {}
            }
        }
        if quit && !ANDROID {
            // The other thread cannot be stopped halfway, and nothing is left to save.
            gpu.drop_surface();
            std::process::exit(0)
        }
        // Keep releases, hotplug and remapped confirms alive. Menu presses cannot
        // become shots or jumps when InputState switches back to gameplay.
        if let Some(i) = &mut input { skip |= i.poll(0., false).confirm.pressed; }
        if quit || gpu.lost() { return false }
        // GLES owns one context. While the worker uses it the main thread
        // can still pump SDL, but must defer surface changes and drawing.
        if serial && !ready {
            std::thread::sleep(Duration::from_millis(12));
            return true
        }
        // Even a complete background/foreground cycle during a GLES load
        // can replace the native window while the worker owns the context.
        let current = TIMES_AWAY.load(Relaxed);
        if current != times_away || AWAY.load(Relaxed) {
            times_away = current;
            gpu.drop_surface();
        }
        if !AWAY.load(Relaxed) {
            if let Some((w, h)) = resize.take() { gpu.resize(w, h) }
            let elapsed = animation_start.get_or_insert_with(Instant::now).elapsed().as_secs_f32();
            let done = ready && (skip || elapsed >= duration);
            if gpu.restore_surface(&window.sdl).is_ok() && (ANDROID || !window.sdl.is_minimized())
                && draw(&mut gpu, &mut flight, if done { duration } else { elapsed }, ready) {
                pictures += 1;
            }
            if done { return false }
        }
        std::thread::sleep(Duration::from_millis(12));
        true
    };
    while !work.is_finished() && tick(false) {}
    let (r, g) = work.join().map_err(|_| t("ui.error.load"))?;
    if flying { while tick(true) {} }
    if flying && !quit && (gpu.lost() || gpu.exhausted()) { return Err(t("ui.error.load").into()) }
    log(&format!("loaded in {:.1} s, {pictures} pictures meanwhile", start.elapsed().as_secs_f32()));
    gpu.set_vsync(vsync);
    Ok((!quit).then_some((gpu, r, g)))
}
/// Everything that takes long, up to a first picture that nobody sees: drivers compile for that one.
fn prepare(gpu: &Gpu, settings: Settings, chapter: Chapter) -> (Renderer, Game) {
    let start = Instant::now();
    let done = |what: &str, part: f32| { log(&format!("{what}: {:.1} s", start.elapsed().as_secs_f32())); reached(part) };
    let v = settings.video;
    let mut r = Renderer::new(gpu, v.quality);
    (r.adaptive, r.tuning, r.occlusion) = (true, v.tuning, v.occlusion);
    done("renderer", 0.08);
    let mut g = Game::new(gpu, &mut r, chapter);
    done("game", 0.6);
    let picture = gpu.offscreen();
    r.render(gpu, &picture.create_view(&Default::default()), &g.frame(gpu.size, &TouchView::default(), Device::KeyboardMouse));
    let _ = gpu.device.poll(wgpu::PollType::Poll);
    done("first picture", 1.0);
    g.ui.adopt(settings);
    g.fit_clothes(gpu,&mut r);
    (r, g)
}
/// A driver that has just crashed may need a moment.
fn load_again(window: &Window, events: &mut sdl3::EventPump, unfocused: &mut Option<Instant>, settings: &Settings, chapter: Chapter) -> Result<Option<Loaded>, String> {
    let mut last = String::new();
    for _ in 0..5 {
        match load(window, events, unfocused, settings.clone(), chapter) { Ok(all) => return Ok(all), Err(e) => last = e }
        std::thread::sleep(Duration::from_millis(700));
    }
    Err(last)
}

pub fn run(o: Options) -> Result<(), String> {
    if ANDROID {
        // Panics would otherwise vanish: Android discards stderr.
        std::panic::set_hook(Box::new(|p| log(&format!("fatal: {p}"))));
    }
    i18n::set(o.lang.unwrap_or_default());
    if let Some(p) = &o.shot { return headless(&o, p) }
    if !ANDROID { journal::open() }
    // SDL overrides the orientation of the Android manifest: without this, a resizable window follows the phone into portrait.
    sdl3::hint::set("SDL_ORIENTATIONS", "LandscapeLeft LandscapeRight");
    sdl3::hint::set("SDL_VIDEO_MINIMIZE_ON_FOCUS_LOSS", "0");
    let sdl = sdl3::init().map_err(|e| e.to_string())?;
    let mut settings = Settings { lang: o.lang.unwrap_or_else(i18n::detect), session_only: o.playtest, ..Default::default() };
    settings.load();
    // The command line counts as the player's latest choice. A size asks for a window.
    if let Some(l) = o.lang { settings.lang = l }
    if let Some(q) = o.quality { settings.video.set_quality(q) }
    if let Some(c) = o.outfit { settings.clothes = c }
    if let Some(on) = o.fullscreen.or(o.size.map(|_| false)) { settings.video.fullscreen = on }
    i18n::set(settings.lang);
    let video = sdl.video().map_err(|e| e.to_string())?;
    let mut window = Window::open(video.clone(), ANDROID || settings.video.fullscreen, settings.window, o.size)?;
    // SDL forgets its watchers when the last user of the event system goes away: this one stays.
    let event_system = sdl.event().map_err(|e| e.to_string())?;
    let watch = event_system.add_event_watch(watch_for_leaving);
    let mut events = sdl.event_pump().map_err(|e| e.to_string())?;
    // Since when another window has the keyboard.
    let mut unfocused: Option<Instant> = None;
    // Where the player left off, so that going on needs no other wait.
    let first = o.chapter.unwrap_or_else(|| settings.first_chapter(now()));
    let Some((mut gpu, mut r, mut g)) = load(&window, &mut events, &mut unfocused, settings, first)? else { return Ok(()) };
    let mut audio = Audio::new(Some(&sdl));
    let mut input = InputState::new(Some(&sdl));
    start_at(&o, &mut g, false);
    let started = Instant::now();
    let (mut last, mut n, mut active) = (Instant::now(), 0u32, true);
    let (mut returned, mut times_away) = (None, 0);
    // When the player last changed something about the picture.
    let mut chosen: Option<Instant> = None;
    // What the game itself takes for a frame, smoothed.
    let mut busy = Duration::ZERO;
    let mut pace = Pace { next: Instant::now() };
    // How often the GPU was lost lately, and when.
    let mut losses = (0, started);
    (g.ui.refresh, input.density) = (window.refresh(), window.sdl.pixel_density());
    'main: loop {
        // Waiting comes first, so that the frame shows the latest input.
        pace.wait(beat(g.ui.frame_limit(), g.ui.settings().video.vsync, g.ui.refresh, ANDROID || unfocused.is_none()));
        for e in events.poll_iter() {
            match &e {
                // Android also quits a game that waits in the background; that one was saved on leaving.
                Sdl::Quit { .. } => { if active { g.leave(None) } break 'main }
                Sdl::KeyDown { keycode, keymod, repeat, .. } if !ANDROID && wants_fullscreen(*keycode, *keymod) => {
                    if !repeat { g.ui.set_fullscreen(!g.ui.settings().video.fullscreen) }
                    continue
                }
                Sdl::Window { win_event, .. } => match win_event {
                    WindowEvent::PixelSizeChanged(w, h) => gpu.resize(*w as u32, *h as u32),
                    WindowEvent::FocusLost => { log("another window has the keyboard"); unfocused = Some(Instant::now()) }
                    WindowEvent::FocusGained => { log("the keyboard is back"); unfocused = None }
                    WindowEvent::DisplayChanged(_) | WindowEvent::Restored | WindowEvent::EnterFullscreen | WindowEvent::LeaveFullscreen => window.check_soon(),
                    _ => {}
                },
                Sdl::Display { .. } => window.check_soon(),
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
        if o.lose_gpu == Some(n) && losses.0 == 0 { gpu.device.destroy() }
        if gpu.lost() {
            // Once in a while a driver starts again. One that keeps failing is not worth an endless loop.
            if losses.1.elapsed() > Duration::from_secs(120) { losses.0 = 0 }
            losses = (losses.0 + 1, Instant::now());
            log(&format!("the GPU was lost after {n} frames, for the {}. time", losses.0));
            if losses.0 > 3 { return Err(t("ui.error.driver").into()) }
            g.leave(Some(now()));
            gpu.drop_surface();
            // The results of an expedition are already saved. She goes on at home.
            let cleared = g.ui.screen == Screen::Levels && !g.ui.in_game() && g.world.chapter() != Chapter::Home;
            let here = if cleared { Chapter::Home } else { g.world.chapter() };
            let Some(all) = load_again(&window, &mut events, &mut unfocused, g.ui.settings(), here)? else { break };
            (gpu, r, g) = all;
            if cleared { g.arrive(Trip::Home) } else { g.reopen(now()) }
            (last, returned) = (Instant::now(), Some(n));
        }
        let lost = gpu.surface.is_none();
        if let Err(e) = gpu.restore_surface(&window.sdl) {
            log(&format!("waiting for a window: {e}"));
            std::thread::sleep(Duration::from_millis(100));
            continue
        }
        // SDL tells nothing of an absence shorter than a frame, but Android may have replaced the window meanwhile.
        if lost { returned = Some(n) }
        // Switching to full screen takes the focus away for a moment on some systems.
        if unfocused.is_some_and(|t| t.elapsed() > Duration::from_millis(150)) && g.ui.screen == Screen::Play && o.script.is_empty() { g.ui.screen = Screen::Pause }
        if !ANDROID { window.track() }
        if window.check_due() {
            if !ANDROID && let Some(on) = window.settle() { g.ui.set_fullscreen(on) }
            (g.ui.refresh, input.density) = (window.refresh(), window.sdl.pixel_density());
        }
        let dt = last.elapsed().as_secs_f32(); last = Instant::now();
        g.ui.count_frame(dt);
        r.measure = g.ui.settings().video.show_fps;
        let mut waited = Duration::ZERO;
        let play = g.ui.screen == Screen::Play;
        sdl.mouse().set_relative_mouse_mode(&window.sdl, play && unfocused.is_none() && input.wants_mouse_capture());
        input.situation = g.situation();
        let real = input.poll(dt, play);
        let device = real.device;
        let i = if o.script.is_empty() { real } else { o.script.at(n) };
        let mut next = None;
        let language = i18n::current();
        for q in g.update(dt, &i, &mut audio) {
            match q {
                Request::Exit => break 'main,
                Request::Travel(to) => next = Some(to),
                Request::Rumble(s, t) => if !audio.rumble(s, t) { input.rumble(s, t) },
                Request::Video(v) => {
                    if !ANDROID { window.set_fullscreen(v.fullscreen) }
                    gpu.set_vsync(v.vsync);
                    (r.quality, r.tuning, r.occlusion) = (v.quality, v.tuning, v.occlusion);
                    chosen = Some(Instant::now());
                }
            }
        }
        let special = !ANDROID && g.ui.settings().dualsense;
        audio.gamepad(special && input.wired_dualsense(), input.plays_with_pad());
        input.feel(g.feel().filter(|_| special), audio.on_gamepad());
        g.fit_clothes(&gpu,&mut r);
        // Other meshes take a moment to make: whoever leafs through the choices waits only once.
        if chosen.is_some_and(|t| t.elapsed() > Duration::from_millis(450)) {
            chosen = None;
            g.world.refit(&gpu, &mut r);
            last = Instant::now();
        }
        if !ANDROID && language != i18n::current() {
            let _ = window.sdl.set_title(t("game.title"));
        }
        if let Some(to) = next {
            input.feel(None, audio.on_gamepad());
            audio.score(crate::mood::on_the_way(to), &[]);
            // The old level goes first: a phone has no room for two.
            let (settings, trip) = (g.ui.settings().clone(), g.trip.take());
            let flight = if matches!(trip, Some(Trip::Expedition { .. })) {
                Flight::new(g, r)
            } else {
                drop((g, r));
                None
            };
            let _ = gpu.device.poll(wgpu::PollType::wait_indefinitely());
            match fill(gpu, &window, &mut events, &mut unfocused, settings.clone(), to, flight, Some(&mut input)) {
                Ok(None) => return Ok(()),
                Ok(Some(all)) => {
                    (gpu, r, g) = all;
                    if let Some(t) = trip { g.arrive(t) }
                }
                Err(e) => {
                    let failed = match trip {
                        Some(Trip::Expedition { fresh, .. }) => Some(fresh),
                        Some(Trip::Home) => None,
                        _ => return Err(e),
                    };
                    log(&format!("flight to {to:?} failed: {e}"));
                    let Some(all) = load_again(&window, &mut events, &mut unfocused, &settings, Chapter::Home)? else { return Ok(()) };
                    (gpu, r, g) = all;
                    g.arrive(Trip::Home);
                    if let Some(fresh) = failed { g.ui.failed_flight(fresh) }
                }
            }
            g.ui.refresh = window.refresh();
            (last, returned) = (Instant::now(), Some(n));
            continue
        }
        if o.trace && n % 15 == 0 { trace(&g, n) }
        if !ANDROID && window.sdl.is_minimized() {
            std::thread::sleep(Duration::from_millis(30));
        } else if let Some(t) = { let before = Instant::now(); let t = gpu.acquire(); waited += before.elapsed(); t } {
            r.render(&gpu, &t.texture.create_view(&Default::default()), &g.frame(gpu.size, &input.touch(), device));
            // Some drivers wait for the GPU here.
            busy = (busy * 9 + last.elapsed().saturating_sub(waited)) / 10;
            g.ui.count_work(busy.as_secs_f32() * 1000.0, r.gpu_times());
            gpu.present(t);
        } else { std::thread::sleep(Duration::from_millis(8)) }
        if gpu.exhausted() && g.ui.settings().video.is_custom() { g.ui.forget_tuning() }
        n += 1;
        if returned.is_some_and(|r| n == r + RETURN_FRAMES) { log(&format!("back after {n} frames, {:?}", g.ui.screen)) }
        if n == STARTUP_FRAMES { log(&format!("{n} frames in {:.1} s", started.elapsed().as_secs_f32())) }
        if o.frames.is_some_and(|f| n >= f) { break }
    }
    log(&format!("frames: {n}"));
    input.let_go();
    if !ANDROID { g.ui.set_window(Some(window.placement())) }
    gpu.drop_surface();
    if ANDROID {
        // MainActivity ends the process next. Taking everything apart first only costs time and gives the GPU driver a chance to crash.
        audio.suspend(true);
        std::mem::forget((events, watch, event_system, input, audio, g, r, gpu, window, video, sdl));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_command_line_chooses_the_window() {
        let parse = |s: &str| Options::from_args(s.split_whitespace().map(String::from));
        assert_eq!(parse("--windowed").map(|o| o.fullscreen), Ok(Some(false)));
        assert_eq!(parse("--fullscreen --size 800x600").map(|o| (o.fullscreen, o.size)), Ok((Some(true), Some((800, 600)))));
        assert_eq!(parse("").map(|o| (o.fullscreen, o.size)), Ok((None, None)));
        assert!(parse("--size 800").is_err());
        assert_eq!(parse("--outfit winter+hat").unwrap().outfit, Clothes::from_key("winter+hat"));
        assert!(parse("--outfit cape").is_err() && parse("--outfit field+hat").is_err() && parse("--outfit field+").is_err());
        let both = parse("--outfit winter+choker+hat").unwrap().outfit.unwrap();
        assert!(both.hat && both.choker);
    }

    #[test]
    fn a_playtest_has_its_own_atlas() {
        let parse = |s: &str| Options::from_args(s.split_whitespace().map(String::from));
        assert!(parse("--playtest").is_err() && parse("--playtest unknown").is_err());
        assert!(parse("--playtest court --chapter harbour").is_err());
        assert!(parse("--chapter harbour --playtest court").is_err());
        assert!(!parse("--chapter harbour").unwrap().playtest);
        let o = parse("--playtest harbour --lang es-419").unwrap();
        assert_eq!((o.chapter, o.playtest), (Some(Chapter::Harbour), true));
        let mut ui = Ui::default();
        let Trip::Expedition { run, fresh } = playtest_trip(&mut ui, Chapter::Harbour) else { panic!("expected a trip") };
        assert!(fresh && ui.settings().passport.unlocked());
        assert_eq!((run.chapter, run.checkpoint), (Chapter::Harbour, 0));
        assert!(!ui.settings().blunderbuss && run.deeds.is_empty());
        ui.land(*run, fresh);
        assert_eq!(ui.saved_run().unwrap().chapter, Chapter::Harbour);
        assert_eq!(playtest_trip(&mut ui, Chapter::Prologue), Trip::NewGame);
        let mut ui = Ui::default();
        assert_eq!(playtest_trip(&mut ui, Chapter::Home), Trip::Home);
        assert!(ui.settings().passport.unlocked());
    }

    #[test]
    fn windows_open_where_they_can_be_reached() {
        let (main, right) = (Area::new(0, 0, 1920, 1040), Area::new(1920, 200, 1280, 700));
        let inside = |p: &Placement, a: &Area| {
            let title = Area::new(p.x, p.y - TITLE_BAR, p.w, p.h + TITLE_BAR as u32);
            a.contains_point(title.top_left()) && a.contains_point((title.right() - 1, title.bottom() - 1))
        };
        let first = fit(None, None, &[main, right]);
        assert!(inside(&first, &main) && first.w > 1200 && !first.maximized, "{first:?}");
        assert!((first.w as f32 / first.h as f32 - 16.0 / 9.0).abs() < 0.01);

        let saved = Placement { x: 2000, y: 300, w: 1000, h: 500, maximized: true };
        assert_eq!(fit(Some(saved), None, &[main, right]), saved);
        let alone = fit(Some(saved), None, &[main]);
        assert!(inside(&alone, &main) && (alone.w, alone.h, alone.maximized) == (1000, 500, true), "{alone:?}");
        let sized = fit(Some(saved), Some((640, 360)), &[main, right]);
        assert_eq!(sized, Placement { w: 640, h: 360, maximized: false, ..saved });

        let huge = Placement { x: -900, y: -500, w: 3840, h: 2160, maximized: false };
        assert!(inside(&fit(Some(huge), None, &[main]), &main), "the monitor may be smaller than before");
        let hidden = Placement { x: 100, y: -40, ..saved };
        assert!(inside(&fit(Some(hidden), None, &[main]), &main), "without its title bar nobody can move it");
        assert!(fit(None, None, &[]).w > 0);
    }

    #[test]
    fn the_monitor_and_the_limit_do_not_fight() {
        assert_eq!(beat(0, true, 60.0, true), 0.0);
        assert_eq!(beat(60, true, 144.0, true), 60.0);
        assert_eq!(beat(60, false, 60.0, true), 60.0);
        for refresh in [59.94, 60.0, 60.3] { assert!(beat(60, true, refresh, true) > refresh * 1.02) }
        assert_eq!(beat(0, true, 60.0, false), 30.0, "nobody looks closely at a window behind others");
        assert_eq!(beat(30, true, 60.0, false), 30.0);
    }

    #[test]
    fn frames_keep_the_limit() {
        let mut pace = Pace { next: Instant::now() };
        let start = Instant::now();
        for _ in 0..30 { pace.wait(200.0) }
        assert!(start.elapsed() > Duration::from_millis(145), "{:?}", start.elapsed());
        // A long frame is not followed by a rush of short ones.
        std::thread::sleep(Duration::from_millis(60));
        let start = Instant::now();
        for _ in 0..10 { pace.wait(200.0) }
        assert!(start.elapsed() > Duration::from_millis(35), "{:?}", start.elapsed());
    }

    #[test]
    fn only_alt_enter_and_f11_switch() {
        let (enter, none) = (Some(Keycode::Return), Mod::NOMOD);
        assert!(wants_fullscreen(enter, Mod::LALTMOD) && wants_fullscreen(Some(Keycode::KpEnter), Mod::RALTMOD | Mod::NUMMOD));
        assert!(wants_fullscreen(Some(Keycode::F11), none));
        assert!(!wants_fullscreen(enter, none) && !wants_fullscreen(enter, Mod::LCTRLMOD) && !wants_fullscreen(Some(Keycode::Space), Mod::LALTMOD));
    }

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
