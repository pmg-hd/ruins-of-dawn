use super::{super::shapes::Frame3, *};
use crate::{chapter::Chapter, world::terrain};
use glam::{IVec3, ivec3};
use rocks::TRIANGLES;
use solids::nearest;

fn high() -> Detail {
    Detail::of(Quality::High).unwrap()
}
fn fine(mat: Mat, b: &Buf) -> Buf {
    refine(mat, b, Some(&high()), None).into_owned()
}
fn triangles(b: &Buf) -> impl Iterator<Item = [Vec3; 3]> + '_ {
    b.idx.chunks_exact(3).map(|t| [t[0], t[1], t[2]].map(|i| at(&b.verts[i as usize])))
}
impl Work<'_> {
    /// Radius, sides and kind of the piece that starts at triangle `t`.
    fn describe(&self, t: usize, n: usize) -> (f32, usize, &'static str) {
        if let Some((r, sides, turned)) = self.measure(t) {
            return (r, sides, if turned { "lathe" } else { "tube" });
        }
        (0.0, n, if n == TRIANGLES { "rock" } else if n == 12 { "stone" } else { "faces" })
    }
}

/// Triangles by the cells they touch, to find what lies near a place.
struct Cells(HashMap<IVec3, Vec<[Vec3; 3]>>);
const CELL: f32 = 0.5;
impl Cells {
    fn new(b: &Buf) -> Self {
        let mut m: HashMap<IVec3, Vec<[Vec3; 3]>> = HashMap::new();
        for t in triangles(b) {
            // Large faces are cut into pieces first, or they would fill a room with cells.
            let mut todo = vec![t];
            while let Some([a, b, c]) = todo.pop() {
                let (x, y, z) = (a.distance(b), b.distance(c), c.distance(a));
                let most = x.max(y).max(z);
                if most > CELL * 4.0 {
                    let (a, b, c) = if most == x { (a, b, c) } else if most == y { (b, c, a) } else { (c, a, b) };
                    let m = (a + b) * 0.5;
                    todo.extend([[a, m, c], [m, b, c]]);
                    continue;
                }
                let (lo, hi) = ((a.min(b).min(c) / CELL).floor().as_ivec3(), (a.max(b).max(c) / CELL).floor().as_ivec3());
                for x in lo.x..=hi.x {
                    for y in lo.y..=hi.y {
                        for z in lo.z..=hi.z {
                            m.entry(ivec3(x, y, z)).or_default().push([a, b, c]);
                        }
                    }
                }
            }
        }
        Self(m)
    }
    /// At most `CELL`.
    fn distance(&self, p: Vec3) -> f32 {
        let lo = (p / CELL - 0.5).floor().as_ivec3();
        let mut best = CELL;
        for k in 0..8 {
            for t in self.0.get(&(lo + ivec3(k & 1, k >> 1 & 1, k >> 2 & 1))).into_iter().flatten() {
                best = best.min(nearest(p, *t).distance(p));
            }
        }
        best
    }
}
/// Largest distance from a place on `a` to the surface of `b`.
fn apart(a: &Buf, b: &Buf) -> f32 {
    let cells = Cells::new(b);
    triangles(a).flat_map(|t| [t[0], (t[0] + t[1]) * 0.5, (t[0] + t[1] + t[2]) / 3.0]).map(|p| cells.distance(p)).fold(0.0, f32::max)
}
fn normals_agree(b: &Buf) {
    for t in b.idx.chunks_exact(3) {
        let v = [t[0], t[1], t[2]].map(|i| b.verts[i as usize]);
        let g = (at(&v[1]) - at(&v[0])).cross(at(&v[2]) - at(&v[0]));
        let n: Vec3 = v.iter().map(|v| Vec3::from(v.normal)).sum();
        assert!(g.length() < 1e-6 || g.normalize().dot(n.normalize_or(g)) > -0.1, "{:?} {g} {n}", at(&v[0]));
    }
}
/// How far the corners are from being at distance `r` from the axis through the origin.
fn wobble(b: &Buf, r: f32) -> f32 {
    triangles(b).flat_map(|t| [(t[0] + t[1]) * 0.5, (t[1] + t[2]) * 0.5, (t[2] + t[0]) * 0.5]).map(|p| (p.with_y(0.0).length() - r).abs()).fold(0.0, f32::max)
}

