//! Her bedroom under the open roof: wardrobe, dressing table, a seat in the east window and a balcony over the garden.
use super::*;
use crate::world::level::cloth::Dye;
use annexe::*;
use furniture::*;

/// Foot point of the middle of the bed at floor level, and the yaw with which its +Z points from the head to the foot end. Around it
/// the floor is free: 2.4 m wide, 2.8 m long, and 0.9 m more along both sides. The head stands against the wall of the bathroom.
pub(crate) const BED: (Vec3, f32) = (vec3(17.44, UP, 12.85), FRAC_PI_2);
/// Where she stands in front of her clothes.
pub(crate) const WARDROBE: Vec3 = vec3(18.9, UP, 10.78);
/// Beside the lamp on the chest of drawers.
pub(crate) const LAMP: Vec3 = vec3(20.9, UP, 10.9);

fn at(x: f32, y: f32, z: f32) -> Vec3 {
    vec3(x, UP + y, z)
}

/// Stands in for the real bed.
fn bed(b: &mut Builder) {
    let mut s = spot(b, BED.0, BED.1);
    for z in [-1.02, 1.02] {
        for x in [-0.86, 0.86] {
            s.bx(Mat::Wood, vec3(x, 0.3, z), vec3(0.045, 0.3, 0.045), WALNUT, 0.012);
        }
    }
    s.bx(Mat::Wood, vec3(0., 0.28, 0.), vec3(0.88, 0.1, 1.05), WALNUT, 0.016);
    s.bx(Mat::Wood, vec3(0., 0.72, -1.05), vec3(0.9, 0.44, 0.04), WALNUT, 0.03);
    s.soft(vec3(0., 0.46, 0.), vec3(0.85, 0.12, 1.02), Quat::IDENTITY, LINEN, 9.);
    s.soft(vec3(0., 0.52, 0.28), vec3(0.89, 0.1, 0.78), Quat::IDENTITY, TEAL, 8.);
    for x in [-0.42, 0.42] {
        s.soft(vec3(x, 0.63, -0.76), vec3(0.34, 0.1, 0.21), Quat::from_rotation_x(-0.25), CREAM, 3.4);
    }
    s.hull(Y * 0.3, vec3(0.9, 0.3, 1.07));
}

/// A dress or coat on its hanger: closed shoulders, soft folds and a hem.
fn garment(s: &mut Spot, hook: Vec3, turn: f32, len: f32, tone: Vec3, folds: f32) {
    let rot = Quat::from_rotation_y(turn);
    s.with_surface(Mat::Cloth, tone, 28, 14, |u, v| {
        let a = u * TAU;
        let down = 1. - v;
        let shoulder = (down / 0.16).min(1.);
        let width = 0.045 + 0.215 * (shoulder * (2. - shoulder)).sqrt() + 0.035 * down;
        let depth = 0.03 + 0.035 * shoulder + 0.02 * down;
        let wave = 1. + 0.16 * down * (folds * a + 2. * down).sin();
        hook + rot * vec3(a.sin() * width, -0.085 - len * down, a.cos() * depth * wave)
    });
    let arm = rot * X * 0.21;
    for x in [-1., 1.] {
        s.rod(Mat::Wood, hook - Y * 0.045, hook - Y * 0.125 + arm * x, 0.014, NUT);
    }
    s.rod(Mat::Gold, hook - Y * 0.055, hook + Y * 0.03, 0.008, BRASS);
}

