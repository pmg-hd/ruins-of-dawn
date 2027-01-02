//! How a good player fights the company of the buried city: what the hints teach, done with the same buttons. The replays use it.
use super::Game;
use crate::{
    enemies::{jaguar::{self, Jaguar, Mode}, steer::flat},
    player::PARRY,
    types::*,
    world::SpawnKind,
};

/// What it wants to do in this step; whoever drives turns it into an `Input`.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Orders {
    pub wish: Vec3,
    /// Point that the camera turns to.
    pub sight: Option<Vec3>,
    pub fire: bool,
    pub guard: bool,
    pub melee: bool,
    pub lamp: bool,
    pub grapple: bool,
    pub jump: bool,
    pub dodge: bool,
    pub slide: bool,
}

/// Which answers it knows. Without the hook it stands behind a pillar.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Skill {
    pub hook: bool,
    pub lamp: bool,
    pub parry: bool,
}
impl Skill {
    pub const ALL: Self = Self { hook: true, lamp: true, parry: true };
}

pub(crate) fn hunt(g: &Game, tick: usize, skill: Skill) -> Option<Orders> {
    let boss = g.enemies.jaguar.as_ref().filter(|b| b.fighting() && b.mode != Mode::Dying);
    let pack = g.enemies.guardians.iter().any(|k| matches!(k.kind, SpawnKind::Cub | SpawnKind::Warrior) && k.hunting());
    if boss.is_none() && !pack {
        return None;
    }
    let mut o = Orders::default();
    let p = &g.player;
    let pulse = |every: usize| tick.is_multiple_of(every);
    // Anything that the shield can turn aside is turned aside.
    o.guard = skill.parry && g.enemies.incoming(&g.ph).is_some_and(|(_, left)| left < PARRY * 0.75);
    // Away from the arena she circles the company itself.
    let centre = if boss.is_some() || flat(g.world.boss_center - p.pos).length() < g.world.boss_radius + 4.0 {
        g.world.boss_center
    } else {
        let all: Vec<Vec3> = g.enemies.guardians.iter().filter(|k| k.hunting()).map(|k| k.pos).collect();
        all.iter().sum::<Vec3>() / all.len().max(1) as f32
    };
    let near = |reach: f32| g.enemies.guardians.iter().filter(|k| k.hunting() && k.pos.distance(p.pos) < reach).min_by(|a, b| a.pos.distance_squared(p.pos).total_cmp(&b.pos.distance_squared(p.pos)));
    let foe = near(if boss.is_some() { 7.0 } else { 26.0 });
    if let Some(k) = foe {
        let to = flat(k.pos - p.pos);
        let gap = to.length();
        o.sight = Some(k.center());
        let out = flat(p.pos - centre);
        let around = Vec3::Y.cross(out.normalize_or(Vec3::X));
        o.wish = (around - out.normalize_or_zero() * (out.length() - 6.0) * 0.4).normalize_or_zero();
        if k.kind == SpawnKind::Warrior && skill.hook && g.enemies.grapple_anchor().is_some() && gap > 2.2 {
            o.grapple = pulse(20);
        }
        let open = k.kind == SpawnKind::Cub || k.reeling() || gap < 1.9;
        o.melee = gap < 2.5 && open && !o.guard && pulse(8);
        if gap < 2.5 && open {
            o.wish = to.normalize_or_zero() * (gap - 1.3).clamp(0.0, 1.0);
        }
        o.fire = !o.melee && !o.guard;
    }
    let Some(b) = boss else { return Some(o) };
    if foe.is_none() {
        against(g, b, &mut o, skill, pulse(20), tick);
    } else if let Some(way) = danger(g, b) {
        o.wish = way;
    }
    Some(o)
}

/// The way out of whatever is announced on the floor.
fn danger(g: &Game, b: &Jaguar) -> Option<Vec3> {
    let p = g.player.pos;
    let mut way = Vec3::ZERO;
    for j in &b.jets {
        let d = flat(p - j.at);
        let along = d.dot(j.dir);
        let off = flat(d - j.dir * along);
        if off.length() < jaguar::JET_WIDE + 0.9 && (-1.0..j.long + 1.0).contains(&along) {
            let side = if off.length() > 0.05 { off.normalize() } else { Vec3::Y.cross(j.dir) };
            way += side * (jaguar::JET_WIDE + 1.2 - off.length());
        }
    }
    for m in &g.enemies.hazards.markers {
        let d = flat(p - m.center);
        if d.length() < m.radius + 0.8 {
            way += d.normalize_or(Vec3::Y.cross(yaw_dir(b.yaw))) * (m.radius + 1.0 - d.length());
        }
    }
    if matches!(b.mode, Mode::Charge) {
        let dir = yaw_dir(b.yaw);
        let d = flat(p - b.pos);
        let off = flat(d - dir * d.dot(dir));
        if d.dot(dir) > -1.0 && off.length() < 2.0 {
            way += if off.length() > 0.05 { off.normalize() } else { Vec3::Y.cross(dir) } * 2.0;
        }
    }
    (way.length() > 0.05).then(|| way.normalize())
}

