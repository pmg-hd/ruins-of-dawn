//! A vertical relief keeps the whole game visible from the four cranks.
//! Crenellations stop the tower. An inset crown must catch it at rest.
use super::*;
use signals::*;
pub(super) struct Games {
    piece: usize,
    light: usize,
    error: usize,
}
pub(super) fn rook(m: &mut Model, r: f32) {
    let g = part(m, Mat::Marble, IVORY);
    let outline = [
        (0., -0.53),
        (0.392, -0.53),
        (0.419, -0.4),
        (0.334, -0.316),
        (0.236, -0.285),
        (0.222, 0.13),
        (0.333, 0.224),
        (0.39, 0.36),
        (0., 0.36),
    ];
    g.lathe(
        Frame3::at(Vec3::ZERO),
        &outline.map(|(a, h)| (a * r, h * r)),
        14,
        false,
    );
    for i in 0..6 {
        let a = i as f32 * PI / 3.;
        let p = vec3(a.sin() * 0.291, 0.445, a.cos() * 0.291) * r;
        g.bevel_box(Frame3::yaw(p, a), vec3(0.087, 0.11, 0.095) * r, 0.012);
    }
    let g = part(m, Mat::Gold, BRASS);
    for (y, w) in [(-0.373, 0.391), (0.218, 0.355)] {
        ring(g, Y * y * r, Y, w * r, 0.057 * r, 15);
    }
    box_at(
        m,
        Mat::Trim,
        vec3(0., -0.047, -0.228) * r,
        vec3(0.081, 0.122, 0.031) * r,
        INK,
    );
}
fn face(b: &mut Builder, g: Game) {
    let hub = g.hub;
    let center = hub + vec3(0., 5.74, 10.88);
    solid(b, Mat::StoneDeep, center, vec3(5.71, 5.94, 0.491), STORM);
    for k in [-1., 1.] {
        let q = hub + X * k * 5.54 + Z * 10.31;
        tube(b, q - Y * 0.133, q + Y * 11.7, 0.547, Mat::Marble, IVORY);
        for i in [0.82, 1.56, 9.77, 11.26] {
            ring(b.buf(Mat::Gold, q), q + Y * i, Y, 0.556, 0.128, 17);
        }
        let p = center + X * k * 4.638 - Z * 0.589;
        solid(b, Mat::Gold, p, vec3(0.128, 4.723, 0.137), IVORY);
        solid(
            b,
            Mat::Gold,
            center + Y * k * 4.593 - Z * 0.56,
            vec3(4.487, 0.112, 0.109),
            IVORY,
        );
    }
    let r = 4.445 / g.size as f32;
    for i in 0..g.size * g.size {
        let p = g.tile(i);
        let tone = if i % 2 == 0 {
            vec3(0.16, 0.423, 0.582)
        } else {
            vec3(0.109, 0.267, 0.382)
        };
        solid(
            b,
            Mat::Marble,
            p - Z * 0.137,
            vec3(r - 0.024, r - 0.024, 0.159),
            tone,
        );
        let mut a = p - Z * 0.318;
        if g.blocks.contains(&i) {
            a -= Z * 0.173;
            solid(b, Mat::Trim, a, vec3(r * 0.886, r * 0.593, 0.241), WINE);
            for j in -1..=1 {
                solid(
                    b,
                    Mat::Stone,
                    a + X * j as f32 * r * 0.641 + Y * 0.679 * r,
                    vec3(r * 0.199, r * 0.169, 0.229),
                    IVORY,
                );
            }
            let q = a - Z * 0.259;
            solid(
                b,
                Mat::Wood,
                q - Y * r * 0.167,
                vec3(r * 0.239, r * 0.357, 0.064),
                INK,
            );
        } else if i == g.goal_pos() || Some(i) == g.stop {
            let first = Some(i) == g.stop;
            let shade = if first { Mat::Glow } else { Mat::Ember };
            ring(b.buf(shade, a), a, Z, r * 0.751, 0.056, 21);
            let mut points = vec![];
            for j in 0..7 {
                let h = if j % 2 == 0 { 0.27 } else { -0.09 };
                points.push(a + X * r * (j as f32 - 3.) * 0.155 + Y * r * h);
            }
            points.push(a + vec3(0.346, -0.289, 0.) * r);
            points.push(a + vec3(-0.346, -0.289, 0.) * r);
            points.push(points[0]);
            b.buf(shade, a).tube(&points, 0.062, 0.061, 5);
            let n = if first || g.stop.is_none() { 1 } else { 2 };
            for j in 0..n {
                let q =
                    p + X * (j as f32 - 0.5 * (n - 1) as f32) * 0.27 + Y * r * 0.793 - Z * 0.406;
                ball(b.buf(shade, q), q, 0.091);
            }
        } else {
            rivet(b.buf(Mat::Gold, p), p - Z * 0.296, -Z, 0.043);
        }
    }
    masonry::arch(
        b,
        center + Y * 4.54 - Z * 0.696,
        Z,
        5.41,
        3.92,
        0.521,
        IVORY,
    );
    lamp(
        b,
        hub + vec3(-4., 8.4, 6.35),
        vec3(2.85, 2.124, 1.234),
        8.93,
    );
}
pub(super) fn build(b: &mut Builder) -> Games {
    for g in GAMES {
        face(b, g);
    }
    let mut m = Model::new();
    rook(&mut m, 1.03);
    let piece = b.model(m);
    let mut m = Model::new();
    ring(buf(&mut m, Mat::Glow), Vec3::ZERO, Z, 0.556, 0.079, 22);
    let light = b.model(m);
    let mut m = Model::new();
    ring(buf(&mut m, Mat::Ember), Vec3::ZERO, Z, 0.549, 0.079, 17);
    Games {
        piece,
        light,
        error: b.model(m),
    }
}
impl Games {
    pub fn draw(&self, c: &Clock, f: &Keys, put: &mut impl FnMut(usize, Vec3, Quat)) {
        for (g, p) in GAMES.iter().zip(c.tiles) {
            put(self.piece, p - Z * 0.882, Quat::IDENTITY);
            if let Some(q) = g.stop
                && g.read(f).ivory
            {
                put(self.light, g.tile(q) - Z * 0.486, Quat::IDENTITY);
            }
            if f.contains(&g.goal) {
                put(self.light, p - Z * 0.481, Quat::IDENTITY);
            }
        }
        if let Some((p, t)) = c.miss {
            put(
                self.error,
                p + Z * 0.67 + Y * (1.48 + 0.21 * t),
                Quat::IDENTITY,
            );
        }
    }
}
