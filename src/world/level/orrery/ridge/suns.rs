//! The image at the rail releases three columns from the nave below.
//! Each disk has its own counterweighted stroke. Nothing spans the
//! gaps at rest. The outer feather cuts mark the actual landing rim.
use super::*;

const PATH: [(f32, f32, f32); 3] = [(72.78, 62.5, -0.91), (78., 63., 0.73), (83.22, 63.5, -0.32)];
pub(super) fn crossing(b: &mut Builder) {
    let near = G + X * 16.36 + Y * 2.;
    let far = H - X * 16.36 - Y * 2.;
    // A short run-up before the lip, clear of stair seams. The receiving
    // stair has the same height for the return jumps.
    stair(b, G + X * 12., near, 5.34);
    plinth(b, near + X * 0.89, 2.48 * 0.5, 2.75, Mat::PavingDeep);
    plinth(b, far - X * 0.89, 2.48 * 0.5, 2.75, Mat::PavingDeep);
    stair(b, far, H - X * 12., 5.34);
    for (base, d) in [(near, -X), (far, X)] {
        for s in [-1., 1.] {
            let foot = base + Z * s * 4.28 + d * 0.86;
            b.column(foot - Y * 19.7, 21.63, 0.62);
            let toe = foot - Y * 19.74;
            let stay = toe + d * 7. - Y * 9.;
            b.buf(Mat::StoneDeep, toe)
                .tube(&[stay, toe - d * 0.43 + Y * 0.04], 1.29, 1.02, 8);
            b.buf(Mat::PavingDeep, toe)
                .tube(&[toe - d * 0.58, toe + d * 6.5], 1.23, 1.32, 8);
            let crown = foot + Y * 1.94;
            b.hull_at(
                Frame3::at(crown + Y * 0.59),
                vec3(0.67, 1.03, 0.67),
                Surface::Stone,
            );
            b.hull_at(
                Frame3::at(crown + Y * 1.94),
                vec3(0.23, 0.57, 0.23),
                Surface::Stone,
            );
            b.buf(Mat::Gold, crown).lathe(
                Frame3::at(crown),
                &[
                    (0.76, -0.14),
                    (0.78, 0.16),
                    (0.49, 0.42),
                    (0.42, 0.68),
                    (0.31, 1.6),
                    (0., 2.79),
                ],
                9,
                false,
            );
            b.buf(Mat::PavingDeep, foot)
                .tube(&[foot - Y * 8., base - Y * 1.51], 0.59, 0.76, 9);
        }
    }
    let low = vec3(70.36, 56.28, 52.);
    net::sling(b, low, vec3(85.66, low.y, 52.), 3.41);
    net::climb(b, near + X * 2.183, X, near.y - low.y);
    b.leg(Move::Walk, low + X * 0.86, low + X * 0.86 + Z * 2.75);
    for side in [-1., 1.] {
        let p = low + Z * side * 3.5;
        // Where the rope rises past the end of the net it is within reach of her shoulder.
        let mut rise = Buf::default();
        rise.tube(&[p + X * 15.24, p + Y * 6.78 + X * 18.19], 0.09, 0.087, 8);
        b.mesh_hull(&rise, Surface::Wood);
        b.buf(Mat::Wood, p).tube(
            &[
                p + Y * 4.98 - X * 2.76,
                p,
                p + X * 15.24,
                p + Y * 6.78 + X * 18.19,
            ],
            0.09,
            0.087,
            8,
        );
    }
    let mut last = near + X * 1.62;
    for (index, (x, h, z)) in PATH.into_iter().enumerate() {
        let top = vec3(x, h, G.z + z);
        let mut disk = Model::new();
        let id = Frame3::at(Vec3::ZERO);
        buf(&mut disk, Mat::Gold).lathe(
            id,
            &[
                (0., -1.91),
                (0.67, -1.54),
                (0.79, -1.26),
                (1.61, -0.74),
                (1.78, -0.65),
                (1.78, -0.54),
                (1.6, -0.46),
                (1.71, -0.16),
                (1.86, -0.071),
                (1.86, 0.),
                (1.5, 0.),
                (1.5, -0.16),
                (0., -0.16),
            ],
            32,
            false,
        );
        buf(&mut disk, Mat::Tiles).lathe(
            id,
            &[(1.67, -0.12), (1.58, 0.032), (0., 0.032)],
            32,
            true,
        );
        buf(&mut disk, Mat::PavingDeep).lathe(id, &[(0.49, -10.), (0.56, -1.34)], 14, true);
        for k in 0..12 {
            let a = TAU * k as f32 / 12.;
            let d = X * a.cos() + Z * a.sin();
            let r = if k % 3 == 0 { 1.45 } else { 0.82 };
            buf(&mut disk, Mat::Trim).tube(&[Y * 0.043, d * r + Y * 0.056], 0.14, 0.016, 8);
            buf(&mut disk, Mat::Ember).tube(
                &[d * 1.78 - Y * 0.52, d * 1.78 - Y * 0.36],
                0.094,
                0.056,
                7,
            );
        }
        buf(&mut disk, Mat::Marble).lathe(
            id,
            &[(0.33, 0.024), (0.28, 0.097), (0., 0.097)],
            12,
            true,
        );
        // The collision copy has the same circular lip and bowl. A square
        // proxy would let a player stand in the air at a corner.
        let mut hull = Buf::default();
        hull.lathe(
            id,
            &[
                (0., -9.94),
                (0.48, -9.94),
                (0.525, -1.79),
                (0.84, -1.25),
                (1.71, -0.54),
                (1.82, 0.026),
                (0., 0.026),
            ],
            24,
            false,
        );
        let col = b.mesh_hull(&hull, Surface::Stone);
        let model = b.model(disk);
        let travel = Y * (h - low.y + 0.23);
        b.level.gates.push(Gate {
            model,
            col,
            pos: top - travel,
            travel,
            open_when: Some(BirdAligned),
            shut_when: None,
            secs: 2.67 + index as f32 * 0.5,
        });
        let base = top - Y * 9.24;
        b.buf(Mat::Gold, base).lathe(
            Frame3::at(base),
            &[(1.05, -0.66), (1.18, -0.36), (1.15, 0.), (0.61, 0.)],
            12,
            false,
        );
        b.buf(Mat::StoneDeep, base)
            .column(base.with_y(-13.), base.y + 12.6, 0.98);
        b.leg(Move::Jump, last, top - X * 1.29);
        last = top + X * 1.29;
    }
    b.leg(Move::Jump, last, far - X * 1.62);
}
