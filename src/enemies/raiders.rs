//! The people and dogs of the harbour. `Guardian` decides what they do; here is what they look like: skinned bodies that move with the clips
//! of Kaia, and strike with arms of their own. The models load only for levels that need them. Built by `tools/build_raiders.py`.
use super::{
    bodies::Attack,
    forge::{Forge, Paint, Solid, at, turn},
    guardian::{Guardian, Mode},
    hound::Gait,
    ragdoll::{Dropped, Ragdoll},
    rig::smooth,
};
use crate::{
    anim::Animator,
    assets,
    character::{model::Model, skeleton::Skeleton},
    gpu::Gpu,
    render::Renderer,
    types::*,
    world::{Spawn, SpawnKind, physics::Physics},
};
use std::f32::consts::{FRAC_PI_2, TAU};

const CAST: [(SpawnKind, &str); 4] = [(SpawnKind::Thug, "thug"), (SpawnKind::Gunner, "gunner"), (SpawnKind::Captain, "captain"), (SpawnKind::Hound, "hound")];
/// Length of their legs over that of Kaia's, whose clips they play.
const TALLER: f32 = 1.108;
/// Beyond these distances from the player a body moves every other step, and then only now and then.
const NEAR: f32 = 22.0;
const FAR: f32 = 50.0;
/// Powder.
const FLASH: Vec3 = Vec3::new(1.0, 0.70, 0.32);

/// People and animals, as opposed to stone.
pub fn flesh(kind: SpawnKind) -> bool {
    person(kind) || kind == SpawnKind::Hound
}
pub fn person(kind: SpawnKind) -> bool {
    matches!(kind, SpawnKind::Thug | SpawnKind::Gunner | SpawnKind::Captain)
}

struct Kit {
    kind: SpawnKind,
    mesh: SkinId,
    /// Joints only: the triangles are with the renderer.
    model: Model,
}

/// Bodies and weapons of everybody in this level.
#[derive(Default)]
pub struct Crew {
    kits: Vec<Kit>,
    club: MeshId,
    sabre: MeshId,
    pistol: MeshId,
    blunderbuss: MeshId,
    figures: Vec<Figure>,
}

struct Figure {
    id: u32,
    skeleton: Skeleton,
    animator: Animator,
    gait: Gait,
    /// Joints of the hands: left, right.
    hands: [usize; 2],
    head: usize,
    mode: Mode,
    /// Time that has not been animated yet.
    late: f32,
    /// How much the arms do what the fight wants instead of what the clip shows.
    arms: [f32; 2],
    /// Where the arm with the weapon was, to leave from there.
    held: Arm,
    recoil: f32,
    /// Once it is beaten: the body, and what it held in each hand.
    limp: Option<Ragdoll>,
    dropped: [Option<Dropped>; 2],
}

impl Crew {
    /// Loads whoever `spawns` calls for and is not here yet.
    pub fn enlist(&mut self, gpu: &Gpu, r: &mut Renderer, spawns: &[Spawn]) {
        for (kind, name) in CAST {
            if !spawns.iter().any(|s| s.kind == kind) || self.kits.iter().any(|k| k.kind == kind) {
                continue;
            }
            if self.kits.is_empty() {
                self.arm(gpu, r);
            }
            let mut model = Model::parse(assets::load(&format!("raiders/{name}.bin"))).unwrap_or_else(|e| {
                log::error!("raiders/{name}.bin: {e}");
                Model::default()
            });
            let base = Some(r.add_texture(gpu, &picture(name)));
            let cloth = Material {
                base, shading: Shading::Skin, shade: vec3(0.72, 0.64, 0.70), outline: 0.0016, outline_color: vec3(0.16, 0.11, 0.18), double_sided: true, ..Default::default()
            };
            let lines = Material { base, shading: Shading::Eye, alpha: Alpha::Cutout, double_sided: true, ..Default::default() };
            let mats = [r.add_material(gpu, &cloth), r.add_material(gpu, &lines)];
            let parts = model.parts.iter().map(|p| Part { start: p.start, count: p.count, mat: mats[usize::from(p.material == "lines")] }).collect();
            let (verts, indices) = (std::mem::take(&mut model.verts), std::mem::take(&mut model.indices));
            let mesh = r.add_skinned(gpu, &SkinnedMeshData { verts, indices, parts, morphs: vec![], joints: model.joints.len() });
            self.kits.push(Kit { kind, mesh, model });
        }
    }

    fn arm(&mut self, gpu: &Gpu, r: &mut Renderer) {
        let lit = r.add_material(gpu, &Material { shade: vec3(0.62, 0.58, 0.72), outline: 0.0016, ..Default::default() });
        [self.club, self.sabre, self.pistol, self.blunderbuss] = [club as fn(&mut Forge), sabre, pistol, blunderbuss].map(|build| {
            let mut f = Forge::default();
            build(&mut f);
            r.add_mesh(gpu, &f.build(lit, lit))
        });
    }

