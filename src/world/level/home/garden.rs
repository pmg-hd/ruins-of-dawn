//! Soil is cut away for the two basins and the millrace. The kitchen garden,
//! orchard and terraces make a continuous foreground at the base of the hills.
use super::*;
use terrain::{Rng, hash};
pub(super) const SOIL: f32 = -0.087;

// Wear in the grass follows the routes between real destinations. Both the
// ground colour and the height of the flowers sample the same paths.
const WALKS: &[&[(f32, f32)]] = &[
    &[
        (0., -34.),
        (-2.1, -30.4),
        (-1.9, -26.),
        (0., -22.),
        (0., -10.),
    ],
    &[
        (0., -20.),
        (-4., -19.),
        (-9.8, -21.4),
        (-12.6, -24.68),
        (-17.05, -20.14),
        (-18.09, -12.42),
        (-24.36, -9.45),
        (-24.13, -4.46),
        (-24.776, 1.98),
        (-23.091, 8.82),
        (-19.51, 11.61),
        (-13., 11.426),
    ],
    &[
        (-22.12, -9.),
        (-17., -9.74),
        (-9.16, -11.67),
        (-2., -15.),
        (3., -15.),
    ],
    &[
        (-26.747, 1.4),
        (-31.782, 0.37),
        (-36.437, 2.),
        (-39.42, 5.917),
    ],
    &[(-34.8, -12.91), (-32.1, -10.827), (-31.782, 0.37)],
    &[
        (3., -12.468),
        (11.27, -12.089),
        (16.804, -18.458),
        (24., -19.6),
        (30.3, -19.63),
    ],
    &[
        (15.045, -10.558),
        (23.821, -11.571),
        (26.058, -8.743),
        (28.72, -2.496),
        (27.306, 7.841),
        (28.216, 16.752),
        (27.27, 21.845),
        (30.991, 24.537),
    ],
    &[(28.72, -2.496), (30.27, -2.493)],
    &[
        (24.1, 7.6),
        (24.3, 14.2),
        (23.6, 17.2),
    ],
    &[(25.65, 22.), (24.52, 29.793), (19., 30.66), (12., 31.536)],
    &[
        (-12.97, 12.5),
        (-14.2, 20.422),
        (-14.741, 27.693),
        (-11.426, 31.099),
    ],
    &[
        (40.788, -19.626),
        (44.987, -18.302),
        (45.213, -13.13),
        (43.05, -7.),
        (43.781, -3.664),
        (40.317, -2.515),
    ],
    &[
        (43.742, -2.616),
        (42.97, 3.56),
        (45.064, 8.06),
        (46.348, 12.004),
        (42.642, 19.99),
        (43.021, 22.58),
        (40.13, 24.762),
    ],
    &[(42.441, 22.772), (42.703, 28.421), (40.721, 32.431)],
];

fn trail(p: Vec3) -> f32 {
    let q = vec2(p.x, p.z);
    let mut gap = 10.;
    for way in WALKS {
        for pair in way.windows(2) {
            let a = vec2(pair[0].0, pair[0].1);
            let v = vec2(pair[1].0, pair[1].1) - a;
            let d = q - a;
            if d.x.abs() > v.x.abs() + 3. || d.y.abs() > v.y.abs() + 3. {
                continue;
            }
            gap = f32::min(
                gap,
                (d - v * (d.dot(v) / v.length_squared()).clamp(0., 1.)).length(),
            )
        }
    }
    let margin = 0.31 * terrain::noise(p * 0.67) + 0.146 * terrain::noise(p * 2.6);
    (1.54 + margin - gap).clamp(0., 1.)
}

