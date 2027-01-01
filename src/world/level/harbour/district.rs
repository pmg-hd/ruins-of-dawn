//! The two loops of the customs district. The return stair from the clock
//! passes UNDER the market, with a masonry spine between the two routes.
use super::*;
use crate::world::level::build::Mover;
use Flag::*;
use bells::{BRASS, IVORY, Motion, TEAL, WINE, bell, moving, mural, stripe};

const TIDE: f32 = -0.34;
const MUD: f32 = -4.8;
const Y: Vec3 = Vec3::Y;
const DARK: Vec3 = vec3(0.43, 0.34, 0.32);

pub(super) fn pool(b: &mut Builder, x: (f32, f32), z: (f32, f32)) {
    let (l, r, a, c) = (x.0, x.1, z.0, z.1);
    b.level.pools.push(Aabb::new(vec3(l, MUD - 0.1, a), vec3(r, TIDE, c)));
    b.solid(Mat::StoneDeep, vec3(l, -5.2, a), vec3(r, MUD, c));
    b.water_rect(vec2(l, a), vec2(r, c), TIDE, TIDE - MUD);
}

fn rail(b: &mut Builder, a: Vec3, end: Vec3, r: f32) {
    let g = b.buf(Mat::Wood, a);
    g.tint = DARK;
    g.tube(&[a, end], r, r, 7);
    g.tint = Vec3::ONE;
}

fn light(b: &mut Builder, at: Vec3, color: Vec3, radius: f32) {
    b.level.lamps.push(PointLight { pos: at, color, radius });
}

/// Counterweighted platform. The same eased translation drives the
/// hull and mesh, including when a checkpoint restores the far endpoint.
pub(super) fn lift(b: &mut Builder, m: Model, pos: Vec3, half: Vec3, travel: Vec3, flag: Flag, secs: f32) {
    let model = b.model(m);
    let col = b.hull(pos - half, pos + half, Surface::Wood);
    b.footprints.pop();
    b.level.gates.push(Gate { model, col, pos, travel, open_when: Some(flag), shut_when: None, secs });
}

fn grate(b: &mut Builder, base: Vec3, width: f32, h: f32, flag: Flag) {
    let mut m = Model::new();
    let g = buf(&mut m, Mat::Cloth);
    g.tint = IRON;
    let half = vec3(width * 0.5, h * 0.5, 0.13);
    let n = (width / 0.34).round() as usize;
    for k in 0..=n {
        let x = width * (k as f32 / n as f32 - 0.5);
        g.bevel_box(Frame3::at(E * x), vec3(0.052, half.y, 0.06), 0.018);
    }
    for y in [-0.86, 0., 0.86] {
        g.bevel_box(Frame3::at(Y * y * half.y), vec3(half.x, 0.092, half.z), 0.02);
    }
    lift(b, m, base + Y * half.y, half, Y * (h + 0.05), flag, 1.9);
}

pub(super) fn cloth_floor(b: &mut Builder, lo: Vec3, hi: Vec3, tint: Vec3) {
    b.solid(Mat::Wood, lo, hi - Y * 0.07);
    b.hull(hi.with_x(lo.x).with_z(lo.z) - Y * 0.11, hi, Surface::Wood);
    let n = ((hi.x - lo.x) / 0.62).ceil() as usize;
    let w = (hi.x - lo.x) / n as f32;
    for i in 0..n {
        let x = lo.x + w * i as f32;
        let c = if i % 2 == 0 { tint } else { IVORY };
        b.show_tinted(Mat::Cloth, vec3(x, hi.y - 0.1, lo.z), vec3(x + w, hi.y, hi.z), c);
        b.show_tinted(Mat::Cloth, vec3(x, hi.y - 0.4, lo.z - 0.06), vec3(x + w, hi.y - 0.04, lo.z + 0.03), c);
    }
}

/// Fill the space beneath the sloped collider with buried masonry,
/// so the stairs cannot be entered from the side.
fn stairs(b: &mut Builder, x0: f32, x1: f32, from: Vec2, to: Vec2, n: usize) {
    b.stairs(x0, x1, from, to, n);
    for i in 1..n {
        let step = from.lerp(to, i as f32 / n as f32);
        b.hull(vec3(x0, from.y - 0.4, step.x), vec3(x1, step.y, to.x), Surface::Stone);
    }
}

