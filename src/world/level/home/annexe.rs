//! The miller's rooms, where she lives: a parlour and a kitchen open to each other, a stair along their south wall, and above them a
//! bedroom with a balcony and a bathroom under the open roof. A lobby joins them to the drying hall.
use super::*;
use furniture::*;
use masonry::*;

/// Middle of the outer walls.
pub(super) const W: f32 = 11.2;
pub(super) const E: f32 = 22.4;
pub(super) const S: f32 = 7.;
pub(super) const N: f32 = 15.6;
/// Their inner faces.
pub(super) const IN: [f32; 4] = [W + THICK, E - THICK, S + THICK, N - THICK];
/// Floor of the upper storey, the ceiling below it, and where the roof meets the long walls.
pub(super) const UP: f32 = 4.4;
pub(super) const CEIL: f32 = 4.08;
pub(super) const EAVE: f32 = 7.35;
pub(super) const RIDGE: f32 = (S + N) * 0.5;
const PITCH: f32 = 0.43;
/// Where the stair begins and ends, and its free side.
pub(super) const STAIR: [f32; 2] = [13.3, 20.];
pub(super) const RAIL: f32 = 8.47;
const TREADS: usize = 24;
/// Partitions upstairs: that along the stair and that between the bedroom and the bathroom.
pub(super) const ALONG: f32 = 8.76;
pub(super) const ACROSS: f32 = 15.94;
/// The lobby between the hall and the parlour.
pub(super) const LOBBY: [f32; 2] = [S + THICK, 9.85];

pub(super) const PINK: Vec3 = vec3(0.965, 0.773, 0.604);
/// Inside the old hall.
pub(super) const HALL: Vec3 = vec3(0.945, 0.845, 0.715);
pub(super) const CHALK: Vec3 = vec3(0.973, 0.918, 0.816);
const DAWN: Vec3 = vec3(0.925, 0.800, 0.706);
const QUARRY: Vec3 = vec3(0.93, 0.87, 0.75);

/// Mouth of the chimney over the parlour.
pub(super) const POTS: Vec3 = vec3(13.55, 11., N + THICK + 0.26);

/// Underside of the roof at a depth of `z`.
pub(super) fn rafters(z: f32) -> f32 {
    EAVE + PITCH * (0.5 * (N - S) - (z - RIDGE).abs())
}

pub(super) const HALL_DOOR: Hole = Hole::door(8.32, 0.74, 2.2, 0.5);
pub(super) const LOBBY_DOOR: Hole = Hole::door(8.47, 0.74, 2.15, 0.5);
pub(super) const TERRACE_DOOR: Hole = Hole::door(12.35, 0.86, 2.3, 0.72);
pub(super) const GARDEN_DOOR: Hole = Hole::door(17.9, 0.8, 2.2, 0.66);
pub(super) const LIBRARY_DOOR: Hole = Hole::door(18.72, 0.72, 2.05, 0.4);
pub(super) const NORTH_LIGHT: Hole = Hole::window(15.35, 0.5, 1.25, 2.35, 0.42);
pub(super) const HERBS: Hole = Hole::window(20.55, 0.82, 1.4, 2.35, 0.6);
pub(super) const SINK: Hole = Hole::window(11.9, 1., 1.4, 2.35, 0.7);
pub(super) const LOBBY_LIGHT: Hole = Hole::window(9.6, 0.52, 1.05, 2.1, 0.42);
pub(super) const BALCONY_DOOR: Hole = Hole::door(20.6, 0.82, 2.15, 0.5);
pub(super) const BATH_NORTH: Hole = Hole::window(12.25, 0.42, 1.25, 2., 0.36);
pub(super) const BATH_WEST: Hole = Hole::window(12.5, 0.86, 1.02, 1.95, 0.6);
pub(super) const BATH_SMALL: Hole = Hole::window(8.9, 0.4, 1.3, 2., 0.34);
/// Between her chest of drawers and the chimney of the kitchen.
pub(super) const SEAT: Hole = Hole::window(12.34, 0.91, 0.56, 1.85, 0.72);
pub(super) const LANDING: Hole = Hole::window(7.98, 0.4, 0.95, 1.95, 0.34);
pub(super) const BED_DOOR: Hole = Hole::door(21.05, 0.66, 2.1, 0.34);
pub(super) const BATH_DOOR: Hole = Hole::door(9.72, 0.62, 2.1, 0.34);

const fn wall<'a>(n: Vec3, plane: f32, ends: [f32; 2], base: f32, top: &'a [(f32, f32)], holes: &'a [Hole], tint: [Vec3; 2]) -> Wall<'a> {
    Wall { n, plane, from: ends[0], to: ends[1], base, top, half: THICK, holes, tint }
}
const LONG: [f32; 2] = [W - THICK, E + THICK];
const DEEP: [f32; 2] = [S + THICK, N - THICK];
const GABLE: &[(f32, f32)] = &[(S + THICK, EAVE - UP + 0.17), (RIDGE, EAVE - UP + PITCH * 4.3 + 0.05), (N - THICK, EAVE - UP + 0.17)];