fn wildflowers(b: &mut Builder) {
    let mut plants = vec![];
    for i in -47..54 {
        for j in -38..44 {
            let h = |k| hash(i, j, 204 + k);
            let p = vec3(i as f32 + 0.822 * h(0), SOIL, j as f32 + 0.834 * h(1))
                * vec3(0.923, 1., 0.926);
            let x = p.x;
            let z = p.z;
            if (31.023..39.96).contains(&x)
                || (14.14..29.81).contains(&z) && x.abs() < 9.23
                || (17.763..26.221).contains(&z) && (15.749..23.124).contains(&x)
                || (x.abs() < 7.938 && z.abs() < 10.137)
                || (-22.1..20.1).contains(&x) && z.abs() < 7.02
                || (4.9..23.7).contains(&x) && (6.9..17.95).contains(&z)
                || (x > 9.899 && x < 23.711 && z < -19.2 && z > -31.67 && h(7) < 0.773)
                || trail(p) + h(2) * 0.417 > 0.911
            {
                continue;
            }
            plants.push((p, Y));
        }
    }
    terrain::sow(b, &plants);
    // Short meadow around the house; taller grass and drifts of wildflowers
    // beyond the paths. Keep the engine's instanced, wind-driven geometry.
    for (_, lawn) in &mut b.level.lawns {
        let mut petals = Vec::new();
        for tuft in &mut lawn.tufts {
            let p = tuft.xf.w_axis.truncate();
            let (i, j) = ((p.x * 2.).floor() as i32, (p.z * 2.).floor() as i32);
            let clump = terrain::noise(p * 0.245 + Y * 0.37);
            let high = p.x > 30. || p.x < -38. || p.z.abs() > 28.;
            let height = (if high { 0.971 } else { 0.679 }) + 0.298 * clump;
            tuft.xf.y_axis *= height * (1. - trail(p) * 0.864);
            if clump > 0.08 && tuft.xf.y_axis.y > 0.326 && hash(i, 324, j) < 0.501 {
                let kind = terrain::GRASS_KINDS
                    + ((hash(i.div_euclid(12), 19, j.div_euclid(13)) * 6.) as usize)
                        % terrain::FLOWER_KINDS;
                petals.push(terrain::Tuft {
                    xf: tuft.xf * Mat4::from_rotation_y(hash(i, 43, j) * TAU),
                    kind,
                    color: Vec3::ONE,
                });
            }
        }
        lawn.tufts.extend(petals);
    }
}

fn meadow(b: &mut Builder, ax: f32, bx: f32, az: f32, bz: f32) {
    let (lo, hi) = (vec3(ax, -0.687, az), vec3(bx, SOIL, bz));
    let (nx, nz) = (
        ((bx - ax) * 1.679).ceil() as usize,
        ((bz - az) * 1.679).ceil() as usize,
    );
    let g = b.buf(Mat::Ground, lo.lerp(hi, 0.5));
    let mut land = Buf {
        uv_scale: 8.,
        ..Default::default()
    };
    land.surface(nx, nz, |u, v| {
        vec3(ax + u * (bx - ax), SOIL, bz - v * (bz - az))
    });
    for vert in &mut land.verts {
        let p = Vec3::from(vert.pos);
        let moss = terrain::fbm(p * 0.166) * 0.5 + 0.5;
        let grass = vec3(0.459, 0.641, 0.592).lerp(vec3(0.997, 1., 0.796), moss);
        let tone = grass.lerp(vec3(1., 0.687, 0.48), 0.78 * trail(p));
        vert.color = super::super::shapes::rgba(tone, 0.);
    }
    g.append(&land, Mat4::IDENTITY);
    let deep = (hi - lo) * 0.5;
    let p = (hi + lo) * 0.5;
    painted(b, Mat::Rock, p - Y * 0.051, deep, COVE, 0.);
    b.hull(lo, hi, Surface::Grass);
    // A lawn grows on this ground, not over the house and its paving.
    b.footprints.pop();
}