pub fn shed(b: &mut Builder) {
    // B. The rope loops off the mural into the water under the bridge.
    for x in [-17.5, -8.5] {
        post(b, vec3(x, 0., 58.), 5.);
    }
    mural(b, vec3(-13., 3.4, 57.8), 1.);
    stripe(b, vec3(-17.5, 3.3, 57.8), vec3(-21., 2.15, 55.8), 0.072);
    post(b, vec3(-21., MUD, 55.8), 2.26);
    stripe(b, vec3(-21., 2.15, 55.8), vec3(-21., -4.77, 55.6), 0.058);
    stripe(b, vec3(-21., -4.77, 55.6), vec3(-33.5, -4.77, 52.2), 0.072);
    pool(b, (-27., -19.), (50., 56.));
    b.near(vec3(-20.5, -1.57, 53.), 3.2, Action::Hint("hint.dive"));
    for (a, c) in [(49.6, 50.), (56., 56.4)] {
        b.solid(Mat::StoneDeep, vec3(-26., -5., a), vec3(-18.9, -2.6, c));
    }
    b.solid(Mat::StoneDeep, vec3(-19., -5., 50.), vec3(-18.6, -2.6, 56.));
    bridge(b, vec3(-23.8, 0., 48.), vec3(-23.8, 0., 58.), 2.8, 0.87);
    for (x, z) in [(-20., 50.2), (-20., 55.8), (-29.5, 49.), (-29.5, 57.)] {
        light(b, vec3(x, -2.3, z), vec3(0.32, 0.87, 1.15), 6.);
    }
    let tinted = PAINT[7];
    wall(b, Mat::Plaster, tinted, vec3(-27., -5., 42.), vec3(-26., 11.5, 64.), &[(50., 56., 0., -1.35)]);
    wall(b, Mat::Plaster, tinted, vec3(-46., -5., 42.), vec3(-45., 11.5, 64.), &[(43., 46.8, 2.7, 7.6)]);
    // Leave the full 9 × 8 m dry bay behind the return line from the
    // checkpoint. A capsule walking straight back must drop into water.
    let back = 42.5;
    wall(b, Mat::Plaster, tinted, vec3(-45., -5., 42.), vec3(-27., 11.5, back), &[]);
    wall(b, Mat::Plaster, tinted, vec3(-45., -5., 63.), vec3(-27., 11.5, 64.), &[(-44.7, -41.3, 0., 3.6), (-40., -36., 4.1, 9.2)]);
    for z in [45.6, 48.5, 51.6, 54.4, 57.5, 60.4] {
        pane(b, vec3(-25.95, 4.5, z), E, 1.94, Pane::GothicLit);
    }
    roof(b, vec2(-46., 42.), vec2(-26., 64.), 11.5, 0.33, 0.32);
    b.hull(vec3(-45., 11.5, back), vec3(-27., 11.85, 63.), Surface::Wood);
    b.area = Area::Store;
    // Seat the bed under both end walls so a ray along the floor joint
    // cannot miss both the stone and the masonry.
    pool(b, (-45., -27.), (back - 0.08, 63.08));
    // Sheltered dry bay, a low loading roof and a narrow route round the cargo.
    planks(b, vec3(-45., -0.46, back), vec3(-35., 0., 53.));
    planks(b, vec3(-45., -0.45, 53.), vec3(-41., 0., 63.));
    // The quiet route past the nest runs over the loading roof.
    planks(b, vec3(-35., -0.42, back), vec3(-27., 0., back + 8.));
    for z in [44.7, 45.8, 49.6] {
        goods(b, "barrel", vec3(-27.94, 0., z), 0.45, 0.76);
    }
    // The rats have been chewing through the hemp ties on the grain sacks.
    for (x, z, r) in [(-28.43, 44.45, 0.33), (-28.62, 45.11, 0.28), (-28.53, 49.47, 0.32)] {
        let p = vec3(x, 0., z);
        let g = b.buf(Mat::Cloth, p);
        g.tint = vec3(0.91, 0.69, 0.45);
        let hemp = g.tint;
        g.lathe(Frame3::at(p), &[(0.85 * r, 0.), (r, 0.19)], 9, false);
        g.tint = WINE;
        g.lathe(Frame3::at(p), &[(r, 0.19), (0.982 * r, 0.27)], 9, false);
        g.tint = hemp;
        g.lathe(Frame3::at(p), &[(0.982 * r, 0.27), (0.87 * r, 0.47), (0.08, 0.59), (0.155, 0.70), (0., 0.66)], 9, false);
        g.tint = Vec3::ONE;
        b.buf(Mat::Wood, p).lathe(Frame3::at(p), &[(0.104, 0.584), (0.103, 0.61)], 8, false);
        b.hull(p - vec3(r * 0.72, 0., r * 0.72), p + vec3(r * 0.72, 0.55, r * 0.72), Surface::Wood);
    }
    crate_box(b, vec3(-31., 0., 43.1), vec3(-29.3, 1.25, 44.4));
    planks(b, vec3(-45., 2.35, back), vec3(-37., 2.7, 47.));
    for x in [-44.6, -37.5] {
        post(b, vec3(x, MUD, 46.6), 2.32);
    }
    for z in [44., 52.5, 61.7] {
        b.show_tinted(Mat::Wood, vec3(-45., 10.7, z - 0.17), vec3(-27., 11.12, z + 0.17), DARK);
        for x in [-44.8, -27.2] {
            // The central eastern post rests on the lintel. Extending it to the bed
            // blocks both directions right where the striped towline leads.
            let foot = if x > -30. && z == 52.5 { -1.35 } else { MUD };
            post(b, vec3(x, foot, z), 10.66);
        }
    }
    for (pos, n) in [(vec3(-27., 4.3, 50.), W), (vec3(-45., 4., 50.), E), (vec3(-34., 5.4, 63.), S), (vec3(-40., 4.8, back), N)] {
        wall_lamp(b, pos, n);
        light(b, pos + n * 1.6, LAMP * 1.25, 9.);
    }
    for (x, z) in [(-43.6, 49.), (-42.3, 49.), (-36.1, 44.)] {
        goods(b, "barrel", vec3(x, 0., z), 0.3, 0.64);
    }
    crate_box(b, vec3(-39., 0., 47.2), vec3(-37.4, 1., 48.5));
    stripe(b, vec3(-45.9, 6.9, 45.45), vec3(-41., 10.5, 45.45), 0.065);
    let pin = quarters::MOORING;
    b.usable(UseKind::Port(Control::Mooring), pin, N, true);
    let mut bolt = Model::new();
    buf(&mut bolt, Mat::Gold).lathe(Frame3::at(Vec3::ZERO), &[(0.15, -0.55), (0.14, 0.27), (0.34, 0.34), (0.29, 0.51), (0., 0.52)], 12, true);
    lift(b, bolt, pin + vec3(0., 0.51, -0.45), vec3(0.2, 0.5, 0.2), -Y * 1.09, BoatDocked, 0.6);
    stripe(b, pin - N * 0.45, pin.with_y(9.3) - N * 0.45, 0.065);
    stripe(b, vec3(-41., 10.5, 45.45), vec3(-41., 10.64, 52.5), 0.053);
    stripe(b, vec3(-41., 10.64, 52.5), vec3(-32., 10.64, 52.5), 0.053);
    b.checkpoint_after(vec3(-36.4, 0., 51.), PI, Aabb::new(vec3(-40.5, -0.1, 48.7), vec3(-35., 1., 52.8)), None);
    b.near(vec3(-36., 0., 51.), 3., Action::Say("say.harbour_store"));
    // An eight metre gondola under a striped canopy, built in local coordinates.
    let mut m = Model::new();
    let g = buf(&mut m, Mat::Wood);
    g.tint = vec3(0.23, 0.22, 0.31);
    for s in [-1., 1.] {
        g.surface(14, 3, |u, v| {
            let t = 2. * u - 1.;
            vec3(s * 1.17 * (1. - t.abs().powi(4)) * (0.46 + 0.54 * v), -2.63 + v * 0.81 + t.powi(4) * 0.85, t * 3.9)
        });
        for z in [-1.45, 1.45] {
            g.tube(&[vec3(s * 0.95, -2.04, z), vec3(s * 0.95, -0.05, z)], 0.075, 0.065, 7);
        }
    }
    let mut deck = Model::new();
    let wood = buf(&mut deck, Mat::Wood);
    wood.tint = vec3(0.23, 0.22, 0.31);
    wood.bevel_box(Frame3::at(Vec3::ZERO), vec3(1.08, 0.12, 2.56), 0.015);
    lift(b, deck, vec3(-31.5, -0.215, 56.6), vec3(1.08, 0.12, 2.56), W * 6.5, BoatDocked, 3.);
    for i in 0..7 {
        let g = buf(&mut m, Mat::Cloth);
        g.tint = if i % 2 == 0 { TEAL } else { IVORY };
        g.bevel_box(Frame3::at(N * (i as f32 - 3.) * 0.54), vec3(1.36, 0.115, 0.27), 0.04);
    }
    lift(b, m, vec3(-31.5, 1.735, 56.6), vec3(1.36, 0.115, 1.89), W * 6.5, BoatDocked, 3.);
    cloth_floor(b, vec3(-40.4, 3.93, 60.45), vec3(-35.6, 4.2, 63.94), WINE);
    for x in [-40.3, -35.7] {
        post(b, vec3(x, MUD, 62.64), 3.88);
    }
    ladder(b, vec3(-41., MUD, 56.6), E, -MUD);
    b.show_tinted(Mat::Wood, vec3(-41.08, -0.165, 55.62), vec3(-40.861, 0.017, 57.572), DARK);
    grate(b, vec3(-38., 4.2, 63.5), 4.1, 5., SailRaised);
    b.floor(vec3(-44.7, -5., 63.), vec3(-41.3, 0., 64.));
    grate(b, vec3(-43., 0., 63.5), 3.5, 3.6, ClockStopped);
    // Preserve item order. The old cellar sun is behind the organ now.
    b.item(Pickup::Secret, vec3(10.3, -1.34, 102.6));
    b.item(Pickup::Medkit, vec3(-43., 0.65, 58.));
    b.gems(vec3(-30., 0., 45.), vec3(-33., 0., 45.), 3, 0.);
    b.gems(vec3(-41., 2.7, 44.), vec3(-38., 2.7, 44.), 3, 0.);
    b.start_route(vec3(-36.4, 0., 51.));
    b.go(Move::Walk, vec3(-40.9, 0., 48.2));
    b.go(Move::Grab, vec3(-40.9, 2.7, 47.));
    b.go(Move::Mantle, vec3(-40.9, 2.7, 46.5));
    b.area = Area::Town;
}