    /// Moves every body along with its guardian.
    pub fn follow(&mut self, dt: f32, all: &[Guardian], player: Vec3, ph: &Physics) {
        if self.kits.is_empty() {
            return;
        }
        self.figures.retain(|f| all.iter().any(|g| g.id == f.id));
        for (n, g) in all.iter().enumerate().filter(|(_, g)| flesh(g.kind) && g.mode != Mode::Gone && (!g.offstage() || g.kind == SpawnKind::Captain))
        {
            let k = self.figures.iter().position(|f| f.id == g.id).or_else(|| {
                let kit = self.kits.iter().find(|k| k.kind == g.kind)?;
                self.figures.push(Figure::new(g.id, &kit.model));
                Some(self.figures.len() - 1)
            });
            let Some(f) = k.map(|k| &mut self.figures[k]) else { continue };
            if g.mode == Mode::Dying {
                if f.limp.is_none() {
                    let Some(kit) = self.kits.iter().find(|k| k.kind == g.kind) else { continue };
                    f.collapse(g, &kit.model);
                }
                f.fall(dt, ph);
                continue;
            }
            f.late += dt;
            let away = g.pos.distance(player);
            let wait = if away > FAR { 0.25 } else if away > NEAR { 2.0 * dt } else { 0.0 };
            // Not all in the same step.
            if f.late + dt * 0.5 >= wait + if wait > 0.2 { n as f32 * dt } else { 0.0 } || f.mode != g.mode {
                f.advance(g, player);
            }
        }
    }

    pub fn draw(&self, g: &Guardian, frame: &mut Frame) {
        let Some((f, kit)) = self.figures.iter().find(|f| f.id == g.id).zip(self.kits.iter().find(|k| k.kind == g.kind)) else { return };
        let dissolve = g.dissolve();
        let head_fwd = f.skeleton.rot(f.head) * Vec3::Z;
        let atlas = if g.kind == SpawnKind::Hound {
            let coat = match g.zone {
                2 => 0.,
                3 | 30 => 1.,
                _ => 2.,
            };
            vec4(1. / 3., 1., coat / 3., 0.)
        } else {
            vec4(1., 1., 0., 0.)
        };
        frame.skinned.push(SkinnedDraw {
            atlas,
            mesh: kit.mesh,
            palette: f.skeleton.palette(),
            morphs: vec![],
            head_fwd,
            flash: g.flash * 0.25,
            dissolve,
            wet: None,
        });
        if f.recoil > 0.35 {
            let k = (f.recoil - 0.35) / 0.65;
            let at = self.muzzle(g);
            let spark = |sprite, size, alpha| Particle { pos: at, size, rot: g.pos.x, color: FLASH.extend(alpha), sprite, additive: true, stretch: Vec3::ZERO };
            frame.particles.extend([spark(Sprite::Star, 0.2 + 0.35 * k, k), spark(Sprite::Soft, 0.4 * k, 0.8 * k)]);
            frame.lights.push(PointLight { pos: at, color: FLASH * k, radius: 4.0 });
        }
        let mut put = |mesh, xf| frame.draws.push(Draw { dissolve, flash: -dissolve, ..Draw::new(mesh, xf) });
        match g.kind {
            SpawnKind::Thug => put(self.club, f.held(1, || f.grip(1))),
            SpawnKind::Gunner => put(self.pistol, f.held(1, || f.gun(1, g))),
            SpawnKind::Captain => {
                put(self.sabre, f.held(1, || f.grip(1)));
                put(self.blunderbuss, f.held(0, || f.gun(0, g)));
            }
            _ => {}
        }
    }

    /// Where the shot leaves, as drawn.
    pub fn muzzle(&self, g: &Guardian) -> Vec3 {
        let hand = usize::from(g.kind != SpawnKind::Captain);
        self.figures.iter().find(|f| f.id == g.id).map_or_else(|| g.muzzle(), |f| f.gun(hand, g).transform_point3(if hand == 0 { BELL } else { MUZZLE }))
    }
}

/// The files are embedded, so a failure here is a packaging mistake; pink makes it obvious without stopping the game.
fn picture(name: &str) -> TextureData {
    match image::load_from_memory(assets::load(&format!("raiders/{name}.png"))) {
        Ok(i) => {
            let i = i.into_rgba8();
            TextureData { w: i.width(), h: i.height(), rgba: i.into_raw(), srgb: true, repeat: false }
        }
        Err(e) => {
            log::error!("raiders/{name}.png: {e}");
            TextureData { w: 1, h: 1, rgba: vec![255, 0, 255, 255], srgb: true, repeat: false }
        }
    }
}