#[test]
fn drums_come_close_to_a_circle() {
    for (r, sides) in [(0.2, 7), (0.5, 8), (1.2, 12), (2.0, 18)] {
        let mut b = Buf::default();
        b.lathe(Frame3::at(Vec3::ZERO), &[(r, 0.0), (r, 2.0)], sides, false);
        let f = fine(Mat::Stone, &b);
        assert!(f.idx.len() > b.idx.len());
        assert!(wobble(&f, r) < 0.0045 + 0.004 * r + 0.011, "{r}: {}", wobble(&f, r));
        assert!(apart(&f, &b) < OUT + 1e-3);
        normals_agree(&f);
    }
}

#[test]
fn what_is_meant_to_have_corners_keeps_them() {
    let mut b = Buf::default();
    let f = Frame3::at(Vec3::ZERO);
    b.bevel_box(f, vec3(1.0, 0.5, 2.0), 0.05);
    b.lathe(f, &[(0.2, 0.0), (0.3, 1.0), (0.0, 1.4)], 6, false);
    b.tube(&[Vec3::ZERO, Vec3::Y], 0.1, 0.1, 4);
    b.quad([Vec3::ZERO, Vec3::X, vec3(1.0, 1.0, 0.0), Vec3::Y], Vec3::Z, [[0.0; 2]; 4], [1.0; 4]);
    // A court of eight sides: nobody would find its rim where it seems to be.
    b.lathe(f, &[(8.0, 0.0), (8.0, 1.0), (0.0, 1.0)], 8, false);
    let r = fine(Mat::Stone, &b);
    assert!(r.verts.len() == b.verts.len() && triangles(&r).eq(triangles(&b)));
    // Leaves and water have nothing to round off, and the lowest detail is what the levels are built with.
    let mut b = Buf::default();
    b.cylinder(f, 1.0, 1.0, 1.0, 12);
    assert!(matches!(refine(Mat::Leaf, &b, Some(&high()), None), Cow::Borrowed(_)));
    assert!(Detail::of(Quality::Low).is_none() && Detail::of(Quality::Lowest).is_none());
}

#[test]
fn a_shape_changed_after_it_was_made_keeps_the_change() {
    let mut b = Buf::default();
    b.cylinder(Frame3::at(Vec3::ZERO), 0.5, 0.5, 2.0, 10);
    for v in &mut b.verts {
        v.pos[0] += 3.0 + v.pos[1] * 0.3;
        v.color = [10, 20, 30, 40];
    }
    let mut whole = Buf::default();
    whole.append(&b, Mat4::from_scale_rotation_translation(vec3(1.0, 2.0, 0.5), Quat::from_rotation_x(0.4), vec3(9.0, 0.0, 1.0)));
    let f = fine(Mat::Stone, &whole);
    assert!(f.idx.len() > whole.idx.len() && apart(&f, &whole) < OUT && apart(&whole, &f) < OUT);
    assert!(f.verts.iter().all(|v| v.color == [10, 20, 30, 40]));
}

#[test]
fn bends_are_round_and_hoops_close() {
    let hoop: Vec<Vec3> = (0..=14).map(|k| (k as f32 / 14.0 * TAU).sin_cos()).map(|(s, c)| vec3(s, 0.0, c)).collect();
    let mut b = Buf::default();
    b.tube(&hoop, 0.1, 0.1, 7);
    let f = fine(Mat::Gold, &b);
    normals_agree(&f);
    // Every corner lies on the torus.
    let off = f.verts.iter().map(|v| at(v)).map(|p| vec2(p.with_y(0.0).length() - 1.0, p.y).length() - 0.1).fold(0.0f32, |m, d| m.max(d.abs()));
    assert!(off < 0.006, "{off}");
    // A dome whose profile is a quarter of a circle.
    let quarter: Vec<(f32, f32)> = (0..=6).map(|k| (k as f32 / 6.0 * PI * 0.5).sin_cos()).map(|(s, c)| (c, s)).collect();
    let mut b = Buf::default();
    b.lathe(Frame3::at(Vec3::ZERO), &quarter, 14, true);
    let f = fine(Mat::Tiles, &b);
    let off = f.verts.iter().map(|v| (at(v).length() - 1.0).abs()).fold(0.0, f32::max);
    assert!(off < 2e-3 && f.verts.len() > b.verts.len(), "{off}");
    normals_agree(&f);
}

