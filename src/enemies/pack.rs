//! The company of the jaguar: cubs of stone that leap at her flanks, and warriors of painted clay behind round shields. How they move,
//! and how a group spreads around her so that each of them comes from another side.
use super::{
    bodies::{Act, Attack, Stance},
    cat::{self, CUB, Carriage, Paws},
    guardian::{Guardian, Mode},
    rig::{Joint, basis, elbow, segment, smooth},
    steer::{angle_diff, flat},
};
use crate::{types::*, world::SpawnKind};
use std::f32::consts::{PI, TAU};

/// Piece indices of a warrior, shared with `models::warrior`.
pub mod warrior {
    pub const TORSO: usize = 0;
    pub const HIPS: usize = 1;
    pub const HEAD: usize = 2;
    pub const UPPER: usize = 3; // left, right
    pub const FORE: usize = 5;
    pub const THIGH: usize = 7;
    pub const SHIN: usize = 9;
    pub const FOOT: usize = 11;
    pub const CLUB: usize = 13;
    pub const SHIELD: usize = 14;
    pub const CREST: usize = 15;
    pub const CAPE: usize = 16;
    pub const COUNT: usize = 17;
}

const SIDES: [f32; 2] = [1.0, -1.0];

/// Who fights side by side with others and takes a place around her.
pub fn pack(kind: SpawnKind) -> bool {
    matches!(kind, SpawnKind::Cub | SpawnKind::Warrior | SpawnKind::Sentinel | SpawnKind::Thug)
}
/// Whoever fights hand to hand, and spreads out with the others.
pub(super) fn melee(kind: SpawnKind) -> bool {
    pack(kind) || matches!(kind, SpawnKind::Stalker | SpawnKind::Spider)
}

// ---------- Places around her ----------

/// Distance at which each kind waits for its turn.
pub fn ring(kind: SpawnKind) -> f32 {
    match kind {
        SpawnKind::Cub => 4.6,
        SpawnKind::Warrior => 4.1,
        SpawnKind::Stalker => 6.2,
        SpawnKind::Spider => 4.4,
        _ => 4.8,
    }
}

/// Gives everybody in the group a direction to come from, as seen from her: evenly spread, and so that nobody has to cross over. The
/// first one of them stays where it is and the circle turns with it.
pub fn surround(all: &mut [Guardian], her: Vec3) {
    let mut band: Vec<(f32, usize)> = all.iter().enumerate()
        .filter(|(_, g)| melee(g.kind) && g.hunting() && flat(g.pos - her).length() < 16.0)
        .map(|(k, g)| (dir_yaw(g.pos - her).rem_euclid(TAU), k)).collect();
    all.iter_mut().filter(|g| !pack(g.kind)).for_each(|g| g.side_of_her = None);
    let count = band.len();
    if count == 0 || count == 1 && !pack(all[band[0].1].kind) {
        return;
    }
    let lead = band.iter().min_by_key(|(_, k)| all[*k].id).map_or(0.0, |(a, _)| *a);
    band.iter_mut().for_each(|(a, _)| *a = (*a - lead).rem_euclid(TAU));
    band.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    for (n, (_, k)) in band.into_iter().enumerate() {
        all[k].side_of_her = Some(lead + n as f32 / count as f32 * TAU);
    }
}

impl Guardian {
    /// Way to its place around her, for whoever waits its turn.
    pub(super) fn take_place(&self, her: Vec3, speed: f32) -> Vec3 {
        let to = flat(her - self.pos);
        let (dist, dir) = (to.length(), to.normalize_or(yaw_dir(self.yaw)));
        let ring = ring(self.kind);
        let pace = match self.kind {
            SpawnKind::Cub | SpawnKind::Stalker => 3.4,
            SpawnKind::Spider => 2.8,
            SpawnKind::Warrior => 1.7,
            _ => 2.3,
        };
        let Some(goal) = self.side_of_her else { return dir * (dist - ring).clamp(-2.0, speed) + Vec3::Y.cross(dir) * self.strafe * 1.3 };
        let gap = angle_diff(dir_yaw(-dir), goal);
        let around = Vec3::Y.cross(-dir) * (gap * 2.2).clamp(-1.0, 1.0);
        let drift = Vec3::Y.cross(dir) * self.strafe * 0.35;
        dir * (dist - ring).clamp(-2.4, speed) + (around + drift * f32::from(u8::from(gap.abs() < 0.25))) * pace
    }
}