/// Open on its left half, with a mirror on the right one. Its back stands against the wall of the landing.
fn wardrobe(b: &mut Builder, foot: Vec3) {
    let mut s = spot(b, foot, 0.);
    let (cream, edge, field) = (LINEN, SAFFRON * 0.92, TEAL);
    s.bx(Mat::Wood, vec3(0., 1.36, -0.385), vec3(1.33, 1.24, 0.03), field, 0.01);
    for x in [-1.33, 0.36, 1.33] {
        s.bx(Mat::Wood, vec3(x, 1.36, 0.), vec3(0.05, 1.24, 0.4), cream, 0.012);
    }
    s.bx(Mat::Wood, vec3(0., 0.12, 0.), vec3(1.41, 0.12, 0.44), cream * 0.95, 0.02);
    s.bx(Mat::Wood, vec3(0., 0.24, 0.), vec3(1.39, 0.02, 0.425), edge, 0.008);
    for (y, w, h, c) in [(2.59, 1.38, 0.05, cream), (2.67, 1.43, 0.035, cream * 1.03), (2.73, 1.48, 0.028, edge)] {
        s.bx(Mat::Wood, vec3(0., y, 0.005), vec3(w, h, 0.42 + (w - 1.38) * 0.7), c, 0.016);
    }
    // A carved crest over the middle.
    let crown: Vec<Vec3> = (0..=14).map(|k| k as f32 / 7. - 1.).map(|t| vec3(t * 0.62, 2.77 + 0.16 * (1. - t * t), 0.36)).collect();
    s.line(Mat::Wood, &crown, 0.035, 0.035, cream, 9);
    for k in 0..5 {
        let a = PI * (0.18 + 0.16 * k as f32);
        s.line(Mat::Gold, &[vec3(0., 2.78, 0.4), vec3(a.cos() * 0.17, 2.78 + a.sin() * 0.14, 0.41)], 0.014, 0.006, BRASS, 6);
    }
    // Two drawers below the open half.
    s.bx(Mat::Wood, vec3(-0.485, 0.66, 0.), vec3(0.82, 0.02, 0.38), OAK, 0.006);
    for x in [-0.905, -0.065] {
        s.bx(Mat::Wood, vec3(x, 0.45, 0.02), vec3(0.395, 0.185, 0.37), cream, 0.01);
        s.bx(Mat::Wood, vec3(x, 0.45, 0.392), vec3(0.34, 0.135, 0.014), field * 1.1, 0.01);
        for d in [-0.17, 0.17] {
            s.turned(Mat::Gold, vec3(x + d, 0.45, 0.405), Quat::from_rotation_x(FRAC_PI_2), &[(0.007, 0.), (0.018, 0.018), (0.014, 0.03), (0., 0.034)], 9, BRASS);
        }
    }
    s.rod(Mat::Gold, vec3(-1.3, 2.36, 0.), vec3(0.33, 2.36, 0.), 0.02, BRASS);
    for (k, (tone, len)) in [(SEA, 1.05), (CREAM, 0.78), (RED, 1.24), (BLUE, 0.86), (SAFFRON, 1.1), (CLAY, 0.8)].into_iter().enumerate() {
        garment(&mut s, vec3(-1.1 + 0.25 * k as f32, 2.33, 0.), FRAC_PI_2 + 0.5 - 0.09 * (k % 3) as f32, len, tone, 5. + (k % 3) as f32);
    }
    // Shoes below the clothes, hat boxes on top.
    for (k, c) in [RED, NUT, CREAM].into_iter().enumerate() {
        for d in [0., 0.085] {
            s.soft(vec3(-1.15 + 0.4 * k as f32 + d, 0.71, 0.2), vec3(0.032, 0.028, 0.1), Quat::IDENTITY, c, 2.8);
        }
    }
    for (x, r, c) in [(-0.95, 0.2, ROSE), (-0.5, 0.16, MINT)] {
        s.lathe(Mat::Cloth, vec3(x, 2.755, -0.06), &[(0., 0.), (r, 0.), (r, 0.16), (r + 0.01, 0.16), (r + 0.01, 0.21), (0., 0.215)], 24, c);
        s.lathe(Mat::Cloth, vec3(x, 2.755, -0.06), &[(r + 0.0115, 0.165), (r + 0.0115, 0.18)], 24, CREAM);
    }
    // A mirror fills the other door.
    s.bx(Mat::Wood, vec3(0.845, 1.42, 0.385), vec3(0.43, 1.14, 0.025), cream, 0.012);
    s.bx(Mat::Gold, vec3(0.845, 1.45, 0.405), vec3(0.315, 0.98, 0.016), BRASS, 0.012);
    // Painted glass: a real reflection would show the sky in the middle of the room.
    s.bx(Mat::Cloth, vec3(0.845, 1.45, 0.418), vec3(0.285, 0.95, 0.01), vec3(0.56, 0.68, 0.70), 0.);
    glint(&mut s, vec3(0.845, 1.45, 0.43), vec2(0.285, 0.95));
    s.turned(Mat::Gold, vec3(0.465, 1.35, 0.415), Quat::from_rotation_x(FRAC_PI_2), &[(0.01, 0.), (0.022, 0.02), (0.016, 0.034), (0., 0.038)], 10, BRASS);
    s.hull(Y * 1.38, vec3(1.41, 1.38, 0.44));
}

