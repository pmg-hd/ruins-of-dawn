//! World transforms of the rig. Rest rotations are the identity, so a normalised pose applies as is.
use super::model::Model;
use crate::types::*;
use glam::Mat3;

pub struct Skeleton {
    parent: Vec<Option<usize>>,
    rest: Vec<Vec3>,
    /// Pose rotation that drives each joint, if any.
    bone: Vec<Option<usize>>,
    /// Extra local rotation, for joints outside `BONE_NAMES` (eyes).
    pub local: Vec<Quat>,
    pos: Vec<Vec3>,
    rot: Vec<Quat>,
    /// What hangs from a joint draws in towards this direction at rest, by this share.
    thin: Vec<(Vec3, f32)>,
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
            thin: vec![(Vec3::Y, 0.0); n],
        }
    }

    fn joint(&self, i: usize) -> (Option<usize>, Vec3) {
        (self.parent[i], self.rest[i])
    }

    /// Whether `model` hangs from these same joints.
    pub fn fits(&self, model: &Model) -> bool {
        model.joints.len() == self.rest.len() && model.joints.iter().enumerate().all(|(i, j)| (j.parent, j.pos) == self.joint(i))
    }

    /// Takes over the joints of a garment. Those she has keep their place, new ones hang from them.
    pub fn refit(&mut self, model: &Model) {
        let old = std::mem::replace(self, Self::new(model));
        // Strands of two garments share nothing but their number.
        let kept = (0..old.pos.len().min(self.pos.len())).take_while(|&i| old.joint(i) == self.joint(i)).count();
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

    /// Wet locks cling together: `share` of the distance from the line along `dir` through joint `i` goes, in what is drawn.
    pub fn draw_in(&mut self, i: usize, dir: Vec3, share: f32) {
        self.thin[i] = (dir, share);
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
        let plain = |i: usize| Mat4::from_rotation_translation(self.rot[i], self.point(i, Vec3::ZERO));
        let drawn_in = |i: usize| {
            let (dir, share) = self.thin[i];
            let along = Mat3::from_cols(dir * dir.x, dir * dir.y, dir * dir.z);
            let m = Mat3::from_quat(self.rot[i]) * (Mat3::IDENTITY * (1.0 - share) + along * share);
            Mat4::from_mat3_translation(m, self.pos[i] - m * self.rest[i])
        };
        (0..self.rest.len()).map(|i| if self.thin[i].1 > 0.0 { drawn_in(i) } else { plain(i) }).collect()
    }
}

#[test]
fn every_garment_brings_its_own_strands() {
    use super::outfit::{Clothes, Outfit};
    let bare = Model::parse(crate::assets::load("kaia/kaia.bin")).unwrap();
    let dressed = Outfit::ALL.map(|outfit| {
        let mut m = bare.clone();
        Clothes { outfit, ..Clothes::MODEL }.apply(&mut m).unwrap();
        m
    });
    for (a, from) in dressed.iter().enumerate() {
        for (b, to) in dressed.iter().enumerate() {
            let strands = from.joints.len().max(to.joints.len()) > bare.joints.len();
            let mut s = Skeleton::new(from);
            assert_eq!(s.fits(to), a == b || !strands, "{:?} to {:?}", Outfit::ALL[a], Outfit::ALL[b]);
            s.refit(to);
            assert!(s.fits(to));
            // At rest every strand starts where its own garment has it.
            assert!(to.joints.iter().enumerate().all(|(i, j)| s.pos[i].distance(j.pos) < 1e-4));
        }
    }
}
