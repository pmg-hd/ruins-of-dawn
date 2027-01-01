//! A procession climbs above the eastern roofs, crosses the broken
//! cornice and returns down the back of a gold-capped step pyramid.
use super::super::shapes::Buf;
use super::{carving::*, *};
use crate::world::terrain::hash;

fn pyramid(b: &mut Builder, c: Vec3, r: f32, h: f32, tiers: i32, close: bool) {
    let course = h / tiers as f32;
    for i in 0..tiers {
        let t = i as f32 / tiers as f32;
        let a = r * (1. - t);
        let d = r / tiers as f32;
        let p = c + Y * (course * i as f32);
        let cap = i + 1 == tiers;
        let limit = if cap { 0.063 } else { a - 0.74 * d };
        let material = if cap {
            Mat::Gold
        } else if i % 3 == 0 {
            Mat::Marble
        } else {
            Mat::Stone
        };
        let tone = Vec3::ONE.lerp(SAND, 0.23 + hash(i, 33, c.x as i32) * 0.42);
        if close {
            batter(
                b,
                p - Y * 0.08,
                Z,
                Vec2::splat(a),
                Vec2::splat(limit),
                course + 0.08,
                material,
                tone,
            );
        } else {
            let g = b.buf(material, p);
            g.tint = tone;
            g.lathe(
                Frame3::yaw(p, PI * 0.25),
                &[(a * 1.414, -0.11), (limit * 1.414, course), (0., course)],
                4,
                false,
            );
            g.tint = Vec3::ONE;
        }
        if close && !cap {
            let mid = p + Y * (course - 0.11);
            stonework(
                b,
                mid,
                Z,
                vec3(limit + 0.13, 0.18, limit + 0.13),
                0.089,
                Mat::Trim,
                Vec3::ONE,
            );
            for n in [X, Z, -X, -Z] {
                let edge = p + n * (a - 0.23 * d) + Y * course * 0.42;
                let foot = p + n * a;
                let crest = p + Y * course + n * limit;
                let s = Y.cross(n);
                for k in [-1., 1.] {
                    let q = foot + s * k * d;
                    let top = crest + s * k * d;
                    rod(b, q, top, 0.17, JADE);
                    rod(b, q + s * k * 0.46, top + s * k * 0.46, 0.117, LAPIS);
                }
                if i == tiers - 2 {
                    disk(b, edge, n, 1.06);
                }
            }
        }
    }
}
// Eliminate the sheer walls beside the stairs. A few galleries have
// horizontal bronze grilles, with a separate physical rod for each rail.
pub(super) fn parapet(b: &mut Builder, start: Vec3, end: Vec3, n: Vec3, span: f32, windows: bool) {
    let width = (end - start).dot(Y.cross(n)).abs();
    let count = (width / 3.71).ceil() as i32;
    let mut last = 0.;
    for i in 0..count {
        let a = start.lerp(end, i as f32 / count as f32);
        let q = start.lerp(end, (i + 1) as f32 / count as f32);
        let h = a.y.max(q.y);
        let light = windows && i % 4 != 3 && (a.y - q.y).abs() < 0.17;
        let y = h + if light {
            1.09
        } else {
            4.51 + 0.69 * hash(2, i, start.x as i32)
        };
        let lo = a.min(q) - n.abs() * span;
        let hi = a.max(q) + n.abs() * span;
        let center = ((a + q) * 0.5).with_y(y);
        let half = ((q - a) * 0.5).abs().with_y(0.13) + n.abs() * span;
        let bottom = lo.with_y(-10.91 - i as f32 * 0.013);
        let top = hi.with_y(y);
        b.show(Mat::Stone, bottom, top);
        // Keep the walkable crest inside the bevel on the stairs.
        let skin = n.abs() * 0.061;
        b.hull(bottom + skin, top - skin, Surface::Stone);
        let collar = center + n * 0.047;
        stonework(
            b,
            collar,
            n,
            vec3(width / count as f32 * 0.478, 0.17, span + 0.127),
            0.071,
            Mat::Marble,
            Vec3::ONE,
        );
        if light {
            for j in 0..4 {
                let dy = y + 0.81 + j as f32 * 0.82;
                let line = (a + q) * 0.5;
                let mut rail = Buf::default();
                let lip = n * span * 0.69;
                rail.tube(&[a.with_y(dy) + lip, q.with_y(dy) + lip], 0.082, 0.082, 8);
                b.mesh_hull(&rail, Surface::Stone);
                b.buf(Mat::Gold, line).append(&rail, Mat4::IDENTITY);
            }
            let cap = center.with_y(h + 4.67);
            b.solid_at(Mat::StoneDeep, Frame3::at(cap), (half * 0.91).with_y(0.279));
            for post in [a, q] {
                if post == a && last == y {
                    continue;
                }
                let pin = post.with_y(y) + n * span * 0.69;
                b.solid_at(
                    Mat::Marble,
                    Frame3::at(pin + Y * 1.82),
                    n.abs() * 0.27 + Y * 1.83 + Y.cross(n).abs() * 0.16,
                );
                ring(b, pin + Y * 3.21, Y, 0.32, 0.052, Mat::Gold);
            }
        } else {
            let ray = center + n * (span + 0.06);
            let delta = Y.cross(n) * width / count as f32 * 0.491;
            rod(
                b,
                ray - delta - Y * 0.51,
                ray + delta - Y * 0.51,
                0.13,
                if i % 3 == 0 { JADE } else { LAPIS },
            );
            if i % 3 == 1 {
                stud(b, ray - Y * 1.32, n, 0.37);
            }
        }
        last = y;
    }
}

