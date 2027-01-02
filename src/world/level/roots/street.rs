//! The Processional Way with its houses, the forum with the three open palms, and the stair up to the archive.
//!
//! The way comes down in three great steps: the landing behind the gate, the square where the watch of the city waits, and a quiet terrace
//! over the forum. Walls too high for her close the square in; bronze grilles shut its two ends. Whoever does not want to go through the
//! middle finds another way from roof to roof.
use super::*;
use crate::world::{
    SpawnKind,
    level::{
        cloth::{self as silk, Dye},
        heights,
        shapes::{Frame3, box_uv},
        wares::Ware,
    },
    marks::{How, Mark},
};
use kit::*;
use std::f32::consts::{FRAC_PI_2, PI};

mod ascent;
mod bronze;
mod forum;
mod life;
mod plain;
pub(super) mod statue;
mod way;

/// Heights of the landing behind the gate, of the square and of the terrace over the forum.
const LANDING: f32 = 25.1;
const SQUARE: f32 = 20.;
const TERRACE: f32 = 16.;
/// Number flags of the old city that keep small things here: two streams run, the company in the forum is beaten, and the two hiding places.
const STREAMS: Flag = CityMap0;
const FORUM_WON: Flag = CityMap1;
const NICHE: Flag = CityMap2;
const PAINTING: Flag = CityMap3;

#[derive(Default, Clone, Debug)]
pub(super) struct Street {
    statue: statue::Palms,
}
impl Part for Street {
    type Works = statue::Works;
    const GROUND: Quarter = Quarter {
        pads: &[
            // Each of them ends exactly below the edge of the terrace wall that holds the next one.
            plot(0., -83., 24., 3.2, 0., LANDING, 1.5, Floor),
            plot(0., -61.75, 24., 15.25, 0., SQUARE, 5., Floor),
            plot(0., -39.5, 24., 6., 0., TERRACE, 1.5, Floor),
            plot(0., -28., 26., 5.5, 0., FORUM.y, 1.5, Floor),
            // The stair to the archive rises from garden to garden.
            plot(0., 29., 13., 5., 0., 12., 1.5, Floor),
            plot(0., 41.5, 13., 6., 0., 16., 1.5, Floor),
            plot(0., 55., 13., 6., 0., 20., 1.5, Floor),
            plot(-9., 42., 2.6, 4.4, 0., 16., 0.8, Grass),
            plot(9., 42., 2.6, 4.4, 0., 16., 0.8, Grass),
            plot(-9., 55.5, 2.6, 4.4, 0., 20., 0.8, Grass),
            plot(9., 55.5, 2.6, 4.4, 0., 20., 0.8, Grass),
        ],
        roads: &[],
        cuts: &[],
        holes: &[],
        mouths: &[],
        clear: &[Shape2::Box(vec2(0., -58.), vec2(25., 29.), 0.), Shape2::Disc(vec2(0., 0.), 31.), Shape2::Box(vec2(0., 44.), vec2(14., 20.), 0.)],
    };
    const KEYS: &'static [Flag] = &[];
    fn build(b: &mut Builder) -> Self::Works {
        way::build(b);
        let whole = b.area;
        b.area = Area::Ward(2);
        forum::build(b);
        b.area = Area::Ward(3);
        ascent::build(b);
        b.area = whole;
        life::build(b);
        statue::build(b)
    }
    fn reset(&mut self, f: &Keys) { self.statue = statue::Palms::new(f) }
    fn tick(&mut self, now: &mut Now) {
        if statue::STREAMS_OF.iter().filter(|k| now.flags.contains(k)).count() > 1 {
            now.flags.insert(STREAMS);
        }
        self.statue.tick(now);
    }
    fn pose(&self, w: &Self::Works, _time: f32, _f: &Keys, put: &mut dyn FnMut(Piece, Vec3, Quat)) { self.statue.pose(w, put) }
    fn lights(&self, all: &mut Vec<PointLight>, _f: &Keys) { self.statue.lights(all) }
    fn falls(&self, w: &Self::Works, time: f32, _f: &Keys, emit: &mut dyn FnMut(usize, Mat4, terrain::Waterfall)) { self.statue.falls(w, time, emit) }
}