pub(super) const NORTH: Wall = wall(Z, N, LONG, 0., &[(0., UP)], &[NORTH_LIGHT, GARDEN_DOOR, HERBS], [PINK, CHALK]);
pub(super) const EAST: Wall = wall(X, E, DEEP, 0., &[(0., UP)], &[SINK], [PINK, CHALK]);
pub(super) const WEST: Wall = wall(NEG_X, W, DEEP, 0., &[(0., UP)], &[LOBBY_DOOR, TERRACE_DOOR], [PINK, CHALK]);
/// Shared with the library, whose low roof leans against it.
pub(super) const SOUTH: Wall = wall(NEG_Z, S, LONG, 0., &[(0., UP)], &[LIBRARY_DOOR], [WALL, CHALK]);
pub(super) const NORTH_UP: Wall = wall(Z, N, LONG, UP, &[(0., EAVE - UP + 0.14)], &[BATH_NORTH, BALCONY_DOOR], [PINK, DAWN]);
pub(super) const EAST_UP: Wall = wall(X, E, DEEP, UP, GABLE, &[LANDING, SEAT], [PINK, DAWN]);
pub(super) const WEST_UP: Wall = wall(NEG_X, W, DEEP, UP, GABLE, &[BATH_SMALL, BATH_WEST], [PINK, CHALK]);
pub(super) const SOUTH_UP: Wall = wall(NEG_Z, S, LONG, UP, &[(0., EAVE - UP + 0.14)], &[], [PINK, CHALK]);
const NEG_X: Vec3 = Vec3::NEG_X;
const NEG_Z: Vec3 = Vec3::NEG_Z;
/// Her bedroom is behind it.
pub(super) const LANDING_WALL: Wall = Wall {
    half: THIN,
    ..wall(NEG_Z, ALONG, [14.69, E - THICK], UP, &[(0., EAVE + PITCH * (ALONG - S) - UP + 0.05)], &[BED_DOOR], [CHALK, DAWN])
};
const BATH_TOP: &[(f32, f32)] = &[(ALONG + THIN, EAVE - UP + PITCH * (ALONG + THIN - S) + 0.05), (RIDGE, EAVE - UP + PITCH * 4.3 + 0.05), (N - THICK, EAVE - UP + 0.17)];
pub(super) const BATH_WALL: Wall = Wall { half: THIN, ..wall(X, ACROSS, [ALONG + THIN, N - THICK], UP, BATH_TOP, &[BATH_DOOR], [DAWN, CHALK]) };
/// Closes the bathroom towards the stairwell.
pub(super) const NOOK_WALL: Wall = Wall { half: THIN, ..wall(X, 14.6, [S + THICK, ALONG + THIN], UP, &[(7.275, EAVE - UP + 0.17), (ALONG + THIN, EAVE - UP + 0.85)], &[], [CHALK, CHALK]) };
pub(super) const LOBBY_NORTH: Wall = Wall { half: 0.2, ..wall(Z, LOBBY[1], [8.275, W - THICK], 0., &[(0., 3.62)], &[LOBBY_LIGHT], [WALL, CHALK]) };

/// East wall of the hall: the arch of the library and, at its northern end, the door to the lobby.
pub(super) const HALL_EAST: Wall = wall(X, 8., [-9.725, 9.725], 0., &[(0., 8.975)], &[Hole::door(0., 2.259, 3.077, 2.259), HALL_DOOR], [WALL, HALL]);
/// North wall of the library as far as the new house; the lobby is behind it.
pub(super) const LIBRARY_NORTH: Wall = wall(Z, S, [8.275, W - THICK], 0., &[(0., 5.92)], &[], [CHALK, WALL]);

#[cfg(test)]
pub(super) const ALL: &[Wall] =
    &[NORTH, EAST, WEST, SOUTH, NORTH_UP, EAST_UP, WEST_UP, SOUTH_UP, LANDING_WALL, BATH_WALL, LOBBY_NORTH, HALL_EAST];

/// Height of the stair at `x`.
pub(super) fn climb(x: f32) -> f32 {
    UP * ((x - STAIR[0]) / (STAIR[1] - STAIR[0])).clamp(0., 1.)
}

/// Boards on joists: what she walks on, a slab below it and the pattern on top of that comes from the rooms.
fn storey(b: &mut Builder, lo: Vec2, hi: Vec2, y: f32, deep: f32, tone: Vec3) {
    let (c, h) = ((lo + hi) * 0.5, (hi - lo) * 0.5);
    painted(b, Mat::Wood, vec3(c.x, y - deep * 0.5 - 0.02, c.y), vec3(h.x, deep * 0.5, h.y), tone, 0.);
    b.hull(vec3(lo.x, y - deep, lo.y), vec3(hi.x, y, hi.y), Surface::Wood);
}

fn floors(b: &mut Builder) {
    let [w, e, s, n] = IN;
    // They run on below the walls, so that no lawn shows in a doorway.
    storey(b, vec2(8., S), vec2(w, LOBBY[1] - 0.2), 0., 0.3, BARK);
    storey(b, vec2(w, S), vec2(e, N + THICK), 0., 0.3, BARK);
    storey(b, vec2(W - THICK, LOBBY[1] - 0.2), vec2(w, N + THICK), 0., 0.3, BARK);
    painted(b, Mat::Wood, vec3(LIBRARY_DOOR.at, 0.006, 7.1375), vec3(LIBRARY_DOOR.r, 0.012, 0.145), NUT, 0.005);
    painted(b, Mat::Marble, NORTH.p(GARDEN_DOOR.at, 0., 0.), NORTH.half(GARDEN_DOOR.r, 0.014, THICK + 0.02), QUARRY, 0.006);
    // Upstairs, around the stairwell.
    storey(b, vec2(w, RAIL + 0.04), vec2(e, n), UP, 0.16, OAK);
    storey(b, vec2(w, s), vec2(14.69, RAIL + 0.04), UP, 0.16, OAK);
    storey(b, vec2(STAIR[1], s), vec2(e, RAIL + 0.04), UP, 0.16, OAK);
    // Joists run from the walls to a main beam in the middle, and that one rests on a post by the stair and on a corbel.
    for k in 0..11 {
        let z = 8.62 + 0.655 * k as f32;
        for (a, c) in [(w, 16.25), (16.55, e)] {
            painted(b, Mat::Wood, vec3((a + c) * 0.5, CEIL + 0.07, z), vec3((c - a) * 0.5, 0.085, 0.05), NUT, 0.012);
        }
    }
    painted(b, Mat::Wood, vec3(16.4, CEIL - 0.05, (RAIL + n) * 0.5), vec3(0.15, 0.19, (n - RAIL) * 0.5), BARK, 0.022);
    b.hull(vec3(16.25, CEIL - 0.24, RAIL), vec3(16.55, CEIL + 0.1, n), Surface::Wood);
    // Trimmer along the stairwell.
    painted(b, Mat::Wood, vec3((w + e) * 0.5, CEIL + 0.02, RAIL + 0.1), vec3((e - w) * 0.5, 0.13, 0.075), BARK, 0.016);
    b.hull(vec3(w, CEIL - 0.11, RAIL + 0.025), vec3(e, UP - 0.16, RAIL + 0.175), Surface::Wood);
    let post = vec3(16.4, 0., RAIL + 0.1);
    block(b, Mat::Wood, post + Y * 1.94, vec3(0.095, 1.94, 0.095), BARK);
    block(b, Mat::Marble, post + Y * 0.14, vec3(0.135, 0.15, 0.135), LIME);
    for d in [X, -X, Z] {
        let (a, c) = (post + Y * 3.1 + d * 0.06, post + Y * 3.86 + d * 0.74);
        girder(b, a, c, 0.05, 0.06, Mat::Wood, NUT);
        b.hull_at(Frame3 { at: (a + c) * 0.5, rot: Quat::from_rotation_arc(Y, (c - a).normalize()) }, vec3(0.055, a.distance(c) * 0.5, 0.055), Surface::Wood);
    }
    for (y, d, h) in [(3.72, 0.16, 0.1), (3.58, 0.1, 0.07)] {
        trim(b, Mat::Wood, vec3(16.4, y, n - d), vec3(0.13, h, d), NUT);
    }
}

