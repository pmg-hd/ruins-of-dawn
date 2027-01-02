//! Turns the state of the encounters into draws, lights and glow sprites.
use super::{
    Enemies, raiders::flesh, Loot, bodies, colossus::{self, Colossus, piece},
    guardian::{Guardian, Mode},
    hazards::{Bolt, Hazards, Marker, Shape, Wave},
    models::{CRIMSON, Models, Piece, TURQUOISE},
    jaguar::{self, Jaguar},
    models::jaguar::{Beasts, MINT, Parts, extra},
    pack,
    rig::{Rig, smooth},
    simurgh::{self, Simurgh},
    tear::{From, Scrap},
};
use crate::{types::*, world::SpawnKind};

const GEM: Vec3 = Vec3::new(1.0, 0.85, 0.4);
const EMBER: Vec3 = Vec3::new(1.0, 0.62, 0.25);
const STALKER: Vec4 = Vec4::new(0.50, 0.44, 0.66, 1.0);
const LIFE: Vec3 = Vec3::new(0.45, 1.0, 0.6);

fn glow(f: &mut Frame, pos: Vec3, size: f32, color: Vec3, alpha: f32) {
    f.particles.push(Particle { pos, size, rot: 0.0, color: color.extend(alpha), sprite: Sprite::Soft, additive: true, stretch: Vec3::ZERO });
}
fn sprite(f: &mut Frame, sprite: Sprite, pos: Vec3, size: f32, rot: f32, color: Vec4) {
    f.particles.push(Particle { pos, size, rot, color, sprite, additive: true, stretch: Vec3::ZERO });
}
fn beam(f: &mut Frame, from: Vec3, to: Vec3, width: f32, color: Vec4) {
    f.particles.push(Particle { pos: from, size: width, rot: 0.0, color, sprite: Sprite::Beam, additive: true, stretch: to - from });
}
/// Light that is brightest in the middle and has no edges.
fn ray(f: &mut Frame, from: Vec3, to: Vec3, width: f32, color: Vec4) {
    f.particles.push(Particle { pos: from, size: width, rot: 0.0, color, sprite: Sprite::Soft, additive: true, stretch: to - from });
}
fn mood(angry: bool) -> (usize, Vec3) {
    if angry { (1, CRIMSON) } else { (0, TURQUOISE) }
}

impl Enemies {
    /// The shot through the lock shows the real captain at his post. The
    /// cinematic never wakes the encounter or puts him on the target list.
    pub fn show_captain(&self, f: &mut Frame) {
        if let Some(g) = self.guardians.iter().find(|g| g.kind == SpawnKind::Captain && g.offstage()) {
            self.crew.draw(g, f);
        }
    }
    pub fn draw(&self, f: &mut Frame) {
        self.nest.draw(f);
        for g in self.guardians.iter().filter(|g| g.mode != Mode::Gone && !g.offstage()) {
            let starts = (f.draws.len(), f.skinned.len());
            if let Some(b) = self.spider.as_ref().filter(|_| g.kind == SpawnKind::Spider) { b.draw(g, f) } else if flesh(g.kind) { self.draw_raider(g, f) } else if matches!(g.kind, SpawnKind::Cub | SpawnKind::Warrior) { draw_pack(&self.models, &self.beasts, g, self.time, f) } else { draw_guardian(&self.models, g, self.time, f) }
            let (solid, skinned) = starts;
            let veil = veil(g, f.camera.eye, self.player + Vec3::Y * 1.2);
            if veil > 0.0 {
                f.draws[solid..].iter_mut().filter(|d| d.dissolve < veil).for_each(|d| (d.dissolve, d.flash) = (veil, -2.0));
                f.skinned[skinned..].iter_mut().for_each(|d| d.dissolve = d.dissolve.max(veil));
            }
            draw_mark(&self.models, g, f);
        }
        if let Some(b) = self.boss.as_ref().filter(|b| b.mode != colossus::Mode::Gone) {
            draw_colossus(&self.models, b, self.time, f);
        }
        if let Some(b) = self.bird.as_ref().filter(|b| b.mode != simurgh::Mode::Gone) {
            draw_simurgh(&self.models, b, self.time, f);
        }
        if !self.pillars.is_empty() {
            self.beasts.pillars.draw(&self.pillars, self.jaguar.as_ref().map(|b| &b.pillars[..]), f);
        }
        if let Some(b) = self.jaguar.as_ref().filter(|b| b.mode != jaguar::Mode::Gone) {
            draw_jaguar(&self.models, &self.beasts, b, self.time, f);
        }
        for s in &self.scraps.0 {
            self.draw_scrap(s, f);
        }
        draw_hazards(&self.models, &self.hazards, self.time, f);
        for d in &self.drops {
            draw_loot(d, self.time, f);
        }
    }
}

/// How much of somebody is left out because he stands between the lens and her, 0..1.
fn veil(g: &Guardian, eye: Vec3, her: Vec3) -> f32 {
    const MOST: f32 = 0.82;
    let (way, to) = (her - eye, g.center() - eye);
    let len = way.length().max(0.01);
    let ahead = to.dot(way / len);
    let aside = (to - way / len * ahead).length() - g.radius();
    let between = smooth((len - ahead - 0.5) / 0.6) * smooth((ahead + 0.6) / 0.4) * (1.0 - smooth((aside - 0.25) / 0.5));
    let close = 1.0 - smooth((to.length() - g.radius() - 0.7) / 0.9);
    MOST * between.max(close)
}

