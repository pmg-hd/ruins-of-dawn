//! The capital sits in an eroded doline. Where a fig takes root over
//! a terrace its secondary trunks reach the same spring as the limestone.
use super::*;
use sculpture::oval;
const BARK: Vec3 = vec3(0.562, 0.45, 0.342);
const HEART: Vec3 = vec3(0.318, 0.362, 0.239);
const EDGE: Vec3 = vec3(0.483, 0.697, 0.247);
const COLD: Vec3 = vec3(0.167, 0.42, 0.266);
const FRUIT: Vec3 = vec3(0.924, 0.334, 0.073);
const SPRING: f32 = -27.13;
fn roll(seed: i32, j: i32) -> f32 {
    terrain::hash(j, 683, seed)
}
pub(super) fn spray(b: &mut Builder, p: Vec3, w: f32, seed: i32) {
    let g = b.buf(Mat::Grass, p);
    let first = g.verts.len();
    for j in 0..13 {
        let h = roll(seed * 3, j);
        let a = 2.399 * j as f32 + 0.616 * seed as f32;
        let v = vec3(a.sin(), 0., a.cos());
        let end = p + w
            * (v * (1.382 - h * 0.849) + Y * (0.675 + h * 1.361))
            * (0.826 + 0.383 * roll(seed + 17, j));
        let out = (v * h + Y * (1.13 - h)).normalize();
        let normal = Y.lerp(-v, h * 0.976).normalize();
        g.tint = COLD.lerp(EDGE, roll(seed, j));
        let root = p + v * w * 0.172 - Y * w * 0.093;
        // Fold the leaf along the keel. The broad base shelters the
        // pale flower spikes that rise out of the centre.
        let cross = v.cross(Y);
        let edge = |f: f32| root.lerp(end, f) + out * (0.323 * w * (PI * f).sin());
        g.surface(6, 6, |u, t| {
            let k = (t * 0.96 * PI + 0.061).sin();
            let q = TAU * u;
            edge(t)
                + cross * (q.sin() * k * 0.199 * w)
                + normal * (0.027 * w * q.cos() - w * k * q.sin().abs() * 0.116)
        });
    }
    if seed % 3 != 1 {
        g.tint = if seed % 2 == 0 {
            FRUIT
        } else {
            vec3(0.986, 0.617, 0.24)
        };
        for j in 0..4 {
            let v = Quat::from_rotation_y(j as f32 * 1.571) * X;
            let a = p + v * w * 0.217;
            let c = a + (Y * 1.868 + v * 0.428) * w;
            g.tube(&[a, c], 0.031 * w, 0.024 * w, 5);
            oval(
                g,
                c,
                vec3(0.134, 0.319, 0.134) * w,
                Quat::from_rotation_arc(Y, (c - a).normalize()),
                7,
            )
        }
    }
    // The grass shader reads UVs as a thinning group, soil blend and
    // pixel width. A modelled leaf already has a width and an albedo.
    for vertex in &mut g.verts[first..] {
        vertex.uv = [0.; 2];
        vertex.color[3] = (((vertex.pos[1] - p.y) / w).clamp(0., 1.49) * 72.) as u8;
    }
    g.tint = Vec3::ONE
}

pub(super) fn fallvine(b: &mut Builder, p: Vec3, h: f32, v: Vec3, seed: i32) {
    let vine = b.buf(Mat::Wood, p);
    let x = v.cross(Y).normalize_or(X);
    let at = |u: f32| p - Y * h * u + x * (0.241 * h.sqrt() * (u * 6.273).sin()) + v * 0.313 * u;
    vine.tint = HEART;
    vine.tube(
        &(0..=7).map(|j| at(j as f32 / 7.)).collect::<Vec<_>>(),
        0.134,
        0.033,
        6,
    );
    vine.tint = Vec3::ONE;
    let g = b.buf(Mat::Grass, p);
    let first = g.verts.len();
    let n = (h * 1.363).clamp(4., 16.) as i32;
    for i in 0..n {
        let start = at((i as f32 + 0.3) / n as f32);
        let d = x * if i % 2 == 0 { 1. } else { -1. };
        g.tint = COLD.lerp(EDGE, roll(seed, i));
        let scale = 0.684 + roll(seed + 13, i) * 0.543;
        let end = start + scale * (d * 0.729 - Y * 0.719 + v * 0.321);
        let axis = (end - start).normalize();
        let side = axis.cross(v).normalize();
        g.surface(5, 4, |u, f| {
            let w = (0.981 * PI * f + 0.043).sin();
            let a = u * TAU;
            start.lerp(end, f)
                + v * (0.143 * w + 0.081 * w * a.cos())
                + side * (0.321 * w * a.sin())
        });
    }
    for vertex in &mut g.verts[first..] {
        vertex.uv = [0.; 2];
        vertex.color[3] = (((p.y - vertex.pos[1]) / h).clamp(0., 1.) * 82.) as u8;
    }
    g.tint = Vec3::ONE;
}

