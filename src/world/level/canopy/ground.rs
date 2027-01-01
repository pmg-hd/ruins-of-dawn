//! Three shelves of living limestone. A continuous stream bed joins the
//! trail to the fig. The west hoofprint is dry, the east one is a reed fen.
use super::*;
use crate::world::terrain::Island;

fn flat(v: Vec3) -> Vec2 {
    vec2(v.x, v.z)
}

fn island(
    b: &mut Builder,
    l: &[(Vec3, f32)],
    clear: &[(Vec3, f32)],
    paths: &[&[Vec3]],
    reeds: &[(Vec3, f32)],
    seed: u32,
) {
    let land = Island {
        discs: l.to_vec(),
        flats: clear.iter().map(|(p, r)| (flat(*p), *r, p.y)).collect(),
        paths: paths
            .iter()
            .map(|points| {
                (
                    points.iter().map(|p| flat(*p)).collect(),
                    if seed == 171 { 1.78 } else { 1.27 },
                )
            })
            .collect(),
        grass: 0.74,
        bumps: 0.49,
        depth: l[0].0.y + 19.,
        seed: seed as f32,
        thickets: reeds.iter().map(|(p, r)| (flat(*p), *r)).collect(),
        ..Default::default()
    };
    super::super::cliffs::finish_island(b, &land, 5);
}

pub(super) fn build(b: &mut Builder) {
    let spill = vec3(-7., 6.2, -36.);
    let turn = vec3(-11., 8.1, -24.);
    let glade = vec3(-4., 9.68, -14.);
    island(
        b,
        &[
            (A, 12.8),
            (spill, 8.3),
            (turn, 7.86),
            (glade, 10.2),
            (B, 15.16),
        ],
        &[
            (A, 5.2),
            (B, 14.1),
            (spill, 2.2),
            (turn, 2.1),
            (glade, 1.56),
        ],
        &[
            &[A, spill, turn, glade, B],
            &[B - X * 14., B, B + X * 14.],
            &[B, B + Z * 13.],
        ],
        &[],
        171,
    );
    for (a, c) in [(A, spill), (spill, turn), (turn, glade), (glade, B)] {
        b.leg(Move::Walk, a, c);
    }
    island(
        b,
        &[
            (J + X * 6., 10.3),
            (J - X * 7. + Z * 2., 10.2),
            (J + Z * 8., 7.52),
        ],
        &[(J, 14.52)],
        &[&[J + X * 14., J, J + Z * 13.], &[J, J - X * 6.]],
        &[(J + vec3(6., 0., -5.41), 3.04)],
        172,
    );
    let mud = vec3(27.45, 7.23, -7.46);
    island(
        b,
        &[
            (B + X * 17., 4.96),
            (mud, 8.14),
            (K - Z * 3., 12.12),
            (K + Z * 6., 10.72),
        ],
        &[(B + X * 17. - Y * 0.15, 3.55), (mud, 3.), (K, 14.)],
        &[
            &[B + X * 14., mud, K, K + Z * 12.],
            &[K + X * 7., K - Z * 6.],
        ],
        &[
            (K + vec3(-5.1, 0., 5.11), 3.08),
            (K + vec3(2.35, 0., -7.16), 3.04),
        ],
        173,
    );
    b.leg(Move::Walk, B + X * 17., mud);
    b.leg(Move::Walk, mud, K);
    island(
        b,
        &[
            (D - X * 5., 9.47),
            (D - X * 3. + Z * 4., 9.26),
            (D + X * 4., 6.35),
        ],
        &[(D, 13.)],
        &[&[D - Z * 10., D, D + X * 10.], &[D, D + Z * 11.]],
        &[(D - X * 5.34 - Z * 4.21, 3.54)],
        174,
    );
    island(
        b,
        &[(C - Z * 6., 8.58), (C, 12.4), (C - X * 8. + Z * 6., 7.17)],
        &[(C, 13.7)],
        &[
            &[C - Z * 12., C, C + Z * 12.],
            &[C - X * 13., C, C + X * 10.],
        ],
        &[],
        175,
    );
    island(
        b,
        &[
            (M - Z * 7., 7.01),
            (M + X * 1.16, 12.),
            (M + Z * 7. - X * 6., 7.82),
        ],
        &[(M, 14.)],
        &[&[M - Z * 12., M, M - X * 11.]],
        &[],
        176,
    );
    island(
        b,
        &[
            (E - X * 6. + Z * 2., 8.67),
            (E + Z * 2., 14.11),
            (E + X * 7., 9.08),
        ],
        &[(E, 14.8)],
        &[&[E - X * 12., E, E + X * 12.], &[E, E + Z * 7.]],
        &[],
        177,
    );
    // The west feeder drops into the mill. The flush rock at the bank
    // marks where wooden treads change back to grass on the return.
    let lower = B - X * 13.65;
    let upper = J + X * 19.24;
    slab(
        b,
        upper - X * 3.69 - Y * 0.079,
        3.77,
        2.38,
        1.26,
        Mat::Stone,
    );
    let knoll = vec3(-24., 10., 0.);
    pier(b, lower - Y * 0.103, knoll - Y * 0.103, 5., None);
    slab(b, knoll - X * 1.6, 1.65, 3.24, 0.91, Mat::Rock);
    stair(b, knoll - X * 3.21, upper, 4.27, Mat::StoneDeep);
    for s in [-1., 1.] {
        let foot = knoll - X * 1.45 + Z * 1.94 * s;
        trunk(
            b,
            &[
                foot.with_y(-16.),
                foot - Y * 5. - Z * 1.94 * s,
                foot - Y * 0.53,
            ],
            1.32,
            0.73,
            BARK,
        );
    }
    // A catchment in front of the fig, under the lower path, recalls
    // the two feeder bowls overhead.
    let cup = A + X * 4.11 + Z * 4.66;
    b.buf(Mat::StoneDeep, cup).lathe(
        Frame3::at(cup),
        &[
            (1.31, -2.),
            (1.18, 0.22),
            (2.58, 1.24),
            (2.59, 1.56),
            (2.22, 1.63),
            (1.51, 0.63),
            (0., 0.62),
        ],
        18,
        false,
    );
    let mut basin = Buf::default();
    basin.lathe(
        Frame3::at(cup),
        &[
            (1.33, -1.),
            (1.21, 0.31),
            (2.55, 1.32),
            (2.55, 1.54),
            (2.22, 1.57),
            (1.48, 0.64),
            (0., 0.63),
        ],
        18,
        false,
    );
    b.mesh_hull(&basin, Surface::Stone);
    let spout = cup + Y * 8.35 + X * 0.52;
    terrain::waterfall(b, spout, -X, 0.86, 7.61, 0.7);
    let mut chute = Buf::default();
    chute.tube(
        &[spout + X * 17. + Y * 2., spout + X * 3. + Y * 0.17, spout],
        1.,
        0.65,
        10,
    );
    b.mesh_hull(&chute, Surface::Stone);
    b.buf(Mat::Stone, spout).append(&chute, Mat4::IDENTITY);
}