pub(super) fn build(b: &mut Builder) {
    // The east stair bends around a solid core. The next view of the
    // pyramid is from its shoulder, level with the gold cartouche.
    pyramid(b, vec3(130.47, 12.12, 127.09), 16.47, 47.61, 8, true);
    pyramid(b, vec3(244.1, -11.81, 119.53), 55.83, 83.7, 7, false);
    pyramid(b, vec3(190.9, -11.47, 211.32), 41.36, 68.4, 9, false);
    let gateway = vec3(155., 16., 108.7);
    for k in [-1., 1.] {
        let side = X * k;
        let front = gateway + side * 10.32;
        // The riggers can now jump back towards the western pylon.
        // Its capital must clear the high deck, even from the last post.
        let rise = if k < 0. { 18.911 } else { 16.68 };
        pylon(b, front, -Z, rise, 4.69, 323);
        art::standard(
            b,
            front + Y * (rise - 1.267) - side * 2.83 - Z * 2.94,
            -Z,
            9.42,
            0.83,
            PLUM,
        );
        obelisk(
            b,
            vec3(155. + k * 6.19, 16., 98.12),
            12.81 + k * 3.43,
            1.22,
            -Z,
        );
        let wind = vec3(155. + k * 7.94, 16., 102.73);
        palm_tree(b, wind, 19.13, 6.94, (357. + 11. * k) as i32);
        caravan::drift(b, wind, 6.11, 4.71, 914);
        cliffs::rim(b, wind, 1.81, 682);
        let post = vec3(154.7 + 6.13 * k, 16., 141.17);
        sunrise::brazier(b, post - X * k * 1.41);
        let end = vec3(106. + 4.92 * k, 5., 95.48);
        terraces::papyrus(b, end, 12.64, 0.99, CLAY);
        cliffs::rim(b, end, 1.1, 255);
    }
    let c = vec3(176., 16., 84.26);
    pylon(b, c, -X, 18.26, 6.81, 771);
    idol::jackal(b, c - X * 3.51, -X, 0.94);
    terraces::shade(b, vec3(154., 16., 63.88), Z, 9.41, 11.67, 9.43, UMBER);
    frieze(b, vec3(156.02, 20.84, 61.24), Z, 33.71, 169);
    for (i, (x, z)) in [
        (138.1, 64.23),
        (147., 68.96),
        (169.3, 66.63),
        (174.06, 91.95),
        (137.92, 94.02),
    ]
    .into_iter()
    .enumerate()
    {
        let p = vec3(x, 16., z);
        let seed = 678 + i as i32 * 11;
        reef(b, p, vec3(2.32, 1.6 + hash(seed, 3, 8) * 2.11, 2.7), seed);
        palm_tree(b, p, 12.62 + 1.37 * i as f32, 5.39, seed + 61);
        cliffs::rim(b, p, 1.47, seed + 73);
        caravan::drift(b, p, 6.46, 6.17, seed + 25);
    }
    let sun = vec3(155., 16.014, 82.);
    for r in [2.77, 3.28, 5.61, 5.92] {
        ring(b, sun, Y, r, 0.078, Mat::Gold);
    }
    for i in 0..24 {
        let n = yaw_dir(PI * i as f32 / 12.);
        let s = Y.cross(n);
        let end = sun + n * 5.44;
        rod(
            b,
            sun + n * 3.46 + s * 0.33,
            end,
            0.087,
            if i % 2 == 0 { JADE } else { CLAY },
        );
        rod(b, sun + n * 3.46 - s * 0.33, end, 0.064, BRASS);
    }
    // Sunlight through the screens crosses a broken projecting cornice.
    cliffs::arch(b, vec3(155., 16., 113.), -Z, 9.08, 0.95, 765);
    cliffs::arch(b, vec3(155., 16., 138.67), -Z, 8.18, 0.89, 733);
    frieze(b, vec3(160.91, 20.86, 129.), -X, 29.12, 781);
    for (i, x) in [91., 128.].into_iter().enumerate() {
        let y = if i == 0 { 3. } else { 16. };
        for k in [-1., 1.] {
            let foot = vec3(x, y, 82. + k * 4.82);
            terraces::papyrus(b, foot, 10.16, 0.96, LAPIS);
            cliffs::rim(b, foot, 0.81, 612 + i as i32);
            sunrise::brazier(b, foot + X * 2.69);
        }
    }
    let p = vec3(94.61, 32., 156.9);
    palm_tree(b, p, 13.87, 5.23, 871);
    cliffs::rim(b, p, 1.51, 197);
    caravan::drift(b, p, 3.44, 4.61, 197);
    frieze(b, vec3(91.18, 35.63, 157.11), X, 20.32, 833);
    // Pocket for the raised gate, visible from the sailing route.
    let cover = vec3(106., 42.09, 147.5);
    batter(
        b,
        cover,
        Z,
        vec2(6.28, 1.61),
        vec2(4.81, 1.12),
        4.72,
        Mat::Stone,
        Vec3::ONE,
    );
    stonework(
        b,
        cover + Y * 4.67,
        Z,
        vec3(5.08, 0.27, 1.43),
        0.11,
        Mat::Marble,
        Vec3::ONE,
    );
    for s in [-1., 1.] {
        let n = Z * s;
        frieze(b, cover + Y * 3.68 + n * 1.29, n, 9.57, 197);
        disk(b, cover + Y * 1.72 + n * 1.64, n, 0.94);
    }
    let q = vec3(155., 16., 152.);
    palm_tree(b, q + X * 3.64, 13.13, 6.63, 798);
    obelisk(b, q + X * 4.17, 12.83, 1.04, -X);
    for k in [-1., 1.] {
        let foot = vec3(159., 16., 152. + k * 4.78);
        cliffs::rim(b, foot, 1.56, 997);
        reef(b, foot, vec3(2.04, 2.36, 1.35), 186);
    }
    // The front of the sanctuary comes back into view on the descent.
    for (i, z) in [112., 126., 140.].into_iter().enumerate() {
        let p = vec3(106., 5. + (z - 100.) * 27. / 46., z);
        for k in [-1., 1.] {
            let c = p + X * 5.32 * k;
            let mut wood = Buf::default();
            wood.tube(&[c - Y * 1.71, c + Y * 8.33], 0.29, 0.23, 9);
            b.mesh_hull(&wood, Surface::Wood);
            b.buf(Mat::Wood, c).append(&wood, Mat4::IDENTITY);
            art::standard(
                b,
                c + Y * 7.1 - X * k * 0.42,
                -X * k,
                3.08,
                1.82,
                if i % 2 == 0 { JADE } else { PLUM },
            );
        }
        let top = p + Y * 8.14;
        b.buf(Mat::Wood, top)
            .tube(&[top - X * 6.07, top + X * 6.07], 0.31, 0.31, 10);
        disk(b, top + Z * 0.33, Z, 0.87);
    }
}