/// What can be seen from a camera: 1 is what stands inside of the walls of the square, 2 the forum below the height of its statue, 3 the
/// stair to the archive with its gardens. From the heights around the city everything shows that is not too far away.
pub(super) fn sees(ward: u8, eye: Vec3) -> bool {
    let (middle, from, to) = match ward {
        1 => (vec3(0., SQUARE, -64.), f32::MIN, -30.),
        2 => (FORUM, -74., f32::MAX),
        _ => (vec3(0., 18., 42.), -66., f32::MAX),
    };
    let far = eye.distance(middle);
    far < 100. && (from..to).contains(&eye.z) || eye.y > 36. && far < 170.
}

/// Two dimensions of a place, for plans.
fn flat(p: Vec3) -> Vec2 { vec2(p.x, p.z) }
/// Box that is drawn and solid, turned by `yaw`, standing on `foot`.
fn block(b: &mut Builder, mat: Mat, foot: Vec3, yaw: f32, half: Vec3, tint: Vec3, surface: Surface) {
    let f = Frame3::yaw(foot + Y * half.y, yaw);
    b.show_at(mat, f, half, tint);
    b.hull_at(f, half, surface);
}
/// Tube through points with a radius of its own at each, closed at neither end.
fn limb(g: &mut Buf, pts: &[(Vec3, f32)], sides: usize, paint: &dyn Fn(Vec3) -> Vec3) {
    let n = pts.len();
    let base = g.verts.len() as u32;
    let mut x = (pts[1].0 - pts[0].0).normalize_or(Y).any_orthonormal_vector();
    for k in 0..n {
        let on = (pts[(k + 1).min(n - 1)].0 - pts[k.saturating_sub(1)].0).normalize_or(Y);
        x = (x - on * x.dot(on)).normalize_or(on.any_orthonormal_vector());
        let y = on.cross(x);
        let (p, r) = pts[k];
        for s in 0..=sides {
            let (sn, cs) = (s as f32 / sides as f32 * TAU).sin_cos();
            let d = x * cs + y * sn;
            let q = p + d * r;
            g.vert(q, d, box_uv(q, d, 4.), paint(q), 0.);
        }
    }
    let w = sides as u32 + 1;
    for k in 0..n as u32 - 1 {
        for s in 0..sides as u32 {
            let i = base + k * w + s;
            g.idx.extend([i, i + 1, i + w, i + 1, i + w + 1, i + w]);
        }
    }
}
/// Smooth curve through points that carry a radius.
fn curve(p: &[(Vec3, f32)], sub: i32) -> Vec<(Vec3, f32)> {
    let at = |i: isize| p[i.clamp(0, p.len() as isize - 1) as usize];
    let mut out = vec![p[0]];
    for i in 0..p.len() as isize - 1 {
        let (a, b, c, d) = (at(i - 1).0, at(i), at(i + 1), at(i + 2).0);
        for k in 1..=sub {
            let t = k as f32 / sub as f32;
            let q = (b.0 * 2. + (c.0 - a) * t + (a * 2. - b.0 * 5. + c.0 * 4. - d) * t * t + (b.0 * 3. - a - c.0 * 3. + d) * t * t * t) * 0.5;
            out.push((q, b.1 + (c.1 - b.1) * t));
        }
    }
    out
}

