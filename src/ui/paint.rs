//! Immediate-mode vector drawing on top of `UiFrame`, with analytic antialiasing (no MSAA needed).
//!
//! Everything samples the font atlas; solid shapes use its white texel.
use super::font::{Fonts, Sprite};
use crate::types::*;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub min: Vec2,
    pub max: Vec2,
}
impl Rect {
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self {
            min: vec2(x, y),
            max: vec2(x + w, y + h),
        }
    }
    pub fn centered(c: Vec2, w: f32, h: f32) -> Self {
        Self::new(c.x - w / 2.0, c.y - h / 2.0, w, h)
    }
    pub fn size(self) -> Vec2 {
        self.max - self.min
    }
    pub fn center(self) -> Vec2 {
        (self.min + self.max) * 0.5
    }
    pub fn grow(self, by: f32) -> Self {
        Self {
            min: self.min - by,
            max: self.max + by,
        }
    }
    pub fn contains(self, p: Vec2) -> bool {
        p.cmpge(self.min).all() && p.cmple(self.max).all()
    }
}

pub struct Painter<'a> {
    pub fonts: &'a Fonts,
    /// Size of the layout space. Narrow windows get a wider space that is scaled down, so no screen
    /// has to cope with less than `MIN_WIDTH`.
    pub w: f32,
    pub h: f32,
    out: &'a mut UiFrame,
    tex: TexId,
    start: usize,
    /// Layout units -> virtual pixels.
    scale: f32,
    /// Width of the antialiased edge: one physical pixel, in layout units.
    feather: f32,
    alpha: f32,
    offset: Vec2,
}

pub const MIN_WIDTH: f32 = 960.0;
/// Scale from layout space to virtual pixels for a given aspect ratio.
pub fn layout_scale(aspect: f32) -> f32 {
    (720.0 * aspect / MIN_WIDTH).clamp(0.05, 1.0)
}

impl<'a> Painter<'a> {
    pub fn new(
        out: &'a mut UiFrame,
        fonts: &'a Fonts,
        tex: TexId,
        aspect: f32,
        height_px: u32,
    ) -> Self {
        let scale = layout_scale(aspect);
        let pixel = if height_px == 0 {
            1.0
        } else {
            720.0 / height_px as f32
        };
        Self {
            fonts,
            w: 720.0 * aspect / scale,
            h: 720.0 / scale,
            start: out.verts.len(),
            out,
            tex,
            scale,
            feather: pixel / scale,
            alpha: 1.0,
            offset: Vec2::ZERO,
        }
    }
    /// Layout units -> virtual pixels: divide points given in virtual pixels by this.
    pub fn scale(&self) -> f32 {
        self.scale
    }
    /// Emits the draw call.
    pub fn finish(self) {
        let count = self.out.verts.len() - self.start;
        if count > 0 {
            let batch = UiBatch {
                tex: Some(self.tex),
                start: self.start as u32,
                count: count as u32,
            };
            self.out.batches.push(batch);
        }
    }

    /// Multiplies the opacity of everything drawn inside.
    pub fn with_alpha(&mut self, alpha: f32, draw: impl FnOnce(&mut Self)) {
        let before = self.alpha;
        self.alpha *= alpha.clamp(0.0, 1.0);
        if self.alpha > 0.002 {
            draw(self);
        }
        self.alpha = before;
    }
    /// Moves everything drawn inside.
    pub fn with_offset(&mut self, offset: Vec2, draw: impl FnOnce(&mut Self)) {
        self.offset += offset;
        draw(self);
        self.offset -= offset;
    }

    fn vert(&mut self, p: Vec2, uv: Vec2, color: Vec4) {
        let c = (color * vec4(1.0, 1.0, 1.0, self.alpha)).clamp(Vec4::ZERO, Vec4::ONE) * 255.0;
        self.out.verts.push(UiVertex {
            pos: ((p + self.offset) * self.scale).to_array(),
            uv: uv.to_array(),
            color: c.round().to_array().map(|v| v as u8),
        });
    }
    fn solid(&mut self, p: Vec2, color: Vec4) {
        self.vert(p, self.fonts.white, color);
    }
    fn triangle(&mut self, corners: [(Vec2, Vec4); 3]) {
        corners.into_iter().for_each(|(p, c)| self.solid(p, c));
    }
    fn quad(&mut self, [a, b, c, d]: [(Vec2, Vec4); 4]) {
        self.triangle([a, b, c]);
        self.triangle([a, c, d]);
    }