#[test]
fn arches_and_doorways_lose_their_corners() {
    let mut b = Buf::default();
    b.arch(Frame3::at(Vec3::ZERO), 3.0, 0.4, 0.5, 0.0, PI);
    let f = fine(Mat::Stone, &b);
    normals_agree(&f);
    assert!(f.idx.len() > b.idx.len() * 3 / 2);
    assert!(apart(&f, &b) < ARCH && apart(&b, &f) < ARCH);
    let mut b = Buf::default();
    b.arched_wall(Frame3::yaw(vec3(3.0, 0.0, 1.0), 0.7), 6.0, 5.0, 1.0, 3.0, 0.5, 2.0);
    let f = fine(Mat::Stone, &b);
    normals_agree(&f);
    assert!(f.idx.len() > b.idx.len() * 4 / 3, "{} {}", f.idx.len(), b.idx.len());
    assert!(apart(&f, &b) < OUT && apart(&b, &f) < OUT);
}

#[test]
fn columns_have_hollow_flutes() {
    let mut b = Buf::default();
    b.column(Vec3::ZERO, 5.0, 0.5);
    let f = fine(Mat::Stone, &b);
    normals_agree(&f);
    assert!(f.idx.len() * 2 > b.idx.len() * 3 && f.idx.len() < b.idx.len() * 3, "{} {}", f.idx.len(), b.idx.len());
    assert!(apart(&b, &f) < OUT);
    assert!(f.verts.iter().zip(f.verts.iter().skip(1)).all(|(a, _)| Vec3::from(a.normal).is_normalized()));
}

#[test]
fn boulders_stay_with_their_colliders() {
    for (k, size) in [0.3, 1.0, 3.0, 7.0].into_iter().enumerate() {
        let b = terrain::boulder(vec3(4.0, 2.0, -7.0), Vec3::splat(size), k as i32);
        let f = fine(Mat::Rock, &b);
        assert_eq!(f.idx.len(), b.idx.len() * if k < 1 { 4 } else { 9 });
        let (out, back) = (apart(&f, &b), apart(&b, &f));
        assert!(out < OUT && back < OUT, "{size}: {out} {back}");
        normals_agree(&f);
    }
}