/// The place behind a pillar that is closest to her.
pub(super) fn shelter(g: &Game, b: &Jaguar) -> Option<Vec3> {
    let p = g.player.pos;
    b.pillars.iter().filter(|q| !q.broken).map(|q| q.at + flat(q.at - b.pos).normalize_or(Vec3::Z) * 2.1)
        .filter(|at| flat(*at - g.world.boss_center).length() < g.world.boss_radius - 0.8)
        .min_by(|x, y| x.distance_squared(p).total_cmp(&y.distance_squared(p)))
}

fn against(g: &Game, b: &Jaguar, o: &mut Orders, skill: Skill, pulse: bool, tick: usize) {
    let p = &g.player;
    let to = flat(b.pos - p.pos);
    let gap = to.length();
    let head = b.rig.joint(crate::enemies::cat::piece::HEAD).pos;
    let gem = b.rig.joint(crate::enemies::models::jaguar::extra::GEM).pos;
    let out = flat(p.pos - g.world.boss_center);
    let around = Vec3::Y.cross(out.normalize_or(Vec3::X));
    let idle = (around * 0.8 - out.normalize_or_zero() * (out.length() - 7.0) * 0.5 - to.normalize_or_zero() * ((7.5 - gap) / 3.0).clamp(-1.0, 1.0)).clamp_length_max(1.0);
    (o.wish, o.sight, o.fire) = (idle, Some(gem), !o.guard);
    let shelter = || shelter(g, b);
    match b.mode {
        Mode::Stalk | Mode::Claws | Mode::Reel => o.wish = if skill.parry { to.normalize_or_zero() * ((gap - 3.4) / 2.0).clamp(-1.0, 1.0) } else { -to.normalize_or_zero() },
        Mode::Tail => {
            o.wish = -to.normalize_or_zero();
            o.jump = b.t > 0.48;
        }
        Mode::Down => {
            // Face to face, not on top of it.
            let snout = b.rig.joint(crate::enemies::cat::piece::HEAD).point(Vec3::Z * 0.8);
            let front = flat(snout - p.pos);
            o.sight = Some(head);
            o.wish = front.normalize_or_zero() * ((front.length() - 0.95) / 0.8).clamp(0.0, 1.0);
            let close = front.length() < 2.0;
            (o.melee, o.fire) = (close && tick.is_multiple_of(7), !close);
        }
        Mode::Reared => o.sight = Some(b.rig.joint(crate::enemies::models::jaguar::extra::HEART).pos),
        Mode::Hide if skill.lamp => {
            (o.lamp, o.sight, o.fire) = (!p.lamp, Some(head + Vec3::Y * 0.12), false);
            o.wish *= 0.4;
        }
        Mode::Surge | Mode::Brace | Mode::Charge if !skill.hook => {
            if let Some(at) = shelter() {
                o.wish = (flat(at - p.pos) * 1.5).clamp_length_max(1.0);
                // Around the stone, not against it.
                for q in b.pillars.iter().filter(|q| !q.broken) {
                    let (d, goal) = (flat(p.pos - q.at), flat(at - q.at));
                    let turn = d.cross(goal).y;
                    if d.length() < 2.6 && goal.length() < 2.6 && d.angle_between(goal) > 0.5 {
                        o.wish = (Vec3::Y.cross(d.normalize_or(Vec3::X)) * if turn < 0.0 { -1.0 } else { 1.0 } + d.normalize_or_zero() * (1.9 - d.length())).normalize_or_zero();
                    }
                }
                o.fire = false;
            }
        }
        Mode::Brace => {
            (o.wish, o.fire) = (Vec3::ZERO, false);
            o.grapple = pulse && g.enemies.grapple_anchor().is_some();
            o.sight = b.anchor().or(o.sight);
        }
        _ => {}
    }
    if let Some(way) = danger(g, b) {
        // Whoever waits behind a pillar stays there.
        if b.mode != Mode::Charge || skill.hook || shelter().is_none_or(|at| flat(at - p.pos).length() > 1.2) {
            o.wish = way;
        }
    }
}
