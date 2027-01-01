//! Wind Cut and the scribe slit. The high rib and the sheltered lee share
//! a landing at the sled. The old entrance remains a dry restart.
use super::*;

pub(super) fn build(b: &mut Builder) {
    b.area = Area::Necropolis;
    let old = b.level.checkpoints[0].pos;
    camp(b, old, Z, None);
    b.level.checkpoints[0].pos = vec3(0., 14., -86.);
    tile(b, (-15., 15.), (-94., -81.), 14.);
    wall(b, (-15., 15.), (-96., -94.), 23.);
    stair(b, vec3(0., 14., -81.), vec3(0., 8., -68.), 14.);
    for sign in [-1.0_f32, 1.] {
        let x = sign * 15.;
        wall(
            b,
            (x.min(x + sign * 2.), x.max(x + sign * 2.)),
            (-94., -61.83),
            23.,
        );
        let wall_end = sign * 12.;
        wall(
            b,
            (
                wall_end.min(wall_end + sign * 2.),
                wall_end.max(wall_end + sign * 2.),
            ),
            (-64., -6.),
            23.04,
        );
        let mid = sign * 7.;
        let xs = (mid.min(x), mid.max(x));
        b.solid(Mat::Stone, vec3(xs.0, -8., -81.), vec3(xs.1, 17.43, -68.));
        let wing = (wall_end.min(x), wall_end.max(x));
        b.solid(
            Mat::StoneDeep,
            vec3(wing.0 + 0.073, -7.87, -64.13),
            vec3(wing.1 - 0.073, 22.91, -61.79),
        );
        b.solid(
            Mat::Stone,
            vec3(wing.0, -8., -68.),
            vec3(wing.1, 15.39, -64.),
        );
    }
    tile(b, (-12., 12.), (-68., -64.), 8.);
    b.leg(Move::Walk, vec3(0., 14., -86.), vec3(0., 8., -67.));
    tile(b, (-12., 12.), (-64., -40.), 8.);
    b.footprints.pop();
    stair(b, vec3(0., 8., -40.), vec3(0., 4., -20.), 24.);
    tile(b, (-12., 12.), (-20., -6.), 4.);
    camp(b, vec3(0., 8., -58.), Z, None);
    for x in [-6., 6.] {
        let p = vec3(x, 8.14, -54.);
        let bed = Island {
            discs: vec![(p, 3.)],
            grass: 0.62,
            bumps: 0.08,
            depth: 0.8,
            seed: 64. + x,
            ..Default::default()
        };
        super::super::cliffs::finish_island(b, &bed, 1);
    }
    wall(b, (-12., -4.), (-43., -41.), 19.);
    wall(b, (4., 12.), (-43., -41.), 19.);
    door(b, vec3(0., 8., -42.), true, 8., 8., SledFree);
    let prop = vec3(0., 8., -48.);
    use_at(b, prop, Z, Control::Prop);
    slab(
        b,
        prop + Y * 0.58 + Z,
        vec3(0.57, 0.58, 0.6),
        -Y * 1.4,
        SledFree,
    );
    rod(b, prop + Y * 8., vec3(0., 16., -42.), 0.14, INK);
    slab(
        b,
        prop + Y * 6.9 + Z,
        vec3(1.84, 0.42, 1.4),
        -Y * 3.6,
        SledFree,
    );
    for x in [-2., 2.] {
        let toe = prop + X * x + Z;
        rod(b, toe, toe + Y * 8., 0.1, INK);
        b.hull_at(
            Frame3::at(toe + Y * 4.),
            vec3(0.108, 4., 0.108),
            Surface::Wood,
        );
    }

    // L can be inspected before the gnomon is restored. The shutter
    // and the four projected bars move with the same permanent cam.
    let p = vec3(18., 0., 38.);
    use_at(b, p, Z, Control::Shutter);
    b.solid(
        Mat::Marble,
        p + vec3(-1., 0., 0.35),
        p + vec3(1., 1.2, 0.98),
    );
    for i in 0..4 {
        let x = i as f32 * 0.44;
        slab(
            b,
            p + vec3(x - 0.66, 2.6, 0.67),
            vec3(0.16, 1.2, 0.22),
            Y * 2.,
            RayAligned,
        );
        let mut m = Model::new();
        buf(&mut m, Mat::Cloth).tint = INK;
        buf(&mut m, Mat::Cloth).bevel_box(Frame3::at(Vec3::ZERO), vec3(0.09, 0.016, 1.38), 0.);
        move_by(
            b,
            m,
            vec3(35.33 + x, -0.12, 32.),
            vec3(0.09, 0.016, 1.38),
            RayAligned,
            Y * 0.15,
            0.8,
        );
    }
    b.level.rules.joins.extend([
        (vec![Balance], RayAligned),
        (vec![JarOne], RayAligned),
        (vec![JarTwo], RayAligned),
        (vec![JarThree], RayAligned),
    ]);
}
