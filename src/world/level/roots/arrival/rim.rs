//! The forest on the rim: a hollow way between mossy banks, closed behind her by a fallen giant, and the overlook at the end of it.
use super::{super::kit::*, crag::*, *};
use terrain::hash;

/// Middle of the round bay of the overlook.
pub(super) const BAY: Vec2 = vec2(21., -135.4);
const BAY_RADIUS: f32 = 5.3;
/// The front of the terrace to both sides of the bay.
const FRONT: f32 = -132.6;
const WEST: f32 = 12.5;
const EAST: f32 = 28.4;

/// Edge of the overlook from west to east.
fn edge() -> Vec<Vec2> {
    let a = ((FRONT - BAY.y) / BAY_RADIUS).asin();
    let mut out = vec![vec2(WEST, -140.), vec2(WEST, FRONT)];
    out.extend((0..=12).map(|k| {
        let t = std::f32::consts::PI - a + (2. * a - std::f32::consts::PI) * k as f32 / 12.;
        BAY + vec2(t.cos(), t.sin()) * BAY_RADIUS
    }));
    out.extend([vec2(EAST, FRONT), vec2(EAST, -140.)]);
    out
}

pub(super) fn build(b: &mut Builder) {
    // ---------- The hollow way ----------
    b.area = Area::Exterior;
    let west = [(10.9, -137.5), (10.3, -140.5), (9.8, -146.), (10.6, -154.), (13.2, -163.), (16.6, -172.), (14.4, -182.), (13.4, -191.), (16.5, -198.5), (22.5, -202.)];
    let east = [(29.9, -137.5), (30.2, -140.5), (31.2, -146.), (29.4, -155.), (26.4, -163.), (31.8, -172.), (35., -182.), (34.8, -191.), (31., -198.5), (23., -202.4)];
    let tall = |k: usize| [5.6, 5.4, 6., 5.6, 6.4, 5.8, 6.2, 6.8, 6.4, 6.][k];
    let line = |l: &[(f32, f32)]| l.iter().enumerate().map(|(k, (x, z))| (vec2(*x, *z), tall(k))).collect::<Vec<_>>();
    // Going north from the edge, the way lies to the right of the western bank and to the left of the eastern one.
    bank(b, &line(&west), 1., 3);
    bank(b, &line(&east), -1., 8);
    // The giant that came down behind her.
    trunk(b, &[(vec3(7., 68.6, -199.6), 1.5), (vec3(14., 66.9, -198.), 1.8), (vec3(24., 65.5, -196.6), 2.), (vec3(33., 66., -195.8), 2.2), (vec3(39.5, 68.3, -195.4), 2.6)], 0.07, true);

    // ---------- The overlook ----------
    let front = Line::new(&edge(), 0.25, false);
    b.area = Area::Cliffs;
    terrace_wall(b, &front, 56.4, 64., 21);
    corbel(b);
    b.area = Area::Highlands;
    pave(b, &Plan::Poly(edge()), 64., &Paving { sign: Motif::Leaf, ..Paving::new(Style::Flagstone, 0.35, Rim::Cut, 22) });
    // Whole at the sides, broken down where the view is.
    let on = |t: f32, r: f32| vec3(BAY.x + t.sin() * r, 64., BAY.y + t.cos() * r);
    balustrade(b, vec3(WEST + 2.6, 64., FRONT - 0.35), vec3(BAY.x - 4.8, 64., FRONT - 0.35), 4);
    balustrade(b, vec3(BAY.x + 4.8, 64., FRONT - 0.35), vec3(EAST - 0.5, 64., FRONT - 0.35), 5);
    balustrade(b, vec3(EAST - 0.35, 64., FRONT - 0.5), vec3(EAST - 0.35, 64., -137.2), 9);
    for (k, s) in [-1., 1.].into_iter().enumerate() {
        balustrade(b, on(s * 0.98, 4.95), on(s * 0.55, 4.95), 6 + k as i32);
    }
    for k in 0..3 {
        let t = -0.32 + k as f32 * 0.31;
        let a = on(t - 0.1, 4.95);
        let c = on(t + 0.1, 4.95);
        low_wall(b, vec2(a.x, a.z), vec2(c.x, c.z), 64., 0.3 + 0.08 * hash(k, 3, 9), 40 + k);
    }

    // ---------- Growth ----------
    b.area = Area::Exterior;
    for (k, line) in [[(12.8, 2.2, -176.), (15.4, 1.1, -176.8), (17.4, 0.25, -178.6), (19.2, -0.1, -181.)], [(33.6, 2.6, -176.5), (31., 1.3, -177.6), (29.4, 0.25, -180.), (28.6, -0.1, -183.)], [(8.6, 2.4, -156.), (11.4, 1., -156.8), (13.6, 0.2, -155.6), (15.4, -0.1, -153.)]].into_iter().enumerate() {
        roots(b, &line.map(|(x, y, z)| vec3(x, 64. + y, z)), 0.34 - 0.05 * k as f32, 70 + k as i32);
    }
    thicket(b, vec2(31., -187.6), 2.6);
    thicket(b, vec2(18.8, -178.), 2.);
    thicket(b, vec2(26.8, -150.5), 2.);
    b.area = Area::Highlands;
    b.start_route(vec3(24., 64., -190.));
    for p in [vec3(25.4, 64., -178.), vec3(20., 64., -161.), vec3(21., 64., -146.), vec3(BAY.x, 64., BAY.y + 2.6), vec3(14.4, 64., -134.9)] {
        b.go(Move::Walk, p);
    }
}

/// Rock that carries the masonry of the overlook and runs back into the wall.
fn corbel(b: &mut Builder) {
    use terrain::noise;
    let line = resample(&edge().iter().map(|p| vec3(p.x, 0., p.y)).collect::<Vec<_>>(), 1.1);
    let rows: Vec<Vec<Vec3>> = line.iter().map(|p| {
        (0..=8).map(|k| {
            let t = k as f32 / 8.;
            let y = 57.6 - 11. * t;
            let wall = face(p.x, y) - 1.1;
            let lump = 0.55 * noise(vec3(p.x * 0.7, y * 0.5, p.z * 0.7)) + 0.2 * noise(vec3(p.x, y, p.z) * 1.7);
            let keep = (1. - t).powf(0.75);
            vec3(p.x, y, wall + (p.z + 0.22 - wall) * keep + lump * (0.25 + t))
        }).collect()
    }).collect();
    let mut g = Buf { uv_scale: 5., ..Default::default() };
    skin(&mut g, &rows, |_, _| Z - Y * 0.3, stone);
    b.buf(Mat::Rock, line[line.len() / 2] + Y * 52.).append(&g, Mat4::IDENTITY);
    let col = b.mesh_hull(&g, Surface::Stone);
    b.level.slopes.push(col);
}
