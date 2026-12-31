//! Wind Cut and the scribe slit. The high rib and the sheltered lee share
//! a landing at the sled. The old entrance remains a dry restart.
use super::*;

pub(super) fn build(b: &mut Builder) {
    b.area = Area::Necropolis;
    let old = b.level.checkpoints[0].pos;
    camp(b, old, Z, None);
    b.level.checkpoints[0].pos = vec3(0., 13., -144.);
    tile(b, (-12., 12.), (-152., -136.), 13.);
    wall(b, (-13., 13.), (-154., -152.), 23.);
    for sign in [-1.0_f32, 1.] {
        let x = sign * 12.;
        wall(b, (x.min(x + sign * 2.), x.max(x + sign * 2.)), (-152., -6.), 19.);
        for k in 0..9 {
            let p = vec3(sign * (14. + (k as f32).sin()), -4., -142. + k as f32 * 16.);
            let h = 24. + (k as f32 * 1.8 + sign).sin() * 4.;
            let mut rock = super::super::shapes::Buf::default();
            rock.lathe(Frame3::at(p), &[(7., 0.), (5., h * 0.7), (2., h), (0., h)], 9, false);
            let id = b.mesh_hull(&rock, Surface::Stone);
            b.level.slopes.push(id);
            b.buf(Mat::Rock, p).append(&rock, Mat4::IDENTITY);
        }
    }
    // A continuous dune, with a stone stair under the lee.
    for (x, crest) in [(-6., 18.), (6., 5.)] {
        let a = vec3(x, 13., -136.);
        let c = vec3(x, crest, -107.);
        let d = vec3(x, crest, -96.);
        let e = vec3(x, 8., -64.);
        if x < 0. {
            for (u, v) in [(a, c), (d, e)] {
                let rot = Quat::from_rotation_arc(Z, (v - u).normalize());
                let frame = Frame3 {
                    at: (u + v) * 0.5 - rot * Y * 0.5,
                    rot,
                };
                let half = vec3(6., 0.5, u.distance(v) * 0.5 + 0.02);
                b.buf(Mat::Rock, frame.at).bevel_box(frame, half, 0.);
                b.hull_at(frame, half, Surface::Stone);
            }
        } else {
            stair(b, a, c, 12.);
            stair(b, d, e, 12.);
        }
        tile(b, (x - 6., x + 6.), (-107., -96.), crest);
        for (from, to) in [(a, c), (c, d), (d, e)] {
            b.leg(Move::Walk, from, to);
        }
    }
    // Prevent a fall through the high bank. The spine tapers at both ends.
    for (z, h) in [(-130., 16.), (-115., 20.), (-100., 22.), (-85., 17.), (-70., 12.)] {
        b.solid(Mat::Rock, vec3(-0.83, 3., z - 7.5), vec3(0.83, h, z + 7.5));
    }
    tile(b, (-12., 12.), (-64.03, -40.), 8.);
    b.footprints.pop();
    stair(b, vec3(0., 8., -40.), vec3(0., 4., -20.), 24.);
    tile(b, (-12., 12.), (-20., -6.), 4.);
    camp(b, vec3(0., 8., -58.), Z, None);
    for x in [-6., 6.] {
        palm(b, vec3(x, 8., -44.), 10.);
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
    slab(b, prop + Y * 0.58 + Z, vec3(0.57, 0.58, 0.6), -Y * 1.4, SledFree);
    rod(b, prop + Y * 8., vec3(0., 16., -42.), 0.14, INK);
    slab(b, prop + Y * 6.9 + Z, vec3(1.84, 0.42, 1.4), -Y * 3.6, SledFree);
    for x in [-2., 2.] {
        rod(b, prop + X * x + Z, prop + X * x + Z + Y * 8., 0.1, INK);
    }

    // L can be inspected before the gnomon is restored. The shutter
    // and the four projected bars move with the same permanent cam.
    let p = vec3(18., 0., 38.);
    use_at(b, p, Z, Control::Shutter);
    b.solid(Mat::Marble, p + vec3(-1., 0., 0.35), p + vec3(1., 1.2, 0.98));
    for i in 0..4 {
        let x = i as f32 * 0.44;
        slab(b, p + vec3(x - 0.66, 2.6, 0.67), vec3(0.16, 1.2, 0.22), Y * 2., RayAligned);
        let mut m = Model::new();
        buf(&mut m, Mat::Cloth).tint = INK;
        buf(&mut m, Mat::Cloth).bevel_box(Frame3::at(Vec3::ZERO), vec3(0.09, 0.016, 1.38), 0.);
        move_by(b, m, vec3(35.33 + x, -0.12, 32.), vec3(0.09, 0.016, 1.38), RayAligned, Y * 0.15, 0.8);
    }
    b.level.rules.joins.extend([
        (vec![Balance], RayAligned),
        (vec![JarOne], RayAligned),
        (vec![JarTwo], RayAligned),
        (vec![JarThree], RayAligned),
    ]);
}