/// Every piece of a level against the same piece as it was built: `CHAPTER=x cargo test nothing_leaves_its_collider`.
#[test]
fn nothing_leaves_its_collider() {
    let level = super::super::build(crate::chapter::tested());
    let (mut coarse, mut finer, mut failed) = (0, 0, 0);
    // By kind: pieces, old and new triangles.
    let mut kinds: std::collections::BTreeMap<String, [usize; 3]> = Default::default();
    let d = high();
    let solids = Solids::of(&level.colliders);
    // As `Scene::upload` does it: what moves about has no place among the colliders.
    let models = level.chunks.iter().map(|c| (&c.model, Some(&solids))).chain(level.models.iter().map(|m| (m, None)));
    let models = models.flat_map(|(m, s)| m.iter().map(move |(mat, b)| (mat, b, s)));
    // Tubes whose rings were twisted against each other: how many, how many of them to stand on, and the farthest.
    let (mut wrung, mut decks, mut farthest) = (0, 0, (0.0, String::new()));
    for (mat, b, solids) in models.filter(|(m, b, _)| solid(**m) && !b.is_empty()) {
        let mut w = Work::new(*mat, b, &d, solids);
        w.work();
        coarse += b.idx.len() / 3;
        finer += w.out.idx.len() / 3;
        if let Some(v) = w.out.verts.iter().find(|v| !(at(v).is_finite() && (Vec3::from(v.normal).length() - 1.0).abs() < 1e-2)) {
            panic!("{mat:?} at {:?} has the normal {:?}", v.pos, v.normal);
        }
        for [t, n, u, m] in std::mem::take(&mut w.log) {
            if n == m {
                continue;
            }
            let (size, sides, name) = w.describe(t, n);
            let k = kinds.entry(format!("{name} {sides:3} r {}", if size < 0.02 { "0.02" } else if size < 0.05 { "0.05" } else if size < 0.12 { "0.12" } else if size < 0.5 { "0.5" } else if size < 2.0 { "2" } else { "9" })).or_default();
            (k[0], k[1], k[2]) = (k[0] + 1, k[1] + n, k[2] + m);
            let near = |b: &Buf, t: usize, n: usize| b.idx[t * 3..(t + n) * 3].chunks(3).map(|t| [t[0], t[1], t[2]].map(|i| at(&b.verts[i as usize]))).collect::<Vec<_>>();
            let (old, new) = (near(b, t, n), near(&w.out, u, m));
            // A sample is enough for the long ones.
            let far = |from: &[[Vec3; 3]], to: &[[Vec3; 3]]| {
                let all = from.iter().step_by((from.len() / 200).max(1)).map(|t| (t[0], to.iter().map(|o| nearest(t[0], *o).distance(t[0])).fold(f32::MAX, f32::min)));
                all.fold((Vec3::ZERO, 0.0f32), |m, d| if d.1 > m.1 { d } else { m })
            };
            let (out, back) = (far(&new, &old), far(&old, &new));
            let off = if out.1 > back.1 { out } else { back };
            if w.wrung.contains(&t) {
                // The collider has a waist there that the tube was never meant to have.
                (wrung, decks) = (wrung + 1, decks + usize::from(w.stands(t)));
                if off.1 > farthest.0 {
                    farthest = (off.1, format!("{mat:?}, {sides} sides, r {size:.2} at {}", off.0));
                }
                continue;
            }
            let most = if w.free.contains(&t) { FREE } else if w.stands(t) { 0.04 } else { BACK };
            if off.1 > most + 0.01 {
                failed += 1;
                if failed < 20 {
                    println!("{mat:?} {name} of {sides} sides, r {size:.2}: {:.3} m off at {}", off.1, off.0);
                }
            }
        }
    }
    println!("{coarse} -> {finer} triangles; {wrung} twisted tubes, {decks} to stand on, up to {:.3} m off: {}", farthest.0, farthest.1);
    let mut kinds: Vec<_> = kinds.into_iter().collect();
    kinds.sort_by_key(|(_, k)| std::cmp::Reverse(k[2] as i64 - k[1] as i64));
    kinds.iter().take(25).for_each(|(name, [n, a, b])| println!("{name}: {n} pieces, {a} -> {b}"));
    assert!(finer > coarse && failed == 0, "{failed} pieces left their place");
}

/// Where the sizes are too large for the sides they have, and how long all of it takes.
#[test]
#[ignore = "prints a table"]
fn what_every_chapter_gains() {
    for c in Chapter::ALL {
        let level = super::super::build(c);
        let t = std::time::Instant::now();
        let solids = Solids::of(&level.colliders);
        println!("{c:?}: colliders in {:.0} ms", t.elapsed().as_secs_f32() * 1e3);
        for q in [Quality::Medium, Quality::High, Quality::Ultra] {
            let d = Detail::of(q);
            let t = std::time::Instant::now();
            let (mut coarse, mut finer) = (0, 0);
            for (mat, b) in level.chunks.iter().map(|c| &c.model).chain(&level.models).flatten() {
                coarse += b.idx.len() / 3;
                finer += refine(*mat, b, d.as_ref(), Some(&solids)).idx.len() / 3;
            }
            println!("{c:?} {q:?}: {coarse} -> {finer} triangles ({:.2}) in {:.0} ms", finer as f32 / coarse as f32, t.elapsed().as_secs_f32() * 1e3);
        }
    }
}

/// The option works in the middle of a level: every mesh keeps its handle, and going back brings back what there was.
#[test]
fn the_detail_changes_while_playing() {
    let Ok(gpu) = crate::gpu::Gpu::new(None, (96, 54)) else { return eprintln!("no GPU: skipped") };
    let mut r = crate::render::Renderer::new(&gpu, Quality::Low);
    let mut ph = crate::world::physics::Physics::new();
    let mut w = crate::world::World::new(&gpu, &mut r, &mut ph, Chapter::Court);
    let (meshes, rough) = r.mesh_resources();
    w.refit(&gpu, &mut r);
    assert_eq!(r.mesh_resources(), (meshes, rough));
    r.tuning.geometry = Some(Quality::High);
    w.refit(&gpu, &mut r);
    let (same, round) = r.mesh_resources();
    assert!(same == meshes && round as f32 > rough as f32 * 1.3, "{rough} -> {round}");
    r.tuning.geometry = None;
    w.refit(&gpu, &mut r);
    assert_eq!(r.mesh_resources(), (meshes, rough));
}
