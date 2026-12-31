//! The hand-coloured chart under the pins. The survey uses thousandths of the
//! unfolded sheet. Engravings keep their proportions even on very wide screens.
use super::super::paint::{Painter, Rect};
use crate::types::*;
use std::f32::consts::TAU;

const INK: Vec4 = vec4(0.22, 0.20, 0.16, 1.0);
const CREAM: Vec4 = vec4(1.0, 0.94, 0.78, 1.0);
const SAND: Vec4 = vec4(0.94, 0.79, 0.53, 1.0);
const MOSS: Vec4 = vec4(0.69, 0.73, 0.47, 1.0);
const DUNE: Vec4 = vec4(0.89, 0.63, 0.36, 1.0);
const SNOW: Vec4 = vec4(0.90, 0.92, 0.85, 1.0);
const ASH: Vec4 = vec4(0.69, 0.44, 0.32, 1.0);
const BLUE: Vec4 = vec4(0.13, 0.35, 0.39, 1.0);

pub(super) fn draw(p: &mut Painter, map: Rect) {
    let unit = map.size() / 1000.0;
    let u = unit.min_element();
    let at = |x, y| map.min + vec2(x, y) * unit;
    sea(p, map);
    // Western valleys, eastern plateau, high passes and the outlying islands.
    shore(p, map, MOSS, &[
        (190, 145), (236, 202), (290, 166), (343, 220), (351, 271), (412, 245),
        (393, 324), (447, 340), (470, 429), (423, 453), (456, 495), (397, 485),
        (398, 580), (344, 559), (310, 676), (274, 600), (244, 636), (188, 630),
        (175, 595), (107, 583), (134, 508), (40, 430), (96, 389), (75, 315),
        (145, 319), (118, 243), (186, 248),
    ]);
    shore(p, map, DUNE, &[
        (505, 463), (589, 507), (576, 440), (658, 439), (674, 359), (739, 394),
        (725, 507), (786, 433), (850, 456), (838, 505), (940, 529), (897, 584),
        (806, 622), (860, 656), (774, 688), (800, 749), (743, 756), (711, 854),
        (651, 821), (577, 928), (541, 827), (567, 746), (499, 788), (445, 718),
        (492, 675), (418, 596), (504, 571),
    ]);
    shore(p, map, SNOW, &[
        (374, 83), (440, 88), (473, 43), (521, 83), (597, 48), (643, 104),
        (713, 86), (700, 137), (797, 148), (743, 244), (663, 233), (627, 317),
        (560, 250), (488, 300), (463, 239), (382, 203), (444, 161),
    ]);
    shore(p, map, MOSS, &[
        (47, 715), (121, 686), (177, 654), (229, 687), (211, 742), (277, 795),
        (202, 807), (218, 860), (150, 923), (121, 842), (57, 851), (82, 793),
    ]);
    shore(p, map, SAND, &[
        (337, 725), (380, 752), (416, 745), (397, 805), (444, 827), (374, 869),
        (348, 915), (309, 878), (322, 831), (279, 810), (340, 785),
    ]);
    shore(p, map, ASH, &[
        (797, 251), (846, 257), (884, 199), (921, 249), (907, 302), (962, 332),
        (901, 367), (890, 410), (846, 385), (809, 393), (819, 344), (769, 304),
    ]);
    shore(p, map, SAND, &[
        (497, 324), (538, 338), (576, 308), (577, 358), (631, 376), (558, 414),
        (528, 448), (511, 413), (469, 396), (513, 368),
    ]);

    for (x, y, r) in [
        (58., 589., 16.), (93., 621., 10.), (316., 64., 21.), (347., 101., 10.),
        (478., 305., 8.), (472., 335., 18.), (447., 319., 7.), (943., 227., 10.),
        (761., 354., 12.), (811., 204., 9.), (678., 285., 16.), (693., 311., 8.),
        (886., 618., 13.), (948., 583., 7.), (475., 834., 14.), (451., 882., 8.),
        (224., 921., 12.), (257., 872., 22.), (268., 899., 7.), (57., 886., 9.),
        (484., 529., 8.), (469., 550., 17.), (365., 626., 15.), (289., 712., 9.),
    ] {
        let c = at(x, y);
        let axis = Vec2::from_angle(x + y) * u * r;
        let coast = [(-1., 0.), (-0.3, -0.5), (0.7, -0.8), (0.6, -0.2),
            (1., 0.), (0.4, 0.7), (-0.4, 0.5)].map(|(x, y)| c + axis * x + axis.perp() * y);
        p.fill(&coast, SAND);
        p.stroke(&coast, true, 1.4 * u, |_| INK.with_w(0.8));
    }

    // River mouths widen towards the sea.
    for bed in [
        [(298., 347.), (276., 390.), (240., 421.), (245., 451.), (213., 465.),
         (203., 488.), (167., 501.), (188., 525.), (185., 564.), (149., 604.)],
        [(711., 543.), (730., 583.), (675., 596.), (651., 618.), (618., 615.),
         (601., 634.), (608., 656.), (589., 668.), (607., 710.), (550., 780.)],
    ] {
        let bends = bed.map(|(x, y)| at(x, y));
        let mut path = Vec::with_capacity(26);
        path.push(bends[0]);
        for three in bends.windows(3) {
            let (a, b, c) = (three[0], three[1], three[2]);
            for t in [0., 0.33, 0.67] {
                path.push(b.lerp(a, 0.5).lerp(b, t).lerp(b.lerp(c, 0.5 * t), t));
            }
        }
        path.push(bends[9]);
        p.ribbon(&path, false, |t| u * (2. + 8. * t), |t| CREAM.with_w(((1. - t) * 16.).min(1.)));
        p.ribbon(&path, false, |t| u * (1. + 6. * t), |t| BLUE.with_w(((1. - t) * 16.).min(0.85)));
    }

    // Three rooflines above the cliffs, a lone campanile over the lagoon.
    towers(p, at(183., 278.), u, &[(-16., 22.), (0., 41.), (15., 27.)]);
    towers(p, at(600., 390.), u, &[(0., 48.), (13., 14.)]);
    for (x, y, r) in [(717., 138., 15.), (734., 159., 10.), (701., 114., 7.)] {
        p.star(at(x, y), r * u, 0., ASH);
    }
    for (x, y, r) in [
        (470., 212., 20.), (540., 157., 27.), (573., 166., 47.), (600., 202., 35.),
        (536., 202., 32.), (494., 231., 20.), (202., 331., 28.), (222., 359., 38.),
        (274., 320., 22.), (316., 340., 40.), (338., 364., 30.), (305., 369., 22.),
        (134., 460., 17.), (156., 476., 25.), (321., 510., 29.), (345., 525., 17.),
        (659., 539., 17.), (695., 502., 27.), (697., 548., 42.), (728., 561., 18.),
        (870., 583., 22.), (826., 580., 13.), (833., 314., 32.), (852., 345., 16.),
    ] {
        peak(p, at(x, y), r * u, y < 250.);
    }
    for (x, y) in [(163., 382.), (310., 431.), (365., 465.), (268., 559.),
        (130., 721.), (190., 763.), (155., 834.), (104., 816.), (391., 387.),
        (544., 565.), (586., 709.), (602., 245.), (502., 209.)] {
        let c = at(x, y);
        for (dx, dy, h) in [(-16., 0., 19.), (0., -5., 27.), (10., 3., 21.), (-6., 9., 15.)] {
            let a = c + vec2(dx, dy) * u;
            let tip = a - Vec2::Y * h * u;
            let b = Vec2::X * h * u * 0.37;
            p.fill(&[a - b, tip, a + b], BLUE.with_w(0.78));
            p.line(tip, a - b, 2. * u, CREAM.with_w(0.76));
        }
    }
    for (x, y, width) in [(698., 679., 42.), (659., 694., 58.), (638., 729., 32.),
        (752., 706., 22.), (598., 801., 42.), (631., 820., 33.), (554., 608., 25.)] {
        let dune = [(-1., 0.), (-0.4, -0.14), (0.18, -0.46), (0.59, -0.13), (1., 0.)]
            .map(|(dx, dy)| at(x, y) + vec2(dx, dy) * width * u);
        p.fill(&[dune[0], dune[1], dune[2], dune[4]], CREAM.with_w(0.58));
        p.fill(&[dune[2], dune[3], dune[4], dune[0].lerp(dune[4], 0.44)], ASH.with_w(0.65));
        p.stroke(&dune, false, 1.6 * u, |_| INK.with_w(0.66));
    }

    ship(p, at(112., 137.), u);
    compass(p, at(866., 850.), 103. * u);
    paper(p, map);
}