fn stair(b: &mut Builder) {
    let [x0, x1] = STAIR;
    let (going, rise) = ((x1 - x0) / TREADS as f32, UP / TREADS as f32);
    let (z0, z1) = (IN[2], RAIL - 0.02);
    let (mid, wide) = ((z0 + z1) * 0.5, (z1 - z0) * 0.5);
    for k in 0..TREADS {
        let (x, y) = (x0 + going * k as f32, rise * (k + 1) as f32);
        painted(b, Mat::Wood, vec3(x + going * 0.5 - 0.012, y - 0.02, mid), vec3(going * 0.5 + 0.014, 0.02, wide), OAK * (0.94 + 0.08 * terrain::hash(k as i32, 3, 9)), 0.012);
        painted(b, Mat::Wood, vec3(x + 0.014, y - 0.04 - (rise - 0.04) * 0.5, mid), vec3(0.01, (rise - 0.04) * 0.5, wide), LINEN, 0.);
        // A runner held by rods.
        painted(b, Mat::Cloth, vec3(x + going * 0.5 - 0.014, y + 0.005, mid), vec3(going * 0.5 + 0.018, 0.007, 0.34), TEAL, 0.005);
        painted(b, Mat::Cloth, vec3(x - 0.0045, y - rise * 0.5 - 0.005, mid), vec3(0.007, rise * 0.5, 0.34), TEAL * 0.92, 0.004);
        for s in [-1., 1.] {
            painted(b, Mat::Cloth, vec3(x + going * 0.5 - 0.014, y + 0.0095, mid + s * 0.285), vec3(going * 0.5 + 0.02, 0.006, 0.02), SAFFRON, 0.);
        }
        rod(b, Mat::Gold, vec3(x + 0.004, y - rise + 0.016, mid - 0.38), vec3(x + 0.004, y - rise + 0.016, mid + 0.38), 0.008, BRASS);
    }
    // Strings on both sides and boards below.
    let tilt = Quat::from_rotation_z((UP / (x1 - x0)).atan());
    let run = vec2(x1 - x0, UP).length() * 0.5;
    let c = vec3((x0 + x1) * 0.5, UP * 0.5, 0.);
    angled(b, Mat::Wood, c + vec3(0.05, -0.085, z1 - 0.012), vec3(run - 0.1, 0.165, 0.028), tilt, WALNUT, 0.012);
    angled(b, Mat::Wood, c + vec3(0.05, 0.02, z0 + 0.014), vec3(run - 0.1, 0.24, 0.02), tilt, LINEN, 0.01);
    angled(b, Mat::Wood, c + vec3(0.13, -0.2, mid), vec3(run - 0.22, 0.02, wide - 0.02), tilt, LINEN, 0.);
    // She walks on a ramp; only her feet know the treads.
    let up = vec3(-UP, x1 - x0, 0.).normalize();
    b.hull_at(Frame3 { at: c - X * (going * 0.5) - up * 0.11 + Z * mid, rot: tilt }, vec3(run, 0.11, wide), Surface::Wood);
    b.hull(vec3(x1 - going * 0.5, UP - 0.16, z0), vec3(x1, UP, z1), Surface::Wood);
    b.level.flights.push(super::super::build::Flight { x: (z0, z1), from: vec2(x0, 0.), to: vec2(x1, UP), steps: TREADS, along_x: true });
    let foot = vec3(x0 + 0.06, 0.05, RAIL);
    balustrade(b, foot, vec3(x1 - 0.02, UP + 0.02, RAIL), [true, true], WALNUT, LINEN);
    // Cupboard below the lower half: framed panels that follow the slope.
    let (a, e) = (x0 + 0.5, 16.3);
    let under = |x: f32| climb(x) - 0.33;
    let z = z1 - 0.05;
    let mut g = Buf { tint: LINEN * 0.96, ..Default::default() };
    for (q, n) in [
        ([vec3(a, 0., z), vec3(e, 0., z), vec3(e, under(e), z), vec3(a, under(a), z)], Z),
        ([vec3(e, 0., z0), vec3(e, 0., z), vec3(e, under(e), z), vec3(e, under(e), z0)], X),
    ] {
        g.quad(q, n, q.map(|p| super::super::shapes::box_uv(p, n, 4.)), [0.9, 0.9, 1., 1.]);
    }
    cast(b, Mat::Wood, vec3(a, 0., z), &g);
    painted(b, Mat::Wood, vec3((a + e) * 0.5, 0.08, z + 0.012), vec3((e - a) * 0.5, 0.08, 0.016), TEAL, 0.008);
    let n = 4;
    for k in 0..=n {
        let x = a + (e - a) * k as f32 / n as f32;
        let (x, h) = (x.clamp(a + 0.04, e - 0.04), under(x.clamp(a + 0.04, e - 0.04)));
        painted(b, Mat::Wood, vec3(x, h * 0.5, z + 0.012), vec3(0.04, h * 0.5, 0.02), TEAL, 0.008);
        if k == n {
            break;
        }
        let (l, r) = (a + (e - a) * k as f32 / n as f32 + 0.1, a + (e - a) * (k + 1) as f32 / n as f32 - 0.1);
        let g = b.buf(Mat::Wood, vec3(l, 0., z));
        g.tint = SAGE * 1.15;
        let q = [vec3(l, 0.24, z + 0.014), vec3(r, 0.24, z + 0.014), vec3(r, under(r) - 0.13, z + 0.014), vec3(l, under(l) - 0.13, z + 0.014)];
        if q[3].y > q[0].y + 0.04 {
            g.quad(q, Z, q.map(|p| super::super::shapes::box_uv(p, Z, 4.)), [1.; 4]);
        }
        g.tint = Vec3::ONE;
        if k > 0 {
            stud(b, vec3(l + 0.03, 0.3 + 0.2 * k as f32, z + 0.02), Z, 0.018);
        }
    }
    let len = vec2(e - a, under(e) - under(a)).length() * 0.5;
    angled(b, Mat::Wood, vec3((a + e) * 0.5, (under(a) + under(e)) * 0.5 - 0.03, z + 0.012), vec3(len, 0.035, 0.018), tilt, TEAL, 0.008);
}

