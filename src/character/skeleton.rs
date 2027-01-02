//! World transforms of the rig. Rest rotations are the identity, so a normalised pose applies as is.
use super::model::Model;
use crate::types::*;

pub struct Skeleton {
    parent: Vec<Option<usize>>,
    rest: Vec<Vec3>,
    /// Pose rotation that drives each joint, if any.
    bone: Vec<Option<usize>>,
    /// Extra local rotation, for joints outside `BONE_NAMES` (eyes).
    pub local: Vec<Quat>,
    pos: Vec<Vec3>,
    rot: Vec<Quat>,
}

impl Skeleton {
    pub fn new(model: &Model) -> Self {
        let n = model.joints.len();
        Self {
            parent: model.joints.iter().map(|j| j.parent).collect(),
            rest: model.joints.iter().map(|j| j.pos).collect(),
            bone: model.joints.iter().map(|j| BONE_NAMES.iter().position(|b| *b == j.name)).collect(),
            local: vec![Quat::IDENTITY; n],
            pos: model.joints.iter().map(|j| j.pos).collect(),
            rot: vec![Quat::IDENTITY; n],
        }
    }

    /// Takes over the joints of a garment. Those she has keep their place, new ones hang from them.
    pub fn refit(&mut self, model: &Model) {
        let old = std::mem::replace(self, Self::new(model));
        let kept = old.pos.len().min(self.pos.len());
        self.local[..kept].copy_from_slice(&old.local[..kept]);
        self.pos[..kept].copy_from_slice(&old.pos[..kept]);
        self.rot[..kept].copy_from_slice(&old.rot[..kept]);
        for i in kept..self.pos.len() {
            let (at, frame) = self.follow(i);
            self.set(i, at, frame);
        }
    }

    pub fn pose(&mut self, pos: Vec3, rot: Quat, pose: &Pose) {
        for i in 0..self.rest.len() {
            let local = self.bone[i].map_or(self.local[i], |b| pose.rot[b]);
            let (at, frame) = match self.parent[i] {
                Some(_) => self.follow(i),
                None => (pos + rot * (self.rest[i] + pose.hips), rot),
            };
            self.set(i, at, (frame * local).normalize());
        }
    }

    /// Position of joint `i` and rotation of its parent, both from the parent's current transform.
    pub fn follow(&self, i: usize) -> (Vec3, Quat) {
        match self.parent[i] {
            Some(p) => (self.point(p, self.rest[i]), self.rot[p]),
            None => (self.pos[i], self.rot[i]),
        }
    }

    pub fn set(&mut self, i: usize, pos: Vec3, rot: Quat) {
        self.pos[i] = pos;
        self.rot[i] = rot;
    }

    /// Current position of a point that at rest is at `rest` and moves with joint `i`.
    pub fn point(&self, i: usize, rest: Vec3) -> Vec3 {
        self.pos[i] + self.rot[i] * (rest - self.rest[i])
    }

    pub fn parent(&self, i: usize) -> Option<usize> {
        self.parent[i]
    }

    pub fn rest(&self, i: usize) -> Vec3 {
        self.rest[i]
    }

    pub fn rot(&self, i: usize) -> Quat {
        self.rot[i]
    }

    pub fn world(&self, i: usize) -> Mat4 {
        Mat4::from_rotation_translation(self.rot[i], self.pos[i])
    }

    /// Skinning matrices: world transform times inverse bind.
    pub fn palette(&self) -> Vec<Mat4> {
        (0..self.rest.len()).map(|i| Mat4::from_rotation_translation(self.rot[i], self.point(i, Vec3::ZERO))).collect()
    }
}