// ---------- Cub ----------

/// What a cub needs between two steps to walk on four paws.
#[derive(Clone, Debug)]
pub struct Limbs {
    now: Carriage,
    paws: Paws,
}
impl Limbs {
    pub fn new(pos: Vec3, yaw: f32) -> Self {
        let root = Joint::new(pos, Quat::from_rotation_y(yaw));
        let mut s = Self { now: Carriage { root, ..Default::default() }, paws: Paws::new(CUB.stand(root)) };
        s.now = s.asleep(root);
        s
    }
    fn asleep(&self, root: Joint) -> Carriage {
        let at = |x: f32, z: f32| root.point(vec3(x, 0.0, z) * CUB.size);
        Carriage {
            root, front: 0.44, rear: 0.40, neck: -0.45, nod: 0.35, tilt: 0.3, bend: 0.5, paws: [at(0.40, 1.9), at(-0.40, 1.9), at(0.62, -0.8), at(-0.62, -0.8)],
            tail: vec3(-0.55, 0.55, 0.25), look: root.point(Vec3::Z * 3.0), ..Default::default()
        }
    }
    pub fn pose(&self) -> Vec<Joint> {
        cat::pose(&CUB, &self.now)
    }

    /// One step of its body. `k` is the progress of the act.
    pub fn step(&mut self, dt: f32, g: &Guardian, k: f32, clock: f32, look: Vec3) {
        let vel = g.velocity();
        let leap = if g.mode == Mode::Strike { smooth(k * 1.15) } else { 0.0 };
        let high = if g.mode == Mode::Strike { (k * PI).sin() * 0.62 } else { 0.0 };
        let root = Joint::new(g.pos + Vec3::Y * high, Quat::from_rotation_y(g.yaw));
        if g.mode == Mode::Dormant {
            self.now = self.asleep(root);
            return;
        }
        let stand = CUB.stand(Joint::new(g.pos, root.rot));
        if g.mode == Mode::Strike {
            self.paws = Paws::new(stand);
        } else {
            self.paws.walk(dt, CUB.size, stand, vel);
        }
        let speed = flat(vel).length();
        let run = smooth((speed - 2.5) / 3.0);
        let beat = (clock * 3.6 * TAU).sin();
        let mut c = Carriage { root, paws: self.paws.at, look, heed: 1.0, neck: 0.22, ..Default::default() };
        (c.front, c.rear, c.arch) = (0.94 - 0.10 * run * (1.0 + beat), 0.96 - 0.10 * run * (1.0 - beat), 0.18 * run * beat);
        c.tail = vec3(0.30, 0.4 * (clock * 3.0).sin(), 0.42);
        c.bend = 0.4 * angle_diff(g.yaw, dir_yaw(look - g.pos)).clamp(-1.0, 1.0);
        c.jaw = 0.08;
        let at = |x: f32, y: f32, z: f32| root.point(vec3(x, y, z) * CUB.size);
        match g.mode {
            Mode::Assemble => {
                let up = smooth((g.t - 0.35) / 0.6);
                let shake = smooth(g.t / 0.2) * (1.0 - smooth((g.t - 0.9) / 0.25));
                (c.front, c.rear) = (0.44 + 0.5 * up, 0.40 + 0.55 * up);
                (c.roll, c.tilt) = ((g.t * 38.0).sin() * 0.16 * shake, (g.t * 38.0 + 1.0).sin() * 0.35 * shake);
            }
            Mode::Windup => {
                // Flat on the floor in front, the rump up and wriggling.
                let w = smooth(k * 1.8);
                (c.front, c.rear, c.lean, c.neck) = (0.94 - 0.42 * w, 0.96 - 0.05 * w, -0.25 * w, 0.1);
                (c.roll, c.jaw) = ((clock * 26.0).sin() * 0.09 * w, 0.35 * w);
                c.tail = vec3(0.7 * w, 0.6 * (clock * 15.0).sin(), 0.2);
            }
            Mode::Strike => {
                (c.front, c.rear, c.lift, c.jaw, c.arch) = (1.0, 0.95, 0.5 - 0.9 * leap, 0.85, -0.2);
                c.paws = [at(0.55, 1.1 - 0.7 * leap, 2.4), at(-0.55, 1.1 - 0.7 * leap, 2.4), at(0.40, 0.4, -2.4 + leap), at(-0.40, 0.4, -2.4 + leap)];
                c.toes = [-0.8, -0.8, 1.0, 1.0];
            }
            Mode::Stagger => {
                // On its back foot, with stars around its head.
                let d = 1.0 - smooth(k * 1.2 - 0.2);
                (c.front, c.rear, c.roll, c.heed) = (0.94 - 0.2 * d, 0.96 - 0.35 * d, 0.55 * d * if g.id % 32 == 0 { 1.0 } else { -1.0 }, 0.3);
                (c.tilt, c.neck) = (0.5 * (clock * 6.0).sin() * d, 0.3);
            }
            _ => {}
        }
        let hurry = if g.mode == Mode::Strike { 26.0 } else { 13.0 };
        self.now.ease(&c, 1.0 - (-hurry * dt).exp());
    }
}

