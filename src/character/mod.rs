//! Kaia's skinned model, expressions, hair and secondary motion.
mod choker;
#[cfg(test)]
mod demo;
mod face;
mod look;
mod outfit;
pub use outfit::{Clothes,Outfit};
pub(crate) mod model;
pub(crate) mod skeleton;
mod spring;
mod studio;
pub(crate) use studio::Studio;
mod soft;
mod wet;

use crate::{assets, gpu::Gpu, render::Renderer, types::*};
use face::Expression;
use model::Model;
use skeleton::Skeleton;
use spring::Springs;

/// Longest step the springs take at once.
const SPRING_STEP: f32 = 1.0 / 60.0;

pub struct Kaia {
    mesh: SkinId,
    wardrobe: look::Wardrobe,
    clothes: Clothes,
    joints: Vec<String>,
    skeleton: Skeleton,
    springs: Springs,
    expression: Expression,
    wet: wet::Wet,
    head: usize,
    eyes: [Option<usize>; 2],
    look_at: Option<Vec3>,
    time: f32,
}

impl Kaia {
    pub fn new(gpu: &Gpu, r: &mut Renderer) -> Self {
        let model = dressed(Clothes::MODEL).unwrap_or_else(|| {
            log::error!("No character file");
            Model::default()
        });
        let mut wardrobe = look::Wardrobe::default();
        // Keeps its place, so that changing clothes never adds resources.
        wardrobe.material(gpu, r, "garment");
        wardrobe.material(gpu, r, "choker");
        let parts = model.parts.iter().map(|p| Part { start: p.start, count: p.count, mat: wardrobe.material(gpu, r, &p.material) }).collect();
        let (skeleton, springs, expression) = (Skeleton::new(&model), Springs::new(&model), Expression::new(&model.morphs));
        let wet = wet::Wet::new(&model);
        let (head, eyes) = (model.joint("head").unwrap_or(0), [model.joint("leftEye"), model.joint("rightEye")]);
        let mesh = r.add_skinned(gpu, &SkinnedMeshData {
            verts: model.verts,
            indices: model.indices,
            parts,
            morphs: model.morphs,
            joints: model.joints.len(),
        });
        let joints = model.joints.into_iter().map(|j| j.name).collect();
        Self { mesh, wardrobe, clothes: Clothes::MODEL, joints, skeleton, springs, expression, wet, head, eyes, look_at: None, time: 0.0 }
    }

    /// Keep the current expression, springs, pose, equipment and wetness.
    /// Read from the original bind pose every time so offsets cannot accumulate.
    /// `true` when some joints have changed places, so that nobody compares her with the pose before.
    pub fn wear(&mut self,gpu:&Gpu,r:&mut Renderer,clothes:Clothes)->bool {
        if clothes==self.clothes{return false;}
        let Some(m)=dressed(clothes) else {
            log::error!("Invalid fitting for {:?}",clothes);
            return false;
        };
        self.wardrobe.change(gpu,r,self.clothes.outfit,clothes.outfit);
        self.wet.fit(&m);
        let rebuilt=!self.skeleton.fits(&m);
        if rebuilt {
            // A coat brings its own strands. Hair settles along with them.
            self.skeleton.refit(&m);
            let soft=self.springs.soft;
            self.springs=Springs::new(&m);
            self.springs.soft=soft;
            self.joints=m.joints.iter().map(|j|j.name.clone()).collect();
        } else {
            self.springs.dress(&m);
        }
        let parts=m.parts.iter().filter(|p|p.count!=0).map(|p|Part{
            start:p.start,count:p.count,mat:self.wardrobe.material(gpu,r,&p.material)
        }).collect();
        r.replace_skin(gpu,self.mesh,&SkinnedMeshData {
            verts:m.verts, indices:m.indices, parts, morphs:m.morphs, joints:m.joints.len(),
        });
        self.clothes=clothes;
        rebuilt
    }

