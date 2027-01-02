//! Every piece of the kit on a flat piece of ground, for pictures and measures: `ROOTS_KIT=1` with `level::views`.
use super::*;

fn ground(b: &mut Builder, lo: Vec2, hi: Vec2) {
    let mut g = Buf::default();
    let map = |u: f32, v: f32, l: f32| vec3(u, l - 0.065, v);
    let n = ((hi - lo) / 2.0).ceil();
    stones::sheet(&mut g, &map, [lo.x, hi.x, lo.y, hi.y], [n.x as usize, n.y as usize], 0.0, &|p| {
        let t = terrain::smooth(-0.3, 0.4, terrain::noise(p * 0.13));
        EARTH.lerp(vec3(0.5, 0.62, 0.34), t) * (0.92 + 0.16 * terrain::noise(p * 0.9))
    });
    terrain::split_into_cells(b, Mat::Ground, &g);
    b.mesh_hull(&g, Surface::Stone);
}
fn grass(b: &mut Builder, lo: Vec2, hi: Vec2) {
    let mut spots = vec![];
    let step = 0.42;
    for i in 0..((hi.x - lo.x) / step) as i32 {
        for j in 0..((hi.y - lo.y) / step) as i32 {
            let p = lo + vec2(i as f32 + stones::h(i, j, 1), j as f32 + stones::h(i, j, 2)) * step;
            if terrain::noise(vec3(p.x, 0.0, p.y) * 0.16) > -0.12 {
                spots.push((up(p, -0.065), Vec3::Y));
            }
        }
    }
    terrain::sow(b, &spots);
}