pub fn roofs(b: &mut Builder) {
    // Service stairs and arcade. The two openings are deliberately offset.
    b.floor(vec3(-41., -5., 64.), vec3(-26., 4.2, 81.));
    stairs(b, -40., -36., vec2(64., 4.2), vec2(72., 9.), 20);
    b.floor(vec3(-41., 4.15, 72.), vec3(-26., 9., 81.));
    b.show(Mat::Trim, vec3(-26.4, 8.76, 71.91), vec3(-25.92, 9.02, 81.08));
    wall(b, Mat::Plaster, PAINT[4], vec3(-42., -5., 64.), vec3(-41., 9., 81.), &[]);
    b.floor(vec3(-46., -5., 64.), vec3(-42., 0., 81.));
    planks(b, vec3(-46., 8.64, 64.), vec3(-42., 9., 81.));
    for z in [65., 70., 75., 80.] {
        wall_lamp(b, vec3(-42., 2.7, z), W);
    }
    for z in [66., 69., 72.] {
        pane(b, vec3(-25.94, 0.1, z), E, 2.2, Pane::Shop);
    }
    for z in [65., 68.4, 71.8] {
        b.column(vec3(-29., 4.18, z), 4.2, 0.25);
    }
    planks(b, vec3(-33., 8.42, 64.), vec3(-26., 9., 72.));
    for i in 0..2 {
        stall(b, vec3(-31., 4.2, 66. + i as f32 * 3.6), PI * 0.5, 2 + i);
    }
    let takeoff = vec3(-27., 9., 73.5);
    b.checkpoint_after(vec3(-36., 9., 74.), PI * 0.5, Aabb::new(vec3(-41., 8.9, 72.), vec3(-29., 10., 80.)), Some(BoatDocked));
    b.start_route(vec3(-38., 4.2, 64.1));
    b.go(Move::Walk, vec3(-38., 9., 72.4));
    b.go(Move::Walk, vec3(-34., 9., 74.));
    b.go(Move::Walk, takeoff);
    // The catch awning cannot be reached from a stall. A ladder returns to
    // takeoff and the sign over the dye shop leads back from the sun.
    cloth_floor(b, vec3(-26., 4.75, 67.5), vec3(-16., 5.1, 81.), TEAL);
    for x in [-25.5, -16.55] {
        for z in [67.9, 80.6] {
            post(b, vec3(x, -5., z), 4.71);
        }
    }
    ladder(b, vec3(-26., 5.1, 74.), E, 3.9);
    b.solid(Mat::Plaster, vec3(-20., -5., 64.4), vec3(-16., 7.45, 67.5));
    pane(b, vec3(-18., 5.14, 67.54), N, 1.48, Pane::Blue);
    b.solid(Mat::Plaster, vec3(-20., 7.45, 64.4), vec3(-16., 10.52, 64.83));
    pane(b, vec3(-18., 7.57, 64.87), N, 1.91, Pane::Blue);
    roof(b, vec2(-20., 64.4), vec2(-16., 64.83), 10.51, 0.26, 0.8);
    b.show_tinted(Mat::Wood, vec3(-19.8, 7.22, 67.37), vec3(-16.2, 7.42, 67.69), TEAL);
    // The blue shop sign hinges out when the attic sun is taken.
    let hinge = vec3(-18., 7.34, 67.63);
    let mut sign = Model::new();
    let g = buf(&mut sign, Mat::Wood);
    g.tint = TEAL;
    let half = vec3(1.06, 0.10, 0.55);
    g.bevel_box(Frame3::at(Vec3::ZERO), half, 0.025);
    let g = buf(&mut sign, Mat::Gold);
    for z in [-0.41, 0.41] {
        g.bevel_box(Frame3::at(N * z), vec3(1.11, 0.132, 0.052), 0.019);
    }
    // Gilded sun on the face exposed while the sign hangs down.
    g.lathe(Frame3::at(Y * 0.115), &[(0.164, 0.), (0.151, 0.035), (0., 0.049)], 16, true);
    for i in 0..12 {
        let rot = Quat::from_rotation_y(PI * i as f32 / 6.);
        g.bevel_box(Frame3 { at: Y * 0.133 + rot * N * 0.255, rot }, vec3(0.022, 0.026, 0.053), 0.012);
    }
    let col = b.hull_at(Frame3 { at: hinge - Y * 0.55, rot: Quat::from_rotation_x(PI * 0.5) }, half, Surface::Wood);
    b.footprints.pop();
    moving(b, hinge, Motion::Sign(col), sign);
    planks(b, vec3(-16., 8.06, 70.), vec3(-6., 8.5, 81.));
    for x in [-15.65, -11., -6.4] {
        for z in [70.4, 80.4] {
            b.column(vec3(x, -5., z), 13.08, 0.38);
        }
    }
    // A single functional ring, other lines are washing and bell ropes.
    let anchor = vec3(-21., 16.35, 74.8);
    let top = anchor + Y * 1.22;
    b.grapple_facing(anchor, 5.5, top, vec3(1., 0., 0.21).normalize());
    // Carry the ring diagonally from the corners of the awning. Keep
    // the camera orbit clear when turning back from the dye shop.
    for (x, z) in [(-25.5, 67.9), (-16.55, 80.6)] {
        post(b, vec3(x, 5.1, z), 17.63);
        rail(b, vec3(x, 17.57, z), top, 0.17);
    }
    b.go(Move::Swing, anchor);
    b.go(Move::Swing, vec3(-14.5, 8.5, 76.2));
    b.go(Move::Walk, vec3(-11.45, 8.5, 73.62));
    // These perches rise above a safe return deck. Approach at the
    // south end to keep clear of the third perch's support.
    b.leg(Move::Grab, vec3(-12.96, 8.5, 76.), vec3(-13.44, 9.911, 77.64));
    b.leg(Move::Drop, vec3(-9.12, 10.887, 74.348), vec3(-8., 8.5, 73.66));
    for (j, z) in [69.1, 79.4].into_iter().enumerate() {
        // The return swing from the blue shutter finishes higher. Hang the
        // north line above the camera as it turns towards the landing.
        let height = if j == 0 { 13.4 } else { 15. };
        post(b, vec3(-34.5, if j == 0 { 4.2 } else { 9. }, z), height);
        let peg=if j==0{-8.0}else{-6.724};
        post(b, vec3(peg, if j == 0 { 0. } else { 8.5 }, z), height);
        for i in 0..13 {
            let point = |k: usize| {
                let t = k as f32 / 13.;
                vec3(-34.5 + (34.5+peg) * t, height - 0.05 - 3.8 * t * (1. - t), z)
            };
            let (a, c) = (point(i), point(i + 1));
            rail(b, a, c, 0.035);
            if (i + j) % 3 != 0 {
                let cloth = [WINE, IVORY, TEAL, IVORY][(i + j) % 4];
                let center = (a + c) * 0.5 - Y * 0.55;
                let f = Frame3 { at: center, rot: Quat::from_rotation_z(((c.y - a.y) / 2.).atan()) };
                b.show_at(Mat::Cloth, f, vec3(0.61, 0.57, 0.022), cloth);
                b.show_at(Mat::Cloth, Frame3 { at: center - Y * 0.41, ..f }, vec3(0.605, 0.048, 0.063), BRASS);
            }
        }
    }
    for (k, z) in [78.6, 79.1, 79.6].into_iter().enumerate() {
        stripe(b, vec3(-34.5, 13.1 + k as f32 * 0.2, z), vec3(-6., 14.15 + k as f32 * 0.24, z), 0.047);
    }
    // The back wall stops a roof jump into the clock yard.
    wall(b, Mat::Plaster, PAINT[1], vec3(-46., -5., 81.), vec3(-6., 17., 82.035), &[(-45.6, -42.4, 0., 4.)]);
    for x in [-43., -38., -33., -28., -23., -18., -13., -8.] {
        pane(b, vec3(x, 10.1, 80.94), S, 2.15, Pane::Gothic);
    }
    b.item(Pickup::Medkit, vec3(-34., 9.6, 77.));
    b.gems(vec3(-34., 9., 73.), vec3(-28., 9., 73.), 3, 0.);
    b.gems(vec3(-14., 8.5, 76.), vec3(-10., 8.5, 76.), 3, 0.);
}

