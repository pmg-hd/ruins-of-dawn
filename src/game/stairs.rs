//! Measures how she takes stairs: the capsule, the body that is drawn, her feet and the eye of the camera, step by step.
use super::*;
use crate::world::physics::Surface;

/// One step of the simulation as it is shown.
struct Row {
    capsule: f32,
    root: Vec3,
    hips: f32,
    head: f32,
    eye: f32,
    /// Direction of the view, up, in radians.
    tilt: f32,
    ground: bool,
    entered: bool,
    held_back: bool,
    /// How deep the worst point of a boot is inside of the stone, and how far above it a standing one hovers.
    sunk: [f32; 2],
    hover: f32,
    /// Way over the ground in this step, in m/s.
    pace: f32,
    /// Way of a standing foot over the ground in this step.
    slid: f32,
    let_go: bool,
    /// Largest step of the ball of a foot relative to her hips.
    pop: f32,
}

struct Climb {
    w: World,
    ph: Physics,
    p: Player,
    a: Animator,
    c: CameraRig,
    balls: [Vec3; 2],
    planted: [bool; 2],
    /// Ground speed of the balls in the last step.
    pace: [Vec3; 2],
    jump: bool,
    rows: Vec<Row>,
}

impl Climb {
    fn new(ph: Physics, at: Vec3, yaw: f32) -> Self {
        Self::within(World::default(), ph, at, yaw)
    }
    fn within(w: World, ph: Physics, at: Vec3, yaw: f32) -> Self {
        let mut c = CameraRig::new(yaw);
        c.snap(at, yaw);
        Self { w, ph, p: Player::new(at, yaw), a: Animator::new(), c, balls: [at; 2], planted: [false; 2], pace: [Vec3::ZERO; 2], jump: false, rows: vec![] }
    }
    fn floor(&self, p: Vec3) -> Option<f32> {
        self.w.floor_near(p - Vec3::Y * 0.08, &self.ph).map(|h| h.0)
    }
    /// `way`: where the stick leads in the world, 0..1.
    fn step(&mut self, way: Vec3, sprint: bool, walk: bool) {
        let cam = yaw_dir(self.c.yaw);
        let mut i = Input { mv: vec2(way.dot(cam.cross(Vec3::Y)), way.dot(cam)), ..Default::default() };
        i.sprint.held = sprint;
        i.walk.held = walk;
        (i.jump.pressed, i.jump.held) = (self.jump, self.jump);
        self.ph.step(STEP);
        self.p.update(STEP, &i, self.c.yaw, None, &mut self.w, &mut self.ph, &mut vec![]);
        let (root, rot) = (shown(&self.p), self.p.rot());
        animate(&mut self.a, &self.p, root, rot, &self.w, &self.ph);
        self.c.update(STEP, &i, &self.p, None, &self.w, &self.ph);
        let s = self.a.stance();
        let world = |p: Vec3| root + rot * p;
        let (mut sunk, mut hover, mut slid, mut pop) = ([0.0f32; 2], 0.0f32, 0.0f32, 0.0f32);
        for h in 0..2 {
            let ball = world(s.balls[h]);
            let low = s.soles[h].iter().map(|q| world(*q)).filter_map(|q| self.floor(q).map(|g| q.y - g));
            let low = low.fold(f32::MAX, f32::min);
            if low < f32::MAX {
                let k = s.planted[h] as usize;
                sunk[k] = sunk[k].max(-low);
                if s.planted[h] && self.planted[h] { hover = hover.max(low) }
            }
            if s.planted[h] && self.planted[h] { slid = slid.max((ball - self.balls[h]).with_y(0.0).length()) }
            let pace = ball - self.balls[h];
            if self.rows.len() > 1 { pop = pop.max((pace - self.pace[h]).length()) }
            self.pace[h] = pace;
            (self.balls[h], self.planted[h]) = (ball, s.planted[h]);
        }
        if std::env::var("TRACE").is_ok() {
            let f = |h: usize| {
                let b = world(s.balls[h]) - Vec3::Y * 0.076;
                let low = s.soles[h].iter().map(|q| world(*q)).filter_map(|q| self.floor(q).map(|g| (q.y - g, (q - b).dot(rot * Vec3::Z)))).fold((9.0, 0.0), |a: (f32, f32), b| if b.0 < a.0 { b } else { a });
                format!("{}{} z {:6.3} y {:6.3} over {:6.3} at {:5.2}", if s.planted[h] { "#" } else { "." }, if s.loose[h] { "L" } else { " " }, b.z, b.y, low.0, low.1)
            };
            println!("eye {:.3} {:.3} pitch {:.3}", self.c.cam.eye.y - root.y, self.c.cam.eye.z - root.z, self.c.pitch);
            println!("{:4} caps {:6.3} {:6.3} root {:6.3} hips {:6.3} | {} | {} | {}", self.rows.len(), self.p.pos.z, self.p.pos.y, root.y, world(s.hips).y - root.y, f(0), f(1), self.a.trace());
        }
        let moved = self.rows.last().map_or(0.0, |r| (root - r.root).with_y(0.0).length() / STEP);
        let view = (self.c.cam.target - self.c.cam.eye).normalize();
        self.rows.push(Row {
            capsule: self.p.pos.y, root, hips: world(s.hips).y, head: world(s.head).y, eye: self.c.cam.eye.y, tilt: view.y.asin(),
            ground: self.p.on_ground(), entered: s.entered, held_back: s.held_back, sunk, hover, slid, pace: moved, let_go: s.loose[0] || s.loose[1], pop,
        })
    }
}
/// Where her feet are in the picture.
fn shown(p: &Player) -> Vec3 { p.shown() }
fn animate(a: &mut Animator, p: &Player, root: Vec3, rot: Quat, w: &World, ph: &Physics) { a.update_on(STEP, root, rot, &p.anim, &|q| w.floor_near(q, ph)) }