fn towers(p: &mut Painter, c: Vec2, u: f32, buildings: &[(f32, f32)]) {
    let at = |x, y| c + vec2(x, y) * u;
    p.line(at(-22., 0.), at(26., 0.), u * 2., INK);
    for &(x, height) in buildings {
        let wall = [at(x - 6., 0.), at(x - 6., -height), at(x + 6., -height), at(x + 6., 0.)];
        p.fill(&wall, CREAM);
        p.stroke(&wall, false, 1.6 * u, |_| INK);
        p.line(at(x + 3., 0.), at(x + 3., -height), 4. * u, ASH.with_w(0.7));
        let roof = [at(x - 9., -height), at(x, -height * 1.45), at(x + 9., -height)];
        p.fill(&roof, ASH);
        p.stroke(&roof, true, 1.6 * u, |_| INK);
        p.line(at(x - 1., -height + 3.), at(x - 1., -height + 11.), 3. * u, INK);
    }
}

/// Each coast is star shaped. Perturb only the radial distance between capes
/// so inlets never double back across the fill triangles.
fn shore(p: &mut Painter, map: Rect, hue: Vec4, capes: &[(u16, u16)]) {
    let unit = map.size() / 1000.0;
    let u = unit.min_element();
    let at = |(x, y): (u16, u16)| map.min + vec2(x as f32, y as f32) * unit;
    let middle = capes.iter().copied().map(at).sum::<Vec2>() / capes.len() as f32;
    let mut coast = Vec::with_capacity(capes.len() * 4);
    for (i, &cape) in capes.iter().enumerate() {
        let b = at(cape);
        let a = b.lerp(at(capes[(i + capes.len() - 1) % capes.len()]), 0.5);
        let c = b.lerp(at(capes[(i + 1) % capes.len()]), 0.5);
        for k in 0..4 {
            let t = k as f32 / 4.;
            let v = a.lerp(b, t).lerp(b.lerp(c, t), t);
            let seed = (cape.0 as u32 * 17 + cape.1 as u32 * 51 + k * 31).wrapping_mul(0x9e3779b9);
            let amount = ((seed ^ (seed >> 16)) % 201) as f32 * 0.12 - 12.;
            coast.push(v + (v - middle).normalize_or_zero() * amount * u);
        }
    }
    let shallows: Vec<_> = coast.iter().map(|v| middle.lerp(*v, 1.057)).collect();
    p.fill(&shallows, CREAM.with_w(0.42));
    p.polygon(&coast, |v| {
        let d = ((v - middle) / unit).length();
        hue.lerp(SAND.lerp(CREAM, 0.44), (d / 230.).min(1.0))
    });
    p.stroke(&coast, true, 2.1 * u, |_| INK.with_w(0.91));
}