/// Courses of tiles on a slope from the ridge `a` to the eave `c`, half as long as `half` along the ridge. Each one lies on the next.
pub(super) fn tiles(b: &mut Builder, a: Vec3, c: Vec3, along: Vec3, half: f32, seed: i32) {
    let down = (c - a).normalize();
    let up = along.cross(down) * along.cross(down).y.signum();
    let long = a.distance(c);
    let n = (long / 0.46).round() as usize;
    let each = long / n as f32;
    let rot = Quat::from_mat3(&glam::Mat3::from_cols(along, up, along.cross(up)));
    let sign = rot * Z;
    let lean = Quat::from_axis_angle(along, 0.055 * if sign.dot(down) > 0. { 1. } else { -1. });
    for k in 0..n {
        let tone = vec3(1., 0.839, 0.685) * (0.9 + 0.12 * terrain::hash(seed, k as i32, 4));
        let m = a + down * (each * (k as f32 + 0.5)) + up * 0.052;
        angled(b, Mat::Tiles, m, vec3(half, 0.032, each * 0.5 + 0.055), lean * rot, tone, 0.02);
    }
}

fn roof(b: &mut Builder) {
    const OUT: f32 = 0.78;
    let (x0, x1) = (W - THICK - OUT, E + THICK + OUT);
    let (mx, hx) = ((x0 + x1) * 0.5, (x1 - x0) * 0.5);
    let top = rafters(RIDGE);
    for s in [-1.0f32, 1.] {
        let eave = vec3(mx, EAVE - PITCH * OUT, RIDGE + s * (4.3 + OUT));
        let peak = vec3(mx, top, RIDGE);
        let rot = Quat::from_rotation_x(s * PITCH.atan());
        let n = rot * Y;
        let (c, run) = ((eave + peak) * 0.5, eave.distance(peak) * 0.5);
        // Boards, then battens, then tiles.
        angled(b, Mat::Wood, c + n * 0.08, vec3(hx - 0.06, 0.06, run + 0.015), rot, vec3(0.86, 0.66, 0.47), 0.);
        b.hull_at(Frame3 { at: c + n * 0.13, rot }, vec3(hx - 0.03, 0.12, run + 0.04), Surface::Wood);
        angled(b, Mat::Wood, c + n * 0.17, vec3(hx, 0.05, run + 0.03), rot, BARK, 0.01);
        tiles(b, peak + n * 0.2, eave + n * 0.2 + (eave - peak).normalize() * 0.1, X, hx + 0.07, 91 + s as i32);
        // Rafters show inside and as brackets under the eave.
        for k in 0..=12 {
            // Where two of them meet at the ridge, neither lies in the plane of the other.
            let x = W + 0.38 + (E - W - 0.76) * k as f32 / 12. + s * 0.003;
            let p = (c - n * 0.045).with_x(x);
            angled(b, Mat::Wood, p, vec3(0.05, 0.075, run), rot, NUT, 0.012);
        }
        for t in [0.3, 0.68] {
            let p = peak.lerp(eave, t) - n * 0.16;
            painted(b, Mat::Wood, p, vec3(E - W - 0.5, 0., 0.) * 0.5 + vec3(0., 0.075, 0.07), BARK, 0.014);
        }
        // Gutter on iron hooks and its pipe.
        let g = eave + Y * 0.06 + Z * (s * 0.14);
        let line: Vec<Vec3> = [x0 + 0.1, x1 - 0.1].into_iter().map(|x| g.with_x(x)).collect();
        let m = b.buf(Mat::Gold, g);
        m.tint = COPPER * 0.8;
        m.tube(&line, 0.075, 0.075, 9);
        m.tint = Vec3::ONE;
        if s > 0. {
            for x in [W - THICK - 0.16, E + THICK + 0.16] {
                let z = N + THICK - 0.06;
                let m = b.buf(Mat::Gold, g);
                m.tint = COPPER * 0.8;
                m.tube(&[vec3(x, g.y, g.z), vec3(x, g.y - 0.22, z + 0.32), vec3(x, g.y - 0.62, z), vec3(x, 0.3, z), vec3(x + 0.04, 0.12, z + 0.16)], 0.05, 0.05, 8);
                m.tint = Vec3::ONE;
                for y in [1.1, 3.1, 5.6] {
                    hoop(b, vec3(x, y, z), Y, 0.062, 0.012, Mat::Trim, INK);
                }
            }
        }
        // Barge boards with a carved lower edge.
        for (x, d) in [(x0, -1.), (x1, 1.)] {
            let p = (c + n * 0.05).with_x(x + d * 0.03 + s * 0.003);
            angled(b, Mat::Wood, p, vec3(0.04, 0.15, run + 0.05), rot, SEA, 0.016);
            angled(b, Mat::Wood, p - n * 0.17 + X * d * 0.02, vec3(0.035, 0.035, run), rot, CREAM, 0.012);
            for k in 0..14 {
                let t = (k as f32 + 0.5) / 14.;
                let q = peak.lerp(eave, t).with_x(x + d * 0.03) - n * 0.14;
                let g = b.buf(Mat::Wood, q);
                g.tint = SEA;
                g.cylinder(Frame3 { at: q - X * 0.03, rot: Quat::from_rotation_z(-FRAC_PI_2) }, 0.085, 0.085, 0.06, 12);
                g.tint = Vec3::ONE;
            }
        }
    }
    let p = vec3(mx, top + 0.26, RIDGE);
    for k in 0..26 {
        let x = x0 + (x1 - x0) * (k as f32 + 0.5) / 26.;
        let g = b.buf(Mat::Tiles, p);
        g.tint = vec3(1., 0.84, 0.69) * (0.9 + 0.12 * terrain::hash(k, 5, 5));
        g.lathe(Frame3 { at: p.with_x(x - 0.24), rot: Quat::from_rotation_z(-FRAC_PI_2) }, &[(0., 0.), (0.15, 0.), (0.125, 0.5), (0., 0.5)], 12, false);
        g.tint = Vec3::ONE;
    }
    // Trusses: tie beam, king post and struts.
    for x in [13.55, 18.95] {
        let y = EAVE - 0.06;
        let c = vec3(x, y, RIDGE);
        painted(b, Mat::Wood, c, vec3(0.085, 0.105, 4.03), BARK, 0.018);
        b.hull_at(Frame3::at(c), vec3(0.085, 0.105, 4.03), Surface::Wood);
        painted(b, Mat::Wood, vec3(x, (y + top) * 0.5, RIDGE), vec3(0.075, (top - y) * 0.5, 0.075), BARK, 0.014);
        for s in [-1., 1.] {
            girder(b, c + vec3(0., 0.16, s * 0.1), vec3(x, rafters(RIDGE + s * 1.9) - 0.1, RIDGE + s * 1.9), 0.05, 0.055, Mat::Wood, NUT);
            // Knees on stone corbels.
            girder(b, c + vec3(0., -0.06, s * 3.3), c + vec3(0., -0.66, s * 3.93), 0.05, 0.055, Mat::Wood, NUT);
            trim(b, Mat::Marble, c + vec3(0., -0.76, s * 3.93), vec3(0.1, 0.09, 0.1), LIME);
        }
        for s in [-1., 1.] {
            trim(b, Mat::Trim, c + X * (s * 0.088), vec3(0.008, 0.07, 0.19), INK);
            for z in [-0.13, 0.13] {
                stud(b, c + vec3(s * 0.098, 0., z), X * s, 0.02);
            }
        }
    }
}