// ---------- Movement ----------

impl Figure {
    fn new(id: u32, model: &Model) -> Self {
        let joint = |name| model.joint(name).unwrap_or(0);
        Self {
            id, skeleton: Skeleton::new(model), animator: Animator::new(), gait: Gait::new(model), hands: ["leftHand", "rightHand"].map(joint), head: joint("head"),
            mode: Mode::Dormant, late: 0.0, arms: [0.0; 2], held: CARRY, recoil: 0.0, limp: None, dropped: [None, None],
        }
    }

    fn advance(&mut self, g: &Guardian, player: Vec3) {
        let dt = std::mem::take(&mut self.late);
        let shot = g.attack == Attack::Bolt && g.mode == Mode::Strike && self.mode != Mode::Strike;
        self.recoil = if shot { 1.0 } else { (self.recoil - dt * 5.0).max(0.0) };
        self.mode = g.mode;
        if g.kind == SpawnKind::Hound {
            return self.gait.advance(dt, g, player, &mut self.skeleton);
        }
        let rot = Quat::from_rotation_y(g.yaw);
        let v = rot.inverse() * g.velocity() / TALLER;
        let shoots = g.attack == Attack::Bolt && matches!(g.mode, Mode::Windup | Mode::Strike | Mode::Recover);
        let throws = throwing(g);
        let aims = shoots || g.kind == SpawnKind::Gunner && g.hunting() && !throws && !matches!(g.mode, Mode::Stagger | Mode::Enter);
        let eyes = if g.hunting() { player + Vec3::Y * 1.4 } else { g.outlook() };
        let aim = if shoots { g.aim } else { player + Vec3::Y * 1.1 };
        let state = match g.mode {
            Mode::Stagger => MoveState::Hurt,
            Mode::Evade => MoveState::Dodge,
            _ => MoveState::Ground,
        };
        // Whoever faces her while walking sideways or backwards does it with the steps of a fighter.
        let fights = aims || g.hunting() && v.z < 0.75 * v.length();
        let i = AnimInput {
            state, t: g.t, speed: v.with_y(0.0).length(), local_vel: vec2(-v.x, v.z), aim: fights.then_some(aim / TALLER), look_at: Some(eyes / TALLER), hp: g.health(),
            ..Default::default()
        };
        self.animator.armed = aims;
        self.animator.crouching = g.ducking();
        self.animator.update(dt, g.pos / TALLER, rot, &i);
        let mut pose = self.animator.pose.clone();
        pose.hips *= TALLER;
        if state == MoveState::Ground {
            broaden(&mut pose);
        }
        self.fight(dt, g, &mut pose, aims);
        let root = g.bowl(super::rig::Joint::new(g.pos, rot));
        self.skeleton.pose(root.pos, root.rot, &pose);
    }

    /// Arms of the fight over the pose of the clip.
    fn fight(&mut self, dt: f32, g: &Guardian, pose: &mut Pose, aims: bool) {
        let up = matches!(g.mode, Mode::Stagger | Mode::Evade);
        let blade = g.kind != SpawnKind::Gunner || throwing(g);
        let (key, twist) = if blade { blow(g) } else { (LOW, 0.0) };
        // The hand with the weapon does as told; the other one only when the clip would raise a pistol it does not have.
        let idle = [aims && g.kind == SpawnKind::Gunner || blade && !aims && g.hunting(), blade];
        for (h, idle) in idle.into_iter().enumerate() {
            let goal = if up || !idle { 0.0 } else { 1.0 };
            self.arms[h] += (goal - self.arms[h]) * (1.0 - (-dt * 12.0).exp());
        }
        let quick = if g.mode == Mode::Strike { 45.0 } else { 14.0 };
        self.held = self.held.mix(&key, 1.0 - (-dt * quick).exp());
        for b in [1, 2, 3] {
            pose.rot[b] *= Quat::from_rotation_y(twist * self.arms[1] / 3.0);
        }
        let chest = pose.rot[0] * pose.rot[1] * pose.rot[2] * pose.rot[3];
        let held = self.held;
        if blade {
            held.apply(pose, chest, 1, self.arms[1]);
            curl(pose, 1, 1.25);
        }
        GUARD.mirrored().apply(pose, chest, 0, self.arms[0]);
        // He seats a charge while behind cover. The sabre stays low
        // so its edge clears the lock as the gun comes to the chest.
        if g.kind == SpawnKind::Captain && g.ducking() {
            let weight = smooth(g.t * 4.);
            let bring = arm([-0.40, -0.74, 0.43], [0.37, 0.47, 0.78], [0.05, 0.92, 0.38]);
            let seat = arm([-0.47, -0.66, 0.41], [0.43, 0.78, 0.4], [0.1, 0.76, 0.68]);
            bring.mix(&seat, 0.5 - 0.5 * (g.t * 6.2).cos()).mirrored().apply(pose, chest, 0, weight);
            LOW.apply(pose, chest, 1, weight);
        }
        if g.kind == SpawnKind::Gunner && g.mode == Mode::Windup {
            let lift = 0.13 * (std::f32::consts::PI * g.t / g.timing().windup).sin();
            pose.rot[3] *= Quat::from_rotation_y(lift);
        }
        if g.kind != SpawnKind::Thug {
            curl(pose, usize::from(!blade), 1.1);
        }
    }