fn peak(p: &mut Painter, base: Vec2, r: f32, snowy: bool) {
    let slope = [(-1., 0.), (-0.65, -0.22), (-0.50, -0.56), (-0.38, -0.5),
        (0.05, -1.18), (0.4, -0.6), (0.45, -0.65), (0.65, -0.24), (1., 0.)]
        .map(|(x, y)| base + vec2(x, y) * r);
    let [a,b,c,d,top,e,f,g,h] = slope;
    let foot = base - Vec2::X * 0.16 * r;
    p.fill(&[a,b,c,d,top,foot], if snowy { CREAM } else { SAND });
    p.fill(&[foot,top,e,f,g,h], if snowy { BLUE.with_w(0.55) } else { INK.with_w(0.55) });
    for n in 1..5 {
        let t = n as f32 * 0.17;
        p.line(top.lerp(foot, t), top.lerp(h, t), r * 0.035, CREAM.with_w(0.70));
    }
    let ice = if snowy { 0.85 } else { 0.53 };
    p.fill(&[top.lerp(d, ice), top, top.lerp(e, ice), top.lerp(foot, 0.28)], CREAM);
    p.stroke(&slope, false, r * 0.063, |_| INK.with_w(0.84));
}

fn sea(p: &mut Painter, map: Rect) {
    let unit = map.size() / 1000.0;
    let u = unit.min_element();
    let at = |x, y| map.min + vec2(x, y) * unit;
    let water = vec4(0.40, 0.66, 0.66, 1.0);
    p.gradient(map, [water.lerp(SAND, 0.46), water, water.lerp(BLUE, 0.45), water.lerp(SAND, 0.28)]);
    p.glow(map.center(), map.size() * 0.49, CREAM.with_w(0.64));
    for n in 1..10 {
        let t = n as f32 * 100.;
        p.line(at(t, 0.), at(t, 1000.), u, BLUE.with_w(0.31));
        p.line(at(0., t), at(1000., t), u, BLUE.with_w(0.31));
    }
    // Loxodromes radiate from the two bearing points.
    for (x, y, targets) in [
        (131., 207., [(0., 95.), (862., 0.), (1000., 356.), (1000., 912.), (444., 1000.), (0., 819.)]),
        (866., 850., [(1000., 698.), (847., 0.), (370., 0.), (0., 277.), (0., 810.), (315., 1000.)]),
    ] {
        for (a, b) in targets {
            p.line(at(x, y), at(a, b), 1.3 * u, ASH.with_w(0.52));
        }
    }
    for n in 1..67 {
        let x = 45 + n * 353 % 910;
        let y = 37 + n * n * 41 % 930;
        let center = at(x as f32, y as f32);
        let points = [(-19., 2.), (-10., -2.), (0., 2.), (10., -2.), (19., 2.)]
            .map(|(a, b)| center + vec2(a, b) * u);
        p.stroke(&points, false, 1.7 * u, |_| CREAM.with_w(0.4));
    }
}