pub fn loft(b: &mut Builder) {
    // The customs grille below, loft above, and a stair through the
    // south hatch that is useful in both directions after the peal.
    b.floor(vec3(-26., -5., 74.), vec3(8., 0., 82.));
    wall(b, Mat::Plaster, PAINT[1], vec3(6., -5., 81.), vec3(13., 16., 82.035), &[]);
    wall(b, Mat::Plaster, BRICK, vec3(-6., -5., 81.), vec3(6., 8.5, 82.), &[(-2.6, 2.6, 0., 5.2)]);
    grate(b, vec3(0., 0., 81.5), 5.25, 5.22, TowerChain);
    b.level.gates.last_mut().unwrap().travel = -Y * 5.4;
    for x in [-3.3, 3.3] {
        // The camera can swing through the wider square base of a fluted
        // column. Match the plinth from Buf::column as well as its shaft.
        let half = 0.46 * 1.45;
        b.hull(vec3(x - half, 0., 80.55 - half), vec3(x + half, 0.46 * 0.45, 80.55 + half), Surface::Stone);
        b.column(vec3(x, 0., 80.55), 7.95, 0.46);
        wall_lamp(b, vec3(x * 1.4, 2.9, 81.), S);
    }
    stairs(b, 2., 5.8, vec2(55.5, 0.), vec2(70., 8.5), 36);
    for x in [1.55, 6.25] {
        wall(b, Mat::Plaster, PAINT[5], vec3(x - 0.44, -0.3, 54.), vec3(x + 0.44, 14.4, 70.), &[]);
        for z in [56.5, 61., 65.5] {
            let n = if x < 2. { W } else { E };
            pane(b, vec3(x, 4., z) + n * 0.5, n, 2.05, Pane::Blue);
        }
    }
    wall(b, Mat::Plaster, PAINT[5], vec3(1.11, 4.9, 53.5), vec3(6.69, 14.4, 54.), &[]);
    b.solid(Mat::Wood, vec3(1.05, 14.4, 53.45), vec3(6.75, 14.78, 70.));
    roof(b, vec2(1.1, 53.5), vec2(6.7, 70.), 14.75, 0.22, 0.54);
    for (z, y) in [(56., 3.), (60., 5.6), (64., 8.), (68., 10.6)] {
        wall_lamp(b, vec3(2., y, z), E);
    }
    // The high arcade has an uninterrupted north window. The fish sits
    // over a lower sill and the middle of the grille.
    planks(b, vec3(-6., 8.04, 70.), vec3(6., 8.5, 81.));
    wall(b, Mat::Plaster, BRICK, vec3(-6., 8.5, 70.), vec3(6., 16.5, 70.8), &[(-4.8, 0.5, 9.65, 13.8), (2., 5.8, 8.5, 12.8)]);
    wooden_gate(b, vec3(3.9, 8.5, 70.4), 3.84, 4.34, false, Y * 4.6, VaneFree);
    wall(b, Mat::Plaster, BRICK, vec3(-6., 8.5, 70.8), vec3(-5.2, 16.5, 81.), &[(72., 78., 8.5, 14.)]);
    wall(b, Mat::Plaster, BRICK, vec3(5.2, 8.5, 70.8), vec3(6., 16.5, 81.), &[(72., 78., 9.7, 14.)]);
    wall(b, Mat::Plaster, BRICK, vec3(-6., 8.5, 81.), vec3(6., 16.5, 82.), &[(-4.9, 4.9, 9.42, 14.6)]);
    // Slats behind the vanes: an open view must not become an
    // unintended drop into the nave before the peal.
    for i in -10..=10 {
        let x = i as f32 * 0.48;
        b.show_tinted(Mat::Wood, vec3(x - 0.043, 9.37, 81.29), vec3(x + 0.043, 14.63, 81.5), DARK);
    }
    b.hull(vec3(-4.9, 9.4, 81.29), vec3(4.9, 14.61, 81.5), Surface::Wood);
    for x in [-5.6, 5.6] {
        b.column(vec3(x, 0., 70.4), 8.02, 0.38);
    }
    b.solid(Mat::Stone, vec3(-6.24, 16.45, 69.8), vec3(6.24, 16.94, 82.2));
    for (lo, hi) in [
        (vec3(-6., 16.94, 70.), vec3(6., 22.8, 71.)),
        (vec3(-6., 16.94, 81.), vec3(6., 22.8, 82.)),
        (vec3(-6., 16.94, 71.), vec3(-5., 22.8, 81.)),
        (vec3(5., 16.94, 71.), vec3(6., 22.8, 81.)),
    ] {
        let o = if lo.x == -6. && hi.x == 6. { 0. } else { 76. };
        wall(b, Mat::Plaster, PAINT[3], lo, hi, &[(o - 4., o - 0.4, 17.7, 21.9), (o + 0.4, o + 4., 17.7, 21.9)]);
    }
    roof(b, vec2(-6., 70.), vec2(6., 82.), 22.8, 0.4, 1.39);
    let tip = vec3(0., 31.6, 76.);
    b.buf(Mat::Gold, tip).lathe(Frame3::at(tip), &[(0.19, -0.3), (0.14, 0.6), (0.46, 1.), (0.1, 1.6), (0., 3.2)], 14, true);
    for y in [15.7, 21.85] {
        rail(b, vec3(-5.5, y, 76.), vec3(5.5, y, 76.), 0.22);
    }
    bell(b, vec3(0., 21.8, 76.), 0, 2.7);
    bells::cords(b);
    light(b, vec3(0., 12., 74.), LAMP, 9.);
    let scope = vec3(0., 8.5, 80.45);
    let g = b.buf(Mat::Gold, scope);
    g.lathe(Frame3::at(scope), &[(0.4, 0.), (0.35, 0.14), (0.13, 0.25), (0.08, 1.12), (0.16, 1.24)], 10, true);
    let axis = vec3(0., 0.12, 1.);
    for j in 0..4 {
        let base = scope + Y * 1.36 + axis * (j as f32 * 0.27 - 0.54);
        let r = 0.098 + j as f32 * 0.031;
        g.tube(&[base, base + axis * 0.275], r, r, 12);
    }
    round_hull(b, scope, 0.2, 1.25);
    b.usable(UseKind::Port(Control::Lookout), scope + S * 0.34, S, false);
    light(b, scope + S * 0.6 + Y * 1.6, LAMP, 4.);
    b.go(Move::Walk, vec3(-3., 8.5, 74.));
    b.go(Move::Walk, vec3(0., 8.5, 74.));
    b.start_route(vec3(3.9, 8.5, 72.));
    b.go(Move::Walk, vec3(3.9, 8.5, 70.1));
    b.go(Move::Walk, vec3(3.9, 0., 55.2));
    b.go(Move::Walk, vec3(3.9, 0., 52.5));
    b.go(Move::Walk, vec3(0., 0., 53.));
    b.go(Move::Walk, vec3(0., 0., 70.));
    b.go(Move::Walk, vec3(0., 0., 79.));
}