/// What is left of a path after the smooth part has been taken out of it, in metres and m/s2.
struct Shake { rough: f32, accel: f32, jerk: f32 }
fn shake(rows: &[Row], f: impl Fn(&Row) -> f32) -> Shake {
    let y: Vec<f32> = rows.iter().map(f).collect();
    let d = |v: &[f32]| v.windows(2).map(|w| (w[1] - w[0]) / STEP).collect::<Vec<_>>();
    let (v, rms) = (d(&y), |v: &[f32]| (v.iter().map(|x| x * x).sum::<f32>() / v.len().max(1) as f32).sqrt());
    let a = d(&v);
    // Against the mean of a quarter of a second: a ramp leaves nothing.
    let n = 7;
    let rough: Vec<f32> = (n..y.len().saturating_sub(n)).map(|k| y[k] - y[k - n..=k + n].iter().sum::<f32>() / (2 * n + 1) as f32).collect();
    Shake { rough: rms(&rough), accel: rms(&a), jerk: rms(&d(&a)) }
}
fn report(name: &str, rows: &[Row]) {
    let line = |what: &str, s: Shake| format!("{what} {:4.1} mm {:5.1} m/s2 {:5.0} m/s3", s.rough * 1000.0, s.accel, s.jerk);
    let most = |f: fn(&Row) -> f32| rows.iter().map(f).fold(0.0, f32::max) * 1000.0;
    let count = |f: fn(&Row) -> bool| rows.iter().filter(|r| f(r)).count();
    let share = |f: fn(&Row) -> bool| count(f) * 100 / rows.len().max(1);
    println!(
        "{name:34} {} | {} | {} | {} | {}",
        line("capsule", shake(rows, |r| r.capsule)), line("root", shake(rows, |r| r.root.y)), line("hips", shake(rows, |r| r.hips)),
        line("head", shake(rows, |r| r.head)), line("eye", shake(rows, |r| r.eye)),
    );
    println!(
        "{:34} tilt {:.4} rad | sunk {:3.0} mm standing {:3.0} mm, over 3 cm {:2}% {:2}% | pace {:.2} to {:.2} | hover {:3.0} mm, over 3 cm {:2}% | slid {:3.0} mm | foot jumps {:3.0} mm | air {} flips {} | motions {} | let go {:2}% | held back {}",
        "", shake(rows, |r| r.tilt).rough, most(|r| r.sunk[0]), most(|r| r.sunk[1]), share(|r| r.sunk[0] > 0.03), share(|r| r.sunk[1] > 0.03),
        rows[1..].iter().map(|r| r.pace).fold(9.0, f32::min), rows.iter().map(|r| r.pace).fold(0.0, f32::max), most(|r| r.hover), share(|r| r.hover > 0.03), most(|r| r.slid), most(|r| r.pop),
        count(|r| !r.ground), rows.windows(2).filter(|w| w[0].ground != w[1].ground).count(), count(|r| r.entered), share(|r| r.let_go), count(|r| r.held_back),
    );
}