    /// Textured rectangle.
    pub fn sprite(&mut self, r: Rect, s: Sprite, color: Vec4) {
        self.shaded_sprite(r, s, |_| color);
    }
    /// Inscribed circular crop of a landscape or square sprite.
    pub fn medallion(&mut self, c: Vec2, radius: f32, s: Sprite, aspect: f32) {
        let mid = (s.uv_min + s.uv_max) * 0.5;
        let ext = (s.uv_max - s.uv_min) * 0.5 * vec2(1.0 / aspect, 1.0);
        let mut prev = Vec2::X;
        for k in 1..=32 {
            let dir = Vec2::from_angle(k as f32 * TAU / 32.);
            self.vert(c, mid, Vec4::ONE);
            self.vert(c + prev * radius, mid + ext * prev, Vec4::ONE);
            self.vert(c + dir * radius, mid + ext * dir, Vec4::ONE);
            prev = dir;
        }
    }

    /// Textured rectangle whose corners are coloured by position.
    pub fn shaded_sprite(&mut self, r: Rect, s: Sprite, color: impl Fn(Vec2) -> Vec4) {
        let corner = |x: f32, y: f32| {
            let t = vec2(x, y);
            (
                r.min + (r.max - r.min) * t,
                s.uv_min + (s.uv_max - s.uv_min) * t,
            )
        };
        for (x, y) in [
            (0.0, 0.0),
            (1.0, 0.0),
            (1.0, 1.0),
            (0.0, 0.0),
            (1.0, 1.0),
            (0.0, 1.0),
        ] {
            let (p, uv) = corner(x, y);
            self.vert(p, uv, color(p));
        }
    }
    /// Soft elliptical blob.
    pub fn glow(&mut self, center: Vec2, radii: Vec2, color: Vec4) {
        let soft = self.fonts.soft;
        self.sprite(
            Rect {
                min: center - radii,
                max: center + radii,
            },
            soft,
            color,
        );
    }

    /// Rectangle with one colour per corner: top-left, top-right, bottom-right, bottom-left.
    pub fn gradient(&mut self, r: Rect, [tl, tr, br, bl]: [Vec4; 4]) {
        self.quad([
            (r.min, tl),
            (vec2(r.max.x, r.min.y), tr),
            (r.max, br),
            (vec2(r.min.x, r.max.y), bl),
        ]);
    }
    pub fn rect(&mut self, r: Rect, color: Vec4) {
        self.gradient(r, [color; 4]);
    }

    /// Fills a polygon that is star-shaped around its centroid.
    pub fn polygon(&mut self, points: &[Vec2], color: impl Fn(Vec2) -> Vec4) {
        let n = points.len();
        if n < 3 {
            return;
        }
        let center = points.iter().sum::<Vec2>() / n as f32;
        // Mirrored shapes run counter-clockwise, which would turn their normals inwards.
        let area: f32 = (0..n)
            .map(|i| points[i].perp_dot(points[(i + 1) % n]))
            .sum();
        let half = self.feather * 0.5 * area.signum();
        let normals = outline_normals(points, true);
        let clear = |c: Vec4| c.with_w(0.0);
        for i in 0..n {
            let j = (i + 1) % n;
            let (a, b) = (points[i], points[j]);
            let (a_in, b_in) = (a - normals[i] * half, b - normals[j] * half);
            let (ca, cb) = (color(a), color(b));
            self.triangle([(center, color(center)), (a_in, ca), (b_in, cb)]);
            let (a_out, b_out) = (a + normals[i] * half, b + normals[j] * half);
            self.quad([
                (a_in, ca),
                (a_out, clear(ca)),
                (b_out, clear(cb)),
                (b_in, cb),
            ]);
        }
    }
    pub fn fill(&mut self, points: &[Vec2], color: Vec4) {
        self.polygon(points, |_| color);
    }