pub fn nave(b: &mut Builder) {
    b.floor(vec3(-12., -5., 82.), vec3(12., 0., 89.));
    b.checkpoint_after(vec3(0., 0., 86.), 0., Aabb::new(vec3(-10., -0.3, 83.4), vec3(10., 2., 89.)), Some(TowerChain));
    b.go(Move::Walk, vec3(0., 0., 86.));
    b.floor(vec3(12., -5., 83.3), vec3(12.09, 0., 88.52));
    // The church includes an organ loft on the right going back.
    wall(b, Mat::Plaster, PAINT[3], vec3(-13., -5., 82.), vec3(-12., 14., 116.), &[(108., 114., 4.59, 9.6)]);
    wall(b, Mat::Plaster, PAINT[3], vec3(12., -5., 82.), vec3(13., 14., 116.), &[(83.3, 88.52, 0., 5.4)]);
    wall(b, Mat::Plaster, BRICK, vec3(-12., -5., 115.), vec3(12., 14., 116.), &[]);
    b.solid(Mat::Stone, vec3(-12.95, 14., 82.), vec3(12.95, 14.5, 115.95));
    roof(b, vec2(-13., 82.), vec2(13., 116.), 14.5, 0.14, 0.29);
    b.area = Area::Tower;
    pool(b, (-12., 12.), (89., 115.));
    // Double transept. Only the arches go through, below the waterline.
    for z in [95., 104.] {
        wall(b, Mat::Marble, IVORY, vec3(-12., -5., z), vec3(12., 13.99, z + 1.), &[(-2.8, 2.8, 0., -1.62)]);
        b.show_tinted(Mat::Trim, vec3(-2.96, -1.67, z - 0.18), vec3(2.96, -1.39, z + 1.18), BRASS);
        for x in [-3.1, 3.1] {
            for dz in [-0.57, 1.57] {
                b.column(vec3(x, MUD, z + dz), 18.72, 0.48);
            }
        }
        for (n, dz) in [(S, -0.05), (N, 1.05)] {
            for x in [-9., -5.6, 0., 5.6, 9.] {
                pane(b, vec3(x, 3., z + dz), n, if x == 0. { 3.8 } else { 2.4 }, Pane::GothicLit);
            }
        }
        bell(b, vec3(0., 2.62, z - 0.78), 0, 1.8);
        rail(b, vec3(0., 2.64, z - 0.84), vec3(0., 3.4, z), 0.081);
        light(b, vec3(0., 1.3, z - 2.3), LAMP * 1.28, 8.);
        light(b, vec3(0., -2.9, z + 0.52), vec3(0.32, 0.99, 1.31), 8.);
    }
    grate(b, vec3(0., MUD, 95.5), 5.68, 3.25, SluiceOpen);
    // Pew ends leave a wide central swimming lane.
    for s in [-1., 1.] {
        for z in [90.4, 92.6, 98., 100.5, 107.3, 109.6, 112.1] {
            // A pew was removed to carry the pipes in. Keep the whole
            // approach to the hidden passage clear, even at bed level.
            if s > 0. && z == 98. {
                continue;
            }
            let x = s * 4.6;
            b.solid(Mat::Wood, vec3(x - 2., MUD, z), vec3(x + 2., -3.78, z + 0.59));
            b.solid(Mat::Wood, vec3(x - 2., -3.8, z), vec3(x + 2., -3.12, z + 0.12));
        }
        for z in [87., 99.5, 112.] {
            let at = vec3(s * 10., 4., z);
            light(b, at, vec3(0.45, 0.85, 1.) * 1.6, 10.);
            b.light_shaft(at + Y * 8., at - Y * 5., 1.6);
        }
    }
    // Low, luminous towline through the two submerged arches.
    for (z, end) in [(89., 95.), (95., 104.), (104., 108.)] {
        stripe(b, vec3(1.7, -2.65, z), vec3(1.7, -2.65, end), 0.064);
    }
    post(b, vec3(1.7, MUD, 89.1), -2.48);
    // Tie the last length to the bell cable above the clapper. A post
    // here blocks the view just as the swimmer turns for the lift.
    let c = vec3(0., -3.45, 111.4);
    stripe(b, vec3(1.7, -2.65, 108.), c.with_y(-1.46), 0.064);
    // The short tunnel behind the organ has separate entrance and return.
    wall(b, Mat::StoneDeep, IVORY, vec3(7.2, -5., 96.), vec3(8., 9., 104.), &[(96.6, 99.35, 0., -2.08), (100.8, 103.7, 0., 2.8)]);
    wooden_gate(b, vec3(7.65, MUD, 102.25), 3.18, 7.68, true, Y * 7.85, ChapelOpen);
    for i in 0..9 {
        let z = 96.4 + i as f32 * 0.88;
        let at = vec3(6.86, if i < 5 { 0.1 } else { 3.1 }, z);
        b.buf(Mat::Gold, at).lathe(
            Frame3::at(at),
            &[(0.12, 0.), (0.28, 0.7), (0.28, 10. - (i as f32 - 4.).abs() * 0.79), (0.33, 10.1 - (i as f32 - 4.).abs() * 0.79)],
            10,
            true,
        );
    }
    b.usable(UseKind::Port(Control::Hatch), vec3(9.35, -1.67, 101.85), E, true);
    stripe(b, vec3(9., 0.31, 101.85), vec3(9., 6., 101.85), 0.07);
    // Brass links carry the striped line below the surface to the release.
    for i in 0..10 {
        let c = vec3(9., 0.22 - i as f32 * 0.205, 101.85);
        let side = if i % 2 == 0 { E } else { N };
        let links: Vec<_> = (0..=10)
            .map(|k| {
                let a = k as f32 * PI / 5.;
                c + side * (a.cos() * 0.086) + Y * (a.sin() * 0.151)
            })
            .collect();
        b.buf(Mat::Gold, c).tube(&links, 0.024, 0.024, 5);
    }
    light(b, vec3(10., -0.8, 102.), LAMP * 1.25, 6.5);
    light(b, vec3(6., -3., 97.8), vec3(0.44, 0.86, 1.48), 6.);
    b.near(vec3(0., -1.48, 100.), 2.7, Action::Say("say.harbour_air"));
    // Bell beard and the counterweight. The rising clapper leaves the weeds behind.
    b.usable(UseKind::Port(Control::Clapper), c - Y * 0.7 + S * 0.42, S, false);
    let mut m = Model::new();
    buf(&mut m, Mat::Gold).lathe(Frame3::at(Vec3::ZERO), &[(0., -0.43), (0.45, -0.25), (0.5, 0.08), (0.18, 0.45), (0.1, 2.)], 16, true);
    // Like the cords, the clapper swings free. A solid platform here catches
    // the swimmer's head and intercepts the ray to its own use point.
    moving(b, c, Motion::Clapper, m);
    for i in 0..18 {
        let dir = yaw_dir(i as f32 * 2.4);
        let p = c.with_y(MUD) + dir * (0.6 + (i % 4) as f32 * 0.16);
        let g = b.buf(Mat::Vine, p);
        g.tint = vec3(0.22, 0.58, 0.31);
        g.tube(&[p, p + Y * 0.76 + dir * 0.12, p + Y * (1.4 + (i % 4) as f32 * 0.18) - dir * 0.45], 0.115, 0.012, 5);
        g.tint = Vec3::ONE;
    }
    light(b, c + S * 1.5, vec3(0.42, 0.68, 0.82), 5.);
    rail(b, c.with_y(-1.46), c.with_y(14.), 0.055);
    bell(b, c.with_y(4.), 1, 2.75);
    b.floor(vec3(-12., -5., 107.), vec3(-7., 0., 115.));
    let mut m = Model::new();
    let half = vec3(1.65, 0.23, 2.85);
    buf(&mut m, Mat::Wood).bevel_box(Frame3::at(Vec3::ZERO), half, 0.06);
    for x in [-1.5, 1.5] {
        for z in [-2.7, 2.7] {
            let q = vec3(x, 0., z);
            buf(&mut m, Mat::Gold).tube(&[q, q + Y * 10.8], 0.053, 0.053, 6);
        }
    }
    lift(b, m, vec3(-10.25, -0.25, 111.), half, Y * 2.4, StoreChain, 2.35);
    b.solid(Mat::Trim, vec3(-13.05, 4.38, 108.), vec3(-11.92, 4.7, 114.));
    wooden_gate(b, vec3(-12.5, 4.7, 111.), 6.08, 4.96, true, Y * 5.2, StoreChain);
    capped_ladder(b, vec3(-7., MUD, 108.), E, -MUD);
    for x in [-8., 0., 8.] {
        pane(b, vec3(x, 3., 114.93), S, 3.1, Pane::GothicLit);
        light(b, vec3(x, 4.8, 113.), LAMP, 8.);
    }
    b.area = Area::Town;
}

