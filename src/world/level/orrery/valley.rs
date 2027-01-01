//! The sunken caldera is continuous from the lower mill to the high
//! observatory. Its outcrops, snow line and light use the same relief.
use super::super::shapes::box_uv;
use super::*;
use terrain::{fbm, hash, smooth};

fn point(x: f32, z: f32) -> Vec3 {
    let p = vec3(x, 14., z);
    let hummock = fbm(p * 0.039);
    let ledges = terrain::noise(p * 0.13);
    let summit = (z * 0.29 + 13.).clamp(-4., 44.);
    let outside = (x - 20.).abs().max((z - 13.).abs()) - 116.;
    let apron = smooth(-12., 56., outside);
    let mass = fbm((p + vec3(46., 57., 38.)) * 0.012);
    let ridge = 1. - (mass * 1.5).abs();
    // Large folds set the distant silhouette. Suppress wavelengths below
    // the coarse grid spacing so the skyline does not turn into needles.
    let detail = 1. - smooth(138., 246., x.abs().max(z.abs()));
    let fold = (x * 0.019 + mass * 1.37).sin() * (z * 0.012 + 0.78).cos();
    let height = 26.
        + ridge * 24.
        + mass * 39.
        + fold * 40.
        + hummock * (6. + detail * 13.)
        + ledges * 2. * detail;
    let pass = smooth(111., 219., x) * smooth(119., 18., (z - 52. - (x - 155.) * 0.51).abs());
    let mut floor = summit - 18. + hummock * (5. + detail * 8.) + ledges * 2. * detail;
    // Water draining to the south separates the two slopes and comes
    // out under the crescent carriage.
    floor -= smooth(24., 0., (x - 35. - z * 0.23).abs()) * 29.;
    let mut base = (floor + apron * height) * (1. - pass * 0.87);
    // Cut the foundation bed below the cistern, including its wet steps.
    if (78.0..=131.).contains(&x) && (-60.0..=-6.).contains(&z) {
        base = base.min(5.84);
    }
    vec3(x, base, z)
}