    /// Beaten: from here on the body falls by itself, and the weapons for themselves.
    fn collapse(&mut self, g: &Guardian, model: &Model) {
        (self.mode, self.recoil) = (g.mode, 0.0);
        let push = g.velocity();
        let blow = push.normalize_or(-yaw_dir(g.yaw)) * 3.2 + Vec3::Y * 0.9;
        self.limp = Some(Ragdoll::new(model, &self.skeleton, push * 0.5, blow));
        let throw = blow.with_y(0.2) * 0.5 + Quat::from_rotation_y(g.yaw) * Vec3::NEG_X * 1.2;
        let loose = |at: Mat4, ends: [Vec3; 2]| Some(Dropped::new(at, ends, throw));
        let barrel = [vec3(0.0, -0.05, -0.03), MUZZLE];
        self.dropped = match g.kind {
            SpawnKind::Thug => [None, loose(self.grip(1), [Vec3::Y * -0.10, Vec3::Y * 0.48])],
            SpawnKind::Gunner => [None, loose(self.gun(1, g), barrel)],
            SpawnKind::Captain => [loose(self.gun(0, g), [vec3(0.0, 0.0, -0.15), BELL]), loose(self.grip(1), [Vec3::Y * -0.07, vec3(0.0, 0.80, 0.0)])],
            _ => [None, None],
        };
    }
    fn fall(&mut self, dt: f32, ph: &Physics) {
        if let Some(l) = &mut self.limp {
            l.advance(dt, ph);
            l.pose(&mut self.skeleton);
        }
        self.dropped.iter_mut().flatten().for_each(|d| d.advance(dt, ph));
    }
    /// Place of the weapon of a hand: there, unless it has let go.
    fn held(&self, h: usize, hand: impl Fn() -> Mat4) -> Mat4 {
        self.dropped[h].as_ref().map_or_else(hand, Dropped::mat)
    }

    fn hand(&self, h: usize) -> Mat4 {
        self.skeleton.world(self.hands[h])
    }
    /// Weapon along +Y held in the fist: it leaves it on the side of the thumb.
    fn grip(&self, h: usize) -> Mat4 {
        let side = if h == 0 { 1.0 } else { -1.0 };
        self.hand(h) * at(0.088 * side, -0.034, 0.0) * Mat4::from_rotation_x(FRAC_PI_2)
    }
    /// Pistol with its barrel along the fingers. While it takes aim the barrel points exactly there.
    fn gun(&self, h: usize, g: &Guardian) -> Mat4 {
        let side = if h == 0 { 1.0 } else { -1.0 };
        let grip = Mat4::from_cols((Vec3::Y * side).extend(0.0), Vec4::Z, (Vec3::X * side).extend(0.0), Vec4::W);
        let (_, rot, pos) = (self.hand(h) * at(0.085 * side, -0.026, 0.0) * grip).to_scale_rotation_translation();
        let to = (g.aim - pos).normalize_or(Vec3::Z);
        let near = g.charge() > 0.0 && (rot * Vec3::Z).dot(to) > 0.5;
        let fix = if near { Quat::from_rotation_arc((rot * Vec3::Z).normalize_or(to), to) } else { Quat::IDENTITY };
        Mat4::from_rotation_translation(fix * rot * Quat::from_rotation_x(-0.5 * self.recoil * self.recoil), pos)
    }
}

/// Heavier than Kaia: arms off the ribs, feet apart, and hips that do not sway.
fn broaden(pose: &mut Pose) {
    let sway = pose.rot[0].to_scaled_axis();
    let calm = Quat::from_scaled_axis(vec3(sway.x, sway.y * 0.6, sway.z * 0.3));
    let back = calm.inverse() * pose.rot[0];
    pose.rot[0] = calm;
    pose.hips.x *= 0.5;
    for b in [1, 14, 18] {
        pose.rot[b] = back * pose.rot[b];
    }
    for (s, arm, leg, foot) in [(1.0, 7, 14, 16), (-1.0, 11, 18, 20)] {
        pose.rot[arm] = Quat::from_rotation_z(0.16 * s) * pose.rot[arm];
        pose.rot[leg] = Quat::from_rotation_z(0.07 * s) * pose.rot[leg];
        pose.rot[foot] *= Quat::from_rotation_z(-0.07 * s);
    }
}