pub fn yard(b: &mut Builder) {
    // A long pause with the walkway aligned across the dry well. If
    // the bridge carries her sideways, the lower steps return to the start.
    b.floor(vec3(-45.6, -5., 81.), vec3(-42.4, 0., 82.));
    b.floor(vec3(-46., -5., 82.), vec3(-13., 0., 116.));
    b.floor(vec3(-46., 0., 95.), vec3(-34., 4.7, 116.));
    b.floor(vec3(-23., 0., 96.), vec3(-13., 4.7, 116.));
    b.show(Mat::Trim, vec3(-23.08, 4.50, 95.91), vec3(-18.99, 4.725, 96.39));
    // A counterweighted return flight. The landing and doors prevent
    // getting behind it while the bridge is running.
    let pitch = Quat::from_rotation_x(-0.47_f32.atan());
    let center = vec3(-44., 2.35, 89.75) - pitch * Y * 0.22;
    let start = center + Y * 4.8;
    let mut flight = Model::new();
    for i in 0..20 {
        let step = vec3(-44., (i + 1) as f32 * 0.235, 85.25 + i as f32 * 0.5) - center;
        buf(&mut flight, Mat::Wood).bevel_box(Frame3::at(step - Y * 0.29), vec3(1.648, 0.29, 0.25), 0.023);
        buf(&mut flight, Mat::Gold).bevel_box(Frame3::at(step - Y * 0.05 + S * 0.25), vec3(1.58, 0.04, 0.028), 0.01);
    }
    let col = b.hull_at(Frame3 { at: start, rot: pitch }, vec3(1.6, 0.22, 5.53), Surface::Wood);
    b.footprints.pop();
    stair::leads(&mut flight, center);
    moving(b, center, Motion::Stair(col, pitch), flight);
    stair::build(b);
    b.solid(Mat::Trim, vec3(-45.67, 4.41, 94.80), vec3(-42.33, 4.73, 95.31));
    stairs(b, -19., -15., vec2(87., 0.), vec2(96., 4.7), 20);
    // The service passage has a door at both ends. Neither side of the
    // mechanism can be used to climb to the far bank.
    grate(b, vec3(-44., 0., 81.5), 3.24, 4., ClockStopped);
    wall(b, Mat::Plaster, PAINT[5], vec3(-40., -1., 82.), vec3(-39., 11., 95.), &[]);
    wall(b, Mat::Plaster, PAINT[5], vec3(-39., 0., 94.), vec3(-34., 4.7, 95.), &[]);
    let half = vec3(5.48, 0.22, 2.1);
    let a = vec3(-28.5, 4.48, 110.);
    let mut m = Model::new();
    buf(&mut m, Mat::Wood).bevel_box(Frame3::at(Vec3::ZERO), half, 0.007);
    for x in [-4.95, 4.95] {
        buf(&mut m, Mat::Gold).bevel_box(Frame3::at(E * x), vec3(0.16, 0.24, 2.12), 0.03);
    }
    let model = b.model(m);
    let col = b.hull(a - half, a + half, Surface::Wood);
    b.level.movers.push(Mover { requires: None, model, col, a, b: a + S * 9., period: 10., phase: 0. });
    for x in [-34.6, -22.4] {
        for z in [99., 112.6] {
            post(b, vec3(x, 4.7, z), 14.8);
        }
        rail(b, vec3(x, 14.6, 98.4), vec3(x, 14.6, 113.), 0.17);
    }
    rail(b, vec3(-35., 14.6, 105.5), vec3(-22., 14.6, 105.5), 0.22);
    let pivot = vec3(-28.5, 14.5, 105.5);
    let mut m = Model::new();
    buf(&mut m, Mat::Wood).tube(&[Vec3::ZERO, Y * (-6.4)], 0.13, 0.11, 9);
    buf(&mut m, Mat::Gold).lathe(Frame3::at(-Y * 6.4), &[(0., -0.86), (0.85, -0.35), (1., 0.12), (0.63, 0.63), (0., 0.8)], 16, true);
    moving(b, pivot, Motion::Pendulum, m);
    b.start_route(vec3(-13.25, 4.7, 110.));
    for x in [-17., -21., -22.7] {
        b.go(Move::Walk, vec3(x, 4.7, 110.));
    }
    b.go(Move::Ride, vec3(-34.6, 4.7, 110.));
    b.go(Move::Walk, vec3(-36., 4.7, 110.));
    for (socket, x, z, control) in [(false, -109., 100., Control::Pin), (true, -36., 114., Control::Socket)] {
        let c = vec3(x, 4.7, z);
        b.usable(UseKind::Port(control), c + Y * 0.56, S, false);
        let base = c + N * 0.4;
        b.buf(Mat::Stone, base).lathe(
            Frame3::at(base),
            &[(0.65, 0.), (0.5, 0.22), (0.37, 0.99), (0.59, 1.07), (0.58, 1.16), (0.22, 1.16), (0.22, 0.7)],
            12,
            false,
        );
        round_hull(b, base, 0.48, 1.1);
        let mut m = Model::new();
        buf(&mut m, Mat::Gold).lathe(Frame3::at(Vec3::ZERO), &[(0.14, 0.78), (0.14, 1.74), (0.32, 1.77), (0.27, 1.97), (0., 2.)], 10, true);
        moving(b, base, Motion::Pin(socket), m);
        if socket {
            beacon(b, c + vec3(0., 2.85, 1.75), 0.31, ClockStopped);
        }
    }
    b.near(vec3(-17., 4.7, 110.), 4., Action::Say("say.harbour_clock"));
    b.trigger_after(Aabb::new(vec3(-43., 4., 108.), vec3(-34., 7., 116.)), Action::Say("say.harbour_gate"), Some(PinTaken));
    // Descend on the far side to the three lanterns. The old gate remains
    // the last line before the outer watch, including on imported saves.
    wall(b, Mat::Plaster, BRICK, vec3(-46., -5., 116.), vec3(13., 12., 117.), &[(-40., -34., 4.6, 9.2)]);
    b.floor(vec3(-40., -5., 116.), vec3(-34., 4.7, 117.));
    b.floor(vec3(-46., -5., 117.), vec3(13., 0., 122.));
    b.floor(vec3(-46., -0.1, 117.), vec3(-34., 4.7, 122.));
    // Wide treads running across X.
    for i in 0..20 {
        let x = -34. + 0.5 * i as f32;
        // Small radiused nosings leave the corners of the outside stair
        // wide enough to plant a foot, even on the last row of stones.
        let y = 4.7 * (19 - i) as f32 / 20. + 0.039;
        let at = vec3(x + 0.25, (y - 0.1) * 0.5, 119.5);
        let h = vec3(0.25, (y + 0.1) * 0.5, 2.5);
        b.buf(Mat::Stone, at).bevel_box(Frame3::at(at), h, 0.005);
        b.hull_at(Frame3::at(at), h - vec3(0., 0., 0.006), Surface::Stone);
    }
    for x in [-42., -32., -23., -14., -5., 4.] {
        for z in [117.] {
            wall_lamp(b, vec3(x, 7., z), N);
        }
    }
    for x in [-43., -37., -31., -25., -19.] {
        pane(b, vec3(x, 6.7, 82.06), N, 2.3, Pane::GothicLit);
    }
    b.start_route(vec3(-38., 4.7, 115.));
    b.go(Move::Walk, vec3(-38., 4.7, 119.5));
    b.go(Move::Walk, vec3(-23., 0., 119.5));
    b.go(Move::Walk, vec3(-23., 0., 125.));
}