/// A flight along Z with a floor before it and a landing behind: `rise` and `tread` of a step.
fn flight(rise: f32, tread: f32, steps: usize) -> Physics {
    let mut ph = Physics::new();
    ph.add_box(vec3(0.0, -0.5, 0.0), vec3(30.0, 0.5, 30.0), Quat::IDENTITY, Surface::Stone);
    for k in 0..steps {
        let (top, z) = (rise * (k + 1) as f32, tread * k as f32);
        let end = if k + 1 == steps { z + 14.0 } else { z + tread };
        ph.add_box(vec3(0.0, top - 0.25, (z + end) * 0.5), vec3(12.0, 0.25, (end - z) * 0.5 + 0.002), Quat::IDENTITY, Surface::Stone);
    }
    ph.step(STEP);
    ph
}
const PITCHES: [(f32, f32); 6] = [(0.15, 0.45), (0.17, 0.30), (0.20, 0.30), (0.206, 0.40), (0.25, 0.35), (0.30, 0.40)];
const PACES: [(&str, bool, bool); 3] = [("walk", false, true), ("run", false, false), ("sprint", true, false)];
fn speed(pace: &str) -> f32 { match pace { "walk" => 1.9, "run" => 5.2, _ => 8.6 } }

/// Crosses a flight and returns the rows on it.
fn cross(rise: f32, tread: f32, up: bool, angle: f32, pace: (&str, bool, bool)) -> Vec<Row> {
    let steps = 24;
    let (len, high) = (tread * (steps - 1) as f32, rise * steps as f32);
    let run = if pace.0 == "walk" { 1.6 } else { 3.6 };
    let (from, way) = if up { (vec3(0.0, 0.0, -run), Quat::from_rotation_y(angle) * Vec3::Z) } else { (vec3(0.0, high, len + run), Quat::from_rotation_y(angle) * Vec3::NEG_Z) };
    let mut c = Climb::new(flight(rise, tread, steps), from - Vec3::X * way.x * 7.0, dir_yaw(way));
    (0..30).for_each(|_| c.step(Vec3::ZERO, false, false));
    let (mut a, mut b) = (0, 0);
    for _ in 0..1200 {
        let z = c.p.pos.z;
        if (-0.2..len + 0.2).contains(&z) { if a == 0 { a = c.rows.len() } b = c.rows.len() + 1 }
        if if up { z > len + 1.0 } else { z < -1.0 } { break }
        c.step(way, pace.1, pace.2);
    }
    assert!(b > a && a > 0, "she never got to the stairs");
    c.rows.drain(a..b.min(c.rows.len())).collect()
}