#[cfg(test)]
mod weigh {
    use super::*;
    use std::collections::BTreeMap;
    #[test]
    #[ignore = "prints what each piece costs"]
    fn street_weights() {
        let count = |f: &dyn Fn(&mut Builder)| {
            let mut b = Builder::default();
            b.area = Area::Highlands;
            f(&mut b);
            let l = b.finish();
            let mut m = BTreeMap::<String, usize>::new();
            for (mat, g) in l.chunks.iter().flat_map(|c| &c.model) { *m.entry(format!("{mat:?}")).or_default() += g.idx.len() / 3 }
            (m.values().sum::<usize>(), m)
        };
        let mut all = life::parts();
        all.extend(way::parts());
        all.extend(forum::parts());
        all.push(("statue", |b| { statue::build(b); }));
        all.push(("ascent", ascent::build));
        for (name, f) in all {
            let (n, m) = count(&f);
            println!("{name:12} {n:8} {m:?}");
        }
        let at = vec3(0., 12., 0.);
        let ones: Vec<(&str, Box<dyn Fn(&mut Builder)>)> = vec![
            ("tree tub", Box::new(move |b| life::tub(b, at, 1., 0.8, life::Green::Tree(0.9), 3))), ("herb tub", Box::new(move |b| life::tub(b, at, 1., 0.8, life::Green::Herb, 3))), ("bush tub", Box::new(move |b| life::tub(b, at, 1., 0.8, life::Green::Bush(0.9), 3))),
            ("fern", Box::new(move |b| terrain::fern(b, at, 1., 3))), ("brazier", Box::new(move |b| brazier(b, at, 1.4))), ("pillar", Box::new(move |b| round_pillar(b, at, 0.46, 5.2, false, 3))), ("broken", Box::new(move |b| round_pillar(b, at, 0.46, 3.2, true, 3))),
            ("jaguar", Box::new(move |b| { jaguar_head(b, at, 0., 0.6); })), ("hem 6m", Box::new(move |b| hem(b, at, at + X * 6., Z, 1., 3))), ("ledge 6m", Box::new(move |b| ledge_garden(b, at, at + X * 6., Z, 1.5, true, 3))), ("lianas 8m", Box::new(move |b| lianas(b, at, at + X * 8., 4., 3))),
            ("strangler", Box::new(move |b| strangler(b, at, 0., 12., 3., 0.01, 5., 3))), ("bunting 20", Box::new(move |b| b.bunting(at, at + X * 20., 1., 3))), ("scroll", Box::new(move |b| b.scroll(at, Z, 1., 3., Dye::Sun(silk::MADDER, silk::SAFFRON)))), ("awning", Box::new(move |b| way::awning(b, at, Z, 3.3, 2.3, 0.6, Dye::Plain(silk::MADDER), 9.))),
            ("colonnade", Box::new(move |b| colonnade(b, at, at + X * 13.6, 3.8, 3.97, false, true, 3))), ("low wall 3", Box::new(move |b| low_wall(b, vec2(0., 0.), vec2(3., 0.), 12., 1.05, 3))), ("fountain", Box::new(move |b| { fountain(b, at, 1.35, 6, 3); })), ("stela", Box::new(move |b| stela(b, at, 0., 2.3, 0., Motif::Hand, 3))),
            ("roots 12", Box::new(move |b| roots(b, &[at, at + X * 6. + Y, at + X * 12.], 0.5, 3))),
            ("stairway 9x4", Box::new(|b| stairway(b, vec3(0., 12., 0.), vec3(0., 16., 8.6), 9., &Stairs::new(Cheek::Plain, 0.4, 3)))),
            ("same jaguar", Box::new(|b| stairway(b, vec3(0., 12., 0.), vec3(0., 16., 8.6), 9., &Stairs::new(Cheek::Jaguar, 0.4, 3)))),
            ("same volute", Box::new(|b| stairway(b, vec3(0., 12., 0.), vec3(0., 16., 8.6), 9., &Stairs::new(Cheek::Volute, 0.4, 3)))),
            ("terrace 24x4", Box::new(|b| terrace_wall(b, &Line::new(&[vec2(12., 0.), vec2(-12., 0.)], 0., false), 12., 16., 3))),
            ("wall 10x5 c.7", Box::new(|b| wall(b, vec2(0., 0.), vec2(10., 0.), 12., 17., &Wall { course: 0.7, ..Wall::default() }))),
            ("wall 10x5 c1.2", Box::new(|b| wall(b, vec2(0., 0.), vec2(10., 0.), 12., 17., &Wall { course: 1.2, ..Wall::default() }))),
            ("wall 10x5 c1.2 paint", Box::new(|b| wall(b, vec2(0., 0.), vec2(10., 0.), 12., 17., &Wall { course: 1.2, paint: Some(Paintwork::RED), ..Wall::default() }))),
            ("wall ring basin", Box::new(|b| wall_along(b, &Line::ring(Vec2::ZERO, 9.), 12., 12.62, &Wall { thick: 0.6, course: 0.3, plinth: false, ..Wall::default() }))),
            ("mosaic ring", Box::new(|b| pave(b, &Plan::ring(Vec2::ZERO, 9.35, 14.6), 12., &Paving { size: 1.1, ..Paving::new(Style::Mosaic, 0.3, Rim::Kerb, 51) }))),
            ("radial ring", Box::new(|b| pave(b, &Plan::ring(Vec2::ZERO, 14.6, 21.), 12., &Paving { size: 1.35, ..Paving::new(Style::Radial, 0.35, Rim::Cut, 52) }))),
            ("radial ring 2", Box::new(|b| pave(b, &Plan::ring(Vec2::ZERO, 14.6, 21.), 12., &Paving { size: 2.1, ..Paving::new(Style::Radial, 0.35, Rim::Cut, 52) }))),
            ("outer ring", Box::new(|b| pave(b, &Plan::ring(Vec2::ZERO, 21., 25.4), 12., &Paving { size: 1.5, ..Paving::new(Style::Flagstone, 0.55, Rim::Ragged, 53) }))),
            ("outer ring 2.2", Box::new(|b| pave(b, &Plan::ring(Vec2::ZERO, 21., 25.4), 12., &Paving { size: 2.2, ..Paving::new(Style::Flagstone, 0.35, Rim::Cut, 53) }))),
            ("hall 2", Box::new(|b| { house(b, &House { roof: Roof::Comb, ..House::new(vec3(0., 12., 0.), 0., vec2(9.4, 6.4), 2, 13) }); })),
            ("hall 1", Box::new(|b| { house(b, &House { roof: Roof::Flat, furnished: false, ..House::new(vec3(0., 12., 0.), 0., vec2(9.4, 6.4), 1, 13) }); })),
            ("hall 1 comb", Box::new(|b| { house(b, &House { roof: Roof::Comb, furnished: false, ..House::new(vec3(0., 12., 0.), 0., vec2(9.4, 6.4), 1, 13) }); })),
            ("house 2 in", Box::new(|b| { house(b, &House { stairs: Climb::Inside, ..House::new(vec3(0., 12., 0.), 0., vec2(9., 8.), 2, 4) }); })),
            ("house 2 coll", Box::new(|b| { house(b, &House { roof: Roof::Collapsed, furnished: false, ruin: 0.7, ..House::new(vec3(0., 12., 0.), 0., vec2(9., 8.), 2, 2) }); })),
            ("house 1 8", Box::new(|b| { house(b, &House { ..House::new(vec3(0., 12., 0.), 0., vec2(9., 8.), 1, 8) }); })),
            ("house thatch", Box::new(|b| { house(b, &House { roof: Roof::Thatch, ..House::new(vec3(0., 12., 0.), 0., vec2(7., 6.), 1, 5) }); })),
            ("house 1 coll", Box::new(|b| { house(b, &House { roof: Roof::Collapsed, furnished: false, ruin: 0.6, ..House::new(vec3(0., 12., 0.), 0., vec2(7.4, 6.), 1, 10) }); })),
            ("panel", Box::new(move |b| panel(b, at, 0., vec2(1.9, 2.4), Motif::Hand, TURQUOISE))), ("mural", Box::new(move |b| mural(b, at, 0., vec2(3.6, 1.9), Motif::Jaguar, [OCHRE, TERRACOTTA, TURQUOISE], 0.7))), ("frieze 13", Box::new(move |b| frieze(b, at, at + X * 13., 0.5, TURQUOISE, 3))),
            ("balustrade 7", Box::new(move |b| balustrade(b, at, at + X * 7., 3))), ("square pillar", Box::new(move |b| square_pillar(b, at, 0.62, 2.3, 0., 3))), ("rubble", Box::new(move |b| rubble(b, at, 1.5, 3))),
            ("flag pole", Box::new(move |b| b.flag_pole(at, 4.4, vec2(1.5, 0.75), Dye::Plain(silk::MADDER)))), ("tub", Box::new(move |b| life::tub(b, at, 1., 0.8, life::Green::Fern, 3))), ("laundry 5", Box::new(move |b| b.laundry(at, at + X * 5., 0.3, 3))),
            ("herb", Box::new(move |b| terrain::broad_herb(b, at, 1., 3))), ("bush", Box::new(move |b| terrain::bush(b, at, 1., 0.3, 3))), ("crown 2", Box::new(move |b| terrain::crown(b.buf(Mat::Leaf, at), at, 2., 0.3, 3))), ("lantern", Box::new(move |b| lantern(b, at, 0.))),
        ];
        for (name, f) in ones { println!("{name:12} {:8}", count(&*f).0) }
    }
}
