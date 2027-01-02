//! Simple pieces for where many of them are seen at once: rounded and painted like those of the kit, of a few hundred triangles each.
use super::*;

/// Colour of old stone at a place: damp and green at its foot, streaked by the rain.
fn aged(tone: Vec3, soil: f32) -> impl Fn(Vec3) -> Vec3 {
    move |p| {
        let streak = terrain::smooth(0.15, 0.6, terrain::noise(vec3(p.x * 2.1, p.y * 0.4, p.z * 2.1)));
        let damp = terrain::smooth(1., 0., p.y - soil + terrain::noise(p * 1.7) * 0.5);
        tone.lerp(vec3(0.66, 0.66, 0.58), streak * 0.45).lerp(vec3(0.46, 0.55, 0.36), damp * 0.6)
    }
}
/// Colours what was added since `first`.
pub(super) fn shade(g: &mut Buf, first: usize, paint: &dyn Fn(Vec3) -> Vec3) {
    for v in &mut g.verts[first..] {
        let c = paint(v.pos.into());
        for (q, k) in v.color.iter_mut().zip(c.to_array()) {
            *q = (*q as f32 * k.clamp(0., 1.)) as u8;
        }
    }
}
fn turned(b: &mut Builder, at: Vec3, rings: &[(f32, f32)], sides: usize, tone: Vec3, soil: f32) {
    let g = b.buf(Mat::Plaster, at);
    let first = g.verts.len();
    g.lathe(Frame3::at(at), rings, sides, false);
    shade(g, first, &aged(tone, soil));
}

/// Round pillar with a painted neck. A broken one ends in a slanting crack.
pub(super) fn column(b: &mut Builder, at: Vec3, r: f32, high: f32, broken: bool, seed: i32) {
    let soil = at.y;
    let tone = LIMEWASH * (0.9 + 0.1 * terrain::hash(seed, 1, 4));
    let mut rings = vec![(r * 1.42, -0.5), (r * 1.42, 0.16), (r * 1.36, 0.2), (r * 1.16, 0.22), (r * 1.2, 0.3), (r * 1.06, 0.38)];
    let drums = (high / 1.05).round().max(1.) as i32;
    let top = if broken { high } else { high - 0.52 };
    for k in 1..=drums {
        let y = 0.38 + (top - 0.38) * k as f32 / drums as f32;
        let w = r * (1.02 - 0.1 * y / high.max(4.));
        rings.extend([(w, y - 0.03), (w * 0.965, y - 0.012), (w * 0.965, y)]);
    }
    if !broken { rings.extend([(r * 1.1, high - 0.42), (r * 1.32, high - 0.22), (r * 1.34, high - 0.2), (r * 1.34, high), (0., high)]) } else { rings.push((0., high + 0.06)) }
    let g = b.buf(Mat::Plaster, at);
    let first = g.verts.len();
    g.lathe(Frame3::at(at), &rings, 18, false);
    let slant = yaw_dir(terrain::hash(seed, 2, 4) * TAU);
    if broken {
        for v in &mut g.verts[first..] {
            let p = Vec3::from(v.pos);
            if p.y > at.y + high - 0.4 {
                let d = p - at;
                v.pos[1] += d.with_y(0.).dot(slant) * 0.55 - 0.12 * terrain::hash((d.x * 9.) as i32, (d.z * 9.) as i32, seed);
            }
        }
    }
    shade(g, first, &aged(tone, soil));
    if !broken {
        let g = b.buf(Mat::Plaster, at);
        g.tint = [TERRACOTTA, TURQUOISE, OCHRE][seed.rem_euclid(3) as usize];
        g.lathe(Frame3::at(at), &[(r * 0.95, high - 0.98), (r * 0.99, high - 0.96), (r * 0.99, high - 0.7), (r * 0.95, high - 0.68)], 18, false);
        g.tint = Vec3::ONE;
    }
    let mut hull = Buf::default();
    hull.lathe(Frame3::at(at), &[(r * 1.4, -0.3), (r * 1.4, 0.18), (r * 1.02, 0.36), (r * 0.97, high - if broken { 0.1 } else { 0.5 }), (if broken { r * 0.9 } else { r * 1.32 }, high - if broken { 0.05 } else { 0.24 }), (if broken { r * 0.9 } else { r * 1.34 }, high), (0., high)], 14, false);
    b.mesh_hull(&hull, Surface::Stone);
    b.footprints.push(Footprint { center: flat(at), half: Vec2::splat(r * 1.4), yaw: 0., y: at.y });
}