fn ship(p: &mut Painter, c: Vec2, u: f32) {
    let at = |x, y| c + u * vec2(x, y);
    p.fill(&[at(-49., -18.), at(-23., -12.), at(51., -14.), at(28., 0.), at(-29., 0.)], INK);
    for (x, h, w) in [(-20., 60., 26.), (16., 82., 36.)] {
        p.line(at(x, -h), at(x, -10.), 2. * u, INK);
        p.fill(&[at(x, -h), at(x - 22., -h + 4.), at(x, -h + 9.)], ASH);
        let sail = [at(x + 4., -h + 14.), at(x + w, -23.), at(x - 1., -18.)];
        p.fill(&sail, CREAM);
        p.stroke(&sail, true, 1.7 * u, |_| INK);
    }
    for y in [5., 12.] {
        p.fading_line(at(-60. + y, y), at(60. - y, y), 2.5 * u, CREAM);
    }
    for (x, y) in [(65., -61.), (97., -80.), (129., -70.)] {
        p.stroke(&[at(x - 13., y), at(x - 4., y + 2.), at(x, y + 7.),
            at(x + 6., y + 1.), at(x + 12., y - 2.)], false, u * 2., |_| INK);
    }
}

fn compass(p: &mut Painter, c: Vec2, r: f32) {
    p.disc(c, r * 0.76, SAND.with_w(0.72));
    for (size, width) in [(0.78, 0.014), (0.73, 0.025), (0.59, 0.012)] {
        p.ring(c, r * size, r * width, INK);
    }
    for i in 0..48 {
        let dir = Vec2::from_angle(i as f32 * TAU / 48.0) * r;
        let reach = if i % 3 == 0 { 0.60 } else { 0.67 };
        p.line(c + dir * reach, c + dir * 0.73, r * 0.015, INK);
    }
    for i in 0..8 {
        let dir = Vec2::from_angle(i as f32 * TAU / 8.) * r;
        let tip = c + dir * if i % 2 == 0 { 1.0 } else { 0.64 };
        let root = c + dir * 0.18;
        let wing = dir.perp() * 0.085;
        let shade = if i == 6 { ASH } else { INK };
        p.fill(&[c, root + wing, tip], shade);
        p.fill(&[c, root - wing, tip], CREAM);
        p.stroke(&[tip, root - wing, c], false, r * 0.016, |_| INK);
    }
    p.disc(c, r * 0.14, INK);
    p.star(c, r * 0.12, 0., CREAM);
}

fn paper(p: &mut Painter, map: Rect) {
    let u = map.size().min_element() / 1000.;
    for i in 0u32..360 {
        let x = (i * 727 % 991) as f32;
        let y = (i * i * 991 % 977) as f32;
        let at = map.min + map.size() * (vec2(x, y) + 5.) / 1000.;
        let tone = if i % 3 == 0 { CREAM } else { INK };
        p.glow(at, vec2(2.0, 1.6) * u * (i % 4 + 1) as f32, tone.with_w(0.19));
    }
    for f in [0.25, 0.50, 0.75] {
        let c = vec2(map.min.x + map.size().x * f, map.min.y);
        let fold = Rect::new(c.x, c.y, 17. * u, map.size().y);
        let before = Rect::new(c.x - fold.size().x, c.y, fold.size().x, map.size().y);
        let (light, shadow) = (CREAM.with_w(0.14), INK.with_w(0.15));
        p.gradient(before, [Vec4::ZERO, shadow, shadow, Vec4::ZERO]);
        p.gradient(fold, [light, light.with_w(0.), light.with_w(0.), light]);
    }
    let edge = 32. * u;
    let (w, h) = (map.size().x, map.size().y);
    let (d, f) = (INK.with_w(0.31), INK.with_w(0.));
    p.gradient(Rect::new(map.min.x, map.min.y, w, edge), [d, d, f, f]);
    p.gradient(Rect::new(map.min.x, map.max.y - edge, w, edge), [f, f, d, d]);
    p.gradient(Rect::new(map.min.x, map.min.y, edge, h), [d, f, f, d]);
    p.gradient(Rect::new(map.max.x - edge, map.min.y, edge, h), [f, d, d, f]);
    for (gap, width) in [(8., 2.), (13., 1.)] {
        let Rect { min, max } = map.grow(-gap * u);
        let edge = [min, vec2(max.x, min.y), max, vec2(min.x, max.y)];
        p.stroke(&edge, true, u * width, |_| INK.with_w(0.72));
    }
}