/// Closes a hand around something.
fn curl(pose: &mut Pose, h: usize, angle: f32) {
    let (first, side) = if h == 0 { (22, -1.0) } else { (37, 1.0) };
    for k in 0..12 {
        pose.rot[first + 3 + k] = Quat::from_rotation_z(angle * side * if k % 3 == 2 { 0.7 } else { 1.0 });
    }
    pose.rot[first] = Quat::from_rotation_y(-0.5 * side) * Quat::from_rotation_z(0.6 * side);
    pose.rot[first + 1] = Quat::from_rotation_y(-0.3 * side) * Quat::from_rotation_z(0.5 * side);
}

/// Directions of the right arm in the space of the body: x towards its left, z forward.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Arm {
    upper: Vec3,
    fore: Vec3,
    /// Where the weapon points.
    edge: Vec3,
}
const fn arm(upper: [f32; 3], fore: [f32; 3], edge: [f32; 3]) -> Arm {
    Arm { upper: Vec3::from_array(upper), fore: Vec3::from_array(fore), edge: Vec3::from_array(edge) }
}
/// On its rounds: the weapon rests on the shoulder.
const CARRY: Arm = arm([-0.42, -0.86, 0.10], [-0.10, 0.62, 0.75], [-0.10, 0.62, -0.78]);
/// Pointing at the floor.
const LOW: Arm = arm([-0.42, -0.90, 0.05], [-0.15, -0.80, 0.60], [0.0, -0.45, 0.9]);
/// Facing her.
const GUARD: Arm = arm([-0.52, -0.78, 0.30], [0.12, 0.25, 0.95], [0.10, 0.92, 0.38]);
const COCKED: Arm = arm([-0.86, 0.32, -0.42], [-0.25, 0.86, -0.42], [0.35, 0.55, -0.75]);
const ACROSS: Arm = arm([-0.45, 0.02, 0.95], [0.05, 0.0, 1.0], [0.25, 0.35, 0.90]);
const LEFT: Arm = arm([0.50, -0.20, 0.85], [0.92, -0.30, 0.20], [0.80, -0.25, -0.45]);
const RIGHT: Arm = arm([-0.90, -0.05, 0.40], [-0.95, 0.10, 0.10], [-0.65, 0.10, -0.75]);
const BACK: Arm = arm([-0.45, -0.15, -0.88], [-0.10, 0.10, 0.98], [0.05, 0.05, 1.0]);
const THRUST: Arm = arm([-0.15, 0.02, 0.98], [0.02, 0.02, 1.0], [0.02, 0.0, 1.0]);

/// In the middle of a throw.
fn throwing(g: &Guardian) -> bool {
    g.attack == Attack::Lob && matches!(g.mode, Mode::Windup | Mode::Strike | Mode::Recover)
}

/// Arm and turn of the trunk for this instant. The turn is positive towards its left.
fn blow(g: &Guardian) -> (Arm, f32) {
    let time = g.timing();
    let rest = if g.hunting() { GUARD } else { CARRY };
    let (from, over, to, back, through) = match g.attack {
        Attack::Swipe => (COCKED, ACROSS, LEFT, -0.75, 0.55),
        Attack::Lob => (COCKED, THRUST, LOW, -0.6, 0.5),
        Attack::Backswing => (LEFT, ACROSS, RIGHT, 0.55, -0.6),
        Attack::Lunge => (BACK, THRUST, THRUST, -0.7, 0.45),
        _ => return (rest, 0.0),
    };
    match g.mode {
        Mode::Windup => {
            let k = smooth(g.t / (time.windup * 0.55));
            (rest.mix(&from, k), back * k)
        }
        Mode::Strike => {
            let k = (g.t / (time.active * 0.8)).min(1.0);
            let arm = if k < 0.5 { from.mix(&over, k * 2.0) } else { over.mix(&to, k * 2.0 - 1.0) };
            (arm, back + (through - back) * k)
        }
        Mode::Recover => {
            let k = smooth((g.t / time.recover - 0.45) / 0.5);
            (to.mix(&rest, k), through * (1.0 - k))
        }
        _ => (rest, 0.0),
    }
}

