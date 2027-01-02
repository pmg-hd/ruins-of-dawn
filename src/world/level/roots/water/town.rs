//! The drowned town: the market quay, and the way from boat to roof to roof and under the aqueduct to the canal.
use super::*;

/// Where the boats lie, their heading and length. The first one is the first step of the way.
const BOATS: [(Vec3, f32, f32); 4] = [
    (vec3(61.3, LAKE, 6.1), 1.35, 5.2),
    (vec3(64.6, LAKE, -3.6), 0.3, 4.6),
    (vec3(66.4, LAKE, 31.), -0.7, 4.6),
    (vec3(77.9, LAKE, 19.6), 1.9, 5.2),
];
/// Roofs of the way: middle, half the size and height.
pub(super) const ROOFS: [(Vec2, Vec2, f32); 3] = [(vec2(60.5, 11.6), vec2(2.5, 2.5), 6.2), (vec2(61.5, 23.2), vec2(3.6, 3.), 7.), (vec2(71.3, 23.6), vec2(3.4, 3.2), 8.6)];

#[derive(Default)]
pub(super) struct Works {
    boats: Vec<Piece>,
}
impl Works {
    pub(super) fn pose(&self, t: f32, put: &mut dyn FnMut(Piece, Vec3, Quat)) {
        for (k, (at, yaw, _)) in BOATS.into_iter().enumerate() {
            let s = k as f32 * 1.7;
            let lift = Y * 0.05 * (t * 0.8 + s).sin();
            let rock = Quat::from_rotation_z(0.022 * (t * 0.63 + s).sin()) * Quat::from_rotation_x(0.012 * (t * 0.5 + s).cos());
            put(self.boats[k], at + lift, Quat::from_rotation_y(yaw) * rock);
        }
    }
}

/// Flat river boat, built of planks, with its bow along +Z. The origin lies in its waterline.
pub(super) fn boat(long: f32) -> Model {
    let mut m = Model::new();
    let (half, beam) = (long * 0.5, 0.95);
    let wide = |t: f32| beam * (1. - (t * 2. - 1.).abs().powi(3) * 0.72);
    let sheer = |t: f32| 0.62 + 0.5 * (t * 2. - 1.).abs().powf(2.6);
    let shell = |t: f32, v: f32, skin: f32| {
        let a = (v - 0.5) * PI * 0.94;
        let (s, c) = a.sin_cos();
        vec3((wide(t) - skin) * s.signum() * s.abs().powf(0.72), sheer(t) - (sheer(t) + 0.34 - skin) * c.max(0.).powf(0.55), (t * 2. - 1.) * half * (1. - skin * 0.3))
    };
    let g = buf(&mut m, Mat::Wood);
    g.tint = vec3(0.78, 0.62, 0.5);
    g.surface(12, 10, |u, v| shell(v, u, 0.));
    g.tint = vec3(0.95, 0.82, 0.68);
    g.surface(12, 10, |u, v| shell(v, 1. - u, 0.07));
    // Gunwale, ribs, thwarts and the deck.
    g.tint = vec3(0.66, 0.42, 0.33);
    for s in [0., 1.] {
        let rim: Vec<Vec3> = (0..=12).map(|k| shell(k as f32 / 12., s, 0.03)).collect();
        g.tube(&rim, 0.06, 0.06, 6);
    }
    g.tint = vec3(0.98, 0.86, 0.72);
    for k in 0..7 {
        let z = (k as f32 - 3.) * (long * 0.7 / 7.);
        g.bevel_box(Frame3::at(vec3(0., 0.36, z)), vec3(wide(0.5 + z / long) - 0.1, 0.05, long * 0.05 - 0.02), 0.015);
    }
    let g = buf(&mut m, Mat::Gold);
    for z in [-half, half] {
        g.lathe(Frame3::at(vec3(0., 1.02, z * 0.985)), &[(0., 0.), (0.09, 0.02), (0.12, 0.12), (0.06, 0.24), (0., 0.3)], 10, true);
    }
    m
}

/// House that stands in the lake up to its first floor: painted walls with empty windows around a dark core, and a terrace on top.
fn drowned(b: &mut Builder, (at, half, top): (Vec2, Vec2, f32), paint: Paintwork, windows: &[(f32, f32, f32, f32, Head)], seed: i32) {
    let (lo, hi) = (at - half, at + half);
    // Under water only the plain foot of it shows.
    block(b, Mat::Stone, vec3(lo.x - 0.14, -2.4, lo.y - 0.14), vec3(hi.x + 0.14, 1.9, hi.y + 0.14), WET);
    block(b, Mat::StoneDeep, vec3(lo.x + 0.42, 1.8, lo.y + 0.42), vec3(hi.x - 0.42, top - 0.12, hi.y - 0.42), vec3(0.42, 0.44, 0.42));
    let openings = windows.iter().map(|&(along, width, sill, head, shape)| Opening { along, width, sill, head, shape }).collect();
    let line = Line::rect(at, half - Vec2::splat(0.25), 0., 0.);
    wall_along(b, &line, 1.9, top, &Wall { thick: 0.5, course: 0.62, paint: Some(paint), openings, plinth: false, seed, ..Wall::default() });
    pave(b, &Plan::rect(at, half - Vec2::splat(0.5), 0.), top - 0.06, &Paving::new(Style::Flagstone, 0.3, Rim::Cut, seed));
}