/// Two strokes of light across painted glass of half size `h`.
pub(super) fn glint(s: &mut Spot, c: Vec3, h: Vec2) {
    for (o, w) in [(0.16, 0.05), (0.02, 0.018)] {
        let y = o * h.y * 1.4;
        let rise = h.x * 1.1;
        s.patch(Mat::Cloth, [c + vec3(-h.x, y - rise * 0.5 - w, 0.), c + vec3(h.x, y + rise * 0.5 - w, 0.), c + vec3(h.x, y + rise * 0.5 + w, 0.), c + vec3(-h.x, y - rise * 0.5 + w, 0.)], Z, vec3(0.6, 0.71, 0.72));
    }
}

fn vanity(b: &mut Builder) {
    let foot = at(17.6, 0., IN[3] - 0.22);
    let mut s = spot(b, foot, PI);
    for x in [-0.6, 0.6] {
        for z in [-0.16, 0.17] {
            s.line(Mat::Wood, &[vec3(x * 1.02, 0., z * 1.1), vec3(x * 0.99, 0.2, z), vec3(x, 0.62, z)], 0.014, 0.03, LINEN, 8);
        }
    }
    s.bx(Mat::Wood, Y * 0.68, vec3(0.64, 0.075, 0.2), LINEN, 0.012);
    s.bx(Mat::Wood, Y * 0.765, vec3(0.67, 0.016, 0.22), ROSE, 0.01);
    for x in [-0.42, 0., 0.42] {
        s.bx(Mat::Wood, vec3(x, 0.68, 0.2), vec3(0.18, 0.045, 0.01), LINEN * 1.04, 0.008);
        s.turned(Mat::Gold, vec3(x, 0.68, 0.21), Quat::from_rotation_x(FRAC_PI_2), &[(0.006, 0.), (0.015, 0.014), (0.012, 0.024), (0., 0.027)], 9, BRASS);
    }
    s.hull(Y * 0.4, vec3(0.64, 0.4, 0.21));
    // Oval mirror on two arms, and wings of small drawers.
    oval_mirror(&mut s, vec3(0., 1.2, -0.06), vec2(0.27, 0.34), BRASS);
    for x in [-0.29, 0.29] {
        s.line(Mat::Gold, &[vec3(x, 0.78, -0.07), vec3(x * 1.08, 1., -0.07), vec3(x * 1.0, 1.2, -0.06)], 0.011, 0.009, BRASS, 7);
    }
    for x in [-0.52, 0.52] {
        s.bx(Mat::Wood, vec3(x, 0.84, -0.06), vec3(0.11, 0.06, 0.12), LINEN, 0.01);
        s.turned(Mat::Gold, vec3(x, 0.84, 0.06), Quat::from_rotation_x(FRAC_PI_2), &[(0.006, 0.), (0.012, 0.012), (0., 0.02)], 8, BRASS);
    }
    for (x, r, h, c) in [(-0.3, 0.024, 0.11, ROSE), (-0.22, 0.018, 0.085, SAFFRON), (-0.34, 0.02, 0.07, MINT)] {
        s.lathe(Mat::Marble, vec3(x, 0.781, 0.04 + x * 0.1), &[(0., 0.), (r, 0.), (r * 1.1, h * 0.5), (r * 0.4, h * 0.72), (r * 0.4, h * 0.84)], 12, c);
        s.lathe(Mat::Gold, vec3(x, 0.781 + h * 0.84, 0.04 + x * 0.1), &[(r * 0.45, 0.), (r * 0.6, h * 0.12), (0., h * 0.3)], 9, BRASS);
    }
    // Brush, a saucer of rings, pearls over the edge of a box.
    s.line(Mat::Wood, &[vec3(0.06, 0.79, 0.12), vec3(0.17, 0.792, 0.1)], 0.008, 0.01, WALNUT, 7);
    s.soft(vec3(0.215, 0.795, 0.092), vec3(0.05, 0.012, 0.026), Quat::from_rotation_y(0.18), WALNUT, 3.);
    plate(&mut s, vec3(0.34, 0.781, 0.08), 0.05, CREAM, ROSE);
    for k in 0..12 {
        let a = k as f32 * 0.52;
        s.lathe(Mat::Marble, vec3(0.34 + 0.034 * a.cos(), 0.789, 0.08 + 0.026 * a.sin()), &[(0., 0.), (0.005, 0.004), (0., 0.009)], 7, CREAM);
    }
    bouquet(&mut s, vec3(0.53, 0.9, -0.06), 0.62, TEAL, [ROSE, CREAM, ROSE]);
    stool(b, foot - Z * 0.36, 0.3, LINEN, ROSE);
    for x in [-0.52, 0.52] {
        sconce(b, foot + vec3(x, 1.3, 0.22), -Z);
    }
}