/// Chimney breast outside with shoulders, and its stack above the roof.
fn stack(b: &mut Builder, foot: Vec3, n: Vec3, shoulder: f32, top: f32) {
    let side = Y.cross(n).abs();
    let ext = |w: f32, h: f32, d: f32| side * w + Y * h + n.abs() * d;
    block(b, Mat::Stone, foot + Y * shoulder * 0.5 + n * 0.26, ext(0.82, shoulder * 0.5, 0.3), QUARRY);
    for k in 0..4 {
        let t = k as f32 / 4.;
        trim(b, Mat::Stone, foot + Y * (shoulder + 0.07 + 0.14 * k as f32) + n * 0.26, ext(0.84 - 0.34 * t, 0.075, 0.31 - 0.02 * t), QUARRY * (1. - 0.03 * k as f32));
    }
    let mid = (shoulder + top) * 0.5;
    block(b, Mat::Stone, foot + Y * mid + n * 0.26, ext(0.46, (top - shoulder) * 0.5, 0.28), QUARRY);
    for (dy, w, tone) in [(-0.34, 0.53, RED), (-0.12, 0.6, LIME), (0.06, 0.54, WALL)] {
        trim(b, Mat::Stone, foot + Y * (top + dy) + n * 0.26, ext(w, 0.085, w - 0.17), tone);
    }
    for s in [-1., 1.] {
        turn(b, Mat::Plaster, CLAY, foot + n * 0.26 + side * (0.22 * s) + Y * (top + 0.12), &[(0.16, 0.), (0.13, 0.42), (0.165, 0.45), (0.165, 0.54), (0.1, 0.54), (0.09, 0.2)], 14);
    }
}

/// Dressed stones at a corner, longer and shorter in turn.
fn quoins(b: &mut Builder, x: f32, z: f32, dx: f32, dz: f32, h: f32) {
    let n = (h / 0.36) as usize;
    for k in 0..n {
        let (a, c) = if k % 2 == 0 { (0.3, 0.19) } else { (0.19, 0.3) };
        let p = vec3(x - dx * (a - 0.035), 0.56 + 0.36 * (k as f32 + 0.5), z - dz * (c - 0.035));
        trim(b, Mat::Marble, p, vec3(a, 0.168, c), LIME * (0.93 + 0.08 * terrain::hash(k as i32, 8, x as i32)));
    }
}