impl Enemies {
    /// A torn plate: as it was, only that nobody wears it.
    fn draw_scrap(&self, s: &Scrap, f: &mut Frame) {
        let of = |v: &Vec<Piece>| v.get(s.piece).copied();
        let part = |v: &Parts| v.get(s.piece).copied().flatten();
        let mesh = match s.from {
            From::Colossus => of(&self.models.colossus),
            From::Simurgh => of(&self.models.simurgh),
            From::Brute => of(&self.models.brute),
            From::Jaguar => part(&self.beasts.idol),
            From::Warrior(order) => part(&self.beasts.warriors[order]),
        };
        let Some(mesh) = mesh else { return };
        f.draws.push(Draw { flash: 0.5 * (1.0 - s.age * 5.0).max(0.0), ..Draw::new(mesh[0], s.place()) });
        if !s.resting() && s.vel.length() > 2.5 {
            // The air behind it, from three of its corners.
            let fast = (s.vel.length() / 9.0).min(1.0);
            for a in [0.3f32, 2.4, 4.5] {
                let from = s.joint.point(vec3(a.cos(), a.sin(), 0.0) * s.size() * 0.8);
                ray(f, from + s.vel * 0.03, from - s.vel * 0.20, 0.10 + 0.16 * s.size(), vec4(1.0, 0.86, 0.58, 0.55 * fast));
            }
        }
    }
    fn draw_raider(&self, g: &Guardian, f: &mut Frame) {
        self.crew.draw(g, f);
        if let Some((dir, k)) = g.cutting() {
            draw_cut(&self.models, g.pos + Vec3::Y * 1.25, g.yaw, dir, 1.7, k, f);
        }
        let charge = g.charge();
        if let Some(left) = g.drawing() {
            draw_aim(g, self.crew.muzzle(g), left, f);
        } else if charge > 0.5 && g.kind == SpawnKind::Captain && g.attack == bodies::Attack::Lunge {
            // The blow that cannot be taken lightly.
            let k = (charge - 0.5) * 2.0;
            sprite(f, Sprite::Star, g.crown() - Vec3::Y * 0.35, 0.2 + 0.35 * k, self.time * 5.0, CRIMSON.lerp(Vec3::ONE, 0.5).extend(k));
        }
    }
}

/// Line of fire: it thickens the moment the aim locks.
fn draw_aim(g: &Guardian, from: Vec3, left: f32, f: &mut Frame) {
    let charge = g.charge();
    let dir = (g.aim - from).normalize_or(Vec3::Z);
    let locked = left < 0.3;
    let (width, alpha) = if locked { (0.055, 0.95) } else { (0.025, 0.25 + 0.35 * charge) };
    beam(f, from, g.aim + dir * 3.0, width, CRIMSON.lerp(Vec3::ONE, if locked { 0.45 } else { 0.1 }).extend(alpha));
    sprite(f, Sprite::Ring, g.aim, 0.2 + 0.5 * (1.0 - charge), 0.0, CRIMSON.extend(0.15 + 0.45 * charge));
    sprite(f, Sprite::Star, from, 0.10 + 0.22 * charge, 0.0, CRIMSON.lerp(Vec3::ONE, 0.4).extend(charge));
}

/// What is behind a plate that rattles comes out around it: light all along its rim, and a glint on the ring where the hook fits.
/// `half`: size of the plate as seen from in front; `gap` 0..1.
fn draw_leak(f: &mut Frame, plate: super::rig::Joint, half: Vec2, gap: f32, color: Vec3, time: f32) {
    let flicker = 0.75 + 0.25 * (time * 23.0).sin() * (time * 31.0).cos();
    for n in 0..9 {
        let (from, out) = super::tear::rim(plate, half, n, 9);
        // Slow and quick ones in turns, like light through leaves.
        let beat = (time * (3.1 + 1.7 * (n % 3) as f32) + n as f32 * 2.1).sin();
        let long = (0.95 + 0.45 * beat) * gap * half.max_element() * 1.7;
        ray(f, from - out * long * 0.35, from + out * long, half.max_element() * (0.20 + 0.10 * gap), color.lerp(Vec3::ONE, 0.2).extend(0.85 * gap * flicker * (0.75 + 0.25 * beat)));
    }
    glow(f, plate.point(Vec3::Z * -0.10), half.max_element() * 2.1, color, 0.38 * gap * flicker);
    f.lights.push(PointLight { pos: plate.point(Vec3::Z * 0.9), color: color * 0.9 * gap * flicker, radius: 4.5 });
}
/// A glint that runs over the ring now and then, nothing more.
fn draw_glint(f: &mut Frame, ring: Vec3, size: f32, time: f32) {
    let k = ((time / 1.15).fract() * 3.2).min(1.0);
    let shine = (k * std::f32::consts::PI).sin();
    let at = ring + (f.camera.eye - ring).normalize_or(Vec3::Z) * 0.25;
    sprite(f, Sprite::Star, at, size * (0.35 + 0.9 * shine), 0.4 + k * 0.9, vec4(1.0, 0.95, 0.78, 0.25 + 0.75 * shine));
    glow(f, at, size * 0.55, vec3(1.0, 0.85, 0.55), 0.22 + 0.25 * shine);
}

fn draw_pieces(f: &mut Frame, rig: &Rig, pieces: &[Piece], mood: impl Fn(usize) -> usize, flash: f32, dissolve: f32) {
    for (k, p) in pieces.iter().enumerate().filter(|(k, _)| !rig.is_gone(*k)) {
        f.draws.push(Draw { flash, dissolve, ..Draw::new(p[mood(k)], rig.joint(k).mat()) });
    }
}

