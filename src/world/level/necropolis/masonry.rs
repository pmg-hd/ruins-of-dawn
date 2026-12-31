//! Reusable bays, stonework, gates and the winged solar disk.
use super::*;

pub fn tile(b: &mut Builder, x: (f32, f32), z: (f32, f32), y: f32) {
    let (lo, hi) = (vec3(x.0, -10., z.0), vec3(x.1, y, z.1));
    // Abutting slabs have square edges. Bevels would leave a visible slot.
    slab_floor(b, lo, hi);
}
fn slab_floor(b: &mut Builder, lo: Vec3, hi: Vec3) {
    let at = (lo + hi) * 0.5;
    let g = b.buf(b.paving(), at);
    g.bevel_box(Frame3::at(at), (hi - lo) * 0.5, 0.);
    b.hull(lo, hi, Surface::Stone);
}
pub fn wall(b: &mut Builder, x: (f32, f32), z: (f32, f32), top: f32) {
    let lo = vec3(x.0, -10.6, z.0);
    let hi = vec3(x.1, top, z.1);
    b.solid(b.stone(), lo, hi);
    let over = vec3(0.08, 0., 0.08);
    let color = if b.area == Area::Vault { JADE } else { LAPIS };
    b.show_tinted(Mat::Cloth, lo.with_y(top - 1.25) - over, hi - Y * 0.7 + over, color);
    let bevel = vec3(0.035, 0., 0.035);
    b.show(Mat::Trim, lo.with_y(top - 0.68) + bevel, hi - bevel + Y * 0.1);
}
pub fn stair(b: &mut Builder, from: Vec3, to: Vec3, width: f32) {
    let n = ((to.y - from.y).abs() / 0.245).ceil() as usize;
    let side = Y.cross(to - from).normalize().abs() * width * 0.5;
    for k in 0..n {
        let a = from.lerp(to, k as f32 / n as f32);
        let d = from.lerp(to, (k + 1) as f32 / n as f32);
        let y = (a.y + d.y) * 0.5;
        slab_floor(b, (a.min(d) - side).with_y(-9.8), (a.max(d) + side).with_y(y));
    }
}
pub fn tint(b: &mut Builder, p: Vec3, half: Vec3, c: Vec3) {
    b.show_tinted(Mat::Cloth, p - half, p + half, c);
}
pub fn rod(b: &mut Builder, a: Vec3, d: Vec3, r: f32, color: Vec3) {
    let g = b.buf(Mat::Cloth, a);
    g.tint = color;
    g.tube(&[a, d], r, r, 9);
    g.tint = Vec3::ONE;
}
pub fn stud(b: &mut Builder, at: Vec3, n: Vec3, r: f32) {
    b.buf(Mat::Gold, at).tube(&[at, at + n * r * 0.42], r, r * 0.8, 12);
    b.buf(Mat::Ember, at).tube(&[at + n * r * 0.40, at + n * r * 0.57], r * 0.65, r * 0.08, 12);
}
pub fn disk(b: &mut Builder, p: Vec3, n: Vec3, r: f32) {
    let side = Y.cross(n);
    let arc = |r: f32| {
        (0..=40)
            .map(|i| {
                let a = i as f32 * PI / 20.;
                p + (side * a.cos() + Y * a.sin()) * r
            })
            .collect::<Vec<_>>()
    };
    stud(b, p, n, r * 0.71);
    for scale in [0.89, 1.0] {
        b.buf(Mat::Gold, p).tube(&arc(r * scale), r * 0.036, r * 0.036, 6);
    }
    for s in [-1., 1.] {
        for i in 0..7 {
            let t = i as f32 * 0.12;
            let a = p + (side * s * (1.05 - t * 0.28) - Y * t) * r;
            let d = p + (side * s * (2.7 - t * 1.6) + Y * (0.5 - t * 1.78)) * r;
            rod(b, a, d, r * 0.073, if i % 2 == 0 { JADE } else { BRASS });
        }
    }
}
pub fn palm(b: &mut Builder, base: Vec3, h: f32) {
    b.column(base, h, 0.65);
    for y in [0.76, h - 1.68, h - 1.19] {
        let g = b.buf(Mat::Cloth, base);
        g.tint = LAPIS;
        g.cylinder(Frame3::at(base + Y * y), 0.75, 0.75, 0.28, 16);
        g.tint = Vec3::ONE;
        b.buf(Mat::Gold, base).cylinder(Frame3::at(base + Y * (y + 0.29)), 0.76, 0.76, 0.055, 16);
    }
    let crown = base + Y * (h - 1.1);
    for k in 0..14 {
        let a = yaw_dir(k as f32 * PI / 7.);
        rod(b, crown + a * 0.69, crown + Y * 0.93 + a * 1.13, 0.135, if k % 2 == 0 { JADE } else { LAPIS });
    }
}
pub fn door(b: &mut Builder, base: Vec3, along_x: bool, w: f32, h: f32, flag: Flag) {
    let mut m = Model::new();
    let axis = if along_x { X } else { Z };
    let normal = if along_x { Z } else { X };
    let half = axis * w * 0.5 + Y * h * 0.5 + normal * 0.19;
    let g = buf(&mut m, Mat::Cloth);
    g.tint = INK;
    let count = (w / 0.34).ceil() as usize;
    for i in 0..=count {
        let at = axis * (i as f32 / count as f32 - 0.5) * w;
        g.bevel_box(Frame3::at(at), Y * h * 0.5 + axis * 0.057 + normal * 0.087, 0.023);
    }
    for t in [-0.47, 0., 0.47] {
        buf(&mut m, Mat::Gold).bevel_box(Frame3::at(Y * (h * t)), half.with_y(0.132), 0.025);
    }
    let p = base + Y * h * 0.5;
    move_by(b, m, p, half, flag, Y * (h + 0.35), 1.55);
}
pub fn move_by(b: &mut Builder, m: Model, pos: Vec3, half: Vec3, flag: Flag, travel: Vec3, secs: f32) {
    let col = b.hull(pos - half, pos + half, Surface::Stone);
    b.footprints.pop();
    let model = b.model(m);
    b.level.gates.push(Gate { model, col, pos, travel, open_when: Some(flag), shut_when: None, secs });
}
pub fn slab(b: &mut Builder, at: Vec3, half: Vec3, lift: Vec3, flag: Flag) {
    let mut m = Model::new();
    buf(&mut m, Mat::Marble).bevel_box(Frame3::at(Vec3::ZERO), half, 0.05);
    buf(&mut m, Mat::Gold).bevel_box(Frame3::at(Y * (half.y - 0.17)), half.with_y(0.044) + vec3(0.067, 0., 0.067), 0.017);
    move_by(b, m, at, half, flag, lift, 1.65);
}
pub fn figure(b: &mut Builder, m: Model, origin: Vec3, motion: Motion) {
    let col = match motion {
        Motion::Cap(col) => Some(col),
        Motion::Lid(_) => Some(b.mesh_hull(&m[&Mat::Marble], Surface::Stone)),
        _ => None,
    };
    let model = b.model(m);
    b.level.figures.push(Figure { model, origin, motion, col });
}
pub fn prop(b: &mut Builder, origin: Vec3, half: Vec3, color: Vec3, motion: Motion) {
    let mut m = Model::new();
    let g = buf(&mut m, Mat::Cloth);
    g.tint = color;
    g.bevel_box(Frame3::at(Vec3::ZERO), half, 0.045_f32.min(half.min_element() * 0.42));
    figure(b, m, origin, motion);
    if matches!(motion, Motion::Pedal(_) | Motion::Pan | Motion::Beam | Motion::Grille | Motion::Vent) {
        let col = b.hull(origin - half, origin + half, Surface::Stone);
        b.footprints.pop();
        // The upper pivot and shutters have no handhold on their underside.
        if matches!(motion, Motion::Vent | Motion::Beam) || origin.y>6. {
            b.level.slopes.push(col);
        }
        b.level.figures.last_mut().unwrap().col = Some(col);
    }
}
pub fn use_at(b: &mut Builder, p: Vec3, dir: Vec3, c: Control) {
    b.usable(UseKind::Tomb(c), p, -dir, true);
}
pub fn lamp(b: &mut Builder, p: Vec3, c: Vec3, r: f32) {
    b.level.lamps.push(PointLight { pos: p, color: c, radius: r });
}
pub fn camp(b: &mut Builder, p: Vec3, dir: Vec3, need: Option<Flag>) {
    b.checkpoint_after(p, dir_yaw(dir), Aabb::around(p, vec3(2.6, 0.7, 2.6)), need);
}
pub fn skyline(b: &mut Builder) {
    b.area = Area::Vista;
    for i in 0..37 {
        let a = i as f32 * 2. * PI / 37.;
        let p = vec3(36., -13., 52.) + yaw_dir(a) * (334. + (a * 9.).cos() * 11.);
        let h = 29. + (a * 7.).sin() * 9.;
        let g = b.buf(Mat::Rock, p);
        g.tint = SAND;
        g.lathe(Frame3::at(p), &[(26., 0.), (19., h * 0.74), (17.6, h * 0.8), (12., h), (0., h)], 10, false);
        g.tint = Vec3::ONE;
        if i % 4 == 0 {
            let g = b.buf(Mat::Stone, p);
            g.lathe(Frame3::yaw(p + Y * (h - 6.), PI / 4.), &[(22., 0.), (20., 4.), (0.06, 29.)], 4, false);
        }
    }
}