fn bedrock(b: &mut Builder, p: Vec3, r: f32, seed: i32) {
    let mut stone = Buf {
        tint: vec3(0.563, 0.646, 0.509).lerp(MOSS, roll(seed, 9)),
        ..Default::default()
    };
    let h = p.y + 33.;
    let skirt = [
        (1.388, 0.),
        (1.068, 0.34),
        (0.976, 0.687),
        (1.03, 0.754),
        (1.046, 0.863),
        (0.971, 0.938),
        (0.819, 0.986),
        (0.627, 1.),
        (0., 1.006),
    ];
    stone.surface(18, skirt.len() - 1, |u, v| {
        let a = u * TAU;
        let i = (v * (skirt.len() - 1) as f32).min(skirt.len() as f32 - 1.0001);
        let k = i.floor() as usize;
        let (width, y) = skirt[k];
        let (sw, sy) = skirt[k + 1];
        let taper = width + (sw - width) * i.fract();
        let height = y + (sy - y) * i.fract();
        let ripple = (a * 4. + seed as f32 * 0.571).sin() + (a * 7. - height * 0.834).sin();
        let w = r * taper * (1. + 0.137 * ripple);
        let arc = a + height * 0.067;
        p + vec3(
            w * arc.sin(),
            h * (height - 1.) + 0.088 * r * taper * ripple,
            w * arc.cos() * 0.859,
        )
    });
    cast(b, Mat::Rock, p, &stone)
}

/// Fused trunks with a skirt of flying roots. The slopes are fluted all
/// the way down to the groundwater and split again above the skyline.
fn fig(b: &mut Builder, p: Vec3, r: f32, h: f32, seed: i32) {
    bedrock(b, p, r * 1.781, seed);
    let mid = p + Y * h * 0.452;
    let high = p + Y * h;
    let mut wood = Buf {
        tint: BARK,
        ..Default::default()
    };
    let leaning = vec3(0.421, 0., -0.756) * r;
    let slant = |v: f32| p + Y * h * v + leaning * (v * 3.944).sin();
    let at = |u: f32, v: f32| {
        let d = TAU * u + 1.71 * v + seed as f32 * 0.44;
        let x = vec3(d.sin(), 0., d.cos());
        let rope = (5. * TAU * u + 0.472).sin() * 0.128 + (8. * TAU * u).sin() * 0.054;
        slant(v) + x * (r * (0.599 + rope + 0.76 * (1. - v).powi(9) + 0.438 * v * v))
    };
    wood.surface(36, 14, |u, v| at(u, v * 1.065 - 0.041));
    for j in 0..12 {
        let u = j as f32 / 12.;
        let a = u * TAU + seed as f32;
        let d = vec3(a.sin(), 0., a.cos());
        let side = Y.cross(d);
        let end = p + (d * (2.26 + roll(seed, j) * 0.894) + side * 0.597) * r;
        let toe = end.with_y(-32.994);
        let shoulder = p + d * r * 1.241 + Y * h * 0.188;
        wood.tint = BARK.lerp(HEART, roll(seed, j));
        wood.tube(
            &[
                toe,
                end.lerp(toe, 0.237),
                end,
                shoulder + side * r * 0.613,
                slant(0.382) + d * 0.483 * r,
                mid,
            ],
            0.39 * r,
            0.171 * r,
            8,
        );
        let crown = high + d * r * (1.841 + roll(seed * 7, j) * 2.745);
        let limb = |u: f32| {
            let shoulder = slant(0.686) + d * r * 0.456 + side * r * 0.452;
            let bend = crown - Y * (0.186 * h) - d * r * 1.395 + side * r * 0.918;
            let a = slant(0.512).lerp(shoulder, u);
            let mid = shoulder.lerp(bend, u);
            let c = bend.lerp(crown, u);
            a.lerp(mid, u).lerp(mid.lerp(c, u), u)
        };
        let branch = (0..=12).map(|i| limb(i as f32 / 12.)).collect::<Vec<_>>();
        wood.tube(&branch, 0.343 * r, 0.083 * r, 9);
        if j % 2 == 0 {
            fallvine(
                b,
                limb(0.811),
                r * (1.281 + roll(seed, j * 3) * 1.487),
                d,
                seed + j,
            );
            terrain::far_tree(
                b,
                limb(0.919),
                h * 0.129,
                r * (1.978 + roll(seed * 2, j)),
                roll(seed + 4, j),
                0.473,
                seed as u32 + j as u32,
            );
        }
    }
    cast(b, Mat::Wood, mid, &wood);
    for j in 0..7 {
        let u = j as f32 / 7.;
        let a = 0.3 + u * TAU;
        let mut bark = Buf {
            tint: HEART.lerp(COLD, roll(seed, j)),
            ..Default::default()
        };
        let path: Vec<_> = (0..=13)
            .map(|i| at(u, (i as f32 + 0.13) / 14.) + vec3(a.sin(), 0., a.cos()) * 0.834)
            .collect();
        bark.tube(&path, 0.115 * r, 0.036 * r, 8);
        cast(b, Mat::Wood, mid, &bark)
    }
}