// ---------- Warrior ----------

/// Left hand with the shield, right hand with the club, feet on the floor.
pub fn warrior(s: &Stance) -> Vec<Joint> {
    use warrior::*;
    let mut j = vec![Joint::default(); COUNT];
    let speed = s.vel.length();
    let run = smooth(speed / 4.0);
    let breath = (s.clock * 2.0).sin();
    let bash = s.attack == Attack::Bash;
    let (wind, blow, rest) = match s.act {
        Act::Windup => (smooth(s.k * 1.5), 0.0, 0.0),
        Act::Strike => (1.0, smooth(s.k * 1.3), 0.0),
        Act::Recover => (1.0, 1.0, smooth(s.k * 1.5 - 0.35)),
        _ => (0.0, 0.0, 1.0),
    };
    let reel = if s.act == Act::Reel { 1.0 - smooth(s.k * 1.15 - 0.1) } else { 0.0 };
    let busy = (wind * (1.0 - rest)).clamp(0.0, 1.0);
    // 1 = from its right shoulder down to the left, -1 = back again.
    let dir = if s.attack == Attack::Backswing { -1.0 } else { 1.0 };
    let twist = if bash { 0.55 * busy * (1.0 - 1.7 * blow) } else { dir * busy * (-0.75 + 1.45 * blow) };

    let drop = 0.07 + 0.08 * run + 0.09 * busy * blow + 0.10 * reel;
    let hips = s.root.child(vec3(0.05 * s.sway, 0.93 - drop + 0.03 * run * (s.clock * 11.0).sin().abs(), -0.02), Quat::from_rotation_y(twist * 0.35 + 0.22) * Quat::from_rotation_z(0.06 * s.sway));
    j[HIPS] = hips;
    let lean = 0.10 + s.vel.y.clamp(-2.0, 4.0) * 0.045 + 0.24 * blow * busy - 0.12 * wind * (1.0 - blow) * busy - 0.45 * reel;
    let spine = Joint::new(hips.pos, s.root.rot * Quat::from_rotation_x(lean));
    let chest = spine.child(vec3(0.0, 0.40 + 0.008 * breath, 0.02), Quat::from_rotation_y(twist * 0.8 + 0.15) * Quat::from_rotation_z(-0.04 * s.sway));
    j[TORSO] = chest;

    let neck = chest.point(vec3(0.0, 0.33, 0.03));
    let local = s.root.rot.inverse() * (s.look - neck).normalize_or(s.root.rot * Vec3::Z);
    let (yaw, pitch) = (local.x.atan2(local.z).clamp(-1.1, 1.1), (-local.y).clamp(-0.5, 0.5));
    let quirk = if s.act == Act::Idle { smooth(((s.clock * 0.8).sin() - 0.8) * 5.0) * 0.25 } else { 0.0 };
    j[HEAD] = Joint::new(neck, s.root.rot * Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch - 0.5 * reel) * Quat::from_rotation_z(quirk));
    j[CREST] = j[HEAD].child(Vec3::ZERO, Quat::from_rotation_x(-0.05 * s.vel.y.clamp(-2.0, 4.0) + 0.03 * breath));
    j[CAPE] = chest.child(vec3(0.0, 0.215, -0.085), Quat::from_rotation_x(0.06 + 0.11 * s.vel.y.clamp(-1.0, 4.5) + 0.03 * (s.clock * 2.7).sin()));

    // ---- Arms
    let shoulder = |side: f32| chest.point(vec3(0.225 * side, 0.22, 0.0));
    let at = |v: Vec3| s.root.point(v);
    let guard = if s.shield {
        let held = at(vec3(0.20, 1.16 - drop + 0.012 * breath, 0.46));
        let aside = at(vec3(0.62, 1.05 - drop, 0.10));
        let thrust = at(vec3(0.06, 1.18 - drop, 0.46 + 0.42 * blow - 0.20 * wind * (1.0 - blow)));
        if bash { held.lerp(thrust, busy) } else { held.lerp(aside, (busy * (0.35 + 0.65 * blow)).max(reel)) }
    } else {
        at(vec3(0.42, 0.95 - drop, 0.22 + 0.10 * (s.clock * 8.0).sin() * run))
    };
    // The club rises behind the head, and comes round in a wide arc.
    let low = at(vec3(-0.36, 0.92 - drop, 0.20 - 0.12 * (s.clock * 8.0).sin() * run));
    let raised = at(vec3(-0.40 * dir, 1.86 - drop, -0.10));
    let a = (-1.25 + 2.5 * blow) * dir;
    let sweep = at(vec3(a.sin() * 0.72, 1.62 - drop - 0.62 * blow, 0.15 + a.cos() * 0.62));
    let hand = if bash { low } else { low.lerp(raised.lerp(sweep, smooth(blow * 5.0)), busy) };
    for (k, (side, hand)) in [(1.0, guard), (-1.0, hand)].into_iter().enumerate() {
        let top = shoulder(side);
        let mid = elbow(top, hand, 0.29, 0.29, s.root.rot * vec3(side * 0.9, -0.7, -0.7));
        j[UPPER + k] = segment(top, mid, s.root.rot * Vec3::Z);
        j[FORE + k] = segment(mid, hand, s.root.rot * Vec3::Z);
    }
    let rest_dir = s.root.rot * vec3(-0.30, 0.55, 0.85);
    let up_dir = s.root.rot * vec3(0.35 * dir, 0.75, -0.75);
    let out_dir = s.root.rot * vec3(a.sin() * 1.1, 0.45 - 0.75 * blow, a.cos());
    let club = if bash { rest_dir } else { rest_dir.lerp(up_dir.lerp(out_dir, smooth(blow * 5.0)), busy) };
    let edge = s.root.rot * vec3(a.cos() * dir, -0.3, -a.sin() * dir).lerp(Vec3::Z, 1.0 - busy);
    j[CLUB] = Joint::new(hand, basis(club, edge));
    let tilt = Quat::from_rotation_y(0.28 + 0.9 * (busy * blow * f32::from(u8::from(!bash))).max(reel)) * Quat::from_rotation_x(-0.06 + 0.05 * breath);
    j[SHIELD] = Joint::new(guard, s.root.rot * tilt).child(vec3(0.0, 0.0, 0.07), Quat::IDENTITY);

    // ---- Legs
    for (k, side) in SIDES.into_iter().enumerate() {
        let foot = s.feet[k];
        let lift = (foot.y - s.root.pos.y).max(0.0);
        let ankle = foot + Vec3::Y * 0.085;
        let top = hips.point(vec3(0.105 * side, -0.06, 0.0));
        let knee = elbow(top, ankle, 0.43, 0.42, s.root.rot * vec3(side * 0.35, 0.0, 1.0));
        j[THIGH + k] = segment(top, knee, s.root.rot * Vec3::Z);
        j[SHIN + k] = segment(knee, ankle, s.root.rot * Vec3::Z);
        j[FOOT + k] = Joint::new(ankle, s.root.rot * Quat::from_rotation_y(0.28 * side + 0.12) * Quat::from_rotation_x(lift * 1.6));
    }
    j
}

/// Where its feet want to be: one a little ahead of the other.
pub fn stance(pos: Vec3, yaw: f32) -> [Vec3; 2] {
    [vec3(0.17, 0.0, 0.13), vec3(-0.17, 0.0, -0.13)].map(|v| pos + Quat::from_rotation_y(yaw) * v)
}
