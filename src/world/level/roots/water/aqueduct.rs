//! The aqueduct: two storeys of arches from the tower over the drowned town towards the forum. Its channel is the way back.
use super::*;

/// Middle of it, half its width, and its floor.
const LINE: f32 = 17.;
const HALF: f32 = 1.7;
pub(super) const DECK: f32 = 28.;
/// Where it broke off, above the basin.
const END: f32 = 45.2;
/// Where the northern parapet has fallen and a part of the water runs over.
const BREACH: [f32; 2] = [64.1, 67.2];
const PIT: f32 = 26.15;
/// The gate in the channel.
const GATE: f32 = 83.;
const PIERS: [f32; 7] = [90., 83., 76., 69., 62., 55., 48.];
/// Level of the basin.
const POND: f32 = 11.6;

#[derive(Default)]
pub(super) struct Works {
    sheets: Vec<(f32, Piece)>,
    leaf: Piece,
}
impl Works {
    pub(super) fn pose(&self, flood: f32, put: &mut dyn FnMut(Piece, Vec3, Quat)) {
        put(self.leaf, vec3(GATE, DECK + 1.6 + 2.9 * (flood * 6.).min(1.), LINE), Quat::IDENTITY);
        for (at, sheet) in &self.sheets {
            // The front of the water runs from the tower to the west.
            let k = (flood * 1.25 - at).clamp(0., 0.25) * 4.;
            if k > 0. {
                put(*sheet, Y * (DECK + 0.03 + 0.37 * k), Quat::IDENTITY);
            }
        }
    }
}
pub(super) fn spill(flood: f32, out: &mut [Option<Stream>]) {
    if flood > 0.62 {
        let flow = terrain::smooth(0.62, 0.8, flood);
        out[0] = Some(Stream { top: vec3((BREACH[0] + BREACH[1]) * 0.5, DECK + 0.34, LINE - HALF - 0.02), out: -Z, width: 2.9, drop: DECK + 0.3 - LAKE, reach: 2.6, flow });
    }
    if flood > 0.94 {
        out[1] = Some(Stream { top: vec3(END - 0.05, DECK + 0.3, LINE), out: Vec3::NEG_X, width: 1.5, drop: DECK - POND, reach: 2.9, flow: terrain::smooth(0.94, 1., flood) });
    }
}

pub(super) fn build(b: &mut Builder) -> Works {
    arches(b);
    channel(b);
    basin(b);
    gate(b)
}

fn arches(b: &mut Builder) {
    let stone = vec3(0.95, 0.92, 0.84);
    let mut spans: Vec<(f32, f32)> = PIERS.windows(2).map(|p| (p[1], p[0])).collect();
    spans.extend([(90., 93.)]);
    for (x0, x1) in spans {
        let (mid, w) = ((x0 + x1) * 0.5, x1 - x0);
        let full = w > 5.;
        for (y0, y1, deep, open, spring, trim) in [(-2.6, 15., 3.1, 4.4, 14.1, TERRACOTTA), (15., PIT, 3.1, 5., 7.6, vec3(0.95, 0.9, 0.8))] {
            if !full {
                block(b, Mat::Stone, vec3(x0, if y0 > 0. { 23. } else { 12.8 }, LINE - deep * 0.5), vec3(x1, y1, LINE + deep * 0.5), stone);
                continue;
            }
            let mut g = Buf { uv_scale: 4., tint: stone, ..Default::default() };
            g.arched_wall(Frame3::at(vec3(mid, y0, LINE)), w, y1 - y0, deep, open, 0., spring);
            b.mesh_hull(&g, Surface::Stone);
            b.buf(Mat::Stone, vec3(mid, y0, LINE)).append(&g, Mat4::IDENTITY);
            ring(b, Mat::Plaster, Frame3::at(vec3(mid, y0 + spring, LINE)), open, 0.4, deep + 0.06, trim);
        }
    }
    // The last pier, and the first at the tower.
    for (x0, x1, y0, y1, deep) in [(END + 0.1, 48., 8., 15., 3.1), (END + 0.1, 48., 15., PIT, 3.1), (88.8, 91.2, -2.6, 13., 3.1), (89., 91., 15., 23., 3.1)] {
        block(b, Mat::Stone, vec3(x0, y0, LINE - deep * 0.5), vec3(x1, y1, LINE + deep * 0.5), stone);
    }
    // Cornice between the storeys and imposts, all of them narrower than a foot.
    b.show_tinted(Mat::Plaster, vec3(END, 14.8, LINE - 1.67), vec3(93., 15.1, LINE + 1.67), vec3(0.96, 0.93, 0.85));
    for x in PIERS {
        b.show_tinted(Mat::Plaster, vec3(x - 1.38, 11.2, LINE - 1.64), vec3(x + 1.38, 11.5, LINE + 1.64), vec3(0.96, 0.93, 0.85));
        b.show_tinted(Mat::Plaster, vec3(x - 1.08, 22.3, LINE - 1.65), vec3(x + 1.08, 22.6, LINE + 1.65), vec3(0.96, 0.93, 0.85));
    }
}