/// Oval of painted glass in a gilt frame, facing +Z.
pub(super) fn oval_mirror(s: &mut Spot, c: Vec3, r: Vec2, rim: Vec3) {
    let ring: Vec<Vec3> = (0..=32).map(|k| k as f32 * TAU / 32.).map(|a| c + vec3(r.x * a.sin(), r.y * a.cos(), 0.)).collect();
    s.line(Mat::Gold, &ring, 0.019, 0.019, rim, 9);
    s.with_surface(Mat::Cloth, vec3(0.56, 0.68, 0.70), 32, 2, |u, v| {
        let a = -u * TAU;
        c + vec3(r.x * a.sin() * (1. - v), r.y * a.cos() * (1. - v), 0.006)
    });
    glint(s, c + Z * 0.012, r * vec2(0.62, 0.6));
    s.turned(Mat::Wood, c - Z * 0.004, Quat::from_rotation_x(-FRAC_PI_2), &[(r.x * 0.98, 0.), (0., 0.012)], 20, WALNUT);
}

/// Seat in the east window, with drawers below, cushions and what she reads.
fn window_seat(b: &mut Builder) {
    let foot = at(IN[1] - 0.24, 0., SEAT.at);
    let mut s = spot(b, foot, -FRAC_PI_2);
    s.bx(Mat::Wood, Y * 0.23, vec3(1.2, 0.2, 0.24), LINEN, 0.012);
    s.bx(Mat::Wood, Y * 0.03, vec3(1.18, 0.03, 0.22), SAGE * 0.8, 0.006);
    s.bx(Mat::Wood, Y * 0.445, vec3(1.25, 0.018, 0.27), OAK, 0.012);
    for x in [-0.8, 0., 0.8] {
        s.bx(Mat::Wood, vec3(x, 0.235, 0.245), vec3(0.36, 0.14, 0.01), LINEN * 1.04, 0.008);
        s.bx(Mat::Wood, vec3(x, 0.235, 0.254), vec3(0.3, 0.085, 0.008), SAGE, 0.006);
        s.turned(Mat::Gold, vec3(x, 0.235, 0.26), Quat::from_rotation_x(FRAC_PI_2), &[(0.006, 0.), (0.016, 0.016), (0.012, 0.028), (0., 0.03)], 9, BRASS);
    }
    s.soft(Y * 0.5, vec3(1.2, 0.055, 0.245), Quat::IDENTITY, SAGE, 9.);
    for (x, c, t) in [(-0.98, CLAY, 0.5), (-0.72, LINEN, 0.3), (0.98, SAFFRON, -0.5)] {
        s.soft(vec3(x, 0.71, -0.08), vec3(0.19, 0.18, 0.07), Quat::from_rotation_y(t) * Quat::from_rotation_x(-0.3) * Quat::from_rotation_z(t * 0.3), c, 3.);
    }
    open_book(&mut s, vec3(0.3, 0.553, 0.03), 0.35);
    mug(&mut s, vec3(0.62, 0.553, -0.1), 0.3, TEAL);
    // A blanket left the way she got up.
    s.with_surface(Mat::Cloth, ROSE, 16, 14, |u, v| {
        let (x, t) = (-0.45 + 0.42 * (u - 0.5) * 2., 1. - v);
        let edge = (t * 1.75).min(1.);
        let over = (t - 0.57).max(0.) / 0.43;
        vec3(x + 0.03 * (v * 8.).sin(), 0.562 + 0.012 * (u * 19. + v * 5.).sin() * (1. - over) - 0.36 * over, -0.18 + 0.455 * edge + 0.012 * (u * 23.).sin())
    });
    s.hull(Y * 0.27, vec3(1.22, 0.27, 0.25));
    curtains(b, at(IN[1] - 0.1, 2.82, SEAT.at), -X, 1.2, 2.3, 0.26, Dye::Plain(CREAM), 0.45);
}

