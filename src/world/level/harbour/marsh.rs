//! The Customs towpath. The low salt flats loop back above the water
//! on the drying arcade. Its lower door is released from the far end.
use super::*;

use Flag::*;
const Y: Vec3 = Vec3::Y;

fn landing(b: &mut Builder, p: Vec3, dir: Vec3) {
    b.checkpoint_after(p, dir_yaw(dir), Aabb::around(p, vec3(5., 1., 5.)), None);
}

fn rise(b: &mut Builder, a: Vec3, c: Vec3, width: f32) {
    let dir = (c - a).normalize();
    let side = Y.cross(dir).normalize();
    let rot = Quat::from_mat3(&glam::Mat3::from_cols(side, dir.cross(side), dir));
    let frame = Frame3 {
        at: (a + c) * 0.5 - rot * Y * 0.56,
        rot,
    };
    let half = vec3(width * 0.5, 0.56, a.distance(c) * 0.5 + 0.04);
    b.buf(Mat::Wood, frame.at).bevel_box(frame, half, 0.);
    b.hull_at(frame, half, Surface::Wood);
    b.leg(Move::Walk, a, c);
}

fn bank(b: &mut Builder, x: f32, z: f32, seed: f32) {
    let bed = Island {
        discs: vec![(vec3(x, 0.16, z), 4.)],
        thickets: vec![(vec2(x, z), 2.45)],
        depth: 0.8,
        bumps: 0.06,
        grass: 0.85,
        seed,
        ..Default::default()
    };
    super::super::cliffs::finish_island(b, &bed, 0);
}