fn facade(b: &mut Builder) {
    let (x0, x1, z1) = (W - THICK, E + THICK, N + THICK);
    for w in [NORTH, EAST, WEST] {
        let side = [(w.from, w.to)];
        let doors = w.free(0.2, 0.2);
        let parts = if std::ptr::eq(w.holes, WEST.holes) { vec![(LOBBY[1] + 0.2, TERRACE_DOOR.at - TERRACE_DOOR.r - 0.2), doors[doors.len() - 1]] } else { doors };
        // Round the corners none of them ends in the plane of the next wall. That in the west vanishes in the roof of the lobby.
        let over = |e: f32| match (w.n.z == 0., e == w.from, e == w.to) {
            (true, true, _) => if w.n.x > 0. { S - THICK + 0.01 } else { 9. },
            (true, _, true) => z1 - 0.01,
            (false, true, _) => e - 0.055,
            (false, _, true) => e + 0.055,
            _ => e,
        };
        let parts: Vec<_> = parts.into_iter().map(|(a, c)| (over(a), over(c))).collect();
        let side = side.map(|(a, c)| (over(a), over(c)));
        w.strip(b, 1., &parts, Mat::Stone, QUARRY, (0.24, 0.3, 0.07));
        w.strip(b, 1., &parts, Mat::Marble, LIME, (0.56, 0.035, 0.1));
        // String course between the storeys.
        w.strip(b, 1., &side, Mat::Marble, LIME, (UP - 0.16, 0.05, 0.085));
        w.strip(b, 1., &side, Mat::Marble, CLAY, (UP - 0.27, 0.06, 0.05));
    }
    // The part of the south wall that the library leaves free.
    wall(Z, S, [20.28, x1], 0., &[(0., UP)], &[], [PINK, PINK]).coat(b);
    for (mat, tone, place) in [(Mat::Stone, QUARRY, (0.24, 0.3, 0.07)), (Mat::Marble, LIME, (0.56, 0.035, 0.1)), (Mat::Marble, LIME, (UP - 0.16, 0.05, 0.085)), (Mat::Marble, CLAY, (UP - 0.27, 0.06, 0.05))] {
        SOUTH.strip(b, 1., &[(20.28, x1 + 0.055)], mat, tone, place);
    }
    NORTH_UP.strip(b, 1., &NORTH_UP.free(2.5, 0.02), Mat::Marble, LIME, (EAVE - UP - 0.34, 0.05, 0.07));
    for (x, dx) in [(x0, -1.), (x1, 1.)] {
        quoins(b, x, z1, dx, 1., 6.6);
    }
    quoins(b, x1, S - THICK, 1., -1., 6.6);
    stack(b, vec3(13.55, 0., N + THICK), Z, 5.1, 10.25);
    stack(b, vec3(E + THICK, 0., 14.35), X, 5.1, 10.1);
}

fn windows(b: &mut Builder) {
    for (w, h) in [(NORTH, NORTH_LIGHT), (NORTH, HERBS), (EAST, SINK), (NORTH_UP, BATH_NORTH), (EAST_UP, LANDING), (EAST_UP, SEAT), (WEST_UP, BATH_WEST), (WEST_UP, BATH_SMALL), (LOBBY_NORTH, LOBBY_LIGHT)] {
        w.window(b, &h, SEA, LINEN, LIME);
    }
    for (w, h) in [(WEST, TERRACE_DOOR), (NORTH, GARDEN_DOOR), (NORTH_UP, BALCONY_DOOR)] {
        w.casing(b, &h, 1., Mat::Marble, LIME, 0.2, 0.07);
        w.casing(b, &h, -1., Mat::Wood, LINEN, 0.13, 0.05);
    }
    for (w, h, front, back) in [
        (WEST, LOBBY_DOOR, LINEN, LINEN),
        (SOUTH, LIBRARY_DOOR, NUT, LINEN),
        (LANDING_WALL, BED_DOOR, LINEN, LINEN),
        (BATH_WALL, BATH_DOOR, LINEN, LINEN),
        (HALL_EAST, HALL_DOOR, LINEN, NUT),
    ] {
        w.casing(b, &h, 1., Mat::Wood, front, 0.13, 0.05);
        w.casing(b, &h, -1., Mat::Wood, back, 0.13, 0.05);
    }
    // Shutters fold back on the facade, where no chimney, door or corner is in their way.
    for (w, h) in [(WEST_UP, BATH_WEST)] {
        let half = h.r * 0.5 - 0.01;
        for s in [-1., 1.] {
            let c = w.p(h.at + s * (h.r + 0.24 + half), (h.sill + h.spring) * 0.5 + 0.08, THICK + 0.045);
            let tall = (h.spring - h.sill) * 0.5 + 0.12;
            painted(b, Mat::Wood, c, w.half(half - 0.006, tall - 0.006, 0.018), PINE, 0.006);
            for x in [-1., 1.] {
                painted(b, Mat::Wood, c + w.along() * (x * (half - 0.035)) + w.n * 0.014, w.half(0.035, tall, 0.018), SEA, 0.008);
            }
            for y in [-1., 0., 1.] {
                painted(b, Mat::Wood, c + Y * (y * (tall - 0.043)) + w.n * 0.014, w.half(half - 0.07, 0.04, 0.017), SEA, 0.008);
            }
            let n = (tall * 2. / 0.075) as i32;
            for k in 1..n {
                let y = -tall + 2. * tall * k as f32 / n as f32;
                if y.abs() > 0.05 && y.abs() < tall - 0.09 {
                    let lean = Quat::from_rotation_arc(Y, (Y + w.n * 0.5).normalize());
                    angled(b, Mat::Wood, c + Y * y + w.n * 0.014, w.half(half - 0.07, 0.006, 0.026), lean, SEA * 1.12, 0.);
                }
            }
            b.hull_at(Frame3::at(c), w.half(half, tall, 0.03), Surface::Wood);
        }
    }
}

/// Leaves of the doors, all of them open and out of the way. The lobby has none: it is open to the hall and to the parlour.
fn leaves(b: &mut Builder) {
    b.area = Area::Room(5);
    leaf(b, vec3(BED_DOOR.at + BED_DOOR.r - 0.03, UP, ALONG + THIN + 0.02), -FRAC_PI_2 + 0.1, 1.24, 2.38, LINEN, false);
    b.area = Area::Room(6);
    leaf(b, vec3(ACROSS - THIN - 0.02, UP, BATH_DOOR.at - BATH_DOOR.r + 0.03), PI + 0.06, 1.16, 2.38, LINEN, false);
    b.area = Area::Highlands;
    for (w, h, lean) in [(NORTH_UP, BALCONY_DOOR, 0.16), (WEST, TERRACE_DOOR, 0.16)] {
        for s in [-1., 1.] {
            let yaw = if w.n.x.abs() > 0.5 { -FRAC_PI_2 * s } else { FRAC_PI_2 * (1. - s) };
            // They lean out from the facade a little.
            let out = (Quat::from_rotation_y(yaw) * X).cross(w.n).y.signum();
            leaf(b, w.p(h.at + s * (h.r + 0.02), 0., THICK + 0.1), yaw + out * lean, h.r - 0.02, h.spring + 0.1, SEA, true);
        }
    }
}