fn draw_guardian(m: &Models, g: &Guardian, time: f32, f: &mut Frame) {
    let roots = f.env.chapter == crate::chapter::Chapter::Roots;
    let basalt = f.env.chapter == crate::chapter::Chapter::Basalt;
    let keep = f.env.chapter == crate::chapter::Chapter::Keep;
    let mine = f.env.chapter == crate::chapter::Chapter::Mine;
    let tide = f.env.chapter == crate::chapter::Chapter::Lagoon;
    let snow = f.env.chapter == crate::chapter::Chapter::Pass;
    let desert = f.env.chapter == crate::chapter::Chapter::Necropolis;
    let canopy = f.env.chapter == crate::chapter::Chapter::Canopy;
    let sky = f.env.chapter == crate::chapter::Chapter::Orrery;
    let pieces = match g.kind {
        SpawnKind::Sentinel | SpawnKind::Stalker if roots => &m.river_masks[0],
        SpawnKind::Archer if roots => &m.river_masks[1],
        SpawnKind::Sentinel | SpawnKind::Stalker if basalt => &m.glassmakers[0],
        SpawnKind::Archer if basalt => &m.glassmakers[1],
        SpawnKind::Sentinel | SpawnKind::Stalker if keep => &m.castellans[0],
        SpawnKind::Archer if keep => &m.castellans[1],
        SpawnKind::Sentinel | SpawnKind::Stalker if mine => &m.miners[0],
        SpawnKind::Archer if mine => &m.miners[1],
        SpawnKind::Sentinel | SpawnKind::Stalker if tide => &m.shells[0],
        SpawnKind::Archer if tide => &m.shells[1],
        SpawnKind::Sentinel | SpawnKind::Stalker if snow => &m.frost[0],
        SpawnKind::Archer if snow => &m.frost[1],
        SpawnKind::Sentinel | SpawnKind::Stalker if desert => &m.masks[0],
        SpawnKind::Archer if desert => &m.masks[1],
        SpawnKind::Sentinel | SpawnKind::Stalker if canopy => &m.beetles[0],
        SpawnKind::Archer if canopy => &m.beetles[1],
        SpawnKind::Sentinel | SpawnKind::Stalker if sky => &m.wardens[0],
        SpawnKind::Archer if sky => &m.wardens[1],
        SpawnKind::Archer => &m.archer,
        SpawnKind::Brute => &m.brute,
        _ => &m.sentinel,
    };
    let charge = g.charge();
    // Turquoise while calm, crimson from the instant a blow is announced.
    let (tone, color) = mood(charge > 0.0 || g.mode == Mode::Engage);
    let dissolve = g.dissolve();
    let first = f.draws.len();
    draw_pieces(f, &g.rig, pieces, |_| tone, g.flash * 0.2, dissolve);
    if g.kind == SpawnKind::Stalker {
        use bodies::sentinel::*;
        // The second blade lies along the other arm.
        let arm = g.rig.joint(FORE);
        let blade = arm.child(vec3(0.0, -0.20, 0.0), Quat::from_rotation_x(2.5));
        f.draws.push(Draw { flash: g.flash * 0.2, dissolve, ..Draw::new(pieces[BLADE][tone], blade.mat()) });
        // Lean: narrower than it is tall, and dark.
        let lean = Mat4::from_translation(g.pos) * Mat4::from_scale(vec3(0.80, 0.90, 0.80)) * Mat4::from_translation(-g.pos);
        for d in &mut f.draws[first..] {
            d.xf = lean * d.xf;
            d.tint = STALKER;
        }
    }
    if g.kind == SpawnKind::Brute && g.rig.is_gone(bodies::brute::SHIELD) {
        f.draws.push(Draw { dissolve, ..Draw::new(m.strap[tone], g.rig.joint(bodies::brute::SHIELD).mat()) });
    }
    if let Some((dir, k)) = g.cutting() {
        draw_cut(m, g.pos + Vec3::Y * 1.2, g.yaw, dir, 1.95, k, f);
    }
    let core = g.rig.joint(0);
    let front = core.point(Vec3::new(0.0, 0.06, 0.24));
    match g.mode {
        Mode::Dormant if g.watch.is_none() => return glow(f, g.pos + Vec3::Y * 0.35, 0.5, TURQUOISE, 0.16 + 0.08 * (time * 1.4 + g.id as f32).sin()),
        Mode::Dying => return glow(f, core.pos, 1.2, TURQUOISE, 0.5 * (1.0 - dissolve)),
        _ => {}
    }
    glow(f, front, 0.34 + 0.26 * charge, color, 0.32 + 0.33 * charge);
    f.lights.push(PointLight { pos: front + yaw_dir(g.yaw) * 0.5, color: color * (0.22 + 0.4 * charge), radius: 3.0 + charge });
    if g.kind == SpawnKind::Archer {
        draw_bow(g, m, time, f);
    } else if matches!(g.kind, SpawnKind::Sentinel | SpawnKind::Stalker) && g.attack != bodies::Attack::Lob && charge > 0.5 {
        let tip = g.blade_tip();
        let k = (charge - 0.5) * 2.0;
        sprite(f, Sprite::Star, tip, 0.16 + 0.3 * k, time * 5.0, CRIMSON.lerp(Vec3::ONE, 0.5).extend(k));
    } else if g.kind == SpawnKind::Brute {
        let back = core.point(vec3(0.0, 0.14, -0.62));
        glow(f, back, 0.8, color, 0.5 + 0.2 * (time * 4.0).sin());
    }
}

/// The pieces that are there.
fn shown<'a>(rig: &'a Rig, parts: &'a Parts) -> impl Iterator<Item = (usize, &'a Piece)> {
    parts.iter().enumerate().filter_map(|(k, p)| p.as_ref().map(|p| (k, p))).filter(|(k, _)| !rig.is_gone(*k))
}
/// Bodies of which a kind may leave some piece out.
fn draw_parts(f: &mut Frame, rig: &Rig, parts: &Parts, tint: Vec3, mood: impl Fn(usize) -> usize, flash: f32, dissolve: f32) {
    for (k, p) in shown(rig, parts) {
        f.draws.push(Draw { flash, dissolve, tint: tint.extend(1.0), ..Draw::new(p[mood(k)], rig.joint(k).mat()) });
    }
}