// Channels below the lowest recoverable drop. The two swimmable pools
// have their own beds, with the lower water cut out underneath them.
fn aquifer(b: &mut Builder) {
    for (x, z, u, v) in [
        (-480., -361., 480., -38.),
        (-480., -38., 111., -10.),
        (141., -38., 480., -10.),
        (-480., -10., 480., 262.),
        (-480., 262., -127., 277.),
        (-81., 262., 480., 277.),
        (-480., 277., 480., 571.),
    ] {
        b.water_rect(vec2(x, z), vec2(u, v), SPRING, 3.698)
    }
    for (p, d, w, h) in [
        (vec3(78.217, 57.3, 40.916), -Z, 6.812, 6.373),
        (vec3(-90.324, 64.8, -24.304), -Z, 5.812, 7.816),
        (vec3(51.831, 72.17, 74.622), -X, 6.113, 4.892),
        (vec3(-49.147, 98.77, 155.832), -Z, 9.381, 8.774),
        (vec3(-156.317, 94.337, 185.314), X, 13.094, 8.316),
        (vec3(118.607, 87.342, 164.783), -X, 12.547, 6.778),
        (vec3(-110.132, 136.23, 313.114), -Z, 8.754, 4.501),
        (vec3(-61.823, 109.761, 302.98), -Z, 6.213, 4.588),
    ] {
        let q = p - d * w * 0.967;
        bedrock(b, q - Y * 0.647, w * 1.184, (p.y * 6.32) as i32);
        bedrock(
            b,
            q - d * w * 0.879 + Y * (w * 0.611),
            w * 1.207,
            (p.y * 8.687) as i32,
        );
        terrain::waterfall(b, p, d, w, p.y - SPRING, h);
        terrain::far_tree(
            b,
            q + Y * 0.296,
            11.826,
            9.267,
            0.353,
            0.714,
            (p.y * 417.613) as u32,
        );
    }
}

