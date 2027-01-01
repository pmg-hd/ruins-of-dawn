//! Mobile parts are sampled once by pose for drawing and collision.
//! The inlaid indicators on their fixed backings are visual only.
use super::*;
#[derive(Default)]
pub struct Molds {
    pub(super) gauges: gauges::Gauges,
    pub(super) bell: bell::Hammer,
    pub(super) raised: raised::Line,
    pub(super) glass: foundry::Glass,
    pub(super) dial: dial::Stack,
    pub(super) vents: vents::Steam,
    pub(super) sky: skyline::Return,
}

#[derive(Default, Clone, Copy)]
pub(super) struct Solid {
    pub model: usize,
    pub col: usize,
}
pub(super) fn moving(b: &mut Builder, m: Model) -> Solid {
    let mut hull = Buf::default();
    for g in m.values() {
        hull.append(g, Mat4::IDENTITY);
    }
    Solid {
        col: b.mesh_hull(&hull, Surface::Stone),
        model: b.model(m),
    }
}
impl Molds {
    fn physical(&self, k: &Kiln, t: f32, f: &Keys, mut put: impl FnMut(Solid, Vec3, Quat)) {
        let id = Quat::IDENTITY;
        for (i, s) in self.vents.caps.iter().enumerate() {
            put(*s, vents::cap(t, i), id)
        }
        for (j, h) in self.dial.discs.iter().enumerate() {
            put(*h, cycles::brake_pos(k, f, j), id)
        }
        for (i, s) in self.bell.arms.iter().enumerate() {
            let (p, q) = bell::tilt(k, f, i);
            put(*s, p, q);
        }
        put(self.raised.rib, raised::cradle(k, f), id);
        put(self.glass.chute, foundry::spout(k, f), id);
        // The car leaves on a scripted passage. Its fixed brake at the
        // station supports the player's capsule while the camera travels.
    }
    pub(crate) fn collision(
        &self,
        k: &Kiln,
        t: f32,
        f: &Keys,
        mut put: impl FnMut(usize, Vec3, Quat),
    ) {
        self.physical(k, t, f, |piece, p, r| put(piece.col, p, r));
    }
    pub(crate) fn pose(&self, k: &Kiln, t: f32, f: &Keys, mut put: impl FnMut(usize, Vec3, Quat)) {
        self.physical(k, t, f, |piece, p, r| put(piece.model, p, r));
        self.gauges.draw(k, t, f, &mut put);
        self.bell.draw(k, f, &mut put);
        self.raised.draw(k, t, f, &mut put);
        self.glass.draw(k, t, f, &mut put);
        self.dial.draw(k, f, &mut put);
        self.vents.draw(t, &mut put);
        self.sky.draw(k, t, f, &mut put);
        let marker = self.gauges.selected;
        if let Some((p, remain)) = k.bad {
            put(
                marker,
                p + Y * (1.754 + remain),
                Quat::from_rotation_z(0.716),
            );
        }
    }
}