fn steps(b: &mut Builder) {
    // From the north end of the quay along its side down into the water.
    block(b, Mat::Stone, vec3(58., -1.6, -12.), vec3(60.4, QUAY, -9.6), Vec3::ONE);
    stairway(b, vec3(59.2, 1.9, -9.6 + stair_run(QUAY - 1.9)), vec3(59.2, QUAY, -9.6), 2., &Stairs::new(Cheek::Open, 0.3, 7));
}

pub(super) fn build(b: &mut Builder) -> Works {
    // ---------- The quay ----------
    let quay = Plan::rect(vec2(54., -3.1), vec2(4., 8.9), 0.);
    platform(b, &quay, -1.6, QUAY, &Paving::new(Style::Ashlar, 0.35, Rim::Cut, 21));
    steps(b);
    // Old wall of the upper town behind it. The lake has taken what stood below.
    rampart(b, vec2(50.2, 6.4), vec2(58., 6.4), 3., 12.4, QUAY, 3);
    rampart(b, vec2(57.4, 6.9), vec2(57.4, 31.), -1.8, 12.4, LAKE, 4);
    // ---------- Boats ----------
    let kinds = [5.2, 4.6].map(|long| Piece::solid(b, boat(long), Surface::Wood));
    let works = Works { boats: BOATS.map(|(.., long)| twin(b, kinds[usize::from(long < 5.)])).to_vec() };
    // ---------- Roofs ----------
    let soft = Head::Soft;
    // The faces that she climbs have pictures instead of windows, so that her hands find the edge and nothing else.
    drowned(b, ROOFS[0], Paintwork::RED, &[(6.7, 1.2, 1.2, 3., Head::Arch), (15.7, 1., 1.3, 3., Head::Arch)], 31);
    mural(b, vec3(60.5, 4.3, 9.08), PI, vec2(1.7, 0.9), Motif::Spiral, [INDIGO, BONE, TERRACOTTA], 0.75);
    drowned(b, ROOFS[1], Paintwork::BLUE, &[(8.2, 1., 1.5, 3.5, soft), (10.7, 1., 1.5, 3.5, soft), (15.5, 1.5, 0.3, 3.3, Head::Arch)], 32);
    mural(b, vec3(61.5, 4.6, 20.18), PI, vec2(2.4, 1.1), Motif::Hand, [TERRACOTTA, BONE, INDIGO], 0.7);
    drowned(b, ROOFS[2], Paintwork::GOLD, &[(3.15, 1.6, 0.2, 3., Head::Arch), (8., 1., 2.6, 4.8, soft), (10.5, 1., 2.6, 4.8, soft), (15.3, 1.6, 0.2, 3., Head::Arch)], 33);
    mural(b, vec3(67.88, 5.6, 23.6), -FRAC_PI_2, vec2(2., 1.2), Motif::Jaguar, [INDIGO, BONE, OCHRE], 0.7);
    // Beams left over from the roofs of the arcade: between the piers of the aqueduct.
    b.pole(vec3(56.75, 8.8, 17.1), vec3(60.25, 8.8, 17.1));
    b.pole(vec3(70.3, 11.2, 17.35), vec3(74.7, 11.2, 17.35));
    bridge(b);
    works
}

/// Stone bridge over the river to the gate of the mill.
fn bridge(b: &mut Builder) {
    let (x0, x1, z) = (61.2, 72.6, -27.5);
    let mut g = Buf { uv_scale: 4., ..Default::default() };
    g.arched_wall(Frame3::at(vec3((x0 + x1) * 0.5, -0.6, z)), x1 - x0, 6., 4.2, 7.6, 0., 1.4);
    b.mesh_hull(&g, Surface::Stone);
    b.buf(Mat::Stone, vec3(66., 2., z)).append(&g, Mat4::IDENTITY);
    ring(b, Mat::Plaster, Frame3::at(vec3((x0 + x1) * 0.5, 0.8, z)), 7.6, 0.45, 4.3, vec3(0.97, 0.94, 0.86));
    pave(b, &Plan::rect(vec2(66.9, z), vec2(5.7, 1.7), 0.), QUAY, &Paving::new(Style::Ashlar, 0.3, Rim::Cut, 9));
    for s in [-1., 1.] {
        balustrade(b, vec3(61.4, QUAY, z + 1.92 * s), vec3(72.2, QUAY, z + 1.92 * s), 5);
    }
}