/// Small lantern on a bracket beside a door.
fn lantern(b: &mut Builder, at: Vec3, n: Vec3) {
    let mut s = spot(b, at, dir_yaw(n));
    s.bx(Mat::Trim, vec3(0., 0.1, 0.012), vec3(0.04, 0.13, 0.014), INK, 0.01);
    s.line(Mat::Trim, &[vec3(0., 0.02, 0.02), vec3(0., 0.16, 0.12), vec3(0., 0.17, 0.22), vec3(0., 0.1, 0.26)], 0.012, 0.01, INK, 7);
    s.lathe(Mat::Trim, vec3(0., -0.02, 0.26), &[(0.1, 0.), (0.075, 0.05), (0.02, 0.11), (0., 0.13)], 6, INK);
    s.lathe(Mat::Ember, vec3(0., -0.2, 0.26), &[(0.05, 0.), (0.07, 0.18)], 6, CREAM);
    s.lathe(Mat::Trim, vec3(0., -0.23, 0.26), &[(0., 0.), (0.06, 0.01), (0.055, 0.035)], 6, INK);
    for k in 0..6 {
        let d = yaw_dir(k as f32 * TAU / 6.);
        s.rod(Mat::Trim, vec3(0., -0.2, 0.26) + d * 0.056, vec3(0., -0.02, 0.26) + d * 0.078, 0.005, INK);
    }
    s.light(vec3(0., -0.28, 0.4), vec3(1.5, 0.93, 0.43), 3.6);
}

fn balcony(b: &mut Builder) {
    let (x0, x1, z0, z1) = (17.2, 22.5, N + THICK, 17.35);
    let (c, h) = (vec3((x0 + x1) * 0.5, 0., (z0 + z1) * 0.5), vec3((x1 - x0) * 0.5, 0., (z1 - z0) * 0.5));
    painted(b, Mat::Wood, c + Y * (UP - 0.13), h.with_y(0.045), BARK, 0.);
    b.hull(vec3(x0, UP - 0.22, z0), vec3(x1, UP - 0.02, z1), Surface::Wood);
    let n = 11;
    for k in 0..n {
        let w = (z1 - z0) / n as f32;
        let z = z0 + w * (k as f32 + 0.5);
        painted(b, Mat::Wood, vec3(c.x, UP - 0.045, z), vec3(h.x + 0.04, 0.025, w * 0.5 - 0.005), OAK * (0.86 + 0.12 * terrain::hash(k, 2, 6)), 0.008);
    }
    for (p, e) in [(vec3(c.x, UP - 0.14, z1), vec3(h.x + 0.06, 0.1, 0.04)), (vec3(x0, UP - 0.14, c.z), vec3(0.04, 0.1, h.z + 0.02)), (vec3(x1, UP - 0.14, c.z), vec3(0.04, 0.1, h.z + 0.02))] {
        trim(b, Mat::Wood, p, e, SEA);
    }
    // They miss the keystone of the window below and the stones of the corner.
    for x in [17.4, 18.95, 20.55, 21.95] {
        painted(b, Mat::Wood, vec3(x, UP - 0.28, c.z), vec3(0.07, 0.07, h.z - 0.02), BARK, 0.012);
        // Curved brackets on stone corbels.
        let arc: Vec<Vec3> = (0..=8).map(|i| FRAC_PI_2 * i as f32 / 8.).map(|a| vec3(x, UP - 0.96 + 0.64 * a.sin(), z0 + 0.06 + 1.1 * (1. - a.cos()))).collect();
        let g = b.buf(Mat::Wood, arc[0]);
        g.tint = BARK;
        g.tube(&arc, 0.055, 0.055, 7);
        g.tint = Vec3::ONE;
        trim(b, Mat::Marble, vec3(x, UP - 1., z0 + 0.07), vec3(0.09, 0.1, 0.09), LIME);
    }
    let y = UP - 0.02;
    let (a, c2, d, e) = (vec3(x0 + 0.06, y, z0 + 0.06), vec3(x0 + 0.06, y, z1 - 0.06), vec3(x1 - 0.06, y, z1 - 0.06), vec3(x1 - 0.06, y, z0 + 0.06));
    balustrade(b, a, c2, [false, true], SEA, CREAM);
    balustrade(b, c2, d, [false, true], SEA, CREAM);
    balustrade(b, d, e, [false, false], SEA, CREAM);
    // Geraniums on the rail.
    for (k, x) in [18.1, 19.6, 21.2].into_iter().enumerate() {
        let p = vec3(x, UP + 0.72, z1 + 0.1);
        trim(b, Mat::Wood, p, vec3(0.42, 0.1, 0.1), CLAY);
        for i in 0..4 {
            let q = p + vec3(-0.3 + 0.2 * i as f32, 0.08, 0.02);
            orchard::flowers(b, q, 0.34, [RED, ROSE, CREAM][(k + i) % 3], 620 + 9 * k as u32 + i as u32);
        }
        terrain::hanging_vines(b, p + vec3(-0.4, 0.04, 0.1), p + vec3(0.4, 0.04, 0.1), Z, 0.42, 733 + k as u32);
    }
    armchair_wicker(b, vec3(18.3, y, 16.55), 0.5);
    low_table(b, vec3(19.25, y, 16.65), 0., vec2(0.26, 0.26), OAK);
    let mut s = spot(b, vec3(19.25, y + 0.437, 16.65), 0.3);
    mug(&mut s, vec3(0.08, 0., 0.05), 0.4, SAFFRON);
    plant(b, vec3(21.95, y, 16.9), 1.15, 1, CLAY, 41);
    // The sill of its door, as deep as the wall.
    let h = BALCONY_DOOR;
    painted(b, Mat::Wood, NORTH_UP.p(h.at, -0.024, 0.), NORTH_UP.half(h.r + 0.02, 0.03, THICK + 0.012), OAK, 0.008);
    b.hull(vec3(h.at - h.r, UP - 0.16, N - THICK), vec3(h.at + h.r, UP, N + THICK), Surface::Wood);
}

