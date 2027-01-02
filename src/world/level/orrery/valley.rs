//! The sunken caldera is continuous from the lower mill to the high
//! observatory. Its outcrops, snow line and light use the same relief.
use super::super::shapes::box_uv;
use super::*;
use terrain::{fbm, hash, smooth};

/// Shoulders that the mountain lends to what stands on it: a place with the height of the ground there, how far that reaches, and where the
/// natural slope takes over again. Later ones cut into earlier ones.
const SHOULDERS: [(Vec3, f32, f32); 17] = [
    // The rim over the pilgrims' tunnel, and the garden in front of it.
    (vec3(-52., 29., -148.), 18., 40.),
    (vec3(-88., 30., -118.), 8., 30.),
    (vec3(-16., 26., -122.), 6., 28.),
    (vec3(-54., 5.5, -104.), 15., 21.),
    (vec3(-51., 3., -82.), 8., 17.),
    // Storm Peak, from its summit down.
    (vec3(92., 96., 204.), 14., 46.),
    (vec3(58., 74., 152.), 5., 24.),
    (vec3(130., 78., 186.), 6., 28.),
    (vec3(104., 61., 90.), 17., 27.),
    (vec3(112., 55., 163.), 11., 20.),
    (vec3(84., 56., 160.), 17., 27.),
    (vec3(80., 47.5, 111.), 13., 21.),
    (vec3(107., 50., 142.), 5., 12.),
    (vec3(104., 44., 121.), 13., 19.),
    (vec3(108., 45., 134.), 6., 11.),
    (vec3(109., 48., 150.5), 4.5, 9.),
    // Under the treasury.
    (vec3(135., 57., 92.), 6., 15.),
];

/// The visible ground of the valley. Nothing stands on it directly: paths and gardens bring their own.
pub(super) fn ground(x: f32, z: f32) -> f32 {
    point(x, z).y
}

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
    for (c, near, far) in SHOULDERS {
        let d = (vec2(x - c.x, z - c.z)).length() + hummock * 2.4;
        let k = smooth(far, near, d);
        base += (c.y + (hummock * 3. + ledges) * (1. - 0.5 * k) - base) * k;
    }
    // The bore of the tunnel stays clear.
    if (x + 52.).abs() < 9. && (-164.0..-118.).contains(&z) {
        base = base.min(10.);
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
        (vec3(104., 66., 90.), 20.),
        (vec3(80., 52., 110.), 12.),
        (vec3(84., 61., 160.), 19.),
        (vec3(112., 60., 164.), 12.),
        (vec3(-54., 11., -106.), 16.),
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
            // The old intake behind the west curtain of the cistern is hollow.
            let hollow = Aabb::new(vec3(57., 0., -53.), vec3(86., 15., -39.));
            if hollow.distance(top - Y * h * 1.13) < size.x.max(size.z) * 1.35 && i < 24 {
                continue;
            }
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
    // A belt of pine and fir below the highest firn, in stands with clearings between them so the skyline has quiet intervals.
    for i in 0..48 {
        let angle = TAU * hash(i, 38, 44);
        let q = vec3(20., 0., 12.) + vec3(angle.cos(), 0., angle.sin()) * (140. + hash(i, 12, 55) * 69.);
        for j in 0..18 {
            let x = q.x + (hash(i, j, 1) - 0.5) * 32.;
            let z = q.z + (hash(i, j, 2) - 0.5) * 31.;
            stand(b, x, z, i * 31 + j, 0.24);
        }
    }
    // Nearer ones on the shoulders that she walks past.
    for (c, r, n) in [(vec3(-88., 0., -118.), 26., 16), (vec3(-16., 0., -122.), 24., 14), (vec3(62., 0., 146.), 15., 9), (vec3(128., 0., 176.), 18., 10), (vec3(84., 0., 190.), 22., 12)] {
        for j in 0..n {
            let a = TAU * hash(j, 7, c.x as i32);
            let d = r * hash(j, 9, c.z as i32).sqrt();
            stand(b, c.x + a.cos() * d, c.z + a.sin() * d, 4000 + j * 7 + c.x as i32, 0.6);
        }
    }
    b.water_rect(vec2(-340., -340.), vec2(340., 340.), -15., 30.);
}

/// One tree where the slope lets it grow and nobody walks.
fn stand(b: &mut Builder, x: f32, z: f32, seed: i32, share: f32) {
    let p = point(x, z);
    let steep = [(x + 2., z), (x - 2., z), (x, z + 2.), (x, z - 2.)].into_iter().any(|(u, v)| (point(u, v).y - p.y).abs() > 2.55);
    let flight = x > 109. && (z - 52.).abs() < 23.;
    let busy = vec2(x + 52., z + 112.).length() < 31. || vec2(x - 84., z - 160.).length() < 24. || vec2(x - 104., z - 132.).length() < 24. || vec2(x - 112., z - 163.).length() < 19.;
    if steep || flight || busy || p.y > 84. || p.y < 0. {
        return;
    }
    terrain::conifer(b, p - Y * 0.5, 5.5 + 6.5 * hash(seed, 3, 9), share, seed as u32);
}