impl Arm {
    fn mix(&self, o: &Self, k: f32) -> Self {
        Self { upper: arc(self.upper, o.upper, k), fore: arc(self.fore, o.fore, k), edge: arc(self.edge, o.edge, k) }
    }
    fn mirrored(&self) -> Self {
        let m = |v: Vec3| vec3(-v.x, v.y, v.z);
        Self { upper: m(self.upper), fore: m(self.fore), edge: m(self.edge) }
    }
    /// Puts arm `h` (0 left, 1 right) there by a share `w`. `chest` is the rotation of what carries the shoulders.
    fn apply(&self, pose: &mut Pose, chest: Quat, h: usize, w: f32) {
        if w < 0.01 {
            return;
        }
        let bone = [6, 10][h];
        let fingers = if self.edge.dot(self.fore).abs() > 0.8 * self.edge.length() * self.fore.length() { Vec3::NEG_Y + self.fore * 0.2 } else { self.fore };
        let goals = [reach(self.upper, self.fore, h), reach(self.fore, self.edge + self.upper * 0.2, h), hand(fingers, self.edge, h)];
        let mut parent = chest * pose.rot[bone];
        for (k, goal) in goals.into_iter().enumerate() {
            let q = &mut pose.rot[bone + 1 + k];
            *q = q.slerp(parent.inverse() * goal, w);
            parent *= *q;
        }
    }
}
fn arc(a: Vec3, b: Vec3, k: f32) -> Vec3 {
    let (a, b) = (a.normalize_or(Vec3::Z), b.normalize_or(Vec3::Z));
    (Quat::IDENTITY.slerp(Quat::from_rotation_arc(a, b), k) * a).normalize_or(b)
}
fn frame(x: Vec3, y: Vec3, z: Vec3) -> Mat4 {
    Mat4::from_cols(x.extend(0.0), y.extend(0.0), z.extend(0.0), Vec4::W)
}
/// Rotation that takes a bone of the arm from its rest (along ±X, bending towards +Z) to `dir`, bending towards `bend`.
fn reach(dir: Vec3, bend: Vec3, h: usize) -> Quat {
    let x = dir.normalize_or(Vec3::X) * if h == 0 { 1.0 } else { -1.0 };
    let z = bend.reject_from(x).normalize_or(x.any_orthonormal_vector());
    Quat::from_mat4(&frame(x, z.cross(x), z))
}
/// The same for a hand, whose thumb points exactly along `edge`.
fn hand(fingers: Vec3, edge: Vec3, h: usize) -> Quat {
    let z = edge.normalize_or(Vec3::Z);
    let x = fingers.reject_from(z).normalize_or(z.any_orthonormal_vector()) * if h == 0 { 1.0 } else { -1.0 };
    Quat::from_mat4(&frame(x, z.cross(x), z))
}

// ---------- Weapons ----------

const WOOD: Paint = Paint::new(0.52, 0.34, 0.22);
const GRIP: Paint = Paint::new(0.24, 0.17, 0.16);
const IRON: Paint = Paint::new(0.42, 0.44, 0.50).clean();
const STEEL: Paint = Paint::new(0.86, 0.88, 0.92).clean();
const BRASS: Paint = Paint::new(0.90, 0.68, 0.34).clean();
const MUZZLE: Vec3 = Vec3::new(0.0, 0.050, 0.30);
/// The same for the blunderbuss.
pub const BELL: Vec3 = Vec3::new(0.0, 0.056, 0.52);

/// Blunderbuss with the grip at the origin and the barrel along +Z: short butt, brass bands, and a mouth like a bell.
pub fn blunderbuss(f: &mut Forge) {
    f.lit(Solid::block(vec3(0.016, 0.050, 0.022), vec2(0.9, 0.95)), at(0.0, -0.020, -0.012) * turn(-32.0, 0.0, 0.0), 0.008, WOOD);
    f.lit(Solid::block(vec3(0.019, 0.030, 0.075), vec2(0.85, 0.9)), at(0.0, 0.014, -0.085) * turn(16.0, 0.0, 0.0), 0.009, WOOD);
    f.lit(Solid::block(vec3(0.021, 0.038, 0.008), vec2(0.9, 0.9)), at(0.0, -0.006, -0.160) * turn(16.0, 0.0, 0.0), 0.004, BRASS);
    f.lit(Solid::block(vec3(0.021, 0.024, 0.150), vec2(0.8, 0.95)), at(0.0, 0.030, 0.130), 0.008, WOOD);
    let barrel = [(0.0, 0.025, 0.025), (0.16, 0.021, 0.021), (0.34, 0.023, 0.023), (0.44, 0.036, 0.036), (0.50, 0.062, 0.062), (0.512, 0.062, 0.062)];
    f.lit(Solid::loft(12, &barrel), at(0.0, 0.056, 0.008) * turn(90.0, 0.0, 0.0), 0.002, IRON);
    for (z, r) in [(0.06, 0.0275), (0.20, 0.0245), (0.30, 0.0255)] {
        f.lit(Solid::loft(12, &[(0.0, r, r), (0.02, r, r)]), at(0.0, 0.056, z) * turn(90.0, 0.0, 0.0), 0.002, BRASS);
    }
    f.lit(Solid::loft(12, &[(0.0, 0.066, 0.066), (0.012, 0.066, 0.066)]), at(0.0, 0.056, 0.506) * turn(90.0, 0.0, 0.0), 0.002, BRASS);
    // Down the barrel it is dark.
    f.lit(Solid::loft(12, &[(0.0, 0.050, 0.050), (0.002, 0.050, 0.050)]), at(0.0, 0.056, 0.519) * turn(90.0, 0.0, 0.0), 0.0, Paint::new(0.07, 0.06, 0.08).clean());
    f.lit(Solid::block(vec3(0.007, 0.022, 0.010), vec2(0.7, 0.6)), at(-0.022, 0.082, 0.004) * turn(-30.0, 0.0, 0.0), 0.003, IRON);
    f.lit(Solid::arc(0.026, 0.005, 0.008, 8, FRAC_PI_2, FRAC_PI_2 * 3.0), at(0.0, 0.006, 0.040) * turn(0.0, 90.0, 0.0), 0.0012, BRASS);
}

