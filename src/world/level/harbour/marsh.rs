//! Customs, built around a salt channel and the fleet of the guild.
//! A missed piling drops into the same channel as the submerged shortcut.
//! The gantry can be opened from the gallery only, above both paths.
use super::super::craft::{fixtures::*, slab, stair};
use super::*;
use Flag::*;
use bells::{IVORY, TEAL};
const Y: Vec3 = Vec3::Y;

fn landing(b: &mut Builder, p: Vec3, dir: Vec3) {
    b.checkpoint_after(
        p,
        dir_yaw(dir),
        Aabb::around(p, vec3(3.1, 0.79, 3.05)),
        None,
    );
}

fn paths(b: &mut Builder) {
    // The hull of the customs office and the two closed ends of the cut.
    for (x0, x1, z0, z1, h, t) in [
        (-128., -120., -69., 5., 17.83, 1),
        (-120., -42., -69., -62., 14.784, 4),
        (-42., -34., -69., 5., 13.893, 3),
        (-120., -98., -62., -34., 16.679, 5),
        (-66., -42., -62., -34., 15.824, 6),
    ] {
        wall(
            b,
            Mat::Plaster,
            PAINT[t],
            vec3(x0, -6.31, z0),
            vec3(x1, h, z1),
            &[],
        );
        roof(b, vec2(x0, z0), vec2(x1, z1), h, 0.255, 0.412)
    }
    for (x, w) in [(-58.574, 3.51), (-45.5, 3.5)] {
        b.solid(
            Mat::Stone,
            vec3(x - w, -5.37, 4.01),
            vec3(x + w, 10.07, 5.09),
        );
    }
    for (x0, x1, z0, z1) in [(-120., -102., -34., 5.), (-62., -42., -34., 5.)] {
        b.floor(vec3(x0, -5.61, z0), vec3(x1, 0., z1));
        b.footprints.pop();
    }
    // The stone dividing wall also carries the console balcony.
    for (x0, x1, z0, z1, h) in [
        (-114.101, -62., -34., -26., 7.),
        (-107.175, -62., -26., -20., 7.),
        (-98., -94., -62., -34., 7.817),
        (-70., -66., -62., -34., 7.794),
        (-94., -70., -62., -58., 4.94),
    ] {
        slab(
            b,
            vec3((x0 + x1) * 0.5, h, (z0 + z1) * 0.5),
            (x1 - x0) * 0.5,
            (z1 - z0) * 0.5,
            h + 6.517,
            Mat::Stone,
        )
    }
    district::pool(b, (-94., -70.), (-58., -34.));
    district::pool(b, (-102., -62.), (-20., 5.));
    b.solid(
        Mat::StoneDeep,
        vec3(-102., -5.72, 4.891),
        vec3(-62., -2.598, 5.584),
    );
    // No invisible drop from the controls. A grate follows the edge,
    // and its uprights frame the coloured lines running down to the hulls.
    for x in [-98.827, -65.181] {
        b.solid(
            Mat::Plaster,
            vec3(x - 1.164, 6.3, -34.514),
            vec3(x + 1.164, 13.653, -30.73),
        );
    }
    let z = -33.823;
    for j in 0..=80 {
        let x = -98. + j as f32 * 0.4;
        let a = vec3(x, 7., z);
        tube(
            b,
            a - Y * 0.216,
            a + Y * 6.612,
            if j % 10 == 0 { 0.096 } else { 0.037 },
            Mat::Trim,
            IRON,
        );
    }
    for h in [7.26, 7.94, 13.386] {
        let a = vec3(-97.944, h, z);
        girder(b, a, a + E * 31.934, 0.073, 0.091, Mat::Trim, TEAL)
    }
    // The continuous collision belongs to the whole iron grille.
    // Testing each bar alone lets the grab reach the quay through a slot.
    b.hull(
        vec3(-97.915, 6.942, z - 0.047),
        vec3(-66.095, 13.437, z + 0.047),
        Surface::Stone,
    );
    // A continuous stone foundation under the steps prevents the player
    // from entering the very shallow underside of the staircase.
    for side in [-1, 1] {
        let (low, high) = if side < 0 {
            (vec3(-111., 0., -10.), vec3(-111., 7., -26.))
        } else {
            (vec3(-46., 0., -27.), vec3(-62., 7., -27.))
        };
        let axis = (high - low).with_y(0.).normalize();
        let cross = Y.cross(axis);
        stair(b, low, high, 6.14, Mat::Stone);
        for i in 1..=16 {
            let seat = low.lerp(high, (i as f32 - 0.5) / 16.);
            let h = seat.y - 0.48;
            if h > 0. {
                solid(
                    b,
                    Mat::StoneDeep,
                    seat.with_y(h * 0.5 - 0.074),
                    axis.abs() * 0.518 + cross.abs() * 2.991 + Y * (h * 0.5 + 0.063),
                    IVORY,
                )
            }
        }
    }
    // High walls at the sides of the east staircase make the unlocked
    // gallery a shortcut. They carry the two mitred halves of its roof.
    for z in [-30.046, -23.948] {
        let p = vec3(-62., 6.846, z);
        solid(b, Mat::Marble, p, vec3(2.179, 7.924, 0.379), IVORY)
    }
    for (a, c) in [(-34., -29.96), (-24., -19.902)] {
        b.solid(Mat::Plaster, vec3(-63.3, 6.498, a), vec3(-60.6, 14.793, c));
    }
    wooden_gate(
        b,
        vec3(-62.786, 7., -27.),
        6.098,
        6.29,
        true,
        Y * 6.671,
        TowEye,
    );
    solid(
        b,
        Mat::Tiles,
        vec3(-62.136, 13.976, -27.),
        vec3(1.284, 0.74, 3.768),
        TEAL,
    );
    // Four gaps, each with a broad landing. The water is a parallel route.
    for (i, (x0, x1)) in [
        (-66., -62.),
        (-74., -69.),
        (-82., -77.),
        (-90., -85.),
        (-102., -93.),
    ]
    .into_iter()
    .enumerate()
    {
        let mid = vec3((x0 + x1) * 0.5, 0., -6.);
        let w = (x1 - x0) * 0.5;
        slab(b, mid, w, 2.308, 0.513, Mat::Wood);
        for s in [-1., 1.] {
            for t in [-1., 1.] {
                let p = mid + E * s * (w - 0.574) + N * t * 1.872;
                tube(b, p - Y * 5.03, p - Y * 0.253, 0.292, Mat::Wood, IVORY);
                tube(b, p - Y * 0.814, p - Y * 0.61, 0.346, Mat::Trim, TEAL);
            }
        }
        if i > 0 {
            b.leg(
                Move::Jump,
                vec3(x1 + 3.271, 0., -6.),
                vec3(x1 - 0.27, 0., -6.),
            )
        }
    }
    for z in [-15., -0.245] {
        ladder(b, vec3(-62., -4.8, z), W, 4.8);
        ladder(b, vec3(-102., -4.8, z), E, 4.8);
        // The rails of a ladder meet a top tread flush with the quay.
        // Its outer edge carries the foot when turning back to dive.
        for x in [-101.947, -62.051] {
            painted(
                b,
                Mat::Wood,
                vec3(x, -0.058, z),
                vec3(0.148, 0.067, 0.508),
                IVORY,
                0.018,
            )
        }
    }
    for x in [-88., -72.] {
        capped_ladder(b, vec3(x, -4.8, -3.702), N, 4.8);
        capped_ladder(b, vec3(x, -4.8, -8.298), S, 4.8);
    }
    // Two shallow arches with air between them protect a quiet approach.
    for (j, x) in [-71.69, -87.676].into_iter().enumerate() {
        let y = if j == 0 { -1.74 } else { -1.383 };
        for (z0, z1) in [(-20., -18.), (-11.841, -9.536)] {
            // Cap the square landing all the way to the collision edge.
            let lo = vec3(x - 1.714, -5.471, z0);
            let hi = vec3(x + 1.714, 1.43, z1);
            b.hull(lo, hi, Surface::Stone);
            painted(
                b,
                Mat::StoneDeep,
                (lo + hi) * 0.5,
                (hi - lo) * 0.5 + vec3(0.026, 0., 0.023),
                Vec3::ONE,
                0.032,
            );
        }
        b.solid(
            Mat::StoneDeep,
            vec3(x - 1.716, y, -18.),
            vec3(x + 1.716, 1.24, -11.841),
        );
        for z in [-18.261, -11.738] {
            lamp(b, vec3(x, -2.379, z), vec3(0.421, 1.171, 1.525), 5.481)
        }
    }
    b.leg(Move::Walk, vec3(-52., 0., 5.), vec3(-52., 0., -6.));
    b.leg(Move::Walk, vec3(-52., 0., -6.), vec3(-65.811, 0., -6.));
    b.leg(Move::Walk, vec3(-93.189, 0., -6.), vec3(-111., 0., -6.));
    b.leg(Move::Walk, vec3(-111., 7., -28.), vec3(-67., 7., -28.));
    landing(b, vec3(-52., 0., -5.73), W);
    landing(b, vec3(-101., 0., -6.), W);
    landing(b, vec3(-96.6, 7., -26.637), E);
    // The old lookout retains the same save slot.
    let heel = vec3(-117., 0., -9.);
    b.sentry(
        SpawnKind::Thug,
        heel,
        11,
        Watch::Round(heel, vec3(-106., 0., -9.)),
    );
    b.trigger(
        Aabb::new(vec3(-119., -2., -18.), vec3(-94., 3., 3.)),
        Action::Wake(11),
    );
}
pub(super) fn build(b: &mut Builder) {
    b.area = Area::Town;
    paths(b);
    fairway::build(b);
    exchange::build(b);
    // K, L, M and O. The sail uncovers the forked tail, the market
    // clamp opens a return, and the two pipes have different outlets.
    reef::build(b);
    // A returning sailor can lift the old cleat from the upper landing.
    winch(b, vec3(-40.35, 9., 77.), E, SailRaised, Some(BoatDocked));
    swift::build(b);
    organ::build(b);
    astrolabe::build(b);
}