pub(super) fn build(b: &mut Builder, h: &mut House) {
    b.area = Area::Room(5);
    let [_, e, _, n] = IN;
    let w = ACROSS + masonry::THIN;
    masonry::parquet(b, vec2(w, ALONG + 0.05), vec2(e, n), UP, vec3(0.90, 0.66, 0.45));
    for (wall, side) in [(NORTH_UP, -1.), (EAST_UP, -1.), (BATH_WALL, 1.), (LANDING_WALL, -1.)] {
        let inside = |lo: f32, hi: f32| masonry::Wall { from: wall.from.max(lo), to: wall.to.min(hi), ..wall };
        let part = if wall.n.x == 0. { inside(w, e) } else { inside(ALONG + 0.09, n) };
        part.panelling(b, side, 0.95, LINEN, LINEN * 0.96);
        part.strip(b, side, &[(part.from, part.to)], Mat::Wood, LINEN, (2.66, 0.045, 0.05));
        part.strip(b, side, &[(part.from, part.to)], Mat::Wood, ROSE, (2.59, 0.022, 0.03));
    }
    bed(b);
    wardrobe(b, at(18.75, 0., ALONG + masonry::THIN + 0.45));
    vanity(b);
    window_seat(b);
    round_rug(b, at(20.15, 0., 12.5), 0.95, &[ROSE, LINEN, CLAY, LINEN, SAGE, LINEN]);
    rug(b, at(18.5, 0., 10.72), 0., vec2(1.2, 0.5), [SAGE, TEAL, SAFFRON, LINEN]);
    // Chest of drawers between the door and the window.
    let c = at(e - 0.25, 0., 10.3);
    drawers(b, c, -FRAC_PI_2, vec3(0.56, 0.47, 0.23), 3, 2, LINEN, LINEN * 1.04);
    let mut s = spot(b, c + Y * 0.94, -FRAC_PI_2);
    s.lathe(Mat::Marble, vec3(0.34, 0., -0.02), &[(0., 0.), (0.06, 0.), (0.09, 0.06), (0.085, 0.13), (0.035, 0.22), (0.014, 0.25)], 16, CLAY);
    pile(&mut s, vec3(-0.06, 0., 0.02), 3, 17);
    s.bx(Mat::Wood, vec3(-0.36, 0.05, 0.), vec3(0.11, 0.05, 0.08), WALNUT, 0.012);
    s.bx(Mat::Gold, vec3(-0.36, 0.062, 0.081), vec3(0.014, 0.016, 0.004), BRASS, 0.002);
    let lamp_at = s.p(vec3(0.34, 0.26, -0.02));
    switched(b, h, lamp_at, [0.17, 0.095, 0.24], 1, vec3(-0.5, 0.1, -0.4));
    picture(b, at(e, 1.72, 10.02), -X, vec2(0.2, 0.26), 4, OAK);
    picture(b, at(e, 1.62, 10.66), -X, vec2(0.15, 0.15), 1, BRASS * 0.8);
    // Above the head of the bed: a woven hanging between two lamps, and photographs.
    b.scroll(at(w + 0.05, 2.5, BED.0.z), X, 1.15, 0.72, Dye::Sun(CREAM, CLAY));
    for d in [-1.18, 1.18] {
        sconce(b, at(w, 1.42, BED.0.z + d), X);
    }
    picture(b, at(w, 1.98, 14.52), X, vec2(0.2, 0.28), 2, OAK);
    // Low shelf beside the wardrobe.
    parlour::bookcase(b, at(16.68, 0., ALONG + masonry::THIN + 0.14), 0., vec3(0.38, 0.5, 0.14), 3, 77);
    let mut s = spot(b, at(16.68, 1.06, ALONG + masonry::THIN + 0.14), 0.);
    s.lathe(Mat::Gold, vec3(-0.2, 0., 0.), &[(0., 0.), (0.05, 0.), (0.012, 0.02), (0.01, 0.07)], 12, BRASS);
    s.lathe(Mat::Cloth, vec3(-0.2, 0.07, 0.), &[(0., 0.), (0.05, 0.012), (0.085, 0.085), (0.05, 0.158), (0., 0.17)], 18, BLUE);
    plant(s.b, s.f.p(vec3(0.18, 0., 0.)), 0.6, 2, CREAM, 52);
    picture(b, at(16.68, 1.95, ALONG + masonry::THIN), Z, vec2(0.26, 0.34), 5, OAK);
    // The flue of the kitchen range warms the corner by the window.
    let c = at(e - 0.14, 1.52, kitchen::RANGE_Z);
    painted(b, Mat::Plaster, c, vec3(0.16, 1.52, 0.38), DAWN, 0.012);
    b.hull_at(Frame3::at(c), vec3(0.15, 1.52, 0.38), Surface::Stone);
    picture(b, at(e - 0.3, 1.6, kitchen::RANGE_Z), -X, vec2(0.22, 0.28), 3, BRASS * 0.8);
    plant(b, at(e - 0.36, 0., 14.92), 1.55, 1, CLAY, 46);
    curtains(b, at(BALCONY_DOOR.at, 2.92, n - 0.1), -Z, 1.02, 2.88, 0.32, Dye::Plain(CREAM), 0.55);
    // Her travelling chest at the foot of the window seat, a guitar case of sorts for maps beside it.
    let mut s = spot(b, at(19.35, 0., n - 0.3), PI);
    s.bx(Mat::Wood, Y * 0.2, vec3(0.4, 0.17, 0.22), BARK, 0.016);
    s.turned(Mat::Wood, vec3(-0.394, 0.36, 0.), Quat::from_rotation_z(-FRAC_PI_2), &[(0., 0.), (0.222, 0.), (0.222, 0.788), (0., 0.788)], 20, NUT);
    for x in [-0.28, 0.28] {
        s.bx(Mat::Gold, vec3(x, 0.2, 0.), vec3(0.025, 0.175, 0.228), BRASS * 0.85, 0.006);
        s.turned(Mat::Gold, vec3(x - 0.025, 0.36, 0.), Quat::from_rotation_z(-FRAC_PI_2), &[(0.228, 0.), (0.228, 0.05)], 20, BRASS * 0.85);
    }
    s.bx(Mat::Gold, vec3(0., 0.34, 0.226), vec3(0.04, 0.05, 0.01), BRASS, 0.006);
    s.soft(vec3(0.05, 0.6, 0.), vec3(0.27, 0.04, 0.17), Quat::from_rotation_y(0.1), SAGE, 5.);
    s.hull(Y * 0.29, vec3(0.4, 0.29, 0.22));
    // Slippers, as she left them.
    let mut s = spot(b, at(19.5, 0., 11.6), 2.4);
    for (x, z, t) in [(-0.07, 0., 0.1), (0.07, 0.05, -0.25)] {
        let r = Quat::from_rotation_y(t);
        s.tilt(Mat::Cloth, vec3(x, 0.02, z), vec3(0.042, 0.014, 0.115), r, CREAM, 0.012);
        s.soft(vec3(x, 0.045, z + 0.05), vec3(0.043, 0.03, 0.065), r, ROSE, 2.6);
    }
    // The landing has a rug of its own, a plant in the light of its window, and pictures over the stair.
    b.area = Area::Highlands;
    masonry::parquet(b, vec2(STAIR[1], IN[2]), vec2(e, ALONG - 0.05), UP, vec3(0.90, 0.66, 0.45));
    plant(b, at(21.85, 0., 7.5), 1.2, 1, TEAL, 64);
    for (k, x) in [14.9f32, 16.3, 17.7, 19.1].into_iter().enumerate() {
        picture(b, vec3(x, climb(x) + 1.95, IN[2]), Z, [vec2(0.2, 0.26), vec2(0.28, 0.2)][k % 2], k + 1, [OAK, BRASS * 0.8][k % 2]);
    }
    pendant(b, vec3(17.6, rafters(7.9) - 0.1, 7.9), 0.7, 0.2, TEAL);
}
const DAWN: Vec3 = vec3(0.925, 0.800, 0.706);