/// Nothing of the single risers is left in what is seen, and her boots stand on the treads.
#[test]
fn stairs_do_not_shake_her() {
    for (rise, tread, up, pace) in [(0.17, 0.30, true, 1), (0.17, 0.30, false, 1), (0.2, 0.38, true, 0), (0.2, 0.38, false, 0), (0.2, 0.38, true, 2), (0.24, 0.303, true, 1), (0.24, 0.4, false, 2)] {
        let rows = cross(rise, tread, up, 0.0, PACES[pace]);
        let name = format!("{rise}/{tread} {} {}", PACES[pace].0, if up { "up" } else { "down" });
        let (root, hips, eye) = (shake(&rows, |r| r.root.y).accel, shake(&rows, |r| r.hips).accel, shake(&rows, |r| r.eye).accel);
        assert!(root < 25.0 && hips < 110.0 && eye < 25.0, "{name}: root {root}, hips {hips}, eye {eye} m/s2");
        let share = |f: fn(&Row) -> bool| rows.iter().filter(|r| f(r)).count() as f32 / rows.len() as f32;
        assert!(share(|r| r.sunk[1] > 0.03) < 0.1 && share(|r| r.hover > 0.1) < 0.1, "{name}: her boots are not on the treads");
        assert!(rows.iter().all(|r| r.ground), "{name}: she loses the ground");
        let slow = rows[1..].iter().map(|r| r.pace).fold(f32::MAX, f32::min);
        assert!(slow > speed(PACES[pace].0) * 0.95, "{name}: a riser stops her to {slow} m/s");
    }
}

/// A jump leaves the line of the stairs and lands on it again without a jolt.
#[test]
fn jumps_from_stairs_land_on_them() {
    let mut c = Climb::new(flight(0.2, 0.34, 24), vec3(0.0, 0.0, -1.0), 0.0);
    let (mut last, mut flew, mut landed) = (None, 0, 0);
    for k in 0..220 {
        c.jump = k == 60 || k == 130;
        c.step(Vec3::Z, false, false);
        // What is drawn, not the offset: that has to jump whenever the capsule does.
        let y = c.p.shown().y;
        if let Some(l) = last.replace(y) { assert!((y - l).abs() < 0.16, "{k}: from {l} to {y}") }
        if c.p.on_ground() { landed += (flew > 0) as u32 } else { flew += 1 }
        assert!(c.p.lift.abs() < 0.26, "{k}: {}", c.p.lift);
    }
    assert!(flew > 20 && landed > 20, "{flew} {landed}");
}

/// On even ground, on a ramp and on a lift she is drawn where she is.
#[test]
fn only_stairs_lift_the_picture() {
    let mut ph = flight(0.2, 0.34, 1);
    let lift = ph.add_box(vec3(0.0, -0.3, -12.0), vec3(3.0, 0.25, 3.0), Quat::IDENTITY, Surface::Metal);
    ph.step(STEP);
    let mut c = Climb::new(ph, vec3(0.0, 0.0, -12.0), 0.0);
    let mut top = 0.0_f32;
    for k in 0..420 {
        let up = 1.5 * (1.0 - (k as f32 * STEP).cos());
        c.ph.set_pose(lift, vec3(0.0, -0.2 + up, -12.0), Quat::IDENTITY);
        c.step(if k % 120 < 20 { Vec3::X } else if k % 120 < 40 { Vec3::NEG_X } else { Vec3::ZERO }, false, true);
        top = top.max(c.p.pos.y);
        assert!(k < 30 || c.p.lift.abs() < 0.03, "{k}: {}", c.p.lift);
    }
    assert!(c.p.on_ground() && top > 2.5, "{top} {}", c.p.pos);
}