    /// `pos` = feet. Applies the pose, advances secondary physics and prepares the palette.
    pub fn update(&mut self, dt: f32, pos: Vec3, rot: Quat, pose: &Pose, face: &Face, wind: Vec3) {
        self.time += dt;
        self.skeleton.pose(pos, rot, pose);
        // The eyes are leaf joints. Aim from this frame's head, including
        // head turns, instead of following the previous frame by one tick.
        let look = self.look_at.map(|p| self.skeleton.rot(self.head).inverse() * (p - self.eye_level()));
        self.expression.update(dt, face, look);
        for (joint, eyes) in self.eyes.into_iter().zip(self.expression.gaze()) {
            let Some(joint) = joint else { continue };
            let (centre, parent) = self.skeleton.follow(joint);
            self.skeleton.set(joint, centre, parent * Quat::from_rotation_y(eyes.x) * Quat::from_rotation_x(-eyes.y));
        }
        if dt <= 0.0 {
            return;
        }
        let steps = (dt / SPRING_STEP).round().clamp(1.0, 6.0);
        for _ in 0..steps as u32 {
            self.springs.step(dt / steps, &mut self.skeleton, (pos, rot), wind * gust(self.time), self.wet.hair());
        }
    }

    /// Whether the soft parts of her body move on their own. Hair, cloth and gear always do.
    pub fn soft_body(&mut self, on: bool) {
        self.springs.soft = on;
    }

    /// World point her eyes follow; `None` lets them wander.
    pub fn look_at(&mut self, point: Option<Vec3>) {
        self.look_at = point;
    }

    /// Run after posing so a foot entering the water wets only its own boot.
    pub fn water(&mut self, dt: f32, wind: Vec3, contact: Option<impl Fn(Vec3) -> f32>) -> Option<Vec3> {
        let contact = contact.as_ref();
        self.expression.spray(dt, contact.map_or(0.0, |sample| sample(self.eye_level())));
        self.wet.update(dt, &self.skeleton, wind.length(), contact);
        self.wet.drip(&self.skeleton, self.time, dt)
            .filter(|&p| contact.is_none_or(|sample| sample(p) < 0.1))
    }

    /// Keeps hair and cloth out of the stone while she hangs by her hands or climbs.
    pub fn hang_at(&mut self, i: &AnimInput, rot: Quat) {
        use MoveState::*;
        let climbs = matches!(i.state, LedgeHang | LedgeShimmy | LedgeClimb | LedgeSlip | WallClimb);
        let above = if i.state == WallClimb { 9.0 } else { 0.0 };
        let wall = i.hands.map(|h| spring::Wall { edge: (h[0] + h[1]) * 0.5 + Vec3::Y * above, out: rot * Vec3::NEG_Z });
        self.springs.wall = wall.or(self.springs.wall).filter(|_| climbs);
    }

    /// The lounger she lies on holds her hair, too: where it stands.
    pub fn rest_on(&mut self, seat: Option<(Vec3, Quat, bool)>) {
        self.springs.seat = seat.map(|(at, rot, bed)| spring::Couch { at, rot, bed });
    }

    /// Teleport or checkpoint: resets physics without whiplash.
    pub fn reset_physics(&mut self) {
        self.springs.reset();
        self.expression.reset();
        self.wet.reset();
        self.time = 0.0;
    }

    /// World matrix of a bone (`BONE_NAMES`), for weapons and effects.
    ///
    /// Also takes any other joint of the model, such as `leftEye` or `rightHolster`. Unknown names give the head.
    pub fn bone(&self, name: &str) -> Mat4 {
        self.skeleton.world(self.joints.iter().position(|j| j == name).unwrap_or(self.head))
    }

    pub fn draw(&self, flash: f32) -> SkinnedDraw {
        SkinnedDraw {
            atlas: vec4(1., 1., 0., 0.),
            mesh: self.mesh,
            palette: self.skeleton.palette(),
            morphs: self.expression.weights.clone(),
            head_fwd: self.skeleton.rot(self.head) * Vec3::Z,
            flash,
            dissolve: 0.0,
            wet: self.wet.draw(),
        }
    }

    fn eye_level(&self) -> Vec3 {
        self.skeleton.world(self.head).transform_point3(vec3(0.0, 0.065, 0.05))
    }
}

/// Her model in these clothes, ready to move.
fn dressed(clothes: Clothes) -> Option<Model> {
    let mut m = Model::parse(assets::load("kaia/kaia.bin")).map_err(|e| log::error!("{e}")).ok()?;
    clothes.apply(&mut m)?;
    soft::soften(&mut m, clothes.outfit);
    Some(m)
}

/// Slow, never repeating swell between 0.35 and 1.
fn gust(t: f32) -> f32 {
    0.675 + 0.2 * (t * 1.3).sin() + 0.125 * (t * 3.1 + 1.0).sin()
}