/// Cubs and warriors of the buried city.
fn draw_pack(m: &Models, b: &Beasts, g: &Guardian, time: f32, f: &mut Frame) {
    let cub = g.kind == SpawnKind::Cub;
    let parts = if cub { &b.cub } else { &b.warriors[(g.id / super::ID_STEP) as usize % 2] };
    let charge = g.charge();
    let (tone, _) = mood(charge > 0.0 || g.mode == Mode::Engage);
    let color = if tone == 1 { CRIMSON } else { MINT };
    let dissolve = g.dissolve();
    draw_parts(f, &g.rig, parts, Vec3::ONE, |_| tone, g.flash * 0.2, dissolve);
    if let Some(stub) = b.stubs.get((g.id / super::ID_STEP) as usize % 2).copied().flatten().filter(|_| !cub && g.rig.is_gone(pack::warrior::SHIELD)) {
        f.draws.push(Draw { dissolve, ..Draw::new(stub[tone], g.rig.joint(pack::warrior::SHIELD).mat()) });
    }
    if let Some((dir, k)) = g.cutting() {
        draw_cut(m, g.pos + Vec3::Y * 1.15, g.yaw, dir, 1.85, k, f);
    }
    let core = g.rig.joint(0);
    match g.mode {
        Mode::Dormant => return glow(f, g.pos + Vec3::Y * 0.4, 0.45, MINT, 0.14 + 0.07 * (time * 1.4 + g.id as f32).sin()),
        Mode::Dying => return glow(f, core.pos, 1.0, MINT, 0.5 * (1.0 - dissolve)),
        _ => {}
    }
    if cub {
        let head = g.rig.joint(crate::enemies::cat::piece::HEAD);
        for s in [-1.0, 1.0] {
            glow(f, head.point(vec3(0.20 * s, 0.158, 0.69) * 0.43), 0.085 + 0.10 * charge, color, 0.6);
        }
        if charge > 0.0 {
            f.lights.push(PointLight { pos: head.pos + yaw_dir(g.yaw) * 0.4, color: color * 0.5 * charge, radius: 2.5 });
        }
        if let Some(k) = g.leaping() {
            streaks(f, &[g.rig.joint(pack_paw(0)).pos, g.rig.joint(pack_paw(1)).pos], g.velocity(), 0.35 * (1.0 - k));
        }
        return;
    }
    let chest = core.point(vec3(0.0, 0.02, 0.19));
    glow(f, chest, 0.24 + 0.18 * charge, color, 0.30 + 0.3 * charge);
    f.lights.push(PointLight { pos: chest + yaw_dir(g.yaw) * 0.5, color: color * (0.16 + 0.4 * charge), radius: 2.6 + charge });
    if g.attack != bodies::Attack::Bash && charge > 0.5 {
        let k = (charge - 0.5) * 2.0;
        sprite(f, Sprite::Star, g.blade_tip(), 0.16 + 0.3 * k, time * 5.0, CRIMSON.lerp(Vec3::ONE, 0.5).extend(k));
    }
}
fn pack_paw(k: usize) -> usize {
    crate::enemies::cat::piece::PAW + k
}
/// Lines of air behind what flies.
fn streaks(f: &mut Frame, from: &[Vec3], vel: Vec3, alpha: f32) {
    for p in from {
        beam(f, *p, *p - vel * 0.12, 0.10, CRIMSON.lerp(Vec3::ONE, 0.55).extend(alpha));
    }
}

fn draw_jaguar(m: &Models, beasts: &Beasts, b: &Jaguar, time: f32, f: &mut Frame) {
    use crate::enemies::cat::piece::*;
    use jaguar::Mode as Act;
    let charge = b.charge();
    let (rage, open) = (charge > 0.0, b.heart_open() || b.kneels());
    let asleep = b.mode == Act::Dormant;
    let tone = |k: usize| usize::from(!asleep && (rage || b.heart_open() && k == extra::HEART || b.kneels() && k == extra::GEM));
    // The dark drinks the colours of the stone, never the light of its eyes.
    let dim = Vec3::splat(1.0 - 0.90 * b.veil);
    if b.mode == Act::Dying && b.t > jaguar::BLAST + 2.2 {
        // The pieces sink into light.
        let k = ((b.t - jaguar::BLAST - 2.2) / 2.5).min(1.0);
        if k < 1.0 {
            draw_parts(f, &b.rig, &beasts.idol, Vec3::ONE, |_| 0, 0.0, k);
        }
    } else {
        let near: &[usize] = match b.struck {
            jaguar::part::HEAD => &[HEAD, JAW],
            jaguar::part::GEM | jaguar::part::HEART => &[extra::GEM, extra::HEART, extra::COLLAR],
            jaguar::part::FLANK => &[HIPS, THIGH, THIGH + 1, LOINS],
            _ => &[CHEST, UPPER, UPPER + 1],
        };
        draw_parts(f, &b.rig, &beasts.idol, dim, tone, 0.0, 0.0);
        let from = f.draws.len() - shown(&b.rig, &beasts.idol).count();
        for (d, (k, _)) in f.draws[from..].iter_mut().zip(shown(&b.rig, &beasts.idol)) {
            // In the dark even a little white would look like grey paint.
            d.flash = b.flash * (1.0 - 1.2 * b.gloom()).max(0.0) * if near.contains(&k) { 0.16 } else { 0.02 };
        }
    }
    if b.mode != Act::Dying || b.t < jaguar::BLAST {
        for (k, p) in extra::COLLARS.into_iter().zip(&beasts.scars).filter(|(k, _)| b.rig.is_gone(*k)) {
            if let Some(p) = p {
                f.draws.push(Draw { tint: dim.extend(1.0), ..Draw::new(p[usize::from(rage)], b.rig.joint(k).mat()) });
            }
        }
    }
    if let Some((spirit, living)) = b.spirit.as_ref().zip(beasts.living.as_ref()) {
        living.draw(&spirit.pose, spirit.presence, f);
        let at = spirit.pos + Vec3::Y * 0.5;
        f.lights.push(PointLight { pos: at + Vec3::Y * 0.5, color: vec3(1.1, 0.75, 0.35) * 0.9 * spirit.presence, radius: 5.0 });
        glow(f, at + Vec3::Y * 0.3, 0.8, vec3(1.0, 0.75, 0.35), 0.16 * spirit.presence);
        return;
    }
    draw_jets(&beasts.spouts, b, time, f);
    if asleep {
        return glow(f, b.rig.joint(extra::GEM).pos, 0.5, MINT, 0.16 + 0.08 * (time * 1.3).sin());
    }
    let color = if rage { CRIMSON } else { MINT };
    let head = b.rig.joint(HEAD);
    let bright = b.veil.max(b.dazzled);
    for s in [-1.0, 1.0] {
        let eye = head.point(vec3(0.215 * s, 0.158, 0.72) * crate::enemies::cat::IDOL.head);
        glow(f, eye, 0.17 + 0.16 * charge + 0.16 * bright + 0.9 * b.dazzled, color.lerp(Vec3::ONE, b.dazzled), 0.55 + 0.35 * bright);
    }
    let gem = b.rig.joint(extra::GEM).point(Vec3::Z * 0.12);
    let shown = 1.0 - b.veil;
    glow(f, gem, 0.55 + 0.45 * charge, color, (0.26 + 0.3 * charge) * shown);
    f.lights.push(PointLight { pos: gem + yaw_dir(b.yaw) * 0.5, color: color * (0.3 + 0.5 * charge) * shown, radius: 5.0 });
    if open {
        let at = if b.heart_open() { b.rig.joint(extra::HEART).pos } else { head.point(vec3(0.0, 0.28, 0.35)) };
        let k = simurgh::pulse(time);
        glow(f, at, 0.95 + 0.25 * k, CRIMSON, 0.34);
        sprite(f, Sprite::Ring, at, 0.8 + 0.35 * k, 0.0, CRIMSON.lerp(Vec3::ONE, 0.4).extend(0.9 - 0.5 * k));
    }
    if let Some(k) = b.loose_part() {
        let part = b.rig.joint(k);
        let ring = b.ring(k);
        let gap = super::rig::smooth(b.t / 0.3) * (1.0 - b.veil);
        let out = (ring - part.point(vec3(0.0, 0.03, 0.30))).normalize_or(Vec3::Y);
        draw_leak(f, super::rig::Joint::new(ring - out * 0.24, Quat::from_rotation_arc(Vec3::Z, out)), vec2(0.42, 0.26), gap, MINT, time);
        if b.anchor().is_some() {
            draw_glint(f, ring, 0.85, time);
        }
    }
    // The paw that is about to strike.
    if b.mode == Act::Claws && charge > 0.45 && b.clawing().is_none() {
        let k = (charge - 0.45) / 0.55;
        sprite(f, Sprite::Star, b.claw_tip(b.striking()), 0.35 + 0.55 * k, time * 5.0, CRIMSON.lerp(Vec3::ONE, 0.5).extend(k));
    }
    if let Some((paw, k)) = b.clawing() {
        // Four claws, four lines.
        let dir = if paw == 0 { 1.0 } else { -1.0 };
        for n in 0..3 {
            draw_cut(m, b.pos + yaw_dir(b.yaw) * 1.1 + Vec3::Y * (0.75 + 0.32 * n as f32), b.yaw, dir, 2.75, k, f);
        }
    }
    if let Some((k, side)) = b.sweeping() {
        draw_cut(m, b.pos - yaw_dir(b.yaw) * 1.4 + Vec3::Y * 0.75, b.yaw + std::f32::consts::PI, side, jaguar::TAIL_REACH, k, f);
    }
    if let Some(t) = jaguar::tail_mark(b) {
        draw_marker(m, &t, time, f);
    }
    if b.airborne_now() || b.mode == Act::Charge {
        let paws = [b.rig.joint(PAW).pos, b.rig.joint(PAW + 1).pos, b.rig.joint(FOOT).pos, b.rig.joint(FOOT + 1).pos];
        streaks(f, &paws, yaw_dir(b.yaw) * 14.0, 0.5);
    }
    if let Some((from, dir, long)) = b.lane() {
        strip(f, from, dir, long, 1.15, (b.t / 0.5).min(1.0), b.t, CRIMSON);
    }
    if b.mode == Act::Dying {
        let k = (b.t / jaguar::BLAST).min(1.0);
        let chest = b.rig.joint(LOINS).pos;
        glow(f, chest + Vec3::Y * (0.3 + 0.9 * k), 1.0 + 1.1 * k, vec3(1.0, 0.85, 0.5), 0.7 * k);
        f.lights.push(PointLight { pos: chest, color: vec3(1.6, 1.2, 0.6) * k, radius: 12.0 });
        for n in 0..9u32 {
            let h = |j: u32| super::forge::hash(n * 11 + j);
            if k > 0.25 + 0.6 * h(1) {
                let dir = (yaw_dir(h(2) * std::f32::consts::TAU) + Vec3::Y * (0.25 + h(3))).normalize();
                beam(f, chest + dir * 0.4, chest + dir * (2.0 + 2.5 * k), 0.10 + 0.14 * k, vec4(1.0, 0.86, 0.5, 0.55));
            }
        }
    }
}