/// Stairs of the levels: where she starts at the foot, and where she ends at the head.
const PLACES: [(&str, Chapter, Vec3, Vec3); 9] = [
    ("prologue cliffs", Chapter::Prologue, vec3(0.5, 15.6, 144.6), vec3(0.5, 18.0, 154.0)),
    ("prologue temple", Chapter::Prologue, vec3(0.5, 18.0, 189.0), vec3(0.5, 18.8, 196.0)),
    ("harbour", Chapter::Harbour, vec3(3.9, 0.0, 54.0), vec3(3.9, 8.5, 69.7)),
    ("orrery clock", Chapter::Orrery, vec3(-9.74, 23.0, -54.0), vec3(-9.74, 28.0, -66.2)),
    ("orrery loom", Chapter::Orrery, vec3(52.0, 15.0, -23.2), vec3(52.0, 20.0, -10.8)),
    ("necropolis saddle", Chapter::Necropolis, vec3(0.0, 8.0, -66.6), vec3(0.0, 14.0, -82.4)),
    ("necropolis road", Chapter::Necropolis, vec3(19.0, 0.0, 42.8), vec3(19.0, 8.0, 55.2)),
    ("home pool", Chapter::Home, vec3(0.0, -0.8, 16.4), vec3(0.0, 0.0, 12.6)),
    ("canopy", Chapter::Canopy, vec3(-96.0, 13.0, 11.2), vec3(-96.0, 15.95, 19.8)),
];

#[test]
#[ignore = "prints measurements of the stairs in the levels"]
fn measure_places() {
    for (name, chapter, foot, head) in PLACES {
        if std::env::var("PLACE").is_ok_and(|p| !name.contains(&p)) { continue }
        for pace in PACES {
            for up in [true, false] {
                let (from, to) = if up { (foot, head) } else { (head, foot) };
                let mut ph = Physics::new();
                let w = World::from_level(crate::world::level::build(chapter), &mut ph);
                ph.step(STEP);
                let way = (to - from).with_y(0.0);
                let mut c = Climb::within(w, ph, from + Vec3::Y * 0.1, dir_yaw(way));
                (0..40).for_each(|_| c.step(Vec3::ZERO, false, false));
                let mut n = 0;
                while (to - c.p.pos).dot(way) > 0.0 && n < 900 {
                    c.step(way.normalize(), pace.1, pace.2);
                    n += 1
                }
                println!("{name}: {n} steps, from {from} to {:.1}, {:?}", c.p.pos, c.p.state);
                report(&format!("{name} {} {}", pace.0, if up { "up" } else { "down" }), &c.rows[40..]);
            }
        }
    }
}

/// `STAIR_SHOTS=dir PLACE=orrery`: her steps on the stairs of the levels from the side, one strip for each way and pace.
#[test]
#[ignore = "needs a GPU and the STAIR_SHOTS variable"]
fn picture_stairs() {
    use crate::{audio::Audio, gpu::Gpu, render::{Quality, Renderer}, ui::Screen};
    let Some(out) = std::env::var_os("STAIR_SHOTS").map(std::path::PathBuf::from) else { return };
    std::fs::create_dir_all(&out).expect("a writable folder");
    const SIZE: (u32, u32) = (320, 400);
    const SHOTS: u32 = 8;
    let gpu = Gpu::new(None, SIZE).expect("a GPU");
    let tex = gpu.offscreen();
    let view = tex.create_view(&Default::default());
    for (name, chapter, foot, head) in PLACES {
        if std::env::var("PLACE").is_ok_and(|p| !name.contains(&p)) { continue }
        let mut r = Renderer::new(&gpu, Quality::High);
        let mut g = Game::new(&gpu, &mut r, chapter);
        let mut audio = Audio::new(None);
        g.ui.screen = Screen::Play;
        g.fit_clothes(&gpu, &mut r);
        for (pace, sprint, walk) in PACES {
            for up in [true, false] {
                let (from, to) = if up { (foot, head) } else { (head, foot) };
                let way = (to - from).with_y(0.0).normalize();
                g.player.respawn(from + Vec3::Y * 0.1, dir_yaw(way));
                g.cam.snap(from, dir_yaw(way));
                let mut sheet = image::RgbaImage::new(SIZE.0 * SHOTS, SIZE.1);
                let (mut shot, mut n) = (0, 0);
                let middle = (from.distance(to) * 0.42).min(6.0);
                while shot < SHOTS && n < 900 {
                    let mut i = Input { mv: if n > 30 { Vec2::Y } else { Vec2::ZERO }, ..Default::default() };
                    (i.sprint.held, i.walk.held) = (sprint, walk);
                    g.cam.yaw = dir_yaw(way);
                    g.update(STEP + 1e-6, &i, &mut audio);
                    n += 1;
                    if (g.player.pos - from).dot(way) < middle || n % if walk { 5 } else { 4 } != 0 { continue }
                    let mut f = g.frame(SIZE, &Default::default(), Device::KeyboardMouse);
                    let side = way.cross(Vec3::Y) * std::env::var("SIDE").ok().and_then(|s| s.parse().ok()).unwrap_or(1.0);
                    f.camera.target = g.player.shown() + Vec3::Y * 0.72;
                    (f.camera.eye, f.camera.fov_y, f.roll) = (f.camera.target + side * 1.7 + Vec3::Y * 0.25, 1.05, 0.0);
                    f.ui = UiFrame::default();
                    r.render(&gpu, &view, &f);
                    let picture = image::RgbaImage::from_raw(SIZE.0, SIZE.1, gpu.pixels(&tex).expect("pixels")).expect("a whole picture");
                    image::imageops::replace(&mut sheet, &picture, (SIZE.0 * shot) as i64, 0);
                    shot += 1;
                }
                let file = format!("{}_{pace}_{}.png", name.replace(' ', "_"), if up { "up" } else { "down" });
                sheet.save(out.join(&file)).expect("a writable folder");
                println!("{file}: {shot} pictures");
            }
        }
    }
}