    /// Line through points. `color` receives the position along the path, 0..1.
    pub fn stroke(
        &mut self,
        points: &[Vec2],
        closed: bool,
        width: f32,
        color: impl Fn(f32) -> Vec4,
    ) {
        self.ribbon(points, closed, |_| width, color);
    }
    /// Line whose width also varies along the path.
    pub fn ribbon(
        &mut self,
        points: &[Vec2],
        closed: bool,
        width: impl Fn(f32) -> f32,
        color: impl Fn(f32) -> Vec4,
    ) {
        let n = points.len();
        if n < 2 {
            return;
        }
        let normals = outline_normals(points, closed);
        let feather = self.feather;
        let segments = if closed { n } else { n - 1 };
        // Half width of the solid part, and colour. Lines thinner than a pixel fade instead of vanishing.
        let at = |k: usize| {
            let t = k as f32 / segments as f32;
            let (w, c) = (width(t), color(t));
            (
                (w - feather).max(0.0) * 0.5,
                c.with_w(c.w * (w / feather).min(1.0)),
            )
        };
        for i in 0..segments {
            let j = (i + 1) % n;
            let ((wa, ca), (wb, cb)) = (at(i), at(i + 1));
            let (a, b, na, nb) = (points[i], points[j], normals[i], normals[j]);
            if wa + wb > 0.0 {
                self.quad([
                    (a - na * wa, ca),
                    (b - nb * wb, cb),
                    (b + nb * wb, cb),
                    (a + na * wa, ca),
                ]);
            }
            for side in [-1.0, 1.0] {
                let (ia, ib) = (a + na * wa * side, b + nb * wb * side);
                let (oa, ob) = (
                    a + na * (wa + feather) * side,
                    b + nb * (wb + feather) * side,
                );
                self.quad([
                    (ia, ca),
                    (ib, cb),
                    (ob, cb.with_w(0.0)),
                    (oa, ca.with_w(0.0)),
                ]);
            }
        }
    }
    pub fn line(&mut self, a: Vec2, b: Vec2, width: f32, color: Vec4) {
        self.stroke(&[a, b], false, width, |_| color);
    }
    /// Thin rule that vanishes towards both ends.
    pub fn fading_line(&mut self, a: Vec2, b: Vec2, width: f32, color: Vec4) {
        let points: Vec<_> = (0..=8).map(|i| a.lerp(b, i as f32 / 8.0)).collect();
        self.stroke(&points, false, width, |t| {
            color.with_w(color.w * (t * PI).sin())
        });
    }
    /// Thick line with round ends.
    pub fn capsule(&mut self, a: Vec2, b: Vec2, width: f32, color: Vec4) {
        let r = width * 0.5;
        let start = (b - a).to_angle() + PI * 0.5;
        let side = |c: Vec2, from: f32| arc_points(c, r, from, from + PI, 9);
        let points: Vec<_> = side(a, start).chain(side(b, start + PI)).collect();
        self.fill(&points, color);
    }

    pub fn disc(&mut self, center: Vec2, radius: f32, color: Vec4) {
        let points: Vec<_> = circle(center, radius).collect();
        self.fill(&points, color);
    }
    pub fn ring(&mut self, center: Vec2, radius: f32, width: f32, color: Vec4) {
        let points: Vec<_> = circle(center, radius).collect();
        self.stroke(&points, true, width, |_| color);
    }
    /// Angles in radians, clockwise from +X.
    pub fn arc(
        &mut self,
        center: Vec2,
        radius: f32,
        from: f32,
        to: f32,
        width: f32,
        color: impl Fn(f32) -> Vec4,
    ) {
        if (to - from).abs() < 1e-3 {
            return;
        }
        let n = (((to - from).abs() / TAU * segments_for(radius) as f32).ceil() as usize).max(2);
        let points: Vec<_> = arc_points(center, radius, from, to, n + 1).collect();
        self.stroke(&points, false, width, color);
    }

    pub fn rounded(&mut self, r: Rect, radius: f32, color: impl Fn(Vec2) -> Vec4) {
        self.polygon(&rounded_points(r, radius), color);
    }
    pub fn rounded_outline(&mut self, r: Rect, radius: f32, width: f32, color: Vec4) {
        self.stroke(&rounded_points(r, radius), true, width, |_| color);
    }

    /// Four-point star with concave sides, the motif of the whole interface.
    pub fn star(&mut self, center: Vec2, radius: f32, rotation: f32, color: Vec4) {
        self.fill(&star_points(center, radius, rotation), color);
    }
    pub fn star_outline(&mut self, center: Vec2, radius: f32, width: f32, color: Vec4) {
        self.stroke(&star_points(center, radius, 0.0), true, width, |_| color);
    }
    pub fn diamond(&mut self, center: Vec2, radius: f32, color: Vec4) {
        let points = [
            vec2(0.0, -1.0),
            vec2(1.0, 0.0),
            vec2(0.0, 1.0),
            vec2(-1.0, 0.0),
        ];
        self.fill(&points.map(|p| center + p * radius), color);
    }
}