/// Belaying pin with iron bands. Weapons point to +Y from the fist.
fn club(f: &mut Forge) {
    f.lit(Solid::loft(8, &[(-0.13, 0.020, 0.020), (-0.10, 0.027, 0.027), (0.08, 0.021, 0.021), (0.18, 0.030, 0.030), (0.44, 0.043, 0.043), (0.51, 0.031, 0.031)]), Mat4::IDENTITY, 0.006, WOOD);
    f.lit(Solid::loft(8, &[(-0.06, 0.026, 0.026), (0.06, 0.026, 0.026)]), Mat4::IDENTITY, 0.003, GRIP);
    for y in [0.25, 0.39] {
        f.lit(Solid::loft(8, &[(y, 0.036 + (y - 0.25) * 0.05, 0.036 + (y - 0.25) * 0.05), (y + 0.035, 0.038 + (y - 0.25) * 0.05, 0.038 + (y - 0.25) * 0.05)]), Mat4::IDENTITY, 0.004, IRON);
    }
}

fn sabre(f: &mut Forge) {
    f.lit(Solid::loft(7, &[(-0.075, 0.015, 0.017), (0.055, 0.013, 0.016)]), Mat4::IDENTITY, 0.004, GRIP);
    f.lit(Solid::gem(6, 0.020, 0.018, 0.018), at(0.0, -0.088, 0.0), 0.003, BRASS);
    f.lit(Solid::block(vec3(0.020, 0.008, 0.058), vec2(0.8, 0.8)), at(0.0, 0.064, 0.0), 0.004, BRASS);
    f.lit(Solid::arc(0.076, 0.010, 0.018, 9, 0.0, TAU * 0.5), at(0.0, -0.010, 0.018) * turn(0.0, -90.0, 0.0) * turn(0.0, 0.0, -90.0), 0.003, BRASS);
    // The cutting side faces +X of the outline, away from the knuckles once turned.
    let blade = Solid::blade(&[
        (0.0, -0.016, 0.018, 0.0055),
        (0.25, -0.020, 0.016, 0.005),
        (0.357, -0.029, 0.009, 0.0047),
        (0.365, -0.021, 0.008, 0.0047),
        (0.372, -0.030, 0.008, 0.0047),
        (0.50, -0.040, -0.002, 0.0045),
        (0.56, -0.050, -0.013, 0.0044),
        (0.568, -0.042, -0.015, 0.0043),
        (0.578, -0.053, -0.016, 0.0043),
        (0.68, -0.070, -0.034, 0.004),
        (0.80, -0.100, -0.092, 0.002),
    ]);
    f.lit(blade, at(0.0, 0.070, 0.0) * turn(0.0, 90.0, 0.0), 0.002, STEEL);
}