/// Warning on the floor for what comes in a line.
fn strip(f: &mut Frame, from: Vec3, dir: Vec3, long: f32, half: f32, appear: f32, t: f32, color: Vec3) {
    let side = Vec3::Y.cross(dir) * half;
    let up = Vec3::Y * 0.10;
    for s in [-1.0, 1.0] {
        beam(f, from + side * s + up, from + side * s + dir * long + up, 0.11, color.lerp(Vec3::ONE, 0.25).extend(0.75 * appear));
    }
    // Chevrons that run where it will go.
    let count = (long / 1.5) as i32;
    for k in 0..count {
        let u = (k as f32 + (t * 2.2).fract()) * 1.5;
        if u > long {
            continue;
        }
        let fade = appear * (u / 1.5).min(1.0) * ((long - u) / 1.5).clamp(0.0, 1.0);
        let tip = from + dir * u + up;
        for s in [-1.0, 1.0] {
            beam(f, tip, tip + side * s * 0.72 - dir * 0.62, 0.13, color.lerp(Vec3::ONE, 0.15).extend(0.62 * fade));
        }
    }
}

/// Water on its way: cracks that shine, then a wall of spray.
fn draw_jets(spouts: &[MeshId], b: &Jaguar, time: f32, f: &mut Frame) {
    const WATER: Vec3 = Vec3::new(0.35, 0.85, 1.0);
    for j in &b.jets {
        if j.t < jaguar::JET_WARNING {
            let k = j.t / jaguar::JET_WARNING;
            strip(f, j.at, j.dir, j.long, jaguar::JET_WIDE, (k * 5.0).min(1.0), j.t, WATER.lerp(CRIMSON, 0.55 * k));
            for n in 0..(j.long * 1.6) as u32 {
                let h = |i: u32| super::forge::hash(n * 17 + i + (time * 3.0) as u32 * 31);
                if h(0) < k {
                    let at = j.at + j.dir * (n as f32 / 1.6) + Vec3::Y.cross(j.dir) * (h(1) - 0.5) * 1.2 + Vec3::Y * 0.2 * (0.3 + h(2));
                    f.particles.push(Particle { pos: at, size: 0.05 + 0.05 * k, rot: 0.0, color: vec4(0.8, 0.95, 1.0, 0.8 * k), sprite: Sprite::Spark, additive: true, stretch: Vec3::Y * 0.28 * k });
                }
            }
        }
        let Some((tail, head)) = j.front() else { continue };
        let mut u = (tail / 0.72).ceil() * 0.72;
        let mut n = (tail / 0.72).ceil() as u32;
        while u < head {
            let h = |i: u32| super::forge::hash(n * 23 + i);
            // Each spring rises fast and falls back.
            let age = ((j.t - jaguar::JET_WARNING - u / jaguar::JET_SPEED) / jaguar::JET_STAY).clamp(0.0, 1.0);
            let high = (age * std::f32::consts::PI).sin().max(0.0).powf(0.6);
            let side = Vec3::Y.cross(j.dir);
            let at = j.at + j.dir * u + side * (h(2) - 0.5) * 0.7;
            let size = vec3(0.95 + 0.35 * h(3), (0.92 + 0.45 * h(1)) * high, 0.95 + 0.35 * h(4)) * vec3(1.0 - 0.3 * age, 1.0, 1.0 - 0.3 * age);
            if let Some(m) = spouts.get(n as usize % spouts.len().max(1)).filter(|_| high > 0.05) {
                let lean = Quat::from_rotation_arc(Vec3::Y, (Vec3::Y + side * (h(5) - 0.5) * 0.5 + j.dir * (h(6) - 0.2) * 0.3).normalize());
                f.draws.push(Draw::new(*m, Mat4::from_scale_rotation_translation(size, lean * Quat::from_rotation_y(h(7) * 6.3 + time * 2.0), at)));
            }
            // Spray that hangs over it.
            let top = at + Vec3::Y * 1.9 * size.y;
            f.particles.push(Particle { pos: top, size: 0.5 + 0.4 * h(8), rot: h(9) * 6.0 + time, color: vec4(0.95, 0.99, 1.0, 0.34 * (1.0 - age)), sprite: Sprite::Smoke, additive: false, stretch: Vec3::ZERO });
            f.particles.push(Particle { pos: top + side * (h(10) - 0.5) * 1.2, size: 0.05, rot: 0.0, color: vec4(0.9, 1.0, 1.0, 0.9 * (1.0 - age)), sprite: Sprite::Spark, additive: true, stretch: Vec3::Y * (0.35 - 0.7 * age) });
            u += 0.72;
            n += 1;
        }
    }
}