fn channel(b: &mut Builder) {
    let lime = vec3(0.97, 0.95, 0.88);
    let stone = vec3(0.95, 0.93, 0.86);
    block(b, Mat::Stone, vec3(END, PIT, LINE - HALF), vec3(93., DECK, LINE + HALF), stone);
    for (x0, x1, s) in [(END, 93., 1.), (END, BREACH[0], -1.), (BREACH[1], 93., -1.)] {
        let z = LINE + s * (HALF - 0.25);
        block(b, Mat::Stone, vec3(x0 + 0.3, DECK, z - 0.25), vec3(x1, DECK + 0.72, z + 0.25), stone);
        let (a, c) = (vec3(x0 + 0.34, DECK + 0.7, z - 0.31), vec3(x1, DECK + 0.86, z + 0.31));
        b.show_tinted(Mat::Plaster, a, c, lime);
        b.hull(a, c, Surface::Stone);
        b.show_tinted(Mat::Tiles, vec3(x0 + 0.4, DECK - 0.75, LINE + s * (HALF + 0.03) - 0.05), vec3(x1, DECK - 0.35, LINE + s * (HALF + 0.03) + 0.05), vec3(0.8, 0.95, 0.95));
    }
    // What is left of the parapet in the breach.
    for (x, z, s) in [(64.5, 15.62, 0.3), (67.0, 15.6, 0.26), (66.1, 18.1, 0.2)] {
        b.show_at(Mat::Stone, Frame3 { at: vec3(x, DECK + s * 0.3, z), rot: Quat::from_euler(glam::EulerRot::XYZ, 0.3 * s, x, 0.3) }, vec3(s, s * 0.6, s * 0.7), lime);
    }
}

fn basin(b: &mut Builder) {
    let lime = vec3(0.95, 0.93, 0.86);
    let [x0, x1, z0, z1] = [31.6, 44., 13.4, 20.6];
    block(b, Mat::Stone, vec3(x0 - 1.3, 6.4, z0 - 1.2), vec3(x1 + 1.6, 7.1, z1 + 1.2), WET);
    for (lo, hi) in [
        (vec3(x0 - 1.5, 7.1, z0 - 1.3), vec3(x0, 12.3, z1 + 1.3)),
        (vec3(x1, 7.1, z0 - 1.3), vec3(x1 + 1.6, 12.3, z1 + 1.3)),
        (vec3(x0, 7.1, z0 - 1.3), vec3(x1, 12.3, z0)),
        (vec3(x0, 7.1, z1), vec3(x1, 12.3, z1 + 1.3)),
    ] {
        block(b, Mat::Stone, lo, hi - Y * 0.22, lime);
        let (a, c) = (lo.with_y(hi.y - 0.22), hi);
        block(b, Mat::Plaster, a, c, vec3(0.97, 0.95, 0.88));
    }
    b.water_rect(vec2(x0, z0), vec2(x1, z1), POND, 4.4);
    b.level.pools.push(Aabb::new(vec3(x0, 5., z0), vec3(x1, POND, z1)));
}

/// Gate of the channel: a tower over one of the piers, wider than anybody could jump around.
fn gate(b: &mut Builder) -> Works {
    let lime = vec3(0.95, 0.92, 0.84);
    for s in [-1., 1.] {
        let z = LINE + s * 2.75;
        block(b, Mat::Stone, vec3(GATE - 0.9, 20.5, z - 1.55), vec3(GATE + 0.9, 34.4, z + 1.55), lime);
        for (y, k) in [(19.9, 0.72), (19.3, 0.46), (18.7, 0.22)] {
            b.show_tinted(Mat::Plaster, vec3(GATE - 0.85, y, LINE + s * 1.5 - 0.05), vec3(GATE + 0.85, y + 0.6, LINE + s * (1.5 + 2.8 * k)).max(vec3(0., 0., LINE - 9.)), lime);
        }
    }
    block(b, Mat::Stone, vec3(GATE - 0.9, 31.2, LINE - 1.2), vec3(GATE + 0.9, 34.4, LINE + 1.2), lime);
    block(b, Mat::Plaster, vec3(GATE - 1.1, 34.4, LINE - 4.5), vec3(GATE + 1.1, 34.8, LINE + 4.5), vec3(0.97, 0.95, 0.88));
    let mut m = Model::new();
    for k in 0..5 {
        part(&mut m, Mat::Wood, vec3(0., 0., (k as f32 - 2.) * 0.47), vec3(0.11, 1.6, 0.23), OAK);
    }
    for y in [-1., 0., 1.] {
        part(&mut m, Mat::Trim, vec3(0., y, 0.), vec3(0.15, 0.08, 1.17), BRONZE);
    }
    let leaf = Piece::solid(b, m, Surface::Wood);
    let mut sheets = vec![];
    let mut x = 93.2;
    while x > END + 0.1 {
        let next = if x - 3.6 < END + 1. { END } else { x - 3.6 };
        let mut m = Model::new();
        surface(&mut m, vec2(next, LINE - 1.2), vec2(x, LINE + 1.2), 0.4);
        if next == END {
            // It bends down where it leaves the channel.
            for v in &mut buf(&mut m, Mat::Water).verts {
                if v.pos[0] < END + 0.01 { v.pos[1] -= 0.28 }
            }
        }
        sheets.push(((93.2 - x) / (93.2 - END), Piece::shown(b, m)));
        x = next;
    }
    let mut m = Model::new();
    buf(&mut m, Mat::Water).quad([vec3(BREACH[0], -0.06, LINE - HALF - 0.04), vec3(BREACH[0], 0., LINE - 1.2), vec3(BREACH[1], 0., LINE - 1.2), vec3(BREACH[1], -0.06, LINE - HALF - 0.04)], Y, [[0.3, 0.]; 4], [1.; 4]);
    sheets.push(((93.2 - BREACH[1]) / (93.2 - END), Piece::shown(b, m)));
    Works { sheets, leaf }
}