pub(super) fn build(b: &mut Builder) {
    // Coarser at a distance. Break up the silhouette and the grid with
    // a deterministic displacement, shared by adjacent triangles.
    let coord = |i: i32| {
        let v = i as f32;
        3. * v + v.signum() * ((v.abs() - 50.).max(0.) * 0.41).powi(2)
    };
    let corner = |i: i32, j: i32| {
        point(
            coord(i) + hash(i, j, 101) * 1.9,
            coord(j) + hash(i, j, 102) * 1.9,
        )
    };
    let vertex = |i, j| {
        let p = corner(i, j);
        let u = corner(i + 1, j) - corner(i - 1, j);
        let v = corner(i, j + 1) - corner(i, j - 1);
        (p, v.cross(u).normalize_or(Y))
    };
    let mut edge: Vec<_> = (-86..=86).map(|j| vertex(-86, j)).collect();
    for i in -86..86 {
        let next: Vec<_> = (-86..=86).map(|j| vertex(i + 1, j)).collect();
        for j in 0..edge.len() - 1 {
            let corners = [edge[j], edge[j + 1], next[j + 1], next[j]];
            let quad = corners.map(|v| v.0);
            for [a, c, d] in [[0, 1, 2], [2, 3, 0]] {
                let n = (quad[c] - quad[a]).cross(quad[d] - quad[a]).normalize_or(Y);
                let center = (quad[a] + quad[c] + quad[d]) / 3.;
                let rock = b.buf(Mat::Rock, center);
                let [x, y, z] = [a, c, d].map(|k| {
                    let p = quad[k];
                    let n = n.lerp(corners[k].1, 0.82).normalize_or(Y);
                    let snow = smooth(79., 103., p.y + 14. * n.y + 12. * terrain::noise(p * 0.07));
                    let turf = smooth(0.51, 0.92, n.y) * smooth(68., 38., p.y);
                    let hue = terrain::noise(p * 0.021);
                    let scree = vec3(0.46, 0.57, 0.69) + vec3(0.11, 0.042, -0.025) * hue;
                    let c = scree.lerp(vec3(0.35, 0.59, 0.42) + Vec3::splat(0.059 * hue), turf);
                    let band = 0.87 + 0.1 * (p.y * 0.6 + terrain::noise(p * 0.11)).sin();
                    rock.vert(
                        p,
                        n,
                        box_uv(p, n, 10.),
                        (c * band).lerp(vec3(1., 0.98, 0.96), snow),
                        0.,
                    )
                });
                rock.tri(x, y, z);
            }
        }
        edge = next;
    }
    // Irregular slopes under the buildings and scree at the foot of
    // the aqueduct replace the old forest of isolated vertical supports.
    for (i, (p, r)) in [
        (A, 16.),
        (J, 16.),
        (B, 16.),
        (K, 16.),
        (C, 17.),
        (L, 16.),
        (D, 17.),
        (M, 15.),
        (E, 17.),
        (N, 16.),
        (F, 17.),
        (O, 17.),
        (G, 14.),
        (H, 18.),
        (vec3(-48., 15., -26.), 10.),
        (vec3(26., 21., 3.), 12.),
        (vec3(0., 26., -63.), 16.),
        (vec3(0., 22., -34.), 8.),
        (vec3(104., 7., -33.), 26.),
        (vec3(80., 18., -33.), 9.),
        (vec3(127., 20., -28.), 12.),
        (vec3(-84., 37., 54.), 11.),
        (vec3(143., 63., 51.), 11.),
        (vec3(80., 13., 2.), 10.),
    ]
    .into_iter()
    .enumerate()
    {
        let seed = i as i32 * 71;
        let depth = if p.y > 30. { 16. } else { 7. };
        for k in 0..10 {
            let t = (k as f32 + hash(seed, k, 4)) * PI / 5.;
            let dir = vec3(t.sin(), 0., t.cos());
            let offset = r * (0.65 + hash(seed, k, 8) * 0.31);
            let h = 11. + p.y * 0.45;
            let top = p + dir * offset - Y * (depth + hash(seed, k, 7) * 6.);
            let size = vec3(r * 0.67, h, r * (0.45 + hash(k, seed, 3) * 0.44));
            let mut rock = terrain::boulder(top - Y * h * 1.13, size, seed + k);
            for v in &mut rock.verts {
                let [x, y, z] = v.pos;
                if (78.0..=131.).contains(&x) && (-60.0..=-6.).contains(&z) {
                    v.pos[1] = y.min(5.36 + 0.39 * (x * 0.22 + z * 0.386 + k as f32).sin());
                }
                let shade = 0.58 + 0.22 * hash(seed, k, 9);
                for channel in &mut v.color[0..3] {
                    *channel = (*channel as f32 * shade) as u8;
                }
            }
            b.buf(Mat::Rock, top).append(&rock, Mat4::IDENTITY);
        }
    }
    // A belt of juniper and pine below the highest firn. Cluster
    // canopies on a few shoulders so the skyline has quiet intervals.
    let mut wood = Model::new();
    for k in 0..7 {
        let r = 1.8 - k as f32 * 0.22;
        let t = vec3(0., 1.3 + k as f32 * 0.9, 0.);
        let g = buf(&mut wood, Mat::Cloth);
        g.tint = vec3(0.18, 0.37, 0.35) * (0.83 + k as f32 * 0.03);
        let twig = |j: i32| {
            let a = j as f32 * TAU / 8. + k as f32 * 1.317;
            let d = vec3(a.sin(), 0., a.cos());
            let p = t + d * r * (0.66 + hash(k, j, 29) * 0.61) - Y * hash(k, j, 42) * 0.8;
            (p, p + Y * 0.48 - d * r * 0.26)
        };
        for j in 0..8 {
            let (u, a) = twig(j);
            let (v, c) = twig((j + 1) % 8);
            let top = t + Y * (1.84 - k as f32 * 0.09);
            let n = (v - u).cross(top - u).normalize_or(Y);
            g.quad([u, v, c, a], n, [[0.; 2]; 4], [0.51, 0.64, 0.92, 0.98]);
            g.quad([a, c, top, top], n, [[0.; 2]; 4], [0.93, 0.91, 1., 1.]);
        }
    }
    buf(&mut wood, Mat::Wood).tube(&[-Y * 2.3, Y * 5.4], 0.22, 0.11, 6);
    for i in 0..48 {
        let angle = TAU * hash(i, 38, 44);
        let q = vec3(20., 0., 12.)
            + vec3(angle.cos(), 0., angle.sin()) * (140. + hash(i, 12, 55) * 69.);
        for j in 0..18 {
            let x = q.x + (hash(i, j, 1) - 0.5) * 32.;
            let z = q.z + (hash(i, j, 2) - 0.5) * 31.;
            let p = point(x, z);
            let steep = [(x + 2., z), (x - 2., z), (x, z + 2.), (x, z - 2.)]
                .into_iter()
                .any(|(u, v)| (point(u, v).y - p.y).abs() > 2.55);
            if steep || p.y > 71. || p.y < 0. || (x > 109. && (z - 52.).abs() < 23.) {
                continue;
            }
            let scale = Vec3::splat(0.61 + hash(i, j, 3) * 0.94);
            let xf = Mat4::from_scale_rotation_translation(
                scale,
                Quat::from_rotation_y(i as f32),
                p - Y,
            );
            for (&mat, g) in &wood {
                b.buf(mat, p).append(g, xf);
            }
        }
    }
    b.water_rect(vec2(-340., -340.), vec2(340., 340.), -15., 30.);
}