/// Mark over the head, always turned to the camera and readable from afar: it fills with doubt and turns red with the alarm.
fn draw_mark(m: &Models, g: &Guardian, f: &mut Frame) {
    let Some((k, alarm)) = g.mark() else { return };
    let head = g.crown();
    let to = f.camera.eye - head;
    let size = 0.3 + 0.017 * to.length();
    let (mesh, size) = if alarm {
        // Pops up and settles, then shrinks away.
        let age = 1.0 - k;
        (m.alarm, size * 1.2 * (1.0 + 0.7 * (1.0 - age * 7.0).max(0.0)) * (k * 6.0).min(1.0))
    } else {
        let Some(full) = m.doubt.len().checked_sub(1) else { return };
        (m.doubt[((k * full as f32).ceil() as usize).min(full)], size * (k * 12.0).min(1.0))
    };
    let at = head + Vec3::Y * (0.5 + size * 0.5);
    let tilt = Quat::from_rotation_y(dir_yaw(to)) * Quat::from_rotation_x(-to.y.atan2(to.with_y(0.0).length()));
    f.draws.push(Draw::new(mesh, Mat4::from_scale_rotation_translation(Vec3::splat(size), tilt, at)));
}

/// Trail behind a sweeping blow. `dir` = 1 from right to left; `k` 0..1 = progress of the cut and its afterglow.
fn draw_cut(m: &Models, center: Vec3, yaw: f32, dir: f32, radius: f32, k: f32, f: &mut Frame) {
    let sweep = Quat::from_rotation_y(yaw + dir * (k * 1.5 - 0.95));
    let tilt = Quat::from_rotation_z(0.3 * dir);
    let mut d = Draw::new(m.cut, Mat4::from_scale_rotation_translation(vec3(dir, 1.0, 1.0) * radius, sweep * tilt, center));
    d.tint.w = (k * 5.0).min(1.0) * (1.0 - k * k) * 1.6;
    f.draws.push(d);
}

/// Bowstring, growing bolt and the warning line that turns solid when the aim locks.
fn draw_bow(g: &Guardian, m: &Models, time: f32, f: &mut Frame) {
    let grip = g.muzzle();
    let hand = g.rig.joint(bodies::archer::FORE + 1).point(Vec3::Y * -0.25);
    let tips = [0, 1].map(|k| g.rig.joint(bodies::archer::LIMB + k).point(vec3(0.0, 0.5, -0.2)));
    let left = g.drawing();
    for tip in tips {
        // The string follows the hand only once it has reached the bow.
        let mid = ((tips[0] + tips[1]) * 0.5).lerp(hand, ((g.charge() - 0.3) * 4.0).clamp(0.0, 1.0));
        beam(f, tip, mid, 0.02, TURQUOISE.lerp(Vec3::ONE, 0.4).extend(0.8));
    }
    let Some(left) = left else { return };
    let charge = g.charge();
    let dir = (g.aim - grip).normalize_or(Vec3::Z);
    let bolt = Quat::from_rotation_arc(Vec3::Z, dir);
    f.draws.push(Draw::new(m.bolt, Mat4::from_scale_rotation_translation(Vec3::splat(0.3 + 0.8 * charge), bolt, hand + dir * 0.35)));
    sprite(f, Sprite::Star, grip, 0.25 + 0.35 * charge, time * 3.0, CRIMSON.extend(charge));
    let locked = left < 0.3;
    let (width, alpha) = if locked { (0.055, 0.95) } else { (0.025, 0.25 + 0.35 * charge) };
    let end = g.aim + dir * 3.0;
    beam(f, grip + dir * 0.4, end, width, CRIMSON.lerp(Vec3::ONE, if locked { 0.45 } else { 0.1 }).extend(alpha));
    sprite(f, Sprite::Ring, g.aim, 0.2 + 0.5 * (1.0 - charge), 0.0, CRIMSON.extend(0.15 + 0.45 * charge));
}

