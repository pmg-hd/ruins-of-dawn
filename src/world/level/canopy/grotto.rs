//! The eel fence is latched on the dry back of the eastern sinkhole.
//! Two low crossings, with a pool of open air and a turn between them.
use super::*;

pub(super) const INTAKE: Vec3 = vec3(153., 8., 100.);
const TIDE: f32 = 7.55;
const SAND: f32 = 0.63;

pub(super) fn build(b: &mut Builder) {
    let lo = vec3(108., SAND, 84.);
    let hi = vec3(148., TIDE, 116.);
    b.water_rect(vec2(lo.x, lo.z), vec2(hi.x, hi.z), TIDE, TIDE - SAND);
    b.level.pools.push(Aabb::new(lo - Y * 0.2, hi));
    slab(b, vec3(128., SAND, 100.), 20.39, 16.31, 1.8, Mat::Ground);
    // The reef ends at a beach on the west bank and a broken floor
    // on the east. The player can take either stair at any tide.
    for (x, dir) in [(108., X), (148., -X)] {
        let bank = vec3(x, 8., 100.);
        slab(b, bank - dir * 3.24 - Y * 0.11, 3.32, 6.68, 7.75, Mat::Rock);
        let start = bank - Z * dir.x * 1.27;
        let bottom = start + dir * 10.68 - Y * 7.21;
        for i in 0..8 {
            let p = start.lerp(bottom, (i as f32 + 0.97) / 8.);
            let h = (p.y - 0.42) * 0.5;
            b.solid_at(
                Mat::Rock,
                Frame3::at(p - dir * 0.67 - Y * (h + 0.19)),
                vec3(0.678, h, 3.989),
            );
        }
        stair(b, start, bottom, 8.17, Mat::StoneDeep);
        for side in [-1., 1.] {
            let q = bank - dir * 0.89 + Z * side * 11.19;
            slab(b, q + Y * 3.72, 1.1, 5.33, 12., Mat::Rock);
            terrain::hanging_vines(
                b,
                q + Y * 3.5 - Z * 5.2,
                q + Y * 3.5 + Z * 5.2,
                dir,
                4.7,
                (x + side * 9.) as u32,
            );
        }
    }
    slab(b, INTAKE + X * 0.07, 5., 8.37, 3.81, Mat::Stone);
    // A hard limestone shelf keeps the first patch of daylight out
    // of sight from the second arch. Follow the glints in the sand.
    for (idx, (x, z)) in [(122., 96.), (135., 104.)].into_iter().enumerate() {
        let sill = vec3(x, 0., z);
        let vault = sill + Y * 4.54;
        for (lo, hi) in [(83.78, z - 3.8), (z + 3.8, 116.22)] {
            let p = vec3(x, 6.21, (lo + hi) * 0.5);
            b.solid_at(Mat::Rock, Frame3::at(p), vec3(2.06, 6.66, (hi - lo) * 0.5));
        }
        let deck = Frame3::at(vault + Y * 4.41);
        let arch = vec3(2.14, 4.48, 3.83);
        b.show_at(Mat::StoneDeep, deck, arch, Vec3::ONE);
        b.hull_at(deck, arch - vec3(0.062, 0., 0.069), Surface::Stone);
        let side = if idx == 0 { -1. } else { 1. };
        for k in [-1., 1.] {
            let foot = sill + Z * 3.78 * k;
            let buttress = [
                foot + X * 2.3 - Y * 0.38,
                foot + Y * 3.37 + X * 1.97,
                foot + Y * 6.34 + X * 1.07,
                foot + Y * 11.91 - X * 3.37,
                foot + Y * 17.4 - X * 4.71 - Z * side * 4.,
            ];
            trunk(b, &buttress, 0.43, 1.96, BARK);
            let light = sill + X * 2.24 * k + Y * 1.35;
            let dot = light + Z * 2.71 * side;
            let water = vec3(0.27, 0.84, 0.74);
            b.level.lamps.push(PointLight {
                pos: light + Y * 0.52,
                color: water * 1.41,
                radius: 8.21,
            });
            for i in 0..5 {
                let q = dot + X * 0.23 * k * i as f32 - Y * 0.75;
                b.buf(Mat::Glow, q).tube(
                    &[q, q + Y * (0.36 + 0.21 * (i % 3) as f32) + Z * 0.24],
                    0.126,
                    0.021,
                    7,
                );
            }
            let rush = vault + X * 2.19 * k + Y * 8.5;
            terrain::hanging_vines(
                b,
                rush - Z * 12.,
                rush + Z * 12.,
                X * k,
                4.93,
                495 + idx as u32 + u32::from(k > 0.) * 30,
            );
        }
        let ridge = vault + Y * 8.39;
        terrain::tree(b, ridge, 12.51, 9.51, 0.49, 511 + idx as u32);
        let floor = sill + Y * 0.74;
        b.level.lamps.push(PointLight {
            pos: floor + Y * 2.1,
            color: vec3(0.16, 0.57, 0.95),
            radius: 6.74,
        });
    }
    for s in [-1., 1.] {
        let lip = vec3(128., 8., 100. + 17.38 * s);
        if s < 0. {
            b.solid_at(
                Mat::StoneDeep,
                Frame3::at(lip - Y * 1.26),
                vec3(21.16, 8.17, 1.43),
            );
        } else {
            // Daylight from the second pool is visible below the fall.
            for (x, r) in [(115.873, 9.033), (140.136, 9.024)] {
                let rim = Frame3::at(lip.with_x(x) - Y * 1.26);
                let half = vec3(r, 8.17, 1.43);
                b.show_at(Mat::StoneDeep, rim, half, Vec3::ONE);
                b.hull_at(rim, half - vec3(0.064, 0., 0.064), Surface::Stone);
            }
            b.solid_at(
                Mat::Rock,
                Frame3::at(lip.with_y(10.224)),
                vec3(3.185, 4.716, 1.385),
            );
        }
        for i in 0..10 {
            if s > 0. && (4..=5).contains(&i) {
                continue;
            }
            let q = lip + X * (i as f32 * 4.71 - 21.) + Z * s * 1.76;
            let r = terrain::hash(i, s as i32, 5);
            let top = q + Y * (9.5 + 6.71 * r);
            b.buf(Mat::Rock, q).lathe(
                Frame3::at(q),
                &[
                    (2.67, -11.),
                    (2.44, 1.5),
                    (2.36, 6.31),
                    (1.65, top.y - 8.),
                    (0., top.y - 7.11),
                ],
                7,
                false,
            );
            if i % 2 == 0 {
                terrain::tree(
                    b,
                    top,
                    14.42,
                    7.42,
                    r * 0.33,
                    730 + i as u32 + u32::from(s > 0.) * 30,
                );
            }
        }
        let cap = lip + Z * s * 5.11 - Y * 1.4 + X * 2.;
        b.buf(Mat::Wood, cap).tube(
            &[
                cap - X * 18. + Z * s,
                cap - X * 4.5 - Z * s * 4.,
                cap + X * 8. - Z * s * 3.,
                cap + X * 16. + Y * 3.4,
            ],
            0.68,
            1.3,
            11,
        );
    }
    // The fall behind the skylight points back to the return opening.
    let crest = vec3(128.1, 17.12, 116.);
    for s in [-1., 1.] {
        let tip = crest + X * s * 4.482;
        terrain::waterfall(b, tip, -Z, 1.748, crest.y - TIDE, 2.28);
        let base = tip - X * s * 1.812;
        terrain::hanging_vines(b, base, tip, -Z, 3.64, 380 + (s > 0.) as u32);
        let beam = base - Z * 0.817 - Y * 5.039;
        fig::pendant(b, beam, 1.643, 0.468);
        trunk(
            b,
            &[base + Z * 1.931, base - Y * 1.647 - Z * 0.459, beam],
            0.572,
            0.219,
            BARK,
        );
    }
    let tree = INTAKE + X * 5.45;
    trunk(
        b,
        &[
            tree.with_y(-14.),
            tree - Y * 2.41,
            tree + Y * 6.7,
            tree + Y * 15.,
        ],
        4.46,
        1.65,
        BARK,
    );
    for s in [-1., 1.] {
        let heel = INTAKE + Z * s * 5.9;
        trunk(
            b,
            &[heel - Y * 8., heel + Y * 1.39, tree + Y * 3.94],
            1.22,
            0.91,
            BARK,
        );
    }
}