pub fn pier(b: &mut Builder) {
    planks(b, vec3(-3.4, -0.4, 148.), vec3(5.4, 0., 160.1));
    for z in [149., 153., 157., 159.7] {
        for x in [-3., 5.] {
            post(b, vec3(x, BED, z), 1.1);
        }
    }
    // The three leaves of the sea lock sink into their grooves together.
    // The keel sits on the canal bed, out of reach even below the gangway.
    for (a, c) in [(-24.1, -1.69), (-1.69, 3.69), (3.69, 24.1)] {
        let width = c - a;
        let x = (a + c) * 0.5;
        let h = 6.46 - BED;
        let half = vec3(width * 0.5, h * 0.5, 0.17);
        let mut m = Model::new();
        let g = buf(&mut m, Mat::Cloth);
        g.tint = IRON;
        let n = (width / 0.51).ceil() as i32;
        for i in 0..n {
            let dx = (i as f32 + 0.5) * width / n as f32 - half.x;
            g.bevel_box(Frame3::at(E * dx), vec3(0.051, half.y, 0.058), 0.018);
        }
        for y in [-0.34, 0.31, half.y - 0.17] {
            g.bevel_box(Frame3::at(Y * y), vec3(half.x, 0.124, 0.13), 0.025);
        }
        let g = buf(&mut m, Mat::Gold);
        for i in 0..n / 2 {
            let dx = (i as f32 * 2. + 0.5) * width / n as f32 - half.x;
            g.bevel_box(Frame3 { at: vec3(dx, 0., -0.09), rot: Quat::from_rotation_z(PI * 0.25) }, vec3(0.19, 0.19, 0.06), 0.018);
        }
        lift(b, m, vec3(x, BED + half.y, 152.3), half, -Y * (h + 0.3), ShipReady, 2.45);
    }
    for x in [-1.69, 3.69] {
        post(b, vec3(x, 0., 152.3), 6.63);
        b.solid(Mat::Trim, vec3(x - 0.32, 6.42, 151.94), vec3(x + 0.32, 6.73, 152.66));
        light(b, vec3(x, 5.63, 151.6), LAMP, 5.);
        wall_lamp(b, vec3(x, 5.15, 152.1), S);
    }
    for x in [-22., 21.] {
        // Either edge leads out of the water during the fight.
        for i in 0..10 {
            let y = -0.22 * i as f32;
            let z = 148. + i as f32 * 0.38;
            b.solid(Mat::Stone, vec3(x - 1., BED, z), vec3(x + 1., y, z + 0.38));
        }
    }
    for x in [-4.3, 6.3] {
        stairs(b, x - 0.9, x + 0.9, vec2(153.6, BED), vec2(158.2, 0.), 10);
        planks(b, vec3(x - 0.9, -0.38, 158.2), vec3(x + 0.9, 0., 159.6));
    }
    let pole = vec3(-2.1, 0., 156.9);
    for x in [-2.85, -1.35] {
        post(b, vec3(x, 0., 156.9), 3.45);
    }
    rail(b, pole + vec3(-1., 3.31, 0.), pole + vec3(1., 3.31, 0.), 0.14);
    bell(b, pole + Y * 3.3, 4, 1.2);
    mural(b, pole + Y * 1.14, 0.41);
    b.hull(pole - vec3(1.72, 0., 0.16), pole + vec3(1.72, 1.66, 0.16), Surface::Wood);
    b.usable(UseKind::Port(Control::Tide), pole, S, false);
    light(b, pole + vec3(0., 2., -1.), LAMP * 1.45, 6.);
    for i in 0..10 {
        let z = 153. + i as f32 * 0.5;
        b.show_tinted(Mat::Cloth, vec3(0.16, 0.01, z), vec3(1.84, 0.046, z + 0.49), if i % 2 == 0 { WINE } else { IVORY });
    }
}