/// Bowl of fire on a turned foot.
pub(super) fn fire(b: &mut Builder, at: Vec3, high: f32) {
    let s = high / 1.3;
    let p = |l: &[(f32, f32)]| l.iter().map(|(r, y)| (r * s, y * s)).collect::<Vec<_>>();
    turned(b, at, &p(&[(0.46, -0.2), (0.46, 0.12), (0.38, 0.17), (0.23, 0.26), (0.2, 0.5), (0.27, 0.78), (0.35, 0.84), (0.35, 0.92), (0., 0.92)]), 16, vec3(0.97, 0.92, 0.82), at.y);
    let g = b.buf(Mat::Gold, at);
    g.tint = vec3(0.82, 0.62, 0.38);
    g.lathe(Frame3::at(at), &p(&[(0.1, 0.9), (0.36, 0.96), (0.54, 1.12), (0.59, 1.3), (0.52, 1.31), (0.45, 1.2)]), 20, true);
    g.tint = Vec3::ONE;
    b.buf(Mat::Ember, at).lathe(Frame3::at(at), &p(&[(0.47, 1.2), (0.26, 1.3), (0., 1.35)]), 12, true);
    let g = b.buf(Mat::Wood, at);
    g.tint = vec3(0.34, 0.25, 0.22);
    for k in 0..4 {
        let d = yaw_dir(k as f32 * 1.6) * 0.3 * s;
        g.tube(&[at + d + Y * 1.2 * s, at - d * 0.3 + Y * (1.42 + 0.05 * k as f32) * s], 0.05 * s, 0.035 * s, 5);
    }
    g.tint = Vec3::ONE;
    let mut hull = Buf::default();
    hull.lathe(Frame3::at(at), &p(&[(0.46, -0.1), (0.44, 0.14), (0.22, 0.28), (0.3, 0.86), (0.54, 1.12), (0.59, 1.3), (0., 1.3)]), 12, false);
    b.mesh_hull(&hull, Surface::Stone);
    b.footprints.push(Footprint { center: flat(at), half: Vec2::splat(0.46 * s), yaw: 0., y: at.y });
    b.level.fires.push(Fire { pos: at + Y * (high + 0.05), size: s, color: vec3(1., 0.62, 0.28), light: 1.1 });
}

/// Spring in a shell of stone: its back looks along `-yaw`.
pub(super) fn spring(b: &mut Builder, at: Vec3, yaw: f32, r: f32) {
    turned(b, at, &[(r, -0.3), (r, 0.1), (r * 0.94, 0.14), (r * 0.94, 0.4), (r * 1.06, 0.48), (r * 1.06, 0.6), (r * 1.02, 0.63), (r * 0.86, 0.63), (r * 0.84, 0.2), (0., 0.16)], 32, LIMEWASH, at.y);
    let f = Frame3::yaw(at, yaw);
    let g = b.buf(Mat::Plaster, at);
    g.tint = TURQUOISE;
    g.lathe(Frame3::at(at), &[(r * 0.95, 0.19), (r * 0.965, 0.2), (r * 0.965, 0.34), (r * 0.95, 0.35)], 32, false);
    // Ribs of the shell.
    for k in 0..9 {
        let a = (k as f32 - 4.) * 0.33;
        let d = f.rot * vec3(a.sin(), a.cos(), 0.);
        let back = f.p(vec3(0., 0.5, -r * 0.72));
        g.tint = if k % 2 == 0 { BONE } else { TURQUOISE };
        let bow = |t: f32| back + d * (t * 1.5) + f.rot * Z * (0.55 * (t * 2.6).sin() * 0.5);
        g.tube(&[bow(0.), bow(0.35), bow(0.7), bow(1.)], 0.09, 0.19, 8);
    }
    g.tint = Vec3::ONE;
    b.disc_of_water(at + Y * 0.5, r * 0.85);
    let mut hull = Buf::default();
    hull.lathe(Frame3::at(at), &[(r, -0.2), (r * 1.05, 0.63), (0., 0.63)], 16, false);
    b.mesh_hull(&hull, Surface::Stone);
    b.hull_at(Frame3::yaw(f.p(vec3(0., 1.2, -r * 0.6)), yaw), vec3(1., 0.75, 0.2), Surface::Stone);
}
impl Builder {
    fn disc_of_water(&mut self, at: Vec3, r: f32) {
        let g = self.buf(Mat::Water, at);
        for k in 0..20 {
            let [a, c] = [k, k + 1].map(|k| at + yaw_dir(k as f32 / 20. * TAU) * r);
            g.quad([a, c, at, at], Y, [[0.4, 0.]; 4], [1.; 4]);
        }
    }
}

