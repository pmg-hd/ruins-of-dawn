//! Types shared by every module. Metres, Y up, right-handed.
//! yaw = 0 faces +Z; direction = (sin yaw, 0, cos yaw).
pub use glam::{Mat4, Quat, Vec2, Vec3, Vec4, vec2, vec3, vec4};
use bytemuck::{Pod, Zeroable};

pub fn yaw_dir(yaw: f32) -> Vec3 { vec3(yaw.sin(), 0.0, yaw.cos()) }
pub fn dir_yaw(d: Vec3) -> f32 { d.x.atan2(d.z) }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)] pub struct TexId(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)] pub struct MatId(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)] pub struct MeshId(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)] pub struct SkinId(pub u32);

// ---------- Geometry ----------
#[repr(C)] #[derive(Clone, Copy, Pod, Zeroable, Debug, Default)]
pub struct Vertex {
    pub pos: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
    /// RGB = tint (sRGB), A = wind weight (0 = rigid, 255 = tip).
    pub color: [u8; 4],
}
#[repr(C)] #[derive(Clone, Copy, Pod, Zeroable, Debug, Default)]
pub struct SkinVertex {
    pub pos: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
    pub joints: [u16; 4],
    pub weights: [f32; 4],
    /// Smoothed normal for the outline in xyz; w = thickness 0..1.
    pub outline: [f32; 4],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Shading { #[default] Toon, Skin, Face, Hair, Eye, Foliage, Water, Unlit, Outfit, Mirror, Masonry, Bronze, Timber, Rime, Glaze, Ore, Ashlar, Slate, Basalt, Obsidian, Magma, Tufa, Inlay, Alabaster, Weave, /// Moves with the wind, see `world::level::cloth`.
    Cloth, /// Turned clay, wicker and fruit: what `world::level::wares` paints with the colours of its vertices.
    Ware }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Alpha { #[default] Opaque, Cutout, Blend }
#[derive(Clone, Debug)]
pub struct TextureData { pub w: u32, pub h: u32, pub rgba: Vec<u8>, pub srgb: bool, pub repeat: bool }
#[derive(Clone, Debug)]
pub struct Material {
    pub base: Option<TexId>,
    pub emissive_tex: Option<TexId>,
    pub color: Vec4,
    pub shade: Vec3,
    pub emissive: Vec3,
    pub shading: Shading,
    pub alpha: Alpha,
    pub double_sided: bool,
    /// Thickness in metres at 1 m distance; 0 = no outline.
    pub outline: f32,
    pub outline_color: Vec3,
    /// Seen from close by, it shows through the hair in front of it.
    pub through_hair: bool,
}
impl Default for Material {
    fn default() -> Self {
        Self { base: None, emissive_tex: None, color: Vec4::ONE, shade: vec3(0.62, 0.66, 0.85), emissive: Vec3::ZERO,
            shading: Shading::Toon, alpha: Alpha::Opaque, double_sided: false, outline: 0.0, outline_color: vec3(0.12, 0.1, 0.2), through_hair: false }
    }
}
#[derive(Clone, Debug)] pub struct Part { pub start: u32, pub count: u32, pub mat: MatId }
#[derive(Clone, Debug, Default)] pub struct MeshData { pub verts: Vec<Vertex>, pub indices: Vec<u32>, pub parts: Vec<Part> }
/// Sparse deltas of one facial expression.
#[derive(Clone, Debug, Default)] pub struct Morph { pub name: String, pub deltas: Vec<(u32, [f32; 3], [f32; 3])> }
#[derive(Clone, Debug, Default)]
pub struct SkinnedMeshData { pub verts: Vec<SkinVertex>, pub indices: Vec<u32>, pub parts: Vec<Part>, pub morphs: Vec<Morph>, pub joints: usize }

// ---------- What the simulation hands to the renderer every frame ----------
#[derive(Clone, Copy, Debug)]
pub struct Camera { pub eye: Vec3, pub target: Vec3, pub fov_y: f32, pub near: f32, pub far: f32 }
impl Default for Camera { fn default() -> Self { Self { eye: vec3(0.0, 2.0, -5.0), target: Vec3::Y, fov_y: 0.9, near: 0.1, far: 600.0 } } }
#[derive(Clone, Copy, Debug)]
pub struct Draw { pub mesh: MeshId, pub xf: Mat4, pub tint: Vec4, /// 0..1: white flash when damaged.
    pub flash: f32, /// 0..1: dissolves into particles. With a negative flash it only gets thinner, and below -1 it still casts its whole shadow.
    pub dissolve: f32 }
impl Draw { pub fn new(mesh: MeshId, xf: Mat4) -> Self { Self { mesh, xf, tint: Vec4::ONE, flash: 0.0, dissolve: 0.0 } } }
pub const WET_BANDS: usize = 32;
/// Wetness along the limbs, torso and hair, sampled in the bind pose.
pub type Moisture = [[f32; 4]; WET_BANDS];
#[derive(Clone, Debug)]
pub struct SkinnedDraw { /// UV scale and offset in a shared atlas.
    pub atlas: Vec4, pub mesh: SkinId, /// joint_world * inverse_bind, in world space.
    pub palette: Vec<Mat4>, pub morphs: Vec<f32>, /// Direction the face points at (face shading).
    pub head_fwd: Vec3, pub flash: f32, /// 0..1: fades away.
    pub dissolve: f32, pub wet: Option<Box<Moisture>> }
#[derive(Clone, Copy, Debug)] pub struct PointLight { pub pos: Vec3, pub color: Vec3, pub radius: f32 }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub enum Sprite { Soft, Spark, Ring, Leaf, Smoke, Star, Beam }
#[derive(Clone, Copy, Debug)]
pub struct Particle { pub pos: Vec3, pub size: f32, pub rot: f32, pub color: Vec4, pub sprite: Sprite, pub additive: bool,
    /// Non-zero: the quad stretches from `pos` to `pos + stretch`.
    pub stretch: Vec3 }
#[derive(Clone, Copy, Debug)]
pub struct Environment { pub sun_dir: Vec3, pub sun_color: Vec3, pub ambient: Vec3, pub sky_top: Vec3, pub sky_horizon: Vec3,
    pub fog_color: Vec3, pub fog_density: f32, /// 0 = outdoors, 1 = indoors without sky.
    pub indoor: f32, /// The level it belongs to.
    pub chapter: crate::chapter::Chapter }
impl Default for Environment {
    fn default() -> Self { Self { sun_dir: vec3(-0.45, -0.75, 0.48), sun_color: vec3(1.0, 0.95, 0.84), ambient: vec3(0.56, 0.64, 0.82),
        sky_top: vec3(0.16, 0.45, 0.86), sky_horizon: vec3(0.74, 0.9, 0.98), fog_color: vec3(0.7, 0.86, 0.95), fog_density: 0.0045, indoor: 0.0, chapter: Default::default() } }
}
/// UI in virtual pixels: fixed height 720, width follows the aspect. (0,0) is top-left.
#[repr(C)] #[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct UiVertex { pub pos: [f32; 2], pub uv: [f32; 2], pub color: [u8; 4] }
#[derive(Clone, Copy, Debug)] pub struct UiBatch { pub tex: Option<TexId>, pub start: u32, pub count: u32 }
#[derive(Clone, Debug, Default)] pub struct UiFrame { pub verts: Vec<UiVertex>, pub batches: Vec<UiBatch> }
/// The active silvered face. Local -Z faces the viewer. Its UV square
/// runs from (-radius, radius) to (radius, -radius) in local XY.
#[derive(Clone, Copy, Debug)]
pub struct Mirror { pub center: Vec3, pub rotation: Quat, pub radius: f32 }
#[derive(Clone, Debug, Default)]
pub struct Frame { /// Camera submersion and speed of a nearby swimmer, in metres per second.
    /// XZ centre and half-length vector of a moving hull. Zero in still water.
    pub wake: Vec4,
    pub immersion: f32,
    pub swim_speed: f32,
    pub time: f32,
    pub camera: Camera,
    /// Of the camera around its view, in radians: clockwise as seen from behind it.
    pub roll: f32,
    pub mirror: Option<Mirror>,
    /// High water mark and current water level for porous stone.
    pub waterline: Option<(f32, f32, Vec4)>,
    pub env: Environment,
    pub draws: Vec<Draw>,
    pub skinned: Vec<SkinnedDraw>,
    /// Lamps and fires that belong to the place.
    pub lamps: Vec<PointLight>,
    /// Light that comes and goes: shots, charged weapons, glowing hearts.
    pub lights: Vec<PointLight>,
    pub particles: Vec<Particle>,
    pub ui: UiFrame,
    /// 0..1: red vignette / slow motion.
    pub hurt: f32,
    pub slowmo: f32,
    /// 0..1: fade to black.
    pub fade: f32,
    /// Lets the grass bend around her.
    pub player_pos: Vec3,
    pub air: crate::world::weather::Air,
    pub torch: Option<Torch>,
}
/// Her flashlight: a cone of light from `pos` along `dir`.
#[derive(Clone, Copy, Debug)]
pub struct Torch { pub pos: Vec3, pub dir: Vec3 }
impl Torch {
    /// How far it still shows anything, in metres, and the cosine at the edge of its cone.
    pub const REACH: f32 = 26.0;
    pub const EDGE: f32 = 0.885;
    /// Whether a place lies well inside the cone.
    pub fn lights(&self, p: Vec3, radius: f32) -> bool {
        let d = p - self.pos;
        let gap = d.length();
        gap < Self::REACH * 0.85 && (gap < radius + 0.6 || d.dot(self.dir) / gap > Self::EDGE.max(1.0 - radius * radius / (gap * gap)).min(0.985))
    }
}

// ---------- Input ----------
#[derive(Clone, Copy, Debug, Default)] pub struct Btn { pub held: bool, pub pressed: bool, pub released: bool }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)] pub enum Device { #[default] KeyboardMouse, Gamepad, Touch }
#[derive(Clone, Debug, Default)]
pub struct Input { /// x right, y forward; length 0..1.
    pub mv: Vec2, /// Radians this frame; x right, y up.
    pub look: Vec2, pub jump: Btn, pub interact: Btn, pub grapple: Btn, pub dodge: Btn, pub fire: Btn, pub aim: Btn, /// Fists and feet, see `combat::moves`.
    pub melee: Btn, pub kick: Btn,
    pub guard: Btn, pub slide: Btn, pub sprint: Btn,
    pub heal: Btn, pub walk: Btn, pub crouch: Btn, pub lamp: Btn, /// The first weapon, the second one, and whichever she does not hold.
    pub first: Btn, pub second: Btn, pub swap: Btn, pub pause: Btn, pub map: Btn, pub confirm: Btn, pub back: Btn, pub nav: Vec2, /// -1 or 1: the previous or next tab of a page.
    pub page: i32, /// Radians this frame that the right stick turns what a menu shows; never the camera.
    pub turn: f32, pub device: Device }
impl Input {
    /// The buttons that drive Kaia.
    fn actions(&mut self) -> [&mut Btn; 18] {
        [&mut self.jump, &mut self.interact, &mut self.grapple, &mut self.dodge, &mut self.fire, &mut self.aim, &mut self.melee, &mut self.kick, &mut self.heal,
            &mut self.guard, &mut self.slide, &mut self.sprint,
            &mut self.walk, &mut self.crouch, &mut self.lamp, &mut self.first, &mut self.second, &mut self.swap]
    }
    /// Adds the presses, releases and turning of an earlier frame that no fixed step has seen.
    pub fn carry(&mut self, old: &Input) {
        self.look += old.look;
        for (b, o) in self.actions().into_iter().zip(old.clone().actions()) { b.pressed |= o.pressed; b.released |= o.released }
    }
    /// Marks every press, release and turn as seen.
    pub fn consume(&mut self) { self.look = Vec2::ZERO; for b in self.actions() { b.pressed = false; b.released = false } }
}

// ---------- Movement and animation ----------
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SprintMode { #[default] Hold, Toggle, Off }

/// How much the camera feels like one that somebody carries behind her.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CameraMotion { Off, Subtle, #[default] Full }
impl CameraMotion {
    pub fn amount(self) -> f32 { match self { Self::Off => 0.0, Self::Subtle => 0.45, Self::Full => 1.0 } }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum MoveState {
    #[default]
    Ground,
    Jump,
    Fall,
    Land,
    HardLand,
    Dodge,
    Slide,
    Guard,
    /// Tucked in behind something, or leaning out of it to shoot.
    Cover,
    /// On a lounger; `AnimInput::combo` tells what she does there.
    Lounge,
    AirKick,
    LedgeHang,
    LedgeShimmy,
    LedgeClimb,
    LedgeSlip,
    WallClimb,
    PoleSwing,
    Swim,
    GrappleSwing,
    Push,
    Interact,
    Melee,
    /// Pulls at something with the hook; `AnimInput::combo` tells which part of it.
    Haul,
    Hurt,
    Dead,
    Victory,
}
#[derive(Clone, Debug)]
pub struct AnimInput {
    /// World displacement supplied by the supporting surface during this tick.
    pub support_delta: Vec3,
    /// Depth of the treads of the stairs she walks on, 0 elsewhere.
    pub tread: f32,
    pub state: MoveState, /// Seconds since the state started.
    pub t: f32, /// Planar m/s.
    pub speed: f32, /// Velocity in body axes: x right, y forward.
    pub local_vel: Vec2, pub vy: f32, /// Point the pistols aim at.
    pub aim: Option<Vec3>, /// World space: [left, right].
    pub hands: Option<[Vec3; 2]>, pub feet: Option<[Vec3; 2]>, /// Combo hit index.
    pub combo: u8, /// How much faster than usual a blow goes, 1 = normal.
    pub pace: f32, /// -1..1: direction while moving along a ledge.
    pub shimmy: f32, /// Lean when turning or swinging, in radians.
    pub lean: f32, /// Where the head looks.
    pub look_at: Option<Vec3>, pub fired: bool, pub hp: f32 }
impl Default for AnimInput {
    fn default() -> Self { Self { support_delta: Vec3::ZERO, tread: 0.0, state: MoveState::Ground, t: 0.0, speed: 0.0, local_vel: Vec2::ZERO, vy: 0.0, aim: None, hands: None, feet: None,
        combo: 0, pace: 1.0, shimmy: 0.0, lean: 0.0, look_at: None, fired: false, hp: 1.0 } }
}
pub const BONES: usize = 52;
/// Humanoid bone order (VRM names) used by `Pose::rot`.
pub const BONE_NAMES: [&str; BONES] = ["hips", "spine", "chest", "upperChest", "neck", "head",
    "leftShoulder", "leftUpperArm", "leftLowerArm", "leftHand", "rightShoulder", "rightUpperArm", "rightLowerArm", "rightHand",
    "leftUpperLeg", "leftLowerLeg", "leftFoot", "leftToes", "rightUpperLeg", "rightLowerLeg", "rightFoot", "rightToes",
    "leftThumbProximal", "leftThumbIntermediate", "leftThumbDistal", "leftIndexProximal", "leftIndexIntermediate", "leftIndexDistal",
    "leftMiddleProximal", "leftMiddleIntermediate", "leftMiddleDistal", "leftRingProximal", "leftRingIntermediate", "leftRingDistal",
    "leftLittleProximal", "leftLittleIntermediate", "leftLittleDistal",
    "rightThumbProximal", "rightThumbIntermediate", "rightThumbDistal", "rightIndexProximal", "rightIndexIntermediate", "rightIndexDistal",
    "rightMiddleProximal", "rightMiddleIntermediate", "rightMiddleDistal", "rightRingProximal", "rightRingIntermediate", "rightRingDistal",
    "rightLittleProximal", "rightLittleIntermediate", "rightLittleDistal"];
/// Normalised pose: identity = T-pose facing +Z with world-aligned axes, for any skeleton.
#[derive(Clone, Debug)] pub struct Pose { /// Hips offset from rest, in metres.
    pub hips: Vec3, pub rot: [Quat; BONES] }
impl Default for Pose { fn default() -> Self { Self { hips: Vec3::ZERO, rot: [Quat::IDENTITY; BONES] } } }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Face {
    pub blink: f32,
    /// Positive closes her left eye, negative her right.
    pub wink: f32,
    pub joy: f32, pub angry: f32, pub sorrow: f32, pub surprised: f32, pub fun: f32, pub thoughtful: f32,
    pub mouth_a: f32, pub mouth_i: f32, pub mouth_u: f32, pub mouth_e: f32, pub mouth_o: f32,
}

/// What the world and its creatures can notice of Kaia.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Presence { pub pos: Vec3, pub vel: Vec3, pub crouching: bool }

/// What a blow of hers does to whoever takes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Strike { /// The head snaps back.
    Head, /// Folds over.
    Belly, /// Swept off the feet.
    Legs, /// Up into the air.
    Launch, /// Turns round and sees stars.
    Spin, /// Flies back, into others and off ledges.
    Shove, /// Goes through a shield.
    Break, /// Nails it to the floor.
    Slam }

// ---------- Events: any system emits them, another consumes them ----------
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sfx { StepGrass, StepStone, Jump, Land, HardLand, LedgeGrab, Climb, Slip, Dodge, Shot, ShotHit, MeleeSwing, MeleeHit, Grapple, GrappleRelease,
    Hurt, Death, Heal, EnemyAlert, EnemyShot, EnemyStep, EnemyHit, EnemyDie, BossRoar, BossSlam, Lever, PlateDown, BlockPush, DoorOpen, Gem, Relic,
    Checkpoint, UiMove, UiAccept, UiBack, DialogueTick, /// Wings of birds that take off.
    Flutter, /// Someone moves through high grass.
    Rustle, /// Clockwork of a lever that does not last.
    Tick, /// Points of steel out of the floor.
    Spikes, /// Smugglers: they find her, get hurt, and are beaten.
    ManAlert, ManHurt, ManDown, Gunshot, Bark, Growl, Yelp, /// A load of lead at once.
    Blunderbuss, Bell, /// The swallow that shows the way.
    Chirp, /// Paint against a wall, or a hat.
    Splat, /// A dummy jumps up.
    Spring, /// Clay breaks.
    Shatter, /// Planks and wicker give way.
    Splinter, /// Glass and bronze tubes in the wind.
    Chime, /// The hook finds its hold in metal.
    HookBite, /// A loose plate claps on its rivets.
    PlateRattle, /// It bends under a pull.
    PlateBend, /// It comes off.
    PlateTear, /// It hits the floor: heavy ones and small ones.
    PlateFall, PlateClank }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)] pub enum Music { #[default] None, Title, Explore, Temple, Combat, Boss, Victory }
#[derive(Clone, Debug)]
pub enum Event { Sfx(Sfx, Vec3), Shake(f32), Rumble(f32, f32), Burst(Burst, Vec3, Vec3), HurtPlayer { amount: f32, from: Vec3, melee: Option<u32> },
    HitEnemy { id: u32, amount: f32, at: Vec3, dir: Vec3 }, EnemyDied(u32), Checkpoint(u32), Trigger(u32),
    /// Comes before the `HitEnemy` of a fist or a foot and tells how it lands.
    Struck(u32, Strike),
    /// Something worth keeping changed, or she is back at a checkpoint she knew already: saves the run without any fuss.
    Progress(u32),
    /// i18n keys, see `crate::i18n`.
    Say(&'static str), Hint(&'static str), /// Takes back a hint that has become pointless, on screen or still waiting.
    Unhint(&'static str),
    Pickup(Pickup), SlowMo(f32), /// The picture all but stands still for a few frames, in real seconds: the weight of a blow.
    HitStop(f32), RelicTaken,
    /// A guardian has struck without hitting her: from where, which way (zero is all around) and how far. Whatever gives way breaks.
    Swing { from: Vec3, way: Vec3, reach: f32 },
    /// Something loose knocks against something, as loud and as high as it is fast and small. Nobody takes notice of it.
    Clatter { sound: Sfx, at: Vec3, gain: f32, pitch: f32 } }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum Burst { Dust, Splash, Drip, Muzzle, Impact, Slash, Magic, Explosion, Leaves, Heal, Sparkle, /// Stuffing of a dummy.
    Straw, /// Of one of the `PAINTS`.
    Paint(u8), /// Left in the air by the swallow.
    Glint, /// Dust of fired clay.
    Shards, /// Chips of wood and straw.
    Chips, /// Bolts that fly out of a plate.
    Rivets, /// Hot breath out of a gap.
    Steam }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum Pickup { Gem, Medkit, Secret, /// Loads for the blunderbuss.
    Loads, Blunderbuss }
/// What Kaia shoots with. The twin pistols never run out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)] pub enum Weapon { #[default] Pistols, Blunderbuss }
/// Her weapons besides the pistols, and which one she uses.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Arsenal { pub weapon: Weapon, /// She has won the blunderbuss.
    pub blunderbuss: bool, pub loads: u32 }
impl Arsenal {
    pub const MOST: u32 = 12;
    /// Loads that come with the weapon itself.
    pub const FIRST: u32 = 8;
    pub fn won(loads: u32) -> Self { Self { weapon: Weapon::Pistols, blunderbuss: true, loads } }
    pub fn fill(&mut self, loads: u32) { self.loads = (self.loads + loads).min(Self::MOST) }
}
/// What combat and camera need from each enemy.
#[derive(Clone, Copy, Debug)] pub struct Target { pub id: u32, pub pos: Vec3, pub radius: f32, pub hp: f32, pub boss: bool }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_press_waits_for_a_step() {
        let tap = Btn { held: true, pressed: true, released: false };
        let mut frame = Input::default();
        frame.look = Vec2::X;
        frame.carry(&Input { jump: tap, look: Vec2::X, ..Default::default() });
        assert!(frame.jump.pressed && !frame.jump.held && !frame.fire.pressed && frame.look.x == 2.0);
        frame.consume();
        assert!(!frame.jump.pressed && frame.look == Vec2::ZERO);
    }
}