/// TRACE=1 FLIGHT=0.2,0.3,run,down: every step of one flight.
#[test]
#[ignore = "prints one flight"]
fn trace_stairs() {
    let Ok(what) = std::env::var("FLIGHT") else { return };
    let f: Vec<&str> = what.split(',').collect();
    let pace = PACES.into_iter().find(|p| p.0 == f[2]).expect("walk, run or sprint");
    report(&what, &cross(f[0].parse().unwrap(), f[1].parse().unwrap(), f[3] == "up", 0.0, pace));
}

#[test]
#[ignore = "prints measurements"]
fn measure_stairs() {
    for pace in PACES {
        let mut c = Climb::new(flight(0.2, 0.3, 1), vec3(0.0, 0.0, -25.0), 0.0);
        let flat = (2.0 * 24.0 / speed(pace.0) * 10.0) as usize;
        (0..60 + flat.min(180)).for_each(|_| c.step(Vec3::Z, pace.1, pace.2));
        report(&format!("flat {}", pace.0), &c.rows[60..]);
    }
    for (rise, tread) in PITCHES {
        for pace in PACES {
            for up in [true, false] {
                report(&format!("{rise:.3}/{tread:.2} {} {}", pace.0, if up { "up" } else { "down" }), &cross(rise, tread, up, 0.0, pace));
            }
        }
        report(&format!("{rise:.3}/{tread:.2} run up at 40 deg"), &cross(rise, tread, true, 0.7, PACES[1]));
        report(&format!("{rise:.3}/{tread:.2} run down at 40 deg"), &cross(rise, tread, false, 0.7, PACES[1]));
    }
    // Stops and turns on the steps.
    for (rise, tread) in [(0.17, 0.30), (0.25, 0.35)] {
        let mut c = Climb::new(flight(rise, tread, 30), vec3(0.0, 0.0, -2.0), 0.0);
        for (seconds, way) in [(1.1, Vec3::Z), (0.9, Vec3::ZERO), (0.6, vec3(0.8, 0.0, 0.6)), (0.5, vec3(-0.8, 0.0, 0.6)), (0.5, Vec3::NEG_Z), (0.8, Vec3::ZERO), (0.5, Vec3::X), (0.7, Vec3::NEG_Z)] {
            (0..(seconds / STEP) as usize).for_each(|_| c.step(way, false, false))
        }
        report(&format!("{rise:.3}/{tread:.2} stops and turns"), &c.rows[40..]);
    }
}