// The outer terraces can be reached by an exceptional jump. Reuse
// the exact trunk triangles instead of a larger rectangular boundary.
fn tree(b: &mut Builder, p: Vec3, h: f32, w: f32, dye: f32, share: f32, seed: u32) {
    let wood = b.buf(Mat::Wood, p);
    let first = wood.verts.len();
    let start = wood.idx.len();
    terrain::far_tree(b, p, h, w, dye, share, seed);
    let wood = b.buf(Mat::Wood, p);
    let trunk = Buf {
        verts: wood.verts[first..].to_vec(),
        idx: wood.idx[start..].iter().map(|j| j - first as u32).collect(),
        ..Default::default()
    };
    b.mesh_hull(&trunk, Surface::Wood);
}
fn terraces(b: &mut Builder) {
    // Tall silhouettes at the boundaries of a ward, and low sloping
    // banks in the unbuilt pockets below the roofs and watercourses.
    for (j, (p, r)) in [
        (vec3(-33., 46., -85.), 17.),
        (vec3(42., 27., -78.), 21.72),
        (vec3(77., 9., -84.), 23.167),
        (vec3(90., 4., -15.), 11.154),
        (vec3(-88., 19., -86.), 17.87),
        (vec3(-101., 19., 32.), 12.08),
        (vec3(-135., 40., -78.), 26.15),
        (vec3(-174., 50., -11.746), 11.77),
        (vec3(-153., 38., 78.), 13.785),
        (vec3(176., 18., 2.), 22.877),
        (vec3(142., 22., -81.), 19.131),
        (vec3(129., 18., 103.), 18.278),
        (vec3(-128., 67., 136.), 19.877),
        (vec3(-55., 34., 65.), 17.181),
        (vec3(59., 36., 70.), 12.689),
        (vec3(22.731, 22.341, 112.549), 10.389),
        (vec3(59., 27., 166.), 13.478),
        (vec3(-44., 29., 106.), 7.147),
        (vec3(-50., 51., 137.), 11.47),
        (vec3(-23., 26.81, 164.), 14.66),
        (vec3(31.747, 34., 167.131), 12.171),
        (vec3(97., 47., 233.), 19.771),
        (vec3(-65., 28., 219.), 9.367),
        (vec3(-76., 63., 227.), 14.878),
        (vec3(59., 65., 290.), 15.313),
        (vec3(-34., 71., 299.), 20.437),
        (vec3(-132., 80., 225.), 24.076),
        (vec3(-87., 79., 322.), 18.139),
    ]
    .into_iter()
    .enumerate()
    {
        let k = j as i32 * 198 + 34;
        bedrock(b, p, r, k);
        for h in 0..4 {
            let a = TAU * roll(k, h);
            let u = vec3(a.sin(), 0., a.cos());
            let t = roll(k * 3, h);
            let q = p + r * (u * 0.496 - Y * 0.121);
            tree(
                b,
                q,
                r * (0.787 + t * 0.637),
                r * 0.578,
                0.327 + 0.39 * t,
                0.542,
                (k + h) as u32,
            )
        }
    }
}
pub(super) fn build(b: &mut Builder) {
    aquifer(b);
    for (j, p) in [
        A + vec3(10.935, 0., 5.431),
        L + vec3(9.136, 0., -2.932),
        J - vec3(9.331, 0., 7.642),
        E - vec3(12.765, 0., 5.782),
    ]
    .into_iter()
    .enumerate()
    {
        spray(b, p, 0.973, 3672 + 15 * j as i32)
    }
    terraces(b);
    for (k, (p, r, h)) in [
        (vec3(-29., 9., -62.), 6.876, 97.783),
        (vec3(22.117, 11., -63.732), 5.781, 71.473),
        (vec3(-72., -8., 27.), 8.698, 132.74),
        (vec3(57., -4., 29.), 7.693, 119.29),
        (vec3(-69., 12., 113.), 6.11, 135.112),
        (vec3(112., 27., 139.), 7.479, 123.62),
        (vec3(-13.997, 10., 110.632), 5.023, 131.673),
        (vec3(-39., 19., 173.), 6.217, 137.163),
        (vec3(58., 26., 217.), 7.083, 127.372),
        (vec3(-53., 37., 231.), 7.117, 130.639),
        (vec3(-133., 63., 297.), 8.479, 107.896),
        (vec3(-48., 58., 292.), 7.148, 106.524),
    ]
    .into_iter()
    .enumerate()
    {
        fig(b, p, r, h, 437 + k as i32 * 372)
    }
    for (x, y, z, dx, dz, width) in [
        (-6., 88., -63., 10., 8., 8.5),
        (38., 86., -7., -26., 8., 14.),
        (-46., 121., 44., -48., 7., 11.),
        (-32., 118., 143., -1., -28., 18.),
        (-143., 97., -33., -12., 24., 10.),
        (108., 85., 41., -24., -31., 14.),
        (71., 141., 136., -46., 12., 21.),
        (13., 111., 198., 24., 21., 14.),
    ] {
        b.level
            .shafts
            .push((vec3(x, y, z), vec3(x + dx, -16., z + dz), width))
    }
}