/// Fig on the crest of a wall, whose roots run down its face. As `strangler` of the kit, for many and for afar.
pub(super) fn fig(b: &mut Builder, crest: Vec3, yaw: f32, drop: f32, wide: f32, tree: f32, seed: i32) {
    let f = Frame3::yaw(crest, yaw);
    let h = |k: i32, s: i32| terrain::hash(seed * 7 + k, s, 23);
    let mut g = Buf::default();
    let bark = |p: Vec3| vec3(0.74, 0.64, 0.5) * (0.78 + 0.3 * terrain::noise(vec3(p.x * 2., p.y * 0.6, p.z * 2.)));
    let n = (3. + wide * 1.2) as i32;
    for k in 0..n {
        let goal = ((k as f32 + 0.5 + (h(k, 1) - 0.5) * 0.6) / n as f32 - 0.5) * wide;
        let r = (0.14 + 0.16 * h(k, 2)) * (1.2 - (goal / wide).abs());
        let mut p = vec![(f.p(vec3(goal * 0.1, 0.5, -0.6)), r * 1.5), (f.p(vec3(goal * 0.2, 0.1, 0.02)), r * 1.5)];
        let steps = (drop / 2.2).ceil() as i32;
        for i in 1..=steps {
            let t = i as f32 / steps as f32;
            let sway = (t * 7. + h(k, 3) * TAU).sin() * 0.3;
            p.push((f.p(vec3(goal * (0.25 + 0.75 * t.sqrt()) + sway, -drop * t, r * 0.45 + if i == steps { 0.14 } else { 0. })), r * (1.3 - 0.55 * t)));
        }
        p.push((f.p(vec3(goal * 1.15, -drop - 0.2, 0.9)), r * 0.35));
        limb(&mut g, &curve(&p, 3), 8, &bark);
    }
    let col = b.mesh_hull(&g, Surface::Wood);
    b.level.slopes.push(col);
    let base = f.p(vec3(0., -0.1, -0.7));
    let top = base + Y * tree + f.rot * vec3((h(0, 9) - 0.5) * 1.5, 0., 0.9);
    limb(&mut g, &curve(&[(base - Y * 0.3, 0.2 + tree * 0.09), (base.lerp(top, 0.5) + Y * 0.3, 0.14 + tree * 0.05), (top, 0.12)], 4), 10, &bark);
    b.buf(Mat::Wood, crest).append(&g, Mat4::IDENTITY);
    let spread = tree * 0.66;
    let leaves = b.buf(Mat::Leaf, crest);
    terrain::crown(leaves, top + Y * spread * 0.2, spread, 0., seed as u32 + 5);
    for s in [-1., 1.] {
        terrain::crown(b.buf(Mat::Leaf, crest), top + f.rot * vec3(s * spread * 0.95, -spread * 0.25, 0.3), spread * 0.62, 0.15, seed as u32 + 8 + (s > 0.) as u32);
    }
}

/// Water spiral carved on a wall. `yaw` looks out of it.
pub(super) fn spiral(b: &mut Builder, at: Vec3, yaw: f32, r: f32, tint: Vec3) {
    let f = Frame3::yaw(at, yaw);
    let g = b.buf(Mat::Plaster, at);
    g.tint = tint;
    let p: Vec<Vec3> = (0..=26).map(|i| {
        let t = i as f32 / 26.;
        let a = t * TAU * 2.1;
        f.p(vec3(a.cos(), a.sin(), 0.) * r * (0.1 + 0.9 * t) + Z * 0.02)
    }).collect();
    g.tube(&p, r * 0.06, r * 0.11, 6);
    g.tint = Vec3::ONE;
}