pub(super) fn build(b: &mut Builder) {
    b.area = Area::Town;
    // J. Two dry banks around the tide channel. The centre is open to
    // swimming, with low walls and stairs at either end.
    for (x0, x1, z0, z1) in [
        (-62., -42., -190., 5.),
        (-380., -62., -190., -179.),
        (-358., -62., -169., -158.),
        (-380., -358., -179., -120.),
        (-380., -358., -60., -18.),
        (-358., -293., -38., -18.),
        (-237., -62., -38., -18.),
    ] {
        let y = if x1 <= -293. && z0 >= -60. { 14. } else { 0. };
        b.floor(vec3(x0, -5., z0), vec3(x1, y, z1));
        b.footprints.pop();
    }
    district::pool(b, (-358., -62.), (-179., -169.));
    for x in [-80., -174., -254., -338.] {
        bridge(b, vec3(x, 0., -182.), vec3(x, 0., -166.), 3.5, 1.9);
        ladder(b, vec3(x + 4., -4.8, -179.), N, 4.8);
        ladder(b, vec3(x - 4., -4.8, -169.), S, 4.8);
    }
    // Quay and inner seawall. A short cut through its arch opens only
    // after the tow eye has been secured.
    for (a, c, u, v, h) in [
        (-42., -34., -198., 5., 15.),
        (-388., -42., -198., -190., 11.),
        (-388., -380., -190., -10., 26.),
        (-380., -62., -18., -10., 24.),
        (-358., -62., -158., -38., 22.),
        (-70., -62., -18., 5., 14.),
    ] {
        let tint = PAINT[((a as i32).unsigned_abs() as usize / 2) % 8];
        wall(b, Mat::Plaster, tint, vec3(a, -6., u), vec3(c, h, v), &[]);
        roof(b, vec2(a, u), vec2(c, v), h, 0.25, 1.8);
    }
    for (x, z) in [(-62., 5.), (-49., 5.)] {
        b.solid(Mat::Stone, vec3(x, -4., z - 1.), vec3(x + 7., 9., z));
    }
    for (a, c) in [(-38., -31.), (-25., -18.)] {
        b.solid(Mat::Plaster, vec3(-65., -4., a), vec3(-62., 12., c));
    }
    wooden_gate(b, vec3(-63., 0., -28.), 6.12, 8., true, Y * 8.4, TowEye);
    for z in [-22., -58., -108., -143.] {
        let side = if z == -58. || z == -143. { -58. } else { -46. };
        stall(b, vec3(side, 0., z), PI * 0.5, 1);
        lamp_post(b, vec3(side, 0., z - 6.));
        for delta in [0., 5., 10.] {
            pane(b, vec3(-42.06, 3., z - delta), W, 2.3, Pane::Blue);
        }
    }
    for (a, c) in [(-104., -91.), (-146., -132.), (-231., -222.), (-304., -287.)] {
        let north = a < -180.;
        let z = if north { -164. } else { -184. };
        stall(b, vec3(a, 0., z), if north { PI } else { 0. }, 2);
        for x in [a, c] {
            lamp_post(b, vec3(x, 0., z - 3.));
            goods(b, "crate", vec3(x, 0., z + 2.), 0.2, 1.2);
            pane(b, vec3(x, 3., -189.94), N, 2.2, Pane::Blue);
        }
    }
    // The bridges have a low route under the arch. Shuttered warehouses
    // alternate banks, so neither towpath alone goes all the way.
    for (x, z) in [(-118., -190.), (-212., -169.), (-286., -190.)] {
        house(b, (x - 5., x + 5.), (z, z + 11.), 12., 5, &[(E, Side::Street), (W, Side::Street)]);
    }
    for x in [-132., -141., -150.] {
        bank(b, x, -164., 26.);
    }
    let a = vec3(-161., 0., -167.);
    b.sentry(SpawnKind::Thug, a, 11, Watch::Round(a, vec3(-136., 0., -167.)));
    b.trigger(Aabb::new(vec3(-180., -1., -169.), vec3(-121., 4., -158.)), Action::Wake(11));
    landing(b, vec3(-52., 0., -151.), W);
    landing(b, vec3(-236., 0., -184.), W);
    for (a, c) in [(-83., -162.), (-182., -230.), (-258., -330.)] {
        let z = if a == -182. { -184. } else if a == -258. { -165.6 } else { -164. };
        b.leg(Move::Walk, vec3(a, 0., z), vec3(c, 0., z));
    }
    rise(b, vec3(-369., 0., -120.), vec3(-369., 14., -60.), 22.);
    rise(b, vec3(-293., 14., -28.), vec3(-237., 0., -28.), 20.);
    // Drying frames step up with the loft.
    for i in 0..9 {
        let z = -144.0_f32 + i as f32 * 13.;
        let y = ((z + 120.) * 14. / 60.).clamp(0., 14.);
        for x in [-377., -361.] {
            post(b, vec3(x, -4., z), y + 8.);
        }
        let bar = vec3(-369., y + 8., z);
        b.solid(Mat::Wood, bar - vec3(8.3, 0.2, 0.19), bar + vec3(8.3, 0.2, 0.19));
        if i % 2 == 0 {
            b.banner(bar + E * 5., N, 3.4, 5.2);
        }
    }
    landing(b, vec3(-369., 14., -44.), E);
    let eye = vec3(-345., 14., -28.);
    winch(b, eye, W, TowEye, None);
    for k in 0..11 {
        let x = -330.0_f32 + k as f32 * 25.;
        let y = ((-237. - x) * 0.25).clamp(0., 14.);
        for z in [-36., -20.] {
            post(b, vec3(x, -3., z), y + 8.);
        }
        pane(b, vec3(x, y + 3., -18.06), S, 2., Pane::Blue);
        let mid = vec3(x, y + 8., -28.);
        b.solid(Mat::Wood, mid - vec3(0.16, 0.2, 8.3), mid + vec3(0.16, 0.2, 8.3));
        if k % 2 == 0 {
            b.banner(mid + N * 5., E, 4., 6.);
        }
        if k > 4 {
            goods(b, "barrel", vec3(x + 3., 0., -34.), 0., 1.);
        }
    }
    let boom = vec3(-334., 17., -28.);
    let mut m = Model::new();
    let half = vec3(0.23, 3., 10.);
    for y in [-2.8, 0., 2.8] {
        buf(&mut m, Mat::Wood).bevel_box(Frame3::at(Y * y), half.with_y(0.18), 0.05);
    }
    for z in -9..10 {
        buf(&mut m, Mat::Wood).bevel_box(Frame3::at(N * z as f32), vec3(0.1, 3., 0.1), 0.02);
    }
    district::lift(b, m, boom, half, Y * 6.4, TowEye, 1.5);

    // K, L, M and O. The sail uncovers the forked tail, the market
    // clamp opens a return, and the two pipes have different outlets.
    winch(b, vec3(-39.55, 4.2, 61.6), E, SailRaised, Some(BoatDocked));
    // An old roof checkpoint may already be above the sail. The cleat
    // can be reached from that side without going back through the grate.
    winch(b, vec3(-40.35, 9., 77.), E, SailRaised, Some(BoatDocked));
    bells::emblem(b, vec3(-38., 6.4, 63.35), 0, 1.6);
    let mut sail = Model::new();
    let cloth = buf(&mut sail, Mat::Cloth);
    cloth.tint = bells::TEAL;
    cloth.surface(10, 8, |u,v| vec3((u-0.5)*3.85, (v-0.5)*4.55, -0.12*(u*PI).sin()));
    district::lift(b, sail, vec3(-38., 6.5, 63.17), vec3(1.92, 2.28, 0.07), Y*4.9, SailRaised, 1.65);
    winch(b, vec3(-8., 8.5, 78.), S, VaneFree, Some(SailRaised));
    bells::bird(b, vec3(-8., 10.6, 79.), 1);
    for (x, h) in [(70., 8.), (74., 5.)] {
        let p = vec3(x, 0., 117.);
        b.buf(Mat::Wood, p).cylinder(Frame3::at(p), 0.66, 0.52, h, 16);
        b.hull(p - vec3(0.5, 0., 0.5), p + vec3(0.5, h, 0.5), Surface::Wood);
        b.banner(p + Y * h + S * 0.6, N, 0.82, 2.2);
    }
    winch(b, vec3(70., 0., 115.), S, ChoirOpen, Some(TowerChain));
    winch(b, vec3(-7., 0., 125.), S, ChainLowered, Some(ArsenalOpen));
    wooden_gate(b, vec3(0., 0., 127.6), 6.82, 5.85, false, Y * 6., ChainLowered);
}