fn draw_colossus(m: &Models, b: &Colossus, time: f32, f: &mut Frame) {
    use piece::*;
    let charge = b.charge();
    let rage = charge > 0.0 || b.phase == 3 && b.mode != colossus::Mode::Overload;
    let weak = |k: usize| match k {
        HEART => b.heart_open() || b.mode == colossus::Mode::Dying,
        k if (CORE..WRIST).contains(&k) => b.core_alive(k - CORE),
        k if k >= WRIST => b.phase == 1 && b.stuck_hand() == Some(k - WRIST),
        _ => false,
    };
    let tone = |k: usize| usize::from(weak(k) || (rage && k < CORE && k != HEART));
    let dissolve = b.dissolve();
    let pieces = if f.env.chapter == crate::chapter::Chapter::Canopy { &m.mantis } else { &m.colossus };
    draw_pieces(f, &b.rig, pieces, tone, b.flash * 0.22, dissolve);
    for (k, p) in m.gashes.iter().enumerate().filter(|(k, _)| b.rig.is_gone(PLATE + k)) {
        f.draws.push(Draw { flash: b.flash * 0.22, dissolve, ..Draw::new(p[1], b.rig.joint(SPINE).mat()) });
        if dissolve == 0.0 && b.mode != colossus::Mode::Dying {
            // It smoulders for the rest of the fight.
            let at = b.rig.joint(SPINE).point(vec3(if k == 0 { 0.5 } else { -0.5 }, 0.24, 0.72));
            glow(f, at, 0.95, vec3(1.0, 0.42, 0.24), 0.20 + 0.06 * (time * 5.0 + k as f32).sin());
        }
    }
    if dissolve > 0.0 {
        return;
    }
    let pulse = 0.5 + 0.5 * (time * 7.0).sin();
    for k in (HEART..COUNT).filter(|&k| weak(k)) {
        let j = b.rig.joint(k);
        let at = if k >= WRIST { j.pos } else { j.point(Vec3::Z * 0.35) };
        glow(f, at, 0.95 + 0.25 * pulse, CRIMSON, 0.4);
        sprite(f, Sprite::Ring, at, 0.85 + 0.35 * pulse, 0.0, CRIMSON.lerp(Vec3::ONE, 0.4).extend(0.9 - 0.5 * pulse));
    }
    if let Some((dir, k)) = b.sweeping() {
        draw_cut(m, b.pos + Vec3::Y, b.yaw, dir, 7.6, k, f);
    }
    let (_, color) = mood(rage);
    let heart = b.rig.joint(HEART).pos;
    glow(f, heart, 1.3 + 0.7 * charge, color, 0.22 + 0.3 * charge);
    f.lights.push(PointLight { pos: heart + yaw_dir(b.yaw) * 2.2, color: color * (0.25 + 0.5 * charge), radius: 7.0 });
    for s in [-0.2, 0.2] {
        glow(f, b.rig.joint(HEAD).point(vec3(s, 0.05, 0.6)), 0.3 + 0.25 * charge, color, 0.8);
    }
    if let Some(k) = b.loose_plate() {
        draw_leak(f, b.rig.joint(k), vec2(0.72, 0.62), b.leak(), vec3(1.0, 0.50, 0.28), time);
        if b.anchor().is_some() {
            draw_glint(f, b.ring(k), 1.3, time);
        }
    }
    if b.mode == colossus::Mode::Dying {
        let k = (b.t / 4.0).min(1.0);
        beam(f, heart, heart + Vec3::Y * 45.0 * k, 0.6 + 1.6 * k, vec4(0.7, 1.0, 1.0, 0.7 * k));
        glow(f, heart, 2.0 + 5.0 * k, vec3(0.8, 1.0, 1.0), 0.8 * k);
    }
}

fn draw_simurgh(m: &Models, b: &Simurgh, time: f32, f: &mut Frame) {
    use simurgh::piece::*;
    let charge = b.charge();
    let (rage, open) = (charge > 0.0, b.lens_open() || b.heart_open());
    let tone = |k: usize| usize::from(rage || open && k == HEART);
    let dissolve = b.dissolve();
    draw_pieces(f, &b.rig, &m.simurgh, tone, b.flash * 0.22, dissolve);
    for (_, p) in ARMOUR.into_iter().zip(&m.raw).filter(|(k, _)| b.rig.is_gone(*k)) {
        f.draws.push(Draw { flash: b.flash * 0.22, dissolve, ..Draw::new(p[usize::from(rage)], b.rig.joint(BODY).mat()) });
    }
    for (at, t) in &b.strokes {
        let since = t - simurgh::STROKE_AT;
        if since >= 0.0 {
            // A crooked line from the cloud, drawn anew in each half of its short life.
            let k = 1.0 - since / simurgh::STROKE_GLOW;
            let salt = (at.x * 13.0 + at.z * 7.0) as i32 as u32 + (since > simurgh::STROKE_GLOW * 0.5) as u32 * 77;
            let mut from = *at;
            for n in 0..9u32 {
                let h = |j: u32| super::forge::hash(salt.wrapping_add(n * 5 + j)) - 0.5;
                let to = at + vec3(h(1) * 2.6, (n + 1) as f32 * 3.4, h(2) * 2.6);
                beam(f, from, to, 0.24 + 0.16 * k, vec4(0.82, 0.93, 1.0, k));
                from = to;
            }
            glow(f, *at + Vec3::Y * 0.6, 3.4, vec3(0.7, 0.88, 1.0), 0.8 * k);
            f.lights.push(PointLight { pos: *at + Vec3::Y * 2.0, color: vec3(1.3, 1.6, 2.1) * k, radius: 16.0 });
        }
    }
    if dissolve > 0.0 {
        return;
    }
    let (_, color) = mood(rage || open);
    let heart = b.rig.joint(HEART);
    let breast = heart.point(vec3(0.0, -0.1, 0.28));
    glow(f, breast, 0.8 + 0.5 * charge, color, 0.28 + 0.3 * charge);
    f.lights.push(PointLight { pos: breast, color: color * (0.3 + 0.5 * charge), radius: 6.0 });
    // In the dark only its eyes can be seen from afar.
    let head = b.rig.joint(HEAD);
    for s in [-1.0, 1.0] {
        let eye = head.point(vec3(0.24 * s, 0.07, 0.2));
        glow(f, eye, 0.34 + 0.35 * b.gloom() + 0.9 * b.dazzled, color.lerp(Vec3::ONE, b.dazzled), 0.75);
    }
    if open {
        let k = simurgh::pulse(time);
        glow(f, breast, 0.95 + 0.25 * k, CRIMSON, 0.4);
        sprite(f, Sprite::Ring, breast, 0.8 + 0.35 * k, 0.0, CRIMSON.lerp(Vec3::ONE, 0.4).extend(0.9 - 0.5 * k));
    }
    if let Some(k) = b.loose_plate() {
        let half = if k >= GUARD { vec2(0.30, 0.42) } else { vec2(0.28, 0.38) };
        let plate = b.rig.joint(k);
        let face = if k >= GUARD { Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2) } else { Quat::IDENTITY };
        draw_leak(f, super::rig::Joint::new(plate.pos, plate.rot * face), half, super::rig::smooth((b.t - 0.3) / 0.4), vec3(0.55, 0.95, 1.0), time);
        if b.anchor().is_some() {
            draw_glint(f, b.ring(k), 0.9, time);
        }
    }
    if b.mode == simurgh::Mode::Gale && charge > 0.9 {
        // The air itself: long streaks from its wings.
        let way = yaw_dir(b.yaw);
        for n in 0..26u32 {
            let h = |j: u32| super::forge::hash(n * 9 + j);
            let run = (time * (1.1 + 0.5 * h(1)) + h(2)).fract();
            let side = Vec3::Y.cross(way) * (h(3) - 0.5) * 15.0;
            let from = b.pos + way * (2.0 + run * 24.0) + side * (0.5 + run * 0.6) + Vec3::Y * (-3.4 + 4.4 * h(4) * (1.0 - 0.6 * run));
            f.particles.push(Particle { pos: from, size: 0.035, rot: 0.0, color: vec4(0.9, 0.97, 1.0, 0.42 * (run * std::f32::consts::PI).sin()), sprite: Sprite::Spark, additive: false, stretch: way * 2.4 });
        }
    }
    if b.mode == simurgh::Mode::Dying {
        let k = (b.t / 3.0).min(1.0);
        beam(f, heart.pos, heart.pos + Vec3::Y * 45.0 * k, 0.6 + 1.6 * k, vec4(0.7, 1.0, 1.0, 0.7 * k));
        glow(f, heart.pos, 2.0 + 5.0 * k, vec3(0.8, 1.0, 1.0), 0.8 * k);
    }
}