/// Flintlock. Grip at the origin, barrel along +Z.
fn pistol(f: &mut Forge) {
    f.lit(Solid::block(vec3(0.014, 0.056, 0.020), vec2(0.9, 0.95)), at(0.0, -0.022, -0.010) * turn(-24.0, 0.0, 0.0), 0.007, WOOD);
    f.lit(Solid::gem(6, 0.024, 0.018, 0.018), at(0.0, -0.078, -0.036), 0.004, BRASS);
    f.lit(Solid::block(vec3(0.015, 0.018, 0.115), vec2(0.8, 0.95)), at(0.0, 0.034, 0.080), 0.006, WOOD);
    f.lit(Solid::loft(8, &[(0.0, 0.016, 0.016), (0.25, 0.0125, 0.0125), (0.28, 0.019, 0.019)]), at(0.0, 0.052, 0.020) * turn(90.0, 0.0, 0.0), 0.002, IRON);
    f.lit(Solid::loft(8, &[(0.0, 0.0165, 0.0165), (0.02, 0.0165, 0.0165)]), at(0.0, 0.050, 0.190) * turn(90.0, 0.0, 0.0), 0.002, BRASS);
    f.lit(Solid::block(vec3(0.006, 0.020, 0.008), vec2(0.7, 0.6)), at(-0.016, 0.072, 0.012) * turn(-30.0, 0.0, 0.0), 0.003, IRON);
    f.lit(Solid::arc(0.022, 0.005, 0.007, 8, FRAC_PI_2, FRAC_PI_2 * 3.0), at(0.0, 0.016, 0.034) * turn(0.0, 90.0, 0.0), 0.0012, BRASS);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_weapon_points_where_the_arm_says() {
        for (key, h) in [(GUARD, 1), (COCKED, 1), (THRUST, 1), (GUARD.mirrored(), 0)] {
            let mut pose = Pose::default();
            pose.rot[3] = Quat::from_rotation_y(0.4);
            let chest = pose.rot[3];
            key.apply(&mut pose, chest, h, 1.0);
            let bone = [6, 10][h];
            let fore = pose.rot[3] * pose.rot[bone] * pose.rot[bone + 1] * pose.rot[bone + 2];
            let out = Vec3::X * if h == 0 { 1.0 } else { -1.0 };
            assert!((fore * out).dot(key.fore.normalize()) > 0.999, "{key:?}");
            assert!((fore * pose.rot[bone + 3] * Vec3::Z).dot(key.edge.normalize()) > 0.999, "{key:?}");
        }
    }

    /// A crew without a renderer, and guardians of each kind.
    fn crew(kinds: &[SpawnKind]) -> (Crew, Vec<Guardian>) {
        let model = |name| Model::parse(assets::load(&format!("raiders/{name}.bin"))).expect(name);
        let kits = CAST.iter().map(|(kind, name)| Kit { kind: *kind, mesh: SkinId::default(), model: model(name) }).collect();
        let all = kinds.iter().enumerate().map(|(k, kind)| Guardian::new(16 * (k as u32 + 1), *kind, 1, vec3(k as f32 * 2.0, 0.0, 5.0), 0.0)).collect::<Vec<_>>();
        let mut all = all;
        // On duty, so that they can be seen.
        all.iter_mut().for_each(|g| g.watch = Some(crate::world::Watch::Post(Vec3::ZERO, Vec3::X)));
        (Crew { kits, ..Default::default() }, all)
    }

    #[test]
    fn bodies_follow_and_go_and_far_ones_cost_less() {
        const DT: f32 = 1.0 / 60.0;
        let kinds = CAST.map(|c| c.0);
        let (mut c, mut all) = crew(&kinds);
        let cost = |c: &mut Crew, all: &[Guardian], player: Vec3| {
            let start = std::time::Instant::now();
            (0..600).for_each(|_| c.follow(DT, all, player, &Physics::new()));
            start.elapsed().as_secs_f32() * 1000.0 / 600.0 / all.len().max(1) as f32
        };
        let near = cost(&mut c, &all, Vec3::ZERO);
        let far = cost(&mut c, &all, Vec3::Z * 90.0);
        println!("{near:.4} ms per body and step nearby, {far:.4} ms far away");
        assert!(far < near * 0.5 && near < 0.6, "{near} and {far} ms");
        for f in &c.figures {
            let palette = f.skeleton.palette();
            assert!(palette.iter().all(|m| m.is_finite()), "{}", f.id);
            let up = f.skeleton.world(f.head).w_axis.y;
            assert!((0.6..1.8).contains(&up), "head at {up}");
        }
        all.pop();
        c.follow(DT, &all, Vec3::ZERO, &Physics::new());
        assert_eq!(c.figures.len(), 3);
    }

    #[test]
    fn every_model_can_be_read_and_stands_on_the_floor() {
        for (kind, name) in CAST {
            let m = Model::parse(assets::load(&format!("raiders/{name}.bin"))).expect(name);
            let low = m.verts.iter().map(|v| v.pos[1]).fold(f32::MAX, f32::min);
            let high = m.verts.iter().map(|v| v.pos[1]).fold(f32::MIN, f32::max);
            assert!(low.abs() < 0.03, "{name} stands at {low}");
            assert!(if person(kind) { (1.8..2.1).contains(&high) } else { (0.9..1.2).contains(&high) }, "{name} is {high} m tall");
            assert!(m.indices.len() / 3 < 10_500, "{name}: {} triangles", m.indices.len() / 3);
            assert_eq!(BONE_NAMES.iter().all(|b| m.joint(b).is_some()), person(kind), "{name}");
        }
    }
}
