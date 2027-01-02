//! What level builders rely on: clean meshes, level floors, stairs that can be walked, and the same stones every time.
use super::*;
use crate::world::physics::Physics;

const R: f32 = 0.3;
const H: f32 = 1.7;

fn made(f: &dyn Fn(&mut Builder)) -> Level {
    let mut b = Builder::default();
    f(&mut b);
    b.finish()
}
fn solid(l: &Level) -> Physics {
    let mut ph = Physics::new();
    for c in &l.colliders {
        match &c.shape {
            Shape::Mesh { verts, idx } => ph.add_mesh(verts, idx, c.surface),
            Shape::Box { center, half, rot } => ph.add_box(*center, *half, *rot, c.surface),
        };
    }
    ph.step(0.0);
    ph
}
type Triangle = [(Vec3, Vec3); 3];
/// All triangles, without the plants.
fn stones(l: &Level) -> Vec<Triangle> {
    let solid = l.chunks.iter().flat_map(|c| &c.model).filter(|(m, _)| !matches!(m, Mat::Grass | Mat::Leaf));
    solid.flat_map(|(_, g)| g.idx.chunks_exact(3).map(|t| [0, 1, 2].map(|k| (Vec3::from(g.verts[t[k] as usize].pos), Vec3::from(g.verts[t[k] as usize].normal)))).collect::<Vec<_>>()).collect()
}
fn a_house(climb: Climb, floors: i32, roof: Roof) -> House {
    House { stairs: climb, roof, ..House::new(Vec3::ZERO, 0.3, vec2(9.0, 8.5), floors, 3) }
}
type Piece = (&'static str, usize, Box<dyn Fn(&mut Builder)>);
/// Each piece with the most triangles it may take.
fn pieces() -> Vec<Piece> {
    let o = Vec3::ZERO;
    let mut v: Vec<Piece> = vec![];
    let mut add = |name, most, f: Box<dyn Fn(&mut Builder)>| v.push((name, most, f));
    add("square of 24 m", 40_000, Box::new(|b| pave(b, &Plan::disc(Vec2::ZERO, 24.0), 0.0, &Paving::new(Style::Mosaic, 0.4, Rim::Kerb, 1))));
    add("street of 60 m", 12_000, Box::new(|b| street(b, &WAY, &a_street())));
    add("stairway", 10_000, Box::new(move |b| stairway(b, o, vec3(0.0, 4.2, stair_run(4.2)), 6.0, &Stairs::new(Cheek::Volute, 0.3, 1))));
    add("stairway with jaguars", 22_000, Box::new(move |b| stairway(b, o, vec3(0.0, 2.1, stair_run(2.1) + 3.0), 4.0, &Stairs::new(Cheek::Jaguar, 0.3, 1))));
    add("winding stair", 8_000, Box::new(|b| winding(b, Vec2::ZERO, [2.5, 4.5], [0.0, 3.6], [0.0, 2.2], &Stairs::new(Cheek::Plain, 0.3, 1))));
    add("wall", 5_000, Box::new(|b| wall(b, vec2(-5.0, 0.0), vec2(5.0, 0.0), 0.0, 3.6, &Wall { paint: Some(Paintwork::RED), top: Top::Broken(1.5), openings: vec![Opening::door(3.0), Opening::window(7.0)], ..Wall::default() })));
    add("terrace wall", 7_000, Box::new(|b| terrace_wall(b, &Line::new(&[vec2(0.0, 0.0), vec2(12.0, 0.0), vec2(12.0, 8.0)], 2.0, false), 0.0, 4.2, 1)));
    add("platform", 9_000, Box::new(|b| platform(b, &Plan::disc(Vec2::ZERO, 4.0), 0.0, 1.4, &Paving::new(Style::Radial, 0.3, Rim::Cut, 1))));
    add("low wall", 1_000, Box::new(|b| low_wall(b, Vec2::ZERO, vec2(3.0, 0.0), 0.0, 1.0, 1)));
    add("balustrade", 4_000, Box::new(move |b| balustrade(b, o, vec3(6.0, 0.0, 0.0), 1)));
    add("arch", 2_000, Box::new(|b| arch(b, vec2(-2.5, 0.0), vec2(2.5, 0.0), 0.0, 4.4, 2.4, 3.0, Head::Arch, 1)));
    add("round pillar", 3_000, Box::new(move |b| round_pillar(b, o, 0.45, 4.0, false, 1)));
    add("square pillar", 7_000, Box::new(move |b| square_pillar(b, o, 0.8, 4.0, 0.3, 1)));
    add("stela", 6_000, Box::new(move |b| stela(b, o, 0.3, 2.6, 0.05, Motif::Jaguar, 1)));
    add("house", 44_000, Box::new(|b| {
        house(b, &a_house(Climb::Outside(Side::Right), 1, Roof::Flat));
    }));
    add("house with a comb", 70_000, Box::new(|b| {
        house(b, &a_house(Climb::Inside, 2, Roof::Comb));
    }));
    add("fallen house", 26_000, Box::new(|b| {
        house(b, &a_house(Climb::None, 1, Roof::Collapsed));
    }));
    add("hut", 32_000, Box::new(|b| {
        house(b, &a_house(Climb::None, 1, Roof::Thatch));
    }));
    add("tower", 64_000, Box::new(move |b| {
        round_tower(b, o, 4.0, 2, 0.0, Roof::Flat, 0.3, Paintwork::BLUE, 1);
    }));
    add("colonnade", 20_000, Box::new(move |b| colonnade(b, o, vec3(16.0, 0.0, 0.0), 4.0, 4.2, false, true, 1)));
    add("gate house", 58_000, Box::new(move |b| {
        gate_house(b, o, 0.3, 1);
    }));
    add("panel", 2_000, Box::new(move |b| panel(b, o, 0.0, Vec2::ONE, Motif::Leaf, TERRACOTTA)));
    add("mural", 1_500, Box::new(move |b| mural(b, o, 0.0, vec2(2.4, 1.0), Motif::Hand, [INDIGO, BONE, TERRACOTTA], 0.8)));
    add("frieze", 2_000, Box::new(move |b| frieze(b, o, vec3(6.0, 0.0, 0.0), 0.7, TURQUOISE, 1)));
    add("jaguar", 12_000, Box::new(move |b| {
        jaguar_head(b, o, 0.0, 0.6);
    }));
    add("hand", 3_000, Box::new(move |b| open_hand(b, o, 0.0, 3.0)));
    add("brazier", 2_500, Box::new(move |b| brazier(b, o, 1.3)));
    add("lantern", 1_200, Box::new(move |b| lantern(b, o, 0.0)));
    add("fountain", 44_000, Box::new(move |b| {
        fountain(b, o, 3.0, 6, 1);
    }));
    add("rubble", 2_000, Box::new(move |b| rubble(b, o, 1.8, 1)));
    add("fallen pillar", 2_000, Box::new(move |b| fallen_pillar(b, o, 0.3, 0.45, 5, 1)));
    add("tilted slab", 100, Box::new(move |b| tilted_slab(b, o, 0.3, vec3(1.3, 0.16, 0.9), vec2(0.3, 0.1), 1)));
    add("roots", 4_500, Box::new(move |b| roots(b, &[o, vec3(1.0, 0.6, 0.0), vec3(3.0, 0.3, 0.5), vec3(6.0, 0.0, 0.0)], 0.3, 1)));
    add("strangler", 28_000, Box::new(|b| strangler(b, vec3(0.0, 4.0, 0.0), 0.0, 4.0, 4.0, 0.03, 4.0, 1)));
    add("root arch", 15_000, Box::new(|b| root_arch(b, vec3(-3.0, 0.0, 0.0), vec3(3.0, 0.0, 0.0), 3.0, 0.26, 1)));
    add("ceiba", 42_000, Box::new(move |b| ceiba(b, o, 4.0, 14.0, true, 1)));
    v
}
const WAY: [Vec3; 4] = [vec3(0.0, 0.0, 0.0), vec3(2.0, 1.0, 20.0), vec3(-2.0, 3.0, 40.0), vec3(0.0, 3.0, 60.0)];
fn a_street() -> Street {
    Street { runnel: Some(1.0), ..Street::new(5.0, Style::Flagstone, 0.4, 1) }
}

#[test]
fn pieces_are_clean_and_always_the_same() {
    for (name, most, f) in pieces() {
        let (l, again) = (made(&f), made(&f));
        let (t, t2) = (stones(&l), stones(&again));
        let all: usize = l.chunks.iter().flat_map(|c| &c.model).map(|(_, g)| g.idx.len() / 3).sum();
        assert!(all > 20 && all <= most, "{name}: {all} triangles");
        assert!(t == t2, "{name} differs the second time");
        let mut turned = 0;
        for [a, c, d] in &t {
            assert!([a, c, d].iter().all(|v| v.0.is_finite() && v.1.is_finite()), "{name}: not a number");
            let face = (c.0 - a.0).cross(d.0 - a.0);
            assert!(face.length() > 1e-7, "{name}: a triangle without an area at {:.2}", a.0);
            turned += (face.dot(a.1 + c.1 + d.1) < -0.05 * face.length()) as usize;
        }
        assert!(turned * 150 <= t.len(), "{name}: {turned} of {} triangles look the wrong way", t.len());
    }
}

#[test]
fn floors_are_level_and_keep_to_their_plan() {
    let plans = [Plan::disc(vec2(3.0, -2.0), 6.0), Plan::rect(vec2(1.0, 2.0), vec2(5.0, 3.5), 0.4), Plan::ring(Vec2::ZERO, 3.0, 7.0), Plan::Poly(vec![vec2(-5.0, -4.0), vec2(4.0, -5.0), vec2(6.0, 2.0), vec2(1.0, 1.0), vec2(-3.0, 5.0)])];
    let y = 2.5;
    for (k, (plan, style)) in plans.iter().flat_map(|p| [Style::Flagstone, Style::Ashlar, Style::Radial, Style::Mosaic, Style::Cobble, Style::Planks].map(|s| (p, s))).enumerate() {
        let rim = [Rim::Ragged, Rim::Kerb, Rim::Cut][k % 3];
        let l = made(&|b| pave(b, plan, y, &Paving::new(style, 0.6, rim, k as i32)));
        let what = format!("{style:?} {rim:?} on {plan:?}");
        for v in stones(&l).iter().flatten() {
            assert!(plan.depth(flat(v.0)) > -0.05, "{what}: a stone at {:.2} lies outside", v.0);
            assert!(v.0.y < y + 0.025 && v.0.y > y - FOOTING - 0.01, "{what}: a stone at the height {:.3}", v.0.y - y);
        }
        let ph = solid(&l);
        let mut hit = 0;
        for p in (-80..=80).flat_map(|i| (-80..=80).step_by(3).map(move |j| vec2(i as f32, j as f32 * 1.01) * 0.11)).filter(|p| plan.depth(*p) > 0.05) {
            let d = ph.ray(up(p, y + 1.0), -Vec3::Y, 3.0).unwrap_or_else(|| panic!("{what}: a hole at {p:.2}")).t;
            assert!((d - 1.0).abs() < 2e-3, "{what}: {:.3} too low at {p:.2}", d - 1.0);
            hit += 1;
        }
        assert!(hit > 300);
    }
}

/// Walks through points at the pace of a run. Returns the steepest jump of her height between two frames.
fn walk(ph: &Physics, way: &[Vec3], what: &str) -> f32 {
    climb(ph, way, 0.12, what)
}
/// The same, where the points lie only within `near` of the height of the steps.
fn climb(ph: &Physics, way: &[Vec3], near: f32, what: &str) -> f32 {
    const DT: f32 = 1.0 / 60.0;
    let (mut p, mut grounded, mut jolt) = (way[0] + Vec3::Y * 0.05, true, 0.0f32);
    for to in &way[1..] {
        for frame in 0.. {
            let d = (*to - p).with_y(0.0);
            if d.length() < 0.15 {
                break;
            }
            assert!(frame < 1500, "{what}: stuck at {p:.2} on the way to {to:.2}");
            let m = ph.move_capsule(p, R, H, d.normalize() * (4.5 * DT).min(d.length()) - Vec3::Y * 0.05, grounded);
            if frame > 5 {
                jolt = jolt.max((m.pos.y - p.y).abs());
            }
            (p, grounded) = (m.pos, m.grounded);
        }
        assert!((p.y - to.y).abs() < near, "{what}: at the height {:.2} instead of {:.2}", p.y, to.y);
    }
    jolt
}
#[test]
fn she_can_walk_all_streets_and_stairs() {
    let ground = |b: &mut Builder, y: f32| b.hull(vec3(-60.0, y - 1.0, -60.0), vec3(60.0, y, 70.0), Surface::Stone);
    let ph = solid(&made(&|b| street(b, &WAY, &a_street())));
    let mut way = WAY.to_vec();
    way[0].z += 0.5;
    way[3].z -= 0.5;
    assert!(walk(&ph, &way, "street") < 0.05);

    let top = vec3(1.0, 3.4, 9.0);
    let ph = solid(&made(&|b| {
        ground(b, 0.0);
        stairway(b, Vec3::ZERO, top, 3.0, &Stairs::new(Cheek::Volute, 0.5, 2));
    }));
    let on = top.with_y(0.0).normalize();
    assert!(walk(&ph, &[-on * 2.0, top - on * 0.2, -on * 2.0], "stairway") < 0.2);

    let at = |a: f32, y: f32| vec3(a.sin() * 3.5, y, a.cos() * 3.5);
    let ph = solid(&made(&|b| {
        ground(b, 0.0);
        winding(b, Vec2::ZERO, [2.5, 4.5], [0.0, 3.6], [0.0, 2.6], &Stairs::new(Cheek::Plain, 0.3, 1));
    }));
    let way: Vec<Vec3> = (-3..=26).map(|k| k as f32 * 0.1 - 0.02).map(|a| at(a, ph.ray(at(a, 6.0), -Vec3::Y, 8.0).map_or(0.0, |h| 6.0 - h.t))).collect();
    assert!((way[29].y - 3.6).abs() < 1e-2);
    climb(&ph, &way, 0.3, "winding stair");
}
#[test]
fn every_storey_of_a_house_can_be_reached() {
    for (climb, floors) in [(Climb::Inside, 1), (Climb::Inside, 2), (Climb::Outside(Side::Left), 1), (Climb::Outside(Side::Right), 2)] {
        let d = House { furnished: false, ..a_house(climb, floors, Roof::Flat) };
        let built = std::cell::RefCell::new(Built::default());
        let l = made(&|b| {
            b.hull(vec3(-20.0, -1.0, -20.0), vec3(20.0, 0.0, 20.0), Surface::Stone);
            *built.borrow_mut() = house(b, &d);
        });
        let (ph, built) = (solid(&l), built.into_inner());
        let (door, yaw) = built.doors[0];
        let out = yaw_dir(yaw);
        walk(&ph, &[door.with_y(0.0) + out * 2.0, door + out * 0.1, door - out * 1.4], "door");
        assert_eq!(built.floors.len(), floors as usize + 1);
        for [foot, head] in &built.stairs {
            let on = (*head - *foot).with_y(0.0).normalize();
            walk(&ph, &[*foot - on * 0.6, *head + on * 0.5, *foot - on * 0.6], &format!("{climb:?}, {floors} storeys"));
        }
    }
    let at = vec3(1.0, 0.0, 2.0);
    let built = std::cell::RefCell::new(Built::default());
    let ph = solid(&made(&|b| {
        b.hull(vec3(-20.0, -1.0, -20.0), vec3(20.0, 0.0, 20.0), Surface::Stone);
        *built.borrow_mut() = round_tower(b, at, 4.2, 3, 0.4, Roof::Flat, 0.3, Paintwork::RED, 2);
    }));
    for [foot, head] in &built.borrow().stairs {
        let bearing = |p: Vec3| dir_yaw((p - at).with_y(0.0));
        let (a, c) = (bearing(*foot), bearing(*head));
        let turn = (c - a).rem_euclid(TAU);
        let r = flat(*foot).distance(flat(at));
        let on = |t: f32| at + yaw_dir(a + turn * t) * r;
        let mut way: Vec<Vec3> = (0..=20).map(|k| on(k as f32 / 20.0).with_y(foot.y + (head.y - foot.y) * k as f32 / 20.0)).collect();
        way[0] = on(-0.08).with_y(foot.y);
        way.push(on(1.06).with_y(head.y));
        climb(&ph, &way, 0.3, "tower");
    }
}