fn draw_hazards(m: &Models, h: &Hazards, time: f32, f: &mut Frame) {
    h.markers.iter().for_each(|k| draw_marker(m, k, time, f));
    for w in &h.waves {
        draw_wave(m, w, f);
    }
    for b in &h.bolts {
        draw_bolt(m, b, f);
    }
    for b in &h.boulders {
        f.draws.push(Draw::new(m.boulder, Mat4::from_scale_rotation_translation(Vec3::splat(b.radius), b.rot, b.pos)));
        glow(f, b.pos, b.radius * 2.4, CRIMSON, 0.3);
    }
    for p in &h.pots {
        f.draws.push(Draw::new(m.boulder, Mat4::from_scale_rotation_translation(Vec3::splat(0.17), Quat::from_rotation_x(p.t * 9.0), p.pos)));
        beam(f, p.pos, p.pos - p.vel * 0.07, 0.16, EMBER.extend(0.7));
        glow(f, p.pos, 0.6, EMBER, 0.9);
        f.lights.push(PointLight { pos: p.pos, color: EMBER * 1.2, radius: 4.0 });
    }
}

fn draw_marker(m: &Models, k: &Marker, time: f32, f: &mut Frame) {
    let mesh = if k.shape == Shape::Circle { m.disc } else { m.sector };
    let lift = Vec3::Y * 0.07;
    let spin = if k.shape == Shape::Circle { time * 0.3 } else { k.yaw };
    let put = |r: f32, y: f32| Mat4::from_scale_rotation_translation(vec3(r, 1.0, r), Quat::from_rotation_y(spin), k.center + lift + Vec3::Y * y);
    let grow = (k.t / k.time).min(1.0);
    let appear = (k.t * 6.0).min(1.0);
    let mut rim = Draw::new(mesh, put(k.radius, 0.0));
    rim.tint.w = 0.75 * appear;
    let mut fill = Draw::new(mesh, put(k.radius * grow, 0.02));
    fill.tint.w = 0.55 + 0.45 * grow * grow;
    f.draws.extend([rim, fill]);
}

fn draw_wave(m: &Models, w: &Wave, f: &mut Frame) {
    let k = w.fade();
    let mut d = Draw::new(m.wave, Mat4::from_scale_rotation_translation(vec3(w.radius, 0.9 * (0.4 + 0.6 * k), w.radius), Quat::IDENTITY, w.center + Vec3::Y * 0.03));
    d.tint.w = k;
    f.draws.push(d);
    let n = (w.radius * 5.0) as u32;
    for i in 0..n {
        let h = super::forge::hash((i * 13).wrapping_add((w.center.x * 10.0) as i32 as u32));
        let at = w.center + yaw_dir((i as f32 + h) / n as f32 * std::f32::consts::TAU) * (w.radius - 0.1 * h) + Vec3::Y * (0.1 + 0.35 * h);
        f.particles.push(Particle {
            pos: at, size: 0.34 + 0.3 * h, rot: h * 6.0 + w.radius, color: vec4(0.80, 0.70, 0.58, 0.45 * k), sprite: Sprite::Smoke, additive: false, stretch: Vec3::ZERO,
        });
    }
}

fn draw_bolt(m: &Models, b: &Bolt, f: &mut Frame) {
    let dir = b.vel.normalize_or(Vec3::Z);
    if b.lead {
        beam(f, b.pos, b.pos - dir * 1.4, 0.07, EMBER.lerp(Vec3::ONE, 0.45).extend(0.95));
        return glow(f, b.pos, 0.28, EMBER, 0.9);
    }
    f.draws.push(Draw::new(m.bolt, Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::Z, dir), b.pos)));
    beam(f, b.pos, b.pos - dir * 1.8, 0.12, CRIMSON.lerp(Vec3::ONE, 0.35).extend(0.8));
    glow(f, b.pos, 0.6, CRIMSON, 0.7);
    f.lights.push(PointLight { pos: b.pos, color: CRIMSON * 1.5, radius: 4.0 });
}

fn draw_loot(d: &Loot, time: f32, f: &mut Frame) {
    let color = match d.kind {
        Pickup::Gem => GEM,
        Pickup::Loads | Pickup::Blunderbuss => EMBER,
        _ => LIFE,
    };
    sprite(f, Sprite::Star, d.pos, 0.34, time * 4.0, color.lerp(Vec3::ONE, 0.4).extend(1.0));
    glow(f, d.pos, 0.6, color, 0.7);
    beam(f, d.pos, d.pos - d.vel * 0.06, 0.1, color.extend(0.6));
}