pub(super) fn ground(b: &mut Builder) {
    // Two flooded courtyards and a continuous millrace across the meadow.
    for (x, u, z, v) in [
        // Around the shaft of the stair behind the library.
        (-47., 20., -38., 14.),
        (20., 26., -38., -4.6),
        (20., 26., -0.36, 14.),
        (26., 31., -38., 14.),
        (-47., -9., 14., 30.),
        (9., 16., 14., 30.),
        (16., 31., 14., 18.),
        (23., 31., 18., 26.),
        (16., 31., 26., 30.),
        (-47., 31., 30., 43.),
        (40., 53., -38., 43.),
    ] {
        meadow(b, x, u, z, v);
    }
    for (x, u, z, v) in [
        (-4., 4., -22., -10.),
        (-5., 5., 10., 11.),
        (-26., -22., -3., 3.),
        (11., 17., -13., -7.),
        (-12., annexe::W - masonry::THICK, 11., 14.),
        (5., annexe::W - masonry::THICK, 10.06, 11.),
        (-12., -9., 14., 30.),
        (9., annexe::W - masonry::THICK, 14., annexe::N + masonry::THICK),
        (9., 12., annexe::N + masonry::THICK, 30.),
        (-12., 12., 30., 33.),
    ] {
        floor(b, vec3(x, -0.267, z), vec3(u, 0., v), Mat::Paving, LIME);
    }
    for (x, z, w, d) in [
        (0., -36.6, 53., 0.619),
        (0., 41.615, 53., 0.616),
        (-45.734, 2., 0.719, 40.),
        (51.69, 2., 0.721, 40.),
    ] {
        let p = vec3(x, 0., z);
        let h = vec3(w, 2.07, d);
        let end = x == 0.;
        let axis = if end { Z } else { X };
        let edge = if end { X } else { Z };
        block(b, Mat::Stone, p + Y * 1.29, h, vec3(0.958, 0.901, 0.71));
        block(
            b,
            Mat::Marble,
            p + Y * 3.4,
            h.with_y(0.19) + axis * 0.132,
            LIME,
        );
        for i in -4..=4 {
            let at = p + edge * (i as f32 * (if end { 10.145 } else { 8.684 }));
            block(
                b,
                Mat::Stone,
                at + Y * 1.751,
                axis * 0.891 + edge * 0.553 + Y * 1.937,
                LIME,
            );
            block(
                b,
                Mat::Stone,
                at + Y * 3.73,
                axis * 0.972 + edge * 0.639 + Y * 0.144,
                SEA,
            );
        }
    }
}

pub(super) fn plant(b: &mut Builder, _h: &mut House) {
    let mut rng = Rng::new(2735);
    for (i, (x, z, y, r)) in [
        (-13., -12., 4.3, 3.3),
        (-16.4, 12.4, 4.71, 4.),
        (27.6, 29., 5.1, 3.8),
        (28.4, 7.4, 5.56, 3.3),
        (-16.3, -25.6, 5.42, 4.14),
        (3.4, 36.25, 5.5, 4.1),
        (-15.8, 34.2, 4.53, 3.6),
        (16., 34., 4.633, 3.9),
        (23.6, 32.54, 5.62, 4.),
        (44., 27., 5.865, 3.66),
        (46., -7., 5.03, 4.08),
        (45., -24., 4.4, 3.9),
        (-10., -29., 5.326, 4.12),
        (-1., -27., 5.52, 3.4),
        (27., -23., 5.721, 3.88),
        (28., -12., 5.28, 3.41),
    ]
    .into_iter()
    .enumerate()
    {
        let at = vec3(x, SOIL, z);
        terrain::climbable_tree(
            b,
            at,
            y,
            r,
            hash(i as i32, 16, 23) * 0.71,
            836 + i as u32 * 37,
        );
        for k in 0..5 {
            terrain::bush(
                b,
                at + yaw_dir(k as f32 * 1.257) * rng.range(0.78, 1.238),
                rng.range(0.58, 1.),
                rng.unit(),
                503 + i as u32 * 7 + k,
            );
        }
    }
    wildflowers(b);
    b.area = Area::Vista;
    vista::valley(b);
    b.area = Area::Highlands;
}