fn star_points(center: Vec2, radius: f32, rotation: f32) -> [Vec2; 16] {
    // Points of an astroid-like curve: long at the tips, pinched at the diagonals.
    std::array::from_fn(|i| {
        let r = [1.0, 0.46, 0.30, 0.46][i % 4];
        center + Vec2::from_angle(rotation + i as f32 * TAU / 16.0 - PI * 0.5) * radius * r
    })
}
fn segments_for(radius: f32) -> usize {
    // Keeps the flat of each segment under a quarter of a virtual pixel.
    ((radius.max(1.0).sqrt() * 5.0) as usize).clamp(12, 72)
}
fn arc_points(c: Vec2, r: f32, from: f32, to: f32, n: usize) -> impl Iterator<Item = Vec2> {
    (0..n).map(move |i| c + Vec2::from_angle(from + (to - from) * i as f32 / (n - 1) as f32) * r)
}
fn circle(c: Vec2, r: f32) -> impl Iterator<Item = Vec2> {
    let n = segments_for(r);
    (0..n).map(move |i| c + Vec2::from_angle(i as f32 * TAU / n as f32) * r)
}
fn rounded_points(r: Rect, radius: f32) -> Vec<Vec2> {
    let radius = radius.min(r.size().min_element() * 0.5).max(0.01);
    let n = (segments_for(radius) / 4).max(3);
    let inner = r.grow(-radius);
    let corners = [
        inner.max,
        vec2(inner.min.x, inner.max.y),
        inner.min,
        vec2(inner.max.x, inner.min.y),
    ];
    let quarter = |(i, c): (usize, Vec2)| {
        let from = i as f32 * PI * 0.5;
        arc_points(c, radius, from, from + PI * 0.5, n)
    };
    let mut points: Vec<Vec2> = corners.into_iter().enumerate().flat_map(quarter).collect();
    // Fully round ends make neighbouring corners meet; a repeated point has no direction.
    points.dedup_by(|a, b| a.distance_squared(*b) < 1e-4);
    if points.len() > 1 && points[0].distance_squared(points[points.len() - 1]) < 1e-4 {
        points.pop();
    }
    points
}
/// Outward miter per point for clockwise (y down) outlines, limited so that sharp tips do not explode.
fn outline_normals(points: &[Vec2], closed: bool) -> Vec<Vec2> {
    let n = points.len();
    let edge = |a: Vec2, b: Vec2| {
        let d = (b - a).normalize_or_zero();
        vec2(d.y, -d.x)
    };
    (0..n)
        .map(|i| {
            let before = (closed || i > 0).then(|| edge(points[(i + n - 1) % n], points[i]));
            let after = (closed || i + 1 < n).then(|| edge(points[i], points[(i + 1) % n]));
            let (a, b) = (
                before.or(after).unwrap_or_default(),
                after.or(before).unwrap_or_default(),
            );
            let sum = a + b;
            let miter = sum.normalize_or(a);
            miter / miter.dot(a).clamp(0.5, 1.0)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normals_point_outwards() {
        let square = [
            vec2(0.0, 0.0),
            vec2(1.0, 0.0),
            vec2(1.0, 1.0),
            vec2(0.0, 1.0),
        ];
        for (p, n) in square.iter().zip(outline_normals(&square, true)) {
            assert!((*p - 0.5).dot(n) > 0.0);
        }
        for shape in [
            rounded_points(Rect::new(0.0, 0.0, 40.0, 20.0), 6.0),
            star_points(Vec2::ZERO, 9.0, 0.0).to_vec(),
        ] {
            let c = shape.iter().sum::<Vec2>() / shape.len() as f32;
            for (p, n) in shape.iter().zip(outline_normals(&shape, true)) {
                assert!((*p - c).dot(n) > 0.0);
            }
        }
    }

    #[test]
    fn narrow_windows_scale_the_layout_down() {
        assert_eq!(layout_scale(16.0 / 9.0), 1.0);
        assert_eq!(layout_scale(4.0 / 3.0), 1.0);
        assert!((layout_scale(1.0) - 0.75).abs() < 1e-6);
    }
}
