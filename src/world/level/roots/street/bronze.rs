//! Grilles of bronze that sink into the floor when a place is free.
use super::*;

const BRONZE: Vec3 = vec3(0.78, 0.6, 0.38);
/// Bars that fill an arch `w` wide and `head` high. Its foot is the origin, its front looks along Z.
fn grille(m: &mut Model, x: f32, w: f32, head: f32) {
    let g = buf(m, Mat::Gold);
    g.tint = BRONZE;
    let (a, spring) = (w * 0.5, head - w * 0.5);
    let top = |u: f32| spring + (a * a - u * u).max(0.).sqrt();
    let n = (w / 0.34).round() as i32;
    for k in 0..n {
        let u = ((k as f32 + 0.5) / n as f32 - 0.5) * w;
        let high = top(u) - 0.04;
        g.tube(&[vec3(x + u, -0.1, 0.), vec3(x + u, high, 0.)], 0.036, 0.036, 6);
    }
    let rail = |g: &mut Buf, y: f32| {
        let u = if y < spring { a } else { (a * a - (y - spring).powi(2)).max(0.).sqrt() };
        g.bevel_box(Frame3::at(vec3(x, y, 0.)), vec3(u, 0.05, 0.065), 0.015);
    };
    for y in [0.16, 1.02, spring - 0.06, spring + a * 0.5] { rail(g, y) }
    // Rolling water between the two lower rails.
    let waves = (w / 0.8).round() as i32;
    for k in 0..waves {
        let c = vec3(x + ((k as f32 + 0.5) / waves as f32 - 0.5) * w, 0.59, 0.05);
        let p: Vec<Vec3> = (0..=16).map(|i| {
            let t = i as f32 / 16.;
            let (r, turn) = (0.06 + 0.25 * t, 0.6 + t * TAU * 1.35);
            c + vec3(turn.cos(), turn.sin(), 0.) * r
        }).collect();
        g.tube(&p, 0.022, 0.03, 5);
    }
    // The open eye of the watch in the middle.
    let c = vec3(x, (1.02 + spring) * 0.5 + 0.25, 0.06);
    let f = Frame3 { at: c, rot: Quat::from_rotation_x(FRAC_PI_2) };
    let r = (a * 0.44).min(0.7);
    g.lathe(f, &[(r, -0.05), (r, 0.03), (r * 0.86, 0.06), (r * 0.8, 0.02), (r * 0.46, 0.02), (r * 0.4, 0.1), (0., 0.14)], 28, false);
    g.lathe(Frame3 { at: c - Z * 0.12, rot: Quat::from_rotation_x(-FRAC_PI_2) }, &[(r, -0.05), (r * 0.86, 0.05), (r * 0.46, 0.02), (0., 0.1)], 28, false);
    g.tint = Vec3::ONE;
}

/// Places grilles side by side through `at`. `yaw` is where they look. They sink when `open` is set; with `shut` they only rise for that.
pub(super) fn gate(b: &mut Builder, at: Vec3, yaw: f32, arches: &[f32], w: f32, head: f32, open: Flag, shut: Option<Flag>) {
    let mut m = Model::new();
    let mut hull = Buf::default();
    for x in arches {
        grille(&mut m, *x, w, head);
        hull.bevel_box(Frame3::at(vec3(*x, head * 0.5 - 0.1, 0.)), vec3(w * 0.5 + 0.06, head * 0.5 + 0.1, 0.09), 0.);
    }
    let turn = Mat4::from_rotation_y(yaw);
    let m = m.into_iter().map(|(mat, g)| { let mut t = Buf::default(); t.append(&g, turn); (mat, t) }).collect();
    let mut solid = Buf::default();
    solid.append(&hull, turn);
    let (hull, f) = (solid, Frame3::yaw(at, yaw));
    let (model, col) = (b.model(m), b.mesh_hull(&hull, Surface::Stone));
    b.level.slopes.push(col);
    b.level.gates.push(Gate { model, col, pos: at, travel: -Y * (head + 0.35), open_when: Some(open), shut_when: shut, secs: 1.3 });
    // The slot that they come out of.
    for x in arches {
        b.show_at(Mat::Gold, Frame3::yaw(f.p(vec3(*x, PROUD - 0.16, 0.)), yaw), vec3(w * 0.5 - 0.02, 0.16, 0.13), BRONZE * 0.55);
    }
}