fn armchair_wicker(b: &mut Builder, at: Vec3, yaw: f32) {
    let mut s = spot(b, at, yaw);
    let cane = vec3(0.86, 0.66, 0.43);
    for k in 0..7 {
        let y = 0.06 + 0.055 * k as f32;
        let r = 0.3 - 0.03 * (k as f32 * 0.5).sin();
        s.lathe(Mat::Cloth, Y * y, &[(r - 0.02, -0.03), (r, 0.), (r - 0.02, 0.03)], 20, cane * if k % 2 == 0 { 1. } else { 0.88 });
    }
    s.lathe(Mat::Cloth, Y * 0.42, &[(0.31, 0.), (0.3, 0.06), (0.2, 0.09), (0., 0.1)], 18, CREAM);
    for k in 0..8 {
        // The back rises around the seat and comes forward as arms.
        let y = 0.46 + 0.06 * k as f32;
        let a = PI * (0.86 - 0.065 * k as f32);
        let r = 0.33 + 0.012 * k as f32;
        let arc: Vec<Vec3> = (0..=12).map(|i| PI - a + 2. * a * i as f32 / 12.).map(|t| vec3(t.sin() * r, y, t.cos() * r)).collect();
        s.line(Mat::Cloth, &arc, 0.022, 0.022, cane * if k % 2 == 0 { 0.94 } else { 0.84 }, 6);
    }
    s.soft(vec3(0., 0.68, -0.2), vec3(0.19, 0.17, 0.07), Quat::from_rotation_x(-0.2), SAFFRON, 3.2);
    s.hull(Y * 0.25, vec3(0.3, 0.25, 0.3));
    s.hull(vec3(0., 0.7, -0.28), vec3(0.3, 0.22, 0.06));
}

/// The lobby leans on the hall and on the house, under a tiled roof of its own.
fn lobby(b: &mut Builder) {
    LOBBY_NORTH.raise(b);
    LIBRARY_NORTH.raise(b);
    let (x0, x1) = (8.27, W - THICK);
    let (a, e) = (vec3((x0 + x1) * 0.5, 4.72, S + THICK), vec3((x0 + x1) * 0.5, 3.5, 10.42));
    let run = a.distance(e) * 0.5;
    let pitch = ((a.y - e.y) / (e.z - a.z)).atan();
    let rot = Quat::from_rotation_x(pitch);
    let (c, n, h) = ((a + e) * 0.5, rot * Y, (x1 - x0) * 0.5);
    angled(b, Mat::Wood, c + n * 0.07, vec3(h, 0.07, run), rot, vec3(0.86, 0.66, 0.47), 0.);
    b.hull_at(Frame3 { at: c + n * 0.1, rot }, vec3(h, 0.1, run), Surface::Wood);
    tiles(b, a + n * 0.13, e + n * 0.13 + (e - a).normalize() * 0.06, X, h, 67);
    for k in 0..5 {
        let x = x0 + 0.1 + (x1 - x0 - 0.2) * k as f32 / 4.;
        angled(b, Mat::Wood, (c - n * 0.05).with_x(x), vec3(0.045, 0.065, run - 0.03), rot, NUT, 0.01);
    }
    trim(b, Mat::Wood, e + n * 0.02 + Z * 0.02, vec3(h, 0.09, 0.035), SEA);
    LOBBY_NORTH.strip(b, 1., &[(8.55, W - THICK)], Mat::Stone, QUARRY, (0.24, 0.3, 0.07));
}

/// Paving around the house, and steps of stone at its doors.
fn terrace(b: &mut Builder) {
    floor(b, vec3(12., -0.267, N + THICK), vec3(23.6, 0., 17.9), Mat::Paving, LIME);
    floor(b, vec3(E + THICK, -0.267, 6.9), vec3(23.6, 0., N + THICK), Mat::Paving, LIME);
    for (w, h) in [(WEST, TERRACE_DOOR), (NORTH, GARDEN_DOOR)] {
        let p = w.p(h.at, 0.008, THICK + 0.3);
        painted(b, Mat::Marble, p, w.half(h.r + 0.25, 0.014, 0.3), QUARRY, 0.012);
        for s in [-1., 1.] {
            // Above the open leaves of the terrace door; that to the garden has none.
            lantern(b, w.p(h.at + s * (h.r + 0.46), if w.n.x < 0. { 2.85 } else { 2.2 }, THICK), w.n);
        }
    }
    for (x, z, k) in [(10.05, 13.9, 0), (10.1, 10.75, 1), (16.55, 16.35, 1), (19.3, 16.3, 0), (23.1, 16.2, 1)] {
        plant(b, vec3(x, 0., z), 2.1, k, [CLAY, TEAL][(x * 2.) as usize % 2], (x * 17.) as i32);
    }
    // Vines climb beside the terrace door.
    terrain::hanging_vines(b, vec3(W - THICK - 0.1, 4.1, 14.), vec3(W - THICK - 0.1, 4.1, 15.2), -X, 1.9, 977);
}

pub(super) fn build(b: &mut Builder) {
    b.level.camera_hints.push(crate::world::CameraHint { min: vec3(8.2, -0.4, 6.4), max: vec3(E, 8., N), dir: Vec3::ZERO, dist: 2.75, fov: 1.02 });
    for w in [NORTH, EAST, WEST, SOUTH, NORTH_UP, EAST_UP, WEST_UP, SOUTH_UP, LANDING_WALL, BATH_WALL, NOOK_WALL] {
        w.raise(b);
    }
    floors(b);
    stair(b);
    roof(b);
    facade(b);
    windows(b);
    leaves(b);
    balcony(b);
    lobby(b);
    terrace(b);
}