pub(in crate::world::level) fn showcase(b: &mut Builder) {
    b.checkpoint(vec3(0.0, 0.0, -6.0), 0.0);
    // The renderer wants at least one moving model.
    let mut dot = Buf::default();
    dot.bevel_box(Frame3::at(Vec3::ZERO), Vec3::splat(0.01), 0.001);
    b.model([(Mat::Gold, dot)].into());
    ground(b, vec2(-62.0, -60.0), vec2(62.0, 60.0));
    // ----- The square, with streets that lead into it
    let square = Plan::disc(Vec2::ZERO, 13.0);
    pave(b, &square, 0.0, &Paving { sign: Motif::Jaguar, ..Paving::new(Style::Mosaic, 0.35, Rim::Kerb, 3) });
    street(b, &[vec3(0.0, 0.0, -12.7), vec3(1.5, 0.0, -24.0), vec3(-2.0, 0.6, -38.0), vec3(3.0, 1.6, -54.0)], &Street { runnel: Some(1.0), cut: vec![square.clone()], ..Street::new(5.0, Style::Flagstone, 0.4, 5) });
    street(b, &[vec3(-12.7, 0.0, 0.0), vec3(-26.0, 0.0, -2.0), vec3(-38.0, 0.0, 4.0)], &Street { cut: vec![square.clone()], ..Street::new(3.4, Style::Ashlar, 0.55, 6) });
    street(b, &[vec3(12.7, 0.0, 0.0), vec3(20.0, 0.0, 0.6), vec3(27.0, 0.0, 0.0)], &Street { kerb: false, cut: vec![square.clone()], ..Street::new(4.0, Style::Cobble, 0.3, 7) });
    // ----- Gate house in the north
    let p = gate_house(b, vec3(0.0, 0.0, 19.0), PI, 4);
    assert!(p.width > 3.0);
    strangler(b, vec3(5.0, 6.9, 16.1), PI, 6.9, 4.5, 0.06, 4.0, 9);
    hem(b, vec3(-6.9, -0.06, 16.0), vec3(-2.6, -0.06, 16.0), -Vec3::Z, 0.9, 3);
    // ----- Houses along the street
    let d = House { stairs: Climb::Outside(Side::Left), ..House::new(vec3(10.5, 0.0, -21.0), -FRAC_PI_2, vec2(8.5, 8.5), 1, 3) };
    house(b, &d);
    ledge_garden(b, vec3(6.0, 4.1, -18.5), vec3(6.0, 4.1, -23.0), -Vec3::X, 1.3, true, 4);
    let d = House { stairs: Climb::Inside, roof: Roof::Comb, doors: vec![(Side::Front, 0.0), (Side::Right, 1.0)], ..House::new(vec3(-10.0, 0.0, -20.0), FRAC_PI_2, vec2(9.5, 8.0), 2, 4) };
    house(b, &d);
    let d = House { roof: Roof::Collapsed, ruin: 0.8, ..House::new(vec3(11.0, 0.5, -36.0), -FRAC_PI_2, vec2(7.5, 7.0), 1, 8) };
    house(b, &d);
    let d = House { roof: Roof::Thatch, ..House::new(vec3(-11.0, 0.3, -36.0), FRAC_PI_2, vec2(7.0, 6.0), 1, 6) };
    house(b, &d);
    round_tower(b, vec3(-16.0, 0.0, 14.0), 4.0, 2, 2.3, Roof::Flat, 0.4, Paintwork::BLUE, 5);
    // ----- Terrace in the east, with a broad stair and a winding one
    let edge = Line::new(&[vec2(28.0, -26.0), vec2(28.0, -7.0), vec2(31.5, -7.0), vec2(31.5, 7.0), vec2(28.0, 7.0), vec2(28.0, 22.0)], 1.6, false);
    terrace_wall(b, &edge, 0.0, 4.2, 6);
    pave(b, &Plan::rect(vec2(44.0, 0.0), vec2(11.95, 9.0), 0.0), 4.2, &Paving::new(Style::Ashlar, 0.3, Rim::Cut, 11));
    let mut hill = Buf::default();
    let (lo, hi) = (vec2(28.5, -60.0), vec2(62.0, 60.0));
    for (x, y) in [(32.05, hi.y), (lo.x, -7.6), (lo.x, 22.0)] {
        let (z0, z1) = if y < 0.0 { (-26.0, y) } else if x < 30.0 { (7.6, y) } else { (lo.y, y) };
        stones::sheet(&mut hill, &|u, v, l| vec3(u, 4.135 + l, v), [x, if x < 30.0 { 32.05 } else { hi.x }, z0, z1], [12, 40], 0.0, &|_| vec3(0.5, 0.58, 0.34));
    }
    b.mesh_hull(&hill, Surface::Stone);
    terrain::split_into_cells(b, Mat::Ground, &hill);
    stairway(b, vec3(31.55 - stair_run(4.2), 0.0, 0.0), vec3(31.55, 4.2, 0.0), 6.0, &Stairs::new(Cheek::Jaguar, 0.35, 2));
    winding(b, vec2(28.6, 27.0), [2.6, 4.6], [0.0, 4.2], [PI + 0.3, TAU + 1.2], &Stairs::new(Cheek::Plain, 0.4, 3));
    strangler(b, vec3(28.0, 4.2, -14.0), -FRAC_PI_2, 4.2, 5.0, 0.03, 5.0, 2);
    hem(b, vec3(27.3, -0.06, -7.5), vec3(27.3, -0.06, -25.0), -Vec3::X, 0.8, 8);
    colonnade(b, vec3(38.0, 4.2, 8.0), vec3(54.0, 4.2, 8.0), 4.0, 4.4, true, true, 3);
    balustrade(b, vec3(31.8, 4.2, 4.4), vec3(31.8, 4.2, 7.0), 2);
    ceiba(b, vec3(-44.0, -0.06, 22.0), 4.0, 15.0, true, 3);
    // ----- Yard of samples in the west
    fountain(b, vec3(-26.0, 0.0, 12.0), 3.0, 6, 2);
    fountain(b, vec3(-27.0, 0.0, 24.0), 2.2, 0, 3);
    open_hand(b, vec3(-34.0, 0.0, 12.0), 2.4, 3.2);
    jaguar_head(b, vec3(-20.0, 2.0, 32.0), PI, 0.55);
    wall(b, vec2(-14.0, 32.35), vec2(-30.0, 32.35), 0.0, 3.6, &Wall { paint: Some(Paintwork::RED), top: Top::Broken(1.9), openings: vec![Opening::door(4.0), Opening { shape: Head::Arch, head: 2.6, ..Opening::door(8.5) }, Opening { shape: Head::Corbel, head: 2.8, ..Opening::door(12.6) }], seed: 4, ..Wall::default() });
    wall(b, vec2(-32.0, 32.35), vec2(-44.0, 32.35), 0.0, 3.4, &Wall { paint: Some(Paintwork::BLUE), openings: vec![Opening::window(2.5), Opening { shape: Head::Arch, ..Opening::window(9.0) }], seed: 7, ..Wall::default() });
    panel(b, vec3(-38.0, 1.8, 31.95), PI, vec2(0.9, 0.9), Motif::Jaguar, TERRACOTTA);
    frieze(b, vec3(-44.0, 0.9, 31.95), vec3(-39.5, 0.9, 31.95), 0.7, TURQUOISE, 3);
    for (k, m) in [Motif::Jaguar, Motif::Hand, Motif::Spiral, Motif::Leaf].into_iter().enumerate() {
        stela(b, vec3(-18.0 - 3.2 * k as f32, 0.0, 27.5), PI, 2.6, 0.08 * (k as f32 - 1.0), m, k as i32);
    }
    low_wall(b, vec2(-14.0, 24.0), vec2(-10.5, 24.0), 0.0, 1.05, 2);
    low_wall(b, vec2(7.0, 8.0), vec2(4.4, 9.8), 0.0, 1.0, 3);
    arch(b, vec2(-46.0, 4.5), vec2(-40.5, 4.5), 0.0, 4.6, 2.6, 3.2, Head::Arch, 5);
    root_arch(b, vec3(-39.0, 0.0, -9.0), vec3(-33.5, 0.0, -9.0), 3.0, 0.26, 4);
    round_pillar(b, vec3(-20.0, 0.0, -8.0), 0.45, 4.2, false, 2);
    round_pillar(b, vec3(-23.5, 0.0, -8.0), 0.45, 2.4, true, 3);
    square_pillar(b, vec3(-27.0, 0.0, -8.0), 0.8, 4.0, 0.0, 4);
    fallen_pillar(b, vec3(-22.0, -0.06, -12.5), -FRAC_PI_2, 0.45, 5, 5);
    rubble(b, vec3(-30.0, -0.06, -13.0), 2.0, 6);
    tilted_slab(b, vec3(-33.0, 0.3, -15.5), 0.6, vec3(1.3, 0.16, 0.9), vec2(0.35, 0.1), 7);
    roots(b, &[vec3(-36.0, 0.1, -18.0), vec3(-33.5, 0.7, -18.4), vec3(-31.0, 0.5, -17.2), vec3(-28.0, 0.15, -18.0)], 0.3, 8);
    for (x, z) in [(9.0, 9.0), (-9.0, 9.0), (9.0, -9.0), (-9.0, -9.0)] {
        brazier(b, vec3(x * 0.97, 0.0, z * 0.97), 1.3);
    }
    lantern(b, vec3(-3.4, 0.0, -14.2), 0.3);
    swag(b, vec3(6.2, 3.6, -19.0), vec3(-5.9, 5.5, -19.5), 1.5, 0.05, 3);
    // ----- Floors side by side
    for (k, style) in [Style::Flagstone, Style::Ashlar, Style::Mosaic, Style::Planks, Style::Cobble].into_iter().enumerate() {
        let (x, half) = (-52.0 + 9.0 * k as f32, if style == Style::Cobble { 1.6 } else { 3.8 });
        pave(b, &Plan::rect(vec2(x, 44.0), Vec2::splat(half), 0.0), 0.0, &Paving::new(style, 0.25 * k as f32 % 0.7, if k % 2 == 0 { Rim::Kerb } else { Rim::Ragged }, k as i32));
    }
    pave(b, &Plan::disc(vec2(-6.0, 44.0), 4.0), 0.0, &Paving { sign: Motif::Leaf, ..Paving::new(Style::Radial, 0.5, Rim::Ragged, 9) });
    pave(b, &Plan::Poly(vec![vec2(2.0, 40.0), vec2(9.0, 39.0), vec2(11.0, 45.0), vec2(6.0, 49.0), vec2(1.0, 46.0)]), 0.0, &Paving { sign: Motif::Hand, ..Paving::new(Style::Flagstone, 0.8, Rim::Ragged, 10) });
    grass(b, vec2(-60.0, -58.0), vec2(28.0, 58.0));
}
