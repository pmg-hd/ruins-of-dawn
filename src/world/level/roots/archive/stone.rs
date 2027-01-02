//! Masonry of the archive: large plain blocks, and walls that are laid out straight and then bent around the well.
use super::*;
use crate::world::level::shapes::Frame3;

/// A solid block between two corners with a paler course along its upper edge on the sides that are named.
pub(super) fn block(b: &mut Builder, mat: Mat, lo: Vec3, hi: Vec3) {
    b.solid(mat, lo, hi);
}
/// Course that stands out of a wall between two points at its lower edge. `out` looks away from the wall.
pub(super) fn course(b: &mut Builder, a: Vec3, c: Vec3, out: Vec3, high: f32, deep: f32, tint: Vec3) {
    let (len, mid) = (a.distance(c), (a + c) * 0.5);
    let n = (len / 2.6).ceil().max(1.) as i32;
    let f = Frame3::yaw(mid, dir_yaw(out));
    let side = f.rot * X;
    for k in 0..n {
        let t = (k as f32 + 0.5) / n as f32 - 0.5;
        let roll = terrain::hash((mid.x * 3.) as i32 + k, (mid.y * 3.) as i32, (mid.z * 3.) as i32);
        let at = mid + side * (t * len) + Y * (high * 0.5) + out * (deep * 0.5 - 0.1);
        b.show_at(Mat::Plaster, Frame3 { at, rot: f.rot }, vec3(len / n as f32 * 0.5 - 0.012, high * 0.5, deep * 0.5 + 0.1), tint * (0.93 + 0.1 * roll));
    }
}
/// Rows of steps without cheeks between two points on the middle of their first and last edge, solid down to `foot`.
pub(super) fn steps(b: &mut Builder, from: Vec3, to: Vec3, width: f32, foot: f32, mat: Mat) {
    let n = ((to.y - from.y).abs() / 0.18).round().max(1.) as i32;
    let way = (to - from).with_y(0.);
    let d = way.normalize_or(Z);
    for k in 0..n {
        let (t0, t1) = (k as f32 / n as f32, (k as f32 + 1.) / n as f32);
        let y = from.y + (to.y - from.y) * if to.y > from.y { t1 } else { t0 };
        let mid = from.with_y(0.) + way * ((t0 + t1) * 0.5);
        let half = vec3(width * 0.5, (y - foot) * 0.5, way.length() / n as f32 * 0.5);
        b.solid_at(mat, Frame3::yaw(mid.with_y((y + foot) * 0.5), dir_yaw(d)), half);
    }
}

/// Plain sides of a box without bevels, cut along X so that it can be bent.
pub(super) fn bar(g: &mut Buf, lo: Vec3, hi: Vec3, n: usize, shade: [f32; 2]) {
    let s = g.uv_scale;
    let uv = |p: Vec3, n: Vec3| super::super::super::shapes::box_uv(p, n, s);
    for k in 0..n {
        let x = |k: usize| lo.x + (hi.x - lo.x) * k as f32 / n as f32;
        let (a, c) = (x(k), x(k + 1));
        let mut q = |p: [Vec3; 4], n: Vec3, t: [f32; 4]| g.quad(p, n, p.map(|p| uv(p, n)), t);
        let [low, top] = shade;
        q([vec3(a, lo.y, hi.z), vec3(c, lo.y, hi.z), vec3(c, hi.y, hi.z), vec3(a, hi.y, hi.z)], Z, [low, low, top, top]);
        q([vec3(c, lo.y, lo.z), vec3(a, lo.y, lo.z), vec3(a, hi.y, lo.z), vec3(c, hi.y, lo.z)], -Z, [low, low, top, top]);
        q([vec3(a, hi.y, hi.z), vec3(c, hi.y, hi.z), vec3(c, hi.y, lo.z), vec3(a, hi.y, lo.z)], Y, [top; 4]);
        q([vec3(a, lo.y, lo.z), vec3(c, lo.y, lo.z), vec3(c, lo.y, hi.z), vec3(a, lo.y, hi.z)], -Y, [low; 4]);
    }
    for (x, n) in [(lo.x, -X), (hi.x, X)] {
        let p = if n.x > 0. {
            [vec3(x, lo.y, hi.z), vec3(x, lo.y, lo.z), vec3(x, hi.y, lo.z), vec3(x, hi.y, hi.z)]
        } else {
            [vec3(x, lo.y, lo.z), vec3(x, lo.y, hi.z), vec3(x, hi.y, hi.z), vec3(x, hi.y, lo.z)]
        };
        g.quad(p, n, p.map(|p| uv(p, n)), [shade[0], shade[0], shade[1], shade[1]]);
    }
}

/// Something round that is laid out straight: X along the wall, Y up, Z towards the middle. X = 0 is its northernmost point, and X grows
/// by way of the east.
#[derive(Clone, Copy)]
pub(super) struct Round {
    pub at: Vec2,
    pub r: f32,
}
impl Round {
    pub(super) fn angle(&self, x: f32) -> f32 {
        PI - x / self.r
    }
    pub(super) fn p(&self, p: Vec3) -> Vec3 {
        let d = yaw_dir(self.angle(p.x)) * (self.r - p.z);
        vec3(self.at.x + d.x, p.y, self.at.y + d.z)
    }
    /// Towards the middle.
    pub(super) fn inward(&self, x: f32) -> Vec3 {
        -yaw_dir(self.angle(x))
    }
    fn bend(&self, g: &Buf) -> Buf {
        let mut out = g.clone();
        for v in &mut out.verts {
            let (p, n) = (Vec3::from(v.pos), Vec3::from(v.normal));
            let a = self.angle(p.x);
            v.pos = self.p(p).into();
            v.normal = (vec3(-a.cos(), 0., a.sin()) * n.x + Y * n.y - yaw_dir(a) * n.z).normalize_or(Y).into();
        }
        out
    }
    /// Draws it, bent, in the chunk it belongs to.
    pub(super) fn show(&self, b: &mut Builder, mat: Mat, g: &Buf) {
        let g = self.bend(g);
        let Some(v) = g.verts.first() else { return };
        b.buf(mat, v.pos.into()).append(&g, Mat4::IDENTITY);
    }
    pub(super) fn hull(&self, b: &mut Builder, g: &Buf, s: Surface) -> usize {
        b.mesh_hull(&self.bend(g), s)
    }
    pub(super) fn solid(&self, b: &mut Builder, mat: Mat, g: &Buf) {
        self.show(b, mat, g);
        self.hull(b, g, Surface::Stone);
    }
}
pub(super) fn sheet(mat: Mat) -> Buf {
    Buf { uv_scale: crate::world::level::build::tile(mat), ..Default::default() }
}
