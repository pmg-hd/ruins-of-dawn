//! The cistern under the house, much older than the mill. Behind the sliding bookcase a stair goes down below the lawn, turns, and
//! comes out on a balcony over black water: eight columns, a groined vault, and a bronze sun on the far wall. The boats were built
//! on its north quay. The bookcase is the only way in.
use super::*;

/// Axis of the nave, the gallery and the sun.
const AXIS: f32 = 1.3;
const EAST: f32 = 19.5;
const WEST: f32 = -2.5;
const SOUTH: f32 = AXIS - 1.5 * DEEP;
const NORTH: f32 = AXIS + 1.5 * DEEP;
/// Size of a bay, from column to column.
const WIDE: f32 = 4.4;
const DEEP: f32 = 5.5;
const FLOOR: f32 = -9.2;
const LINE: f32 = -9.6;
const BED: f32 = -12.2;
const BALCONY: f32 = -5.6;
const TURN: f32 = -3.9;
/// Where the vault leaves the capitals, and how high it rises from there.
const SPRING: f32 = -4.45;
const RISE: f32 = 3.;
/// Corners of the basin in the plan.
const BASIN: [f32; 4] = [3.2, 16.4, AXIS - 4.6, AXIS + 4.6];
/// Front edge of the balcony, and the middle of the stairs along the east wall.
const FRONT: f32 = 17.3;
const FLIGHT: f32 = 18.47;
/// Middle of the stair behind the bookcase.
const SHAFT: f32 = -2.48;

const PALE: Vec3 = vec3(0.871, 0.867, 0.787);
const WORN: Vec3 = vec3(0.741, 0.773, 0.729);
const DAMP: Vec3 = vec3(0.541, 0.639, 0.631);
const LAGOON: Vec3 = vec3(0.263, 0.604, 0.639);

/// Workbench on the north quay, where one of her keepsakes waits.
const BENCH: Vec3 = vec3(12.9, FLOOR, 8.93);

/// Dry floor beside the basin, and the landing behind the bookcase.
#[cfg(test)]
pub(in crate::world::level) const QUAY: Vec3 = vec3(1., FLOOR, -5.);
#[cfg(test)]
pub(in crate::world::level) const LANDING: Vec3 = vec3(20.35, 0.011, SHAFT);

/// Boxes of the vault for its light: the shaft with the stair, and everything below the lawn.
pub(super) const SHELL: [[Vec3; 2]; 2] = [
    [vec3(19.9, -4.6, -4.5), vec3(25.9, 4.2, -0.5)],
    [vec3(-3.3, -12.7, -7.7), vec3(30., -0.72, 10.3)],
];

/// 1 in the cistern, 0 in the house and the garden above it.
pub(super) fn below(p: Vec3) -> f32 {
    let [lo, hi] = SHELL[1];
    if !(lo.x..hi.x).contains(&p.x) || !(lo.z..hi.z).contains(&p.z) {
        return 0.;
    }
    let t = ((0.3 - p.y) / 3.2).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// How much of the stair shows from a place above: through the bookcase, the doors of the library and its windows.
fn ajar(eye: Vec3, open: bool) -> f32 {
    let far = (vec2((eye.x - 2.) / 24., eye.z / 14.)).abs().max_element();
    if open { ((1. - far) * 6.).clamp(0., 1.) } else { 0. }
}

/// Nothing of the house shows from the cistern. From above, a piece of the cistern shows only past the `open` bookcase, as far as the turn of the stair.
pub(crate) fn hides(area: Area, center: Vec3, radius: f32, eye: Vec3, open: bool) -> bool {
    if area == Area::Vault {
        return below(eye) == 0. && (ajar(eye, open) == 0. || center.x + radius < 19.9);
    }
    // From the turn of the stair one still looks up at the walls of the shed.
    below(eye) > 0.5 && (eye.x < 19.9 || eye.z > if eye.x > 25.6 { 2.3 } else { -0.6 })
}

/// Light does not pass the floor of the house, in either direction.
pub(crate) fn part(lamps: &mut [PointLight], eye: Vec3, open: bool) {
    let deep = below(eye);
    let [lo, hi] = SHELL[1];
    for l in lamps {
        let under = l.pos.cmpgt(lo).all() && l.pos.cmplt(hi).all();
        let k = match (under, l.pos.x > 19.9) {
            (true, false) => deep,
            (true, true) => deep.max(ajar(eye, open)),
            // The lamp over the stair is seen from its foot.
            (false, true) if l.pos.x < 26. && (l.pos.z - SHAFT).abs() < 2. => 1.,
            (false, _) => 1. - deep,
        };
        l.color *= k;
        l.radius *= k;
    }
}

/// Whether a fire at `p` can be heard.
pub(crate) fn heard(p: Vec3, ear: Vec3) -> bool {
    (p.y < -1.) == (below(ear) > 0.3)
}

fn smooth(t: f32) -> f32 {
    (1. - t * t).max(0.).sqrt()
}

/// Dressed stones along half an ellipse, from springer to springer.
fn rib(b: &mut Builder, a: Vec3, c: Vec3, rise: f32, h: Vec2, tone: Vec3) {
    let (mid, half) = ((a + c) * 0.5, (c - a) * 0.5);
    let n = 2 * (half.length() * 1.55).round() as usize + 1;
    let at = |t: f32| mid - half * (PI * t).cos() + Y * (rise * (PI * t).sin());
    let side = half.cross(Y).normalize();
    let mut hull = Buf::default();
    for i in 0..n {
        let (p, q) = (at(i as f32 / n as f32), at((i + 1) as f32 / n as f32));
        let along = (q - p).normalize();
        let rot = Quat::from_mat3(&glam::Mat3::from_cols(along, side.cross(along), side));
        let grow = if i % 2 == 0 { 0.022 } else { 0. };
        let size = vec3(p.distance(q) * 0.5 + 0.012, h.x + grow, h.y + grow);
        let key = terrain::hash(i as i32, (a.x * 7.) as i32, (a.z * 5.) as i32);
        angled(b, Mat::Marble, (p + q) * 0.5, size, rot, tone * (0.9 + 0.14 * key), 0.026);
        hull.bevel_box(Frame3 { at: (p + q) * 0.5, rot }, size - 0.02, 0.);
    }
    b.mesh_hull(&hull, Surface::Stone);
}

/// Four webs over a bay between springers at the height of `c`. Each one is a piece of a barrel, and they meet on the diagonals.
fn groin(b: &mut Builder, hull: &mut Buf, c: Vec3, half: Vec2, rise: f32) {
    for (along, over) in [(X * half.x, Z * half.y), (Z * half.y, X * half.x)] {
        for s in [-1f32, 1.] {
            let turn = if along.x > 0. { -s } else { s };
            let mut g = Buf { tint: PALE.lerp(CREAM, 0.3), uv_scale: 5., ..Default::default() };
            g.surface(18, 2, |u, v| {
                let t = ((2. * u - 1.) * turn).clamp(-1., 1.);
                c + over * t + along * (s * (t.abs() + v * (1. - t.abs()))) + Y * (rise * smooth(t))
            });
            hull.append(&g, Mat4::IDENTITY);
            b.buf(Mat::Plaster, c).append(&g, Mat4::IDENTITY);
        }
    }
    // The stone that closes the vault.
    let key = c + Y * (rise - 0.04);
    let r = half.x * 0.195;
    turn_down(b, key, r, SEA);
    stud(b, key - Y * 0.19, -Y, r * 0.3);
}

fn vaults(b: &mut Builder) {
    let mut hull = Buf::default();
    for i in 0..5 {
        for j in 0..3 {
            let c = vec3(WEST + WIDE * (i as f32 + 0.5), SPRING, AXIS + DEEP * (j as f32 - 1.));
            groin(b, &mut hull, c, vec2(WIDE, DEEP) * 0.5, RISE);
        }
    }
    b.mesh_hull(&hull, Surface::Stone);
    let (x, z) = (|i: i32| WEST + WIDE * i as f32, |j: i32| SOUTH + DEEP * j as f32);
    for i in 1..5 {
        for j in 0..3 {
            rib(b, vec3(x(i), SPRING, z(j)), vec3(x(i), SPRING, z(j + 1)), RISE - 0.1, vec2(0.17, 0.26), LIME);
        }
    }
    for j in 1..3 {
        for i in 0..5 {
            rib(b, vec3(x(i), SPRING, z(j)), vec3(x(i + 1), SPRING, z(j)), RISE - 0.1, vec2(0.17, 0.235), LIME);
        }
    }
}

fn turn_down(b: &mut Builder, p: Vec3, r: f32, tone: Vec3) {
    let g = b.buf(Mat::Trim, p);
    g.tint = tone;
    let f = Frame3 { at: p, rot: Quat::from_rotation_x(PI) };
    g.lathe(f, &[(r, -0.06), (r, 0.06), (r * 0.7, 0.12), (r * 0.62, 0.17), (0., 0.19)], 20, true);
    g.tint = Vec3::ONE;
}

/// Base, shaft and bell of a column that ends under the springers.
fn column(b: &mut Builder, foot: Vec3, wet: bool) {
    let h = SPRING - 0.26 - foot.y;
    let tone = if wet { WORN } else { PALE };
    block(b, Mat::Marble, foot + Y * 0.13, vec3(0.71, 0.14, 0.71), if wet { DAMP } else { LIME });
    turn(b, Mat::Marble, tone, foot, &[
        (0.66, 0.26), (0.68, 0.36), (0.57, 0.45), (0.52, 0.52), (0.57, 0.6), (0.49, 0.68), (0.47, 0.8),
        (0.45, h * 0.45), (0.4, h - 0.86), (0.4, h - 0.8),
    ], 24);
    turn(b, Mat::Marble, LIME, foot, &[
        (0.4, h - 0.72), (0.43, h - 0.62), (0.47, h - 0.4), (0.57, h - 0.19), (0.69, h - 0.05), (0.69, h), (0.3, h),
    ], 24);
    hoop(b, foot + Y * (h - 0.76), Y, 0.425, 0.042, Mat::Gold, BRASS);
    // Leaves in the bell of the capital.
    for k in 0..8 {
        let d = yaw_dir(TAU * (k as f32 + 0.5) / 8.);
        let q = Quat::from_rotation_y(dir_yaw(d)) * Quat::from_rotation_x(0.34);
        angled(b, Mat::Marble, foot + Y * (h - 0.42) + d * 0.5, vec3(0.108, 0.25, 0.035), q, if k % 2 == 0 { MINT } else { SEA }, 0.03);
    }
    block(b, Mat::Marble, foot + Y * (h + 0.12), vec3(0.76, 0.13, 0.76), LIME);
    round(b, foot + Y * 0.2, 0.52, h - 0.5, Surface::Stone);
    if wet {
        hoop(b, foot.with_y(LINE + 0.09), Y, 0.492, 0.021, Mat::Marble, DAMP);
    }
}

/// Bracket on a wall that takes up a rib. `n` points into the room.
fn corbel(b: &mut Builder, p: Vec3, n: Vec3) {
    let wide = n.cross(Y).abs();
    for (y, w, d, tone) in [(-0.11, 0.44, 0.38, LIME), (-0.31, 0.35, 0.29, SEA), (-0.5, 0.27, 0.2, LIME)] {
        block(b, Mat::Marble, p + Y * y + n * d * 0.5, wide * w + Y * 0.1 + n.abs() * (d * 0.5 + 0.05), tone);
    }
}

/// Blades of the sun around a disc that faces `n`.
fn sun(b: &mut Builder, c: Vec3, n: Vec3, r: f32) {
    let rot = Quat::from_rotation_arc(Y, n);
    let f = Frame3 { at: c, rot };
    let disc = |p: &[(f32, f32)]| p.iter().map(|(a, h)| (a * r, h * r)).collect::<Vec<_>>();
    let g = b.buf(Mat::Gold, c);
    g.tint = BRASS;
    g.lathe(f, &disc(&[(1., 0.), (0.98, 0.07), (0.9, 0.11), (0.82, 0.09), (0.79, 0.04)]), 48, true);
    g.lathe(f, &disc(&[(0.68, 0.04), (0.66, 0.1), (0.58, 0.12), (0.5, 0.1), (0.3, 0.17), (0., 0.2)]), 48, true);
    for k in 0..24 {
        let (a, long) = (TAU * k as f32 / 24., k % 2 == 0);
        let (reach, w) = if long { (1.52, 0.1) } else { (1.27, 0.075) };
        let at = |t: f32, d: f32, h: f32| f.p(vec3((a + t).sin() * d, h, (a + t).cos() * d) * r);
        g.tint = if long { BRASS } else { CLAY };
        let (left, right, tip) = (at(-w, 1.03, 0.), at(w, 1.03, 0.), at(0., reach, 0.01));
        let ridge = at(0., 1.01, 0.085);
        for [p, q, s] in [[left, ridge, tip], [ridge, right, tip]] {
            let up = (q - p).cross(s - p).normalize();
            let (up, flip) = if up.dot(n) < 0. { (-up, true) } else { (up, false) };
            let [i, j, k] = [p, q, s].map(|v| g.vert(v, up, [v.y * 0.6, v.z * 0.6], Vec3::ONE, 0.));
            if flip { g.tri(i, k, j) } else { g.tri(i, j, k) }
        }
    }
    g.tint = Vec3::ONE;
    let glow = b.buf(Mat::Ember, c);
    glow.tint = CREAM;
    glow.lathe(f, &disc(&[(0.8, 0.045), (0.67, 0.045)]), 48, true);
    glow.tint = Vec3::ONE;
    // A calm face in relief: brow, nose, closed eyes.
    let up = (Y - n * n.y).normalize();
    let side = up.cross(n);
    let at = |x: f32, y: f32, h: f32| c + (side * x + up * y + n * h) * r;
    let arc = |x: f32, y: f32, w: f32, bow: f32, h: f32| (0..=8).map(|i| {
        let t = i as f32 / 4. - 1.;
        at(x + w * t, y + bow * (1. - t * t), h - 0.03 * t * t)
    }).collect::<Vec<_>>();
    let g = b.buf(Mat::Gold, c);
    g.tint = CLAY;
    for s in [-1., 1.] {
        g.tube(&arc(0.19 * s, 0.09, 0.12, 0.055, 0.19), 0.017 * r, 0.017 * r, 7);
        g.tube(&arc(0.19 * s, -0.01, 0.1, -0.04, 0.19), 0.014 * r, 0.014 * r, 7);
    }
    g.tube(&[at(0., 0.08, 0.2), at(0., -0.06, 0.235), at(0.03, -0.1, 0.21)], 0.018 * r, 0.014 * r, 7);
    g.tube(&arc(0., -0.2, 0.12, -0.035, 0.185), 0.015 * r, 0.015 * r, 7);
    g.tint = Vec3::ONE;
}

/// Vaulted passage along `path`, whose points lie on its floor. Seen from inside only.
fn bore(b: &mut Builder, path: &[Vec3], half: f32, spring: f32, tone: Vec3) {
    let top = path[0];
    let axis = (path[1] - path[0]).with_y(0.).normalize();
    let side = Y.cross(axis);
    for s in [-1f32, 1.] {
        let mut g = Buf { tint: tone, ground_shade: 0.3, ..Default::default() };
        for w in path.windows(2) {
            let (a, c) = (w[0] + side * s * half, w[1] + side * s * half);
            let low = Y * 0.5;
            let p = [a - low, c - low, c + Y * spring, a + Y * spring];
            let uv = p.map(|v| [v.dot(axis) / 4., v.y / 4.]);
            let (p, uv) = if s > 0. { (p, uv) } else { ([p[1], p[0], p[3], p[2]], [uv[1], uv[0], uv[3], uv[2]]) };
            g.quad(p, -side * s, uv, [0.72, 0.72, 1., 1.]);
        }
        b.buf(Mat::Stone, top).append(&g, Mat4::IDENTITY);
    }
    let mut g = Buf { tint: tone.lerp(CREAM, 0.4), uv_scale: 5., ..Default::default() };
    for w in path.windows(2) {
        g.surface(16, 3, |u, v| {
            let a = PI * (1. - u);
            w[0].lerp(w[1], v) + side * (a.cos() * half) + Y * (spring + a.sin().max(0.) * half)
        });
    }
    b.buf(Mat::Plaster, top).append(&g, Mat4::IDENTITY);
    // Thick slabs hold her in: a jump under a thin shell may end above it.
    let edge = |a: f32| side * (a.cos() * half) + Y * (spring + a.sin() * half);
    let mut ring = vec![(side * half - Y * 0.5, edge(0.))];
    ring.extend((0..6).map(|k| (edge(PI * k as f32 / 6.), edge(PI * (k + 1) as f32 / 6.))));
    ring.push((edge(PI), -side * half - Y * 0.5));
    for w in path.windows(2) {
        let along = (w[1] - w[0]).normalize();
        // The lawn is close to the upper end of a slope.
        let thick = if along.y.abs() < 0.1 { 0.7 } else { 0.4 };
        for (p, q) in &ring {
            let out = (*q - *p).cross(along).normalize();
            let rot = Quat::from_mat3(&glam::Mat3::from_cols(along, out, along.cross(out)));
            let size = vec3(w[0].distance(w[1]) * 0.5 + 0.1, thick, (*q - *p).reject_from(along).length() * 0.5 + 0.06);
            b.hull_at(Frame3 { at: (w[0] + w[1] + *p + *q) * 0.5 + out * thick, rot }, size, Surface::Stone);
        }
    }
}

/// Wall with an arch in it: the same triangles for the eye and the hull.
fn pierced(b: &mut Builder, foot: Vec3, n: Vec3, size: Vec3, r: f32, sill: f32, spring: f32, tone: Vec3) {
    let f = Frame3::yaw(foot, dir_yaw(n));
    let mut g = Buf { tint: tone, ground_shade: 0.2, ..Default::default() };
    g.arched_wall(f, size.x, size.y, size.z, 2. * r, sill, spring);
    cast(b, Mat::Stone, foot, &g);
    // The wall is solid. Without this she pulls herself up into it by the top of the arch.
    let c = r * 0.72;
    let top = spring + r;
    for (x0, x1, y0, y1) in [
        (-0.5 * size.x, -r, 0., size.y),
        (r, 0.5 * size.x, 0., size.y),
        (-r, -c, spring + c, top),
        (c, r, spring + c, top),
        (-r, r, top, size.y),
    ] {
        let half = vec3((x1 - x0) * 0.5, (y1 - y0) * 0.5, size.z * 0.5 - 0.012);
        b.hull_at(Frame3 { at: f.p(vec3((x0 + x1) * 0.5, (y0 + y1) * 0.5, 0.)), rot: f.rot }, half, Surface::Stone);
    }
    stone_arch(b, foot + Y * spring, n, r + 0.015, size.z + 0.17, 0.27, LIME);
}

/// The stair behind the books: open to the roof of the shed at first, then under the lawn.
fn shaft(b: &mut Builder) {
    floor(b, vec3(19.72, -0.47, -4.3), vec3(20.66, 0.011, -0.66), Mat::Stone, SHADE);
    super::super::craft::stair(b, vec3(20.62, 0.011, SHAFT), vec3(26.66, TURN, SHAFT), 3.36, Mat::Stone);
    for (z, n) in [(-4.44, Z), (-0.52, -Z)] {
        let face = z + n.z * 0.277;
        block(b, Mat::Stone, vec3(22.93, -2.29, z), vec3(3.19, 2.3, 0.277), WORN);
        block(b, Mat::Marble, vec3(22.93, 0.03, face - n.z * 0.02), vec3(3.17, 0.085, 0.09), LIME);
        // A band of river tiles goes down with the steps.
        let slope = (TURN - 0.011) / 6.04;
        for k in 0..9 {
            let x = 21.05 + 0.56 * k as f32;
            let p = vec3(x, 0.011 + (x - 20.62) * slope + 0.44, face + n.z * 0.012);
            if p.y > -0.3 { continue; }
            angled(b, Mat::Marble, p, vec3(0.17, 0.17, 0.021), Quat::from_rotation_z(0.785 + slope.atan()), if k % 2 == 0 { MINT } else { SEA }, 0.012);
        }
        let rail = |x: f32| vec3(x, 0.011 + (x - 20.62) * slope + 0.88, face + n.z * 0.13);
        rod(b, Mat::Gold, rail(20.72), rail(25.4), 0.031, BRASS);
        for k in 0..4 {
            let p = rail(21.2 + 1.3 * k as f32);
            rod(b, Mat::Trim, p, p - n * 0.16 - Y * 0.05, 0.021, PINE);
        }
    }
    // The old garden gate is walled up. Inside, its arch frames the way down.
    let wall = vec3(25.9, TURN - 0.5, SHAFT);
    pierced(b, wall, X, vec3(3.72, 8.12, 0.5), 1.33, 0., 2.02, WORN);
    sun(b, vec3(25.62, 1.27, SHAFT), -X, 0.62);
    hanging_lamp(b, vec3(22.4, 2.83, SHAFT), 0.85, 0.27);
}

/// Seen from the garden: a tool shed whose gate somebody closed long ago.
fn shed(b: &mut Builder) {
    let p = vec3(26.15, 0., SHAFT);
    trim(b, Mat::Stone, p + Y * 1.84, vec3(0.022, 1.94, 1.74), WALL);
    stone_arch(b, p + Y * 1.52, X, 1.23, 0.19, 0.27, LIME);
    for s in [-1., 1.] {
        for (k, (y, h)) in [(0.28, 0.37), (1.08, 0.42)].into_iter().enumerate() {
            trim(b, Mat::Marble, p + Z * (1.37 * s) + Y * y, vec3(0.09 - 0.01 * k as f32, h, 0.14), LIME);
        }
    }
    for j in 0..5 {
        let y = 0.2 + 0.5 * j as f32;
        let half = if y < 1.52 { 1.2 } else { (1.2f32 * 1.2 - (y - 1.52) * (y - 1.52)).max(0.).sqrt() } - 0.03;
        let n = if j % 2 == 0 { 3 } else { 4 };
        for i in 0..n {
            let (w, key) = (half / n as f32, terrain::hash(i, j, 61));
            let z = -half + w * (2. * i as f32 + 1.);
            let size = vec3(0.045 + 0.035 * key, 0.235, w - 0.02);
            trim(b, Mat::Rock, p + Y * y + Z * z, size, SHADE.lerp(LIME, 0.25 + 0.4 * key));
        }
    }
    // Firewood keeps the weather off the wall, and questions off the shed.
    for (row, n) in [5, 4, 3].into_iter().enumerate() {
        for i in 0..n {
            let z = -0.66 - 0.27 * (i as f32 - 0.5 * (n as f32 - 1.)) - 2.55;
            let at = vec3(26.53, 0.05 + 0.235 * row as f32, z);
            let long = 0.3 + 0.05 * terrain::hash(row as i32, i, 9);
            rod(b, Mat::Wood, at - X * long, at + X * long, 0.131, if (i + row as i32) % 2 == 0 { NUT } else { BARK });
            let g = b.buf(Mat::Wood, at);
            g.tint = LIME;
            g.lathe(Frame3 { at: at + X * long, rot: Quat::from_rotation_arc(Y, X) }, &[(0.128, -0.01), (0.12, 0.008), (0., 0.008)], 8, false);
            g.tint = Vec3::ONE;
        }
    }
    b.hull(vec3(26.15, -0.09, -3.94), vec3(26.86, 0.62, -2.48), Surface::Wood);
}

/// Where the stair turns back under the house, and the gallery that leads to the balcony.
fn passage(b: &mut Builder) {
    let (w, e, s, n) = (26.15, 29.4, -4.35, 3.05);
    floor(b, vec3(26.1, TURN - 0.4, s - 0.1), vec3(e + 0.1, TURN, n + 0.1), Mat::Paving, DAMP.lerp(LIME, 0.5));
    for (c, h) in [
        (vec3(e + 0.25, -2.5, AXIS * 0.5 - 1.3), vec3(0.25, 1.77, 4.3)),
        (vec3(27.77, -2.5, s - 0.25), vec3(2.1, 1.77, 0.25)),
        (vec3(27.77, -2.5, n + 0.25), vec3(2.1, 1.77, 0.25)),
    ] {
        block(b, Mat::Stone, c, h, WORN);
    }
    let (r, crown, low, mid) = ((e - w) * 0.5, 1.42, -2.28, -0.63);
    let mut hull = Buf::default();
    for (z, v) in [(s, mid), (mid, n)] {
        groin(b, &mut hull, vec3(w + r, low, (z + v) * 0.5), vec2(r, (v - z) * 0.5), crown);
    }
    b.mesh_hull(&hull, Surface::Stone);
    rib(b, vec3(w, low, mid), vec3(e, low, mid), crown - 0.07, vec2(0.11, 0.17), LIME);
    corbel(b, vec3(w, low, mid), X);
    corbel(b, vec3(e, low, mid), -X);
    pierced(b, vec3(25.9, TURN - 0.5, AXIS), X, vec3(3.84, 3.7, 0.5), 1.22, 0., 1.98, WORN);
    // A lamp in a niche, for whoever comes down with both hands full.
    let niche = vec3(e, TURN + 1.42, SHAFT);
    stone_arch(b, niche, X, 0.52, 0.16, 0.16, LIME);
    trim(b, Mat::Marble, niche - Y * 0.36, vec3(0.05, 0.36, 0.52), LAGOON);
    block(b, Mat::Marble, niche - Y * 0.77 - X * 0.1, vec3(0.24, 0.07, 0.74), LIME);
    let bowl = niche - Y * 0.7 - X * 0.15;
    turn(b, Mat::Gold, BRASS, bowl, &[(0.1, 0.), (0.07, 0.07), (0.2, 0.17), (0.23, 0.26), (0.19, 0.26), (0., 0.2)], 16);
    turn(b, Mat::Ember, CREAM, bowl, &[(0.17, 0.23), (0.13, 0.42), (0.05, 0.57), (0., 0.66)], 10);
    lamp(b, bowl + Y * 0.6 - X * 0.5, vec3(2.05, 1.25, 0.6), 5.6);

    let steps = [vec3(26.12, TURN, AXIS), vec3(23.28, BALCONY, AXIS)];
    super::super::craft::stair(b, steps[0], steps[1], 2.52, Mat::Stone);
    floor(b, vec3(EAST + 0.05, BALCONY - 0.4, AXIS - 1.4), vec3(23.34, BALCONY, AXIS + 1.4), Mat::Paving, DAMP.lerp(LIME, 0.5));
    bore(b, &[vec3(26., TURN, AXIS), steps[1], vec3(19.6, BALCONY, AXIS)], 1.27, 1.5, WORN);
    for x in [23.08, 21.2] {
        // Only for the eye: on a shelf under this low vault she would climb into the ceiling.
        let p = vec3(x, BALCONY + 1.5, AXIS);
        let g = b.buf(Mat::Marble, p);
        g.tint = LIME;
        g.arch(Frame3::yaw(p, dir_yaw(X)), 2.34, 0.16, 0.36, 0., PI);
        g.tint = Vec3::ONE;
        trim(b, Mat::Trim, p + Y * 1.23, vec3(0.275, 0.17, 0.13), SEA);
        for s in [-1., 1.] {
            trim(b, Mat::Marble, p + vec3(0., -0.75, 1.24 * s), vec3(0.17, 0.76, 0.08), LIME);
        }
    }
    for s in [-1., 1.] {
        for k in 0..4 {
            let p = vec3(20.28 + 0.2 * k as f32, BALCONY + 1.02, AXIS + 1.262 * s);
            angled(b, Mat::Marble, p, vec3(0.1, 0.1, 0.02), Quat::from_rotation_z(0.785), if k % 2 == 0 { MINT } else { SEA }, 0.01);
        }
    }
    hanging_lamp(b, vec3(22.2, BALCONY + 2.13, AXIS), 0.67, 0.2);
}

/// Walls up to the vault, with a plinth, a band of tiles and the brackets that carry the ribs.
fn walls(b: &mut Builder) {
    let (y, h) = ((BED - 1.) * 0.5, -(BED + 1.) * 0.5);
    for (c, half) in [
        (vec3(WEST - 0.3, y, AXIS), vec3(0.3, h, 9.)),
        (vec3(8.5, y, SOUTH - 0.3), vec3(11.5, h, 0.3)),
        (vec3(8.5, y, NORTH + 0.3), vec3(11.5, h, 0.3)),
    ] {
        block(b, Mat::Stone, c, half, WORN);
    }
    let foot = vec3(EAST + 0.3, FLOOR - 0.5, AXIS);
    pierced(b, foot, X, vec3(17.4, 8.7, 0.6), 1.23, BALCONY - 0.04 - foot.y, BALCONY + 1.5 - foot.y, WORN);
    for (z, n) in [(SOUTH, Z), (NORTH, -Z)] {
        for (y, h, d, m, tone) in [
            (0.17, 0.18, 0.1, Mat::Marble, DAMP),
            (1.43, 0.045, 0.045, Mat::Trim, SEA),
            (1.72, 0.25, 0.022, Mat::Marble, LAGOON),
            (2.01, 0.045, 0.045, Mat::Trim, SEA),
        ] {
            trim(b, m, vec3(8.5, FLOOR + y, z + n.z * d), vec3(10.97, h, d), tone);
        }
        for k in 0..22 {
            let x = WEST + 0.75 + k as f32 * 0.976;
            // Waves and suns take turns along the band.
            let p = vec3(x, FLOOR + 1.72, z + n.z * 0.058);
            if k % 3 == 1 {
                hoop(b, p, n, 0.1, 0.023, Mat::Gold, BRASS);
                stud(b, p, n, 0.05);
            } else {
                for d in [-0.17, 0.17] {
                    angled(b, Mat::Marble, p + X * d, vec3(0.1, 0.1, 0.016), Quat::from_rotation_z(0.785), if k % 3 == 0 { CREAM } else { MINT }, 0.01);
                }
            }
        }
        for i in 1..5 {
            let x = WEST + WIDE * i as f32;
            corbel(b, vec3(x, SPRING, z), n);
            // Half columns under the brackets.
            turn(b, Mat::Marble, PALE, vec3(x, FLOOR, z + n.z * 0.05), &[
                (0.46, 0.), (0.46, 0.26), (0.38, 0.33), (0.33, 0.45), (0.28, 4.05), (0.31, 4.12), (0.31, 4.2), (0., 4.2),
            ], 18);
            round(b, vec3(x, FLOOR, z + n.z * 0.05), 0.33, 4.1, Surface::Stone);
        }
    }
    for j in 1..3 {
        let z = SOUTH + DEEP * j as f32;
        corbel(b, vec3(WEST, SPRING, z), X);
        // Flat on the wall over the stairs, where a bracket would be in the way.
        for (y, w, d, tone) in [(-0.11, 0.44, 0.05, LIME), (-0.31, 0.35, 0.04, SEA), (-0.5, 0.27, 0.03, LIME)] {
            trim(b, Mat::Marble, vec3(EAST - d, SPRING + y, z), vec3(d, 0.1, w), tone);
        }
    }
}

/// Quays around the water, flush with each other, and the channel that feeds it.
fn quays(b: &mut Builder) {
    let [l, r, s, n] = BASIN;
    let lo = FLOOR - 0.45;
    let (a, c) = (AXIS - 0.31, AXIS + 0.31);
    for (x, u, z, v) in [
        (WEST - 0.1, l, SOUTH - 0.1, NORTH + 0.1),
        (l, r, SOUTH - 0.1, s),
        (l, r, n, NORTH + 0.1),
        (r, EAST + 0.1, SOUTH - 0.1, a),
        (r, EAST + 0.1, c, NORTH + 0.1),
    ] {
        floor(b, vec3(x, lo, z), vec3(u, FLOOR, v), Mat::Paving, DAMP.lerp(LIME, 0.62));
    }
    floor(b, vec3(r, lo, a), vec3(EAST + 0.1, FLOOR - 0.13, c), Mat::Marble, SEA);
    b.water_rect(vec2(r - 0.05, a), vec2(17.75, c), FLOOR - 0.045, 0.08);
    floor(b, vec3(l - 0.3, BED - 0.4, s - 0.3), vec3(r + 0.3, BED, n + 0.3), Mat::PavingDeep, LAGOON);
    b.water_rect(vec2(l, s), vec2(r, n), LINE, LINE - BED);
    b.level.pools.push(Aabb::new(vec3(l, BED - 0.3, s), vec3(r, LINE, n)));
    // Sides of the basin. Their top edge can be held from the water.
    for (p, q, d) in [
        (vec3(l, FLOOR, s), vec3(r, FLOOR, s), Z),
        (vec3(l, FLOOR, n), vec3(r, FLOOR, n), -Z),
        (vec3(l, FLOOR, s), vec3(l, FLOOR, n), X),
        (vec3(r, FLOOR, s), vec3(r, FLOOR, n), -X),
    ] {
        let along = (q - p).normalize();
        let (mid, span) = ((p + q) * 0.5, along * p.distance(q) * 0.5);
        block(b, Mat::Rock, mid.with_y((BED + FLOOR - 0.2) * 0.5) - d * 0.2, span + d.abs() * 0.23 + Y * ((FLOOR - 0.2 - BED) * 0.5), DAMP);
        let curb = mid - d * 0.19 + Y * 0.02;
        trim(b, Mat::Marble, curb - Y * 0.14, span + d.abs() * 0.24 + Y * 0.15, LIME);
        trim(b, Mat::Trim, mid + d * 0.03 - Y * 0.9, span * 0.995 + d.abs() * 0.04 + Y * 0.05, SEA);
        let inset = d * 0.071 - Y * 0.01;
        b.ledge(p + inset + along * 0.25, q + inset - along * 0.25, d, true);
    }
    for i in 1..4 {
        for s in [-0.5, 0.5] {
            let foot = vec3(WEST + WIDE * (i as f32 + 1.), BED, AXIS + DEEP * s);
            column(b, foot, true);
            turn(b, Mat::Glow, MINT, foot + X * 0.95, &[(0.21, 0.), (0.15, 0.1), (0., 0.17)], 10);
        }
    }
    for s in [-0.5, 0.5] {
        column(b, vec3(WEST + WIDE, FLOOR, AXIS + DEEP * s), false);
    }
    for x in [6.9, 12.9] {
        lamp(b, vec3(x, BED + 1.15, AXIS), vec3(0.2, 1.35, 1.5), 7.6);
    }
    // A sun under the water answers the one on the wall.
    let c = vec3(10.7, BED + 0.02, AXIS);
    for (r, w, tone) in [(2.2, 0.06, MINT), (1.95, 0.035, CREAM), (0.9, 0.05, MINT)] {
        hoop(b, c, Y, r, w, Mat::Marble, tone);
    }
    let g = b.buf(Mat::Trim, c);
    for j in 0..16 {
        let a = j as f32 * PI * 0.125;
        g.tint = if j % 2 == 0 { SAFFRON } else { CREAM };
        let at = |w: f32, r: f32| c + Y * 0.015 + yaw_dir(a + w) * r;
        let reach = if j % 2 == 0 { 1.85 } else { 1.45 };
        g.quad([at(-0.16, 0.98), at(0.16, 0.98), at(0.01, reach), at(-0.01, reach)], Y, [[0., 0.], [0.4, 0.], [0.2, 1.], [0.2, 1.]], [1.; 4]);
    }
    g.tint = Vec3::ONE;
}

/// Broad steps come out of the water in front of the sun.
fn dais(b: &mut Builder) {
    for k in 0..9 {
        let x = BASIN[0] + 0.43 * k as f32;
        let y = FLOOR - 0.29 * (k + 1) as f32;
        floor(b, vec3(x - 0.02, y - 0.62, AXIS - 1.72), vec3(x + 0.43, y, AXIS + 1.72), Mat::Marble, CREAM.lerp(LAGOON, 0.1 + 0.07 * k as f32));
        trim(b, Mat::Trim, vec3(x + 0.43, y - 0.07, AXIS), vec3(0.022, 0.05, 1.66), if k % 2 == 0 { SEA } else { MINT });
    }
    for (k, (x, half)) in [(1.17, 3.35), (0.62, 2.95)].into_iter().enumerate() {
        let y = FLOOR + 0.19 * (k + 1) as f32;
        floor(b, vec3(WEST - 0.05, y - 0.2, AXIS - half), vec3(x, y, AXIS + half), Mat::Marble, if k == 0 { LIME } else { CREAM });
        trim(b, Mat::Trim, vec3(x - 0.004, y - 0.1, AXIS), vec3(0.02, 0.035, half - 0.02), SEA);
    }
    let y = FLOOR + 0.38;
    // The wall behind the sun is clad in blue.
    for (w, h, d, tone) in [(2.42, 2.9, 0.05, BLUE), (2.28, 2.76, 0.07, COVE)] {
        trim(b, Mat::Marble, vec3(WEST + d, y + h, AXIS), vec3(d, h, w), tone);
    }
    sun(b, vec3(WEST + 0.17, -5.42, AXIS), X, 1.42);
    lamp(b, vec3(WEST + 3.1, -5.0, AXIS), vec3(1.9, 1.25, 0.62), 11.5);
    for s in [-1., 1.] {
        let side = AXIS + 2.66 * s;
        block(b, Mat::Marble, vec3(WEST + 0.2, y + 2.3, side), vec3(0.2, 2.3, 0.23), LIME);
        block(b, Mat::Marble, vec3(WEST + 0.24, y + 4.71, side), vec3(0.25, 0.12, 0.31), SEA);
        // The bowls are of bronze; the fire in them never needed anybody.
        let p = vec3(WEST + 1.55, y, AXIS + 2.32 * s);
        turn(b, Mat::Marble, LIME, p, &[(0.34, 0.), (0.34, 0.14), (0.2, 0.25), (0.16, 0.62), (0.25, 0.74), (0., 0.76)], 16);
        turn(b, Mat::Gold, BRASS, p, &[(0.12, 0.7), (0.4, 0.8), (0.56, 0.98), (0.6, 1.06), (0.5, 1.06), (0., 0.94)], 20);
        turn(b, Mat::Ember, CREAM, p, &[(0.45, 1.), (0.22, 1.09), (0., 1.12)], 12);
        b.level.fires.push(super::super::build::Fire { pos: p + Y * 1.13, size: 0.95, color: vec3(1., 0.56, 0.2), light: 1.15 });
        round(b, p, 0.42, 1.06, Surface::Stone);
    }
}

/// The way in: a balcony in front of the gallery, and two flights along the wall.
fn balcony(b: &mut Builder) {
    let wide = 1.62;
    floor(b, vec3(FRONT, BALCONY - 0.34, AXIS - wide), vec3(EAST + 0.05, BALCONY, AXIS + wide), Mat::Paving, LIME);
    trim(b, Mat::Marble, vec3(FRONT + 0.02, BALCONY - 0.16, AXIS), vec3(0.1, 0.12, wide + 0.04), SEA);
    for s in [-1f32, 1.] {
        let (top, low) = (vec3(FLIGHT, BALCONY, AXIS + s * (wide - 0.04)), vec3(FLIGHT, FLOOR, AXIS + s * 6.74));
        super::super::craft::steps(b, top, low, 2.02, Mat::Stone);
        // Masonry under the steps, as far as the floor.
        let x = FLIGHT - 1.08;
        let under = |t: f32| top.lerp(low, t).with_x(x) - Y * 0.24;
        // It begins a hand's breadth before the first riser.
        let (a, c) = (under(0.) - Z * (0.05 * s), under(0.935));
        let mut g = Buf { tint: WORN, ..Default::default() };
        let base = |p: Vec3| p.with_y(FLOOR - 0.05);
        let p = [base(a), base(c), c, a];
        let p = if s > 0. { p } else { [p[1], p[0], p[3], p[2]] };
        g.quad(p, -X, p.map(|v| [v.z / 4., v.y / 4.]), [0.8, 0.8, 1., 1.]);
        let e = EAST + 0.02;
        let q = [a.with_y(FLOOR - 0.05).with_x(e), a.with_y(FLOOR - 0.05), a.with_y(BALCONY - 0.3), a.with_y(BALCONY - 0.3).with_x(e)];
        let q = if s > 0. { q } else { [q[1], q[0], q[3], q[2]] };
        g.quad(q, -Z * s, q.map(|v| [v.x / 4., v.y / 4.]), [0.8, 0.8, 1., 1.]);
        cast(b, Mat::Stone, a, &g);
        // String of the stair: it covers the seam between the steps and the masonry.
        let (p, q) = (a + X * 0.03 + Y * 0.03, under(0.985) + X * 0.03 + Y * 0.03);
        angled(b, Mat::Marble, (p + q) * 0.5, vec3(0.07, 0.1, p.distance(q) * 0.5), Quat::from_rotation_arc(Z, (q - p).normalize()), LIME, 0.02);
        // Rail on the open side.
        let rail = |t: f32| top.lerp(low, t).with_x(FRONT + 0.16) + Y * 0.97;
        tube(b, rail(0.), rail(0.97), 0.045, Mat::Gold, BRASS);
        tube(b, rail(0.) - Y * 0.44, rail(0.97) - Y * 0.44, 0.025, Mat::Trim, SEA);
        for k in 0..7 {
            let p = rail(k as f32 * 0.161);
            tube(b, p - Y * 1.02, p + Y * 0.03, 0.036, Mat::Trim, PINE);
            stud(b, p + Y * 0.05, Y, 0.057);
        }
        // The parapet leaves the middle open, for the one who cannot resist.
        for z in [0.86, wide - 0.07] {
            let p = vec3(FRONT + 0.16, BALCONY, AXIS + s * z);
            block(b, Mat::Marble, p + Y * 0.47, vec3(0.13, 0.48, 0.13), LIME);
            turn(b, Mat::Gold, BRASS, p + Y * 0.95, &[(0.12, 0.), (0.06, 0.04), (0.11, 0.12), (0.08, 0.2), (0., 0.25)], 12);
        }
        for y in [0.38, 0.8] {
            let p = vec3(FRONT + 0.16, BALCONY + y, AXIS);
            tube(b, p + Z * s * 0.95, p + Z * s * (wide - 0.15), 0.035, Mat::Gold, BRASS);
        }
        corbel(b, vec3(EAST - 1.5, BALCONY - 0.36, AXIS + s * (wide - 0.03)), -Z * s);
    }
    lamp(b, vec3(FRONT + 0.7, BALCONY + 1.9, AXIS), vec3(1.5, 0.95, 0.5), 8.);
    // Under the balcony the spring comes in through a bronze mouth.
    let front = vec3(FLIGHT - 0.9, FLOOR + 1.62, AXIS);
    stone_arch(b, front, X, 1.27, 0.3, 0.3, LIME);
    for s in [-1., 1.] {
        block(b, Mat::Marble, vec3(front.x, FLOOR + 0.81, AXIS + s * 1.43), vec3(0.15, 0.82, 0.16), LIME);
    }
    let mouth = vec3(EAST - 0.26, FLOOR + 2.12, AXIS);
    sun(b, mouth + X * 0.2, -X, 0.52);
    let g = b.buf(Mat::Gold, mouth);
    g.tint = BRASS;
    g.tube(&[mouth + X * 0.15, mouth - X * 0.14, mouth - X * 0.25 - Y * 0.05], 0.14, 0.11, 12);
    g.tint = Vec3::ONE;
    // The sheet runs level for 0.8 before its top and as far beyond.
    terrain::waterfall(b, mouth + X * 0.55 - Y * 0.03, -X, 0.24, 1.57, 1.3);
    // Trough under the spout; what runs over goes to the basin.
    let (x0, x1) = (17.78, EAST + 0.03);
    block(b, Mat::Marble, vec3(x0, FLOOR + 0.19, AXIS), vec3(0.14, 0.2, 1.27), LIME);
    b.water_rect(vec2(x0 + 0.1, AXIS - 1.6), vec2(x1, AXIS + 1.6), FLOOR + 0.385, 0.33);
    floor(b, vec3(x0, FLOOR - 0.2, AXIS - 1.62), vec3(x1, FLOOR + 0.06, AXIS + 1.62), Mat::Marble, LAGOON);
    terrain::waterfall(b, vec3(x0 + 0.66, FLOOR + 0.4, AXIS), -X, 0.34, 0.45, 0.95);
    lamp(b, vec3(FRONT + 0.3, FLOOR + 1.5, AXIS), vec3(0.3, 1.1, 1.2), 4.6);
}

/// A clinker boat, `done` strakes of five on each side. The ribs show where the planks are missing.
fn boat(b: &mut Builder, p: Vec3, d: Vec3, done: usize, tones: [Vec3; 2]) {
    const LONG: f32 = 3.5;
    let x = Y.cross(d);
    let keel = |u: f32| p + d * (LONG * (u - 0.5)) + Y * (0.27 * (2. * u - 1.).powi(4));
    let point = |u: f32, v: f32, s: f32| {
        let full = 0.03 + 0.66 * (PI * u).sin().max(0.).powf(0.72);
        keel(u) + Y * (0.56 * v + 0.16 * (2. * u - 1.).powi(4) * v) + x * (s * full * (0.16 + 1.5 * v - 0.66 * v * v))
    };
    let line = |v: f32, s: f32| (0..=16).map(|i| point(i as f32 / 16., v, s)).collect::<Vec<_>>();
    let mut g = Buf { tint: BARK, ..Default::default() };
    g.tube(&(0..=16).map(|i| keel(i as f32 / 16.) - Y * 0.02).collect::<Vec<_>>(), 0.055, 0.055, 7);
    for u in [0., 1.] {
        g.tube(&[keel(u) - Y * 0.04, point(u, 1., 0.) + Y * 0.19 + d * (u - 0.5) * 0.2], 0.06, 0.045, 7);
    }
    for k in 1..8 {
        let u = k as f32 / 8.;
        let bow = (0..=10).map(|i| {
            let t = i as f32 / 5. - 1.;
            point(u, t.abs(), t.signum()) - (point(u, t.abs(), t.signum()) - keel(u)).with_y(0.) * 0.06 + Y * 0.02
        });
        g.tube(&bow.collect::<Vec<_>>(), 0.027, 0.027, 6);
    }
    for s in [-1f32, 1.] {
        for j in 0..done {
            g.tint = tones[j % 2];
            let plank = |u: f32, v: f32| {
                let out = (point(0.5, 0.5, s) - point(0.5, 0.5, 0.)).normalize() * 0.018 * (1. - v);
                point(u, (j as f32 + v * 1.06) / 5., s) + out
            };
            g.surface(16, 2, |u, v| plank(if s > 0. { 1. - u } else { u }, v));
            g.tint = tones[j % 2] * 0.82;
            g.surface(16, 2, |u, v| plank(if s > 0. { u } else { 1. - u }, v) - x * s * 0.016);
        }
        g.tint = if done == 5 { SEA } else { NUT };
        g.tube(&line(1.01, s), 0.034, 0.034, 7);
    }
    if done == 5 {
        for (u, v) in [(0.26, 0.66), (0.5, 0.62), (0.74, 0.66)] {
            let (a, c) = (point(u, v, -1.), point(u, v, 1.));
            g.tint = NUT;
            g.bevel_box(Frame3 { at: (a + c) * 0.5, rot: Quat::from_rotation_arc(X, (c - a).normalize()) }, vec3(a.distance(c) * 0.5, 0.022, 0.13), 0.012);
        }
        // A floor inside, so that nobody climbs in and stands in the water.
        g.tint = NUT * 0.9;
        g.surface(16, 2, |u, v| point(u, 0.3, 2. * v - 1.));
    }
    cast(b, Mat::Wood, p, &g);
}

/// The boatyard on the north quay, left as if its owner had only gone up for supper.
fn yard(b: &mut Builder) {
    for x in [6.55, 8.85] {
        for s in [-1., 1.] {
            girder(b, vec3(x, FLOOR - 0.02, 7.72 + 0.5 * s), vec3(x, FLOOR + 0.64, 7.72 + 0.16 * s), 0.05, 0.05, Mat::Wood, PINE);
        }
        block(b, Mat::Wood, vec3(x, FLOOR + 0.66, 7.72), vec3(0.07, 0.06, 0.62), NUT);
    }
    boat(b, vec3(7.7, FLOOR + 0.74, 7.72), X, 3, [NUT, LIME]);
    // Workbench.
    block(b, Mat::Wood, BENCH + Y * 0.614, vec3(1.454, 0.097, 0.501), NUT);
    for d in [-1., 1.] {
        let end = BENCH + X * (1.146 * d);
        block(b, Mat::Wood, end + Y * 0.287, vec3(0.105, 0.288, 0.431), SEA);
        stud(b, end - Z * 0.441 + Y * 0.386, -Z, 0.052);
    }
    // A lantern for the fine work.
    let p = BENCH + vec3(-1.05, 0.711, 0.05);
    turn(b, Mat::Gold, BRASS, p, &[(0.13, 0.), (0.13, 0.03), (0.09, 0.05), (0.09, 0.07)], 12);
    turn(b, Mat::Ember, CREAM, p, &[(0.05, 0.07), (0.075, 0.14), (0.05, 0.24), (0., 0.29)], 10);
    for k in 0..4 {
        let d = yaw_dir(PI * 0.5 * (k as f32 + 0.5)) * 0.1;
        tube(b, p + d + Y * 0.04, p + d + Y * 0.32, 0.009, Mat::Gold, BRASS);
    }
    turn(b, Mat::Gold, BRASS, p, &[(0.14, 0.31), (0.1, 0.36), (0.035, 0.42), (0., 0.42)], 12);
    hoop(b, p + Y * 0.48, Z, 0.055, 0.008, Mat::Gold, BRASS);
    lamp(b, p + Y * 0.3 - Z * 0.35, vec3(1.9, 1.2, 0.6), 5.2);
    // The finished one rides on the black water, tied to a post.
    let post = vec3(6.9, FLOOR, 6.3);
    boat(b, vec3(8.5, LINE - 0.16, 5.), X, 5, [RED, CREAM]);
    turn(b, Mat::Wood, PINE, post, &[(0.12, 0.), (0.11, 0.62), (0.15, 0.68), (0.14, 0.78), (0., 0.83)], 10);
    round(b, post, 0.14, 0.8, Surface::Wood);
    hoop(b, post + Y * 0.56, Y, 0.125, 0.028, Mat::Cloth, SAFFRON);
    let g = b.buf(Mat::Cloth, post);
    g.tint = vec3(0.72, 0.52, 0.31);
    let tie = vec3(6.67, LINE + 0.85, 5.);
    g.tube(&(0..=10).map(|i| {
        let t = i as f32 / 10.;
        (post + Y * 0.55).lerp(tie, t) - Y * (1.1 * t * (1. - t))
    }).collect::<Vec<_>>(), 0.018, 0.018, 6);
    g.tint = Vec3::ONE;
    // Oars against the wall.
    let p = vec3(4.9, FLOOR + 1.15, NORTH - 0.23);
    for k in -2..=2 {
        let at = p + X * k as f32 * 0.36;
        let q = Quat::from_rotation_z(0.05 * k as f32);
        angled(b, Mat::Wood, at, vec3(0.037, 1.15, 0.037), q, NUT, 0.014);
        angled(b, Mat::Trim, at + q * Y * 1.28, vec3(0.085, 0.31, 0.018), q, if k % 2 == 0 { SEA } else { CREAM }, 0.012);
    }
    for y in [0.75, 2.15] {
        trim(b, Mat::Wood, vec3(4.9, FLOOR + y, NORTH - 0.1), vec3(0.97, 0.05, 0.09), PINE);
    }
    b.hull(vec3(3.93, FLOOR, NORTH - 0.3), vec3(5.87, FLOOR + 3., NORTH), Surface::Wood);
    // Boards, a barrel, a coil of rope.
    for (k, (z, dx)) in [(8.87, 0.), (8.6, 0.05), (8.84, -0.06), (8.63, 0.02)].into_iter().enumerate() {
        trim(b, Mat::Wood, vec3(15.54 + dx, FLOOR + 0.06 + 0.1 * (k / 2) as f32, z), vec3(0.92, 0.048, 0.125), if k % 3 == 0 { LIME } else { NUT });
    }
    b.hull(vec3(14.6, FLOOR, 8.47), vec3(16.48, FLOOR + 0.2, 9.), Surface::Wood);
    for (x, z) in [(9.84, 9.), (16.95, 9.02)] {
        let p = vec3(x, FLOOR, z);
        turn(b, Mat::Wood, NUT, p, &[(0.28, 0.), (0.35, 0.24), (0.37, 0.43), (0.35, 0.62), (0.28, 0.86), (0.25, 0.86), (0.24, 0.8), (0., 0.8)], 16);
        for (y, r) in [(0.14, 0.325), (0.72, 0.325)] {
            hoop(b, p + Y * y, Y, r, 0.021, Mat::Trim, PINE);
        }
        round(b, p, 0.37, 0.84, Surface::Wood);
    }
    let coil = vec3(10.55, FLOOR, 7.3);
    for (k, (r, y)) in [(0.27, 0.03), (0.21, 0.035), (0.26, 0.09), (0.2, 0.1), (0.24, 0.15)].into_iter().enumerate() {
        hoop(b, coil + Y * y, Y, r, 0.032, Mat::Cloth, if k % 2 == 0 { FLAXEN } else { LIME });
    }
    // The plan of the boat, pinned over the bench.
    let at = vec3(BENCH.x + 0.1, FLOOR + 2.85, NORTH - 0.055);
    trim(b, Mat::Wood, at + Z * 0.02, vec3(0.93, 0.56, 0.02), BARK);
    trim(b, Mat::Cloth, at - Z * 0.012, vec3(0.84, 0.47, 0.012), BLUE);
    let g = b.buf(Mat::Cloth, at);
    g.tint = CREAM;
    let put = |x: f32, y: f32| at + vec3(x, y, -0.03);
    for v in [0., 0.5, 1.] {
        g.tube(&(0..=12).map(|i| {
            let t = i as f32 / 6. - 1.;
            put(0.62 * t, -0.2 + 0.2 * v + (0.1 + 0.08 * v) * t.powi(4))
        }).collect::<Vec<_>>(), 0.006, 0.006, 5);
    }
    for (x, h) in [(-0.62, 0.17), (0.62, 0.17), (0.05, 0.55)] {
        g.tube(&[put(x, -0.14), put(x, h - 0.14)], 0.006, 0.006, 5);
    }
    g.tube(&[put(0.05, 0.38), put(0.46, 0.06), put(0.05, 0.03)], 0.006, 0.006, 5);
    g.tint = Vec3::ONE;
}
const FLAXEN: Vec3 = vec3(0.84, 0.65, 0.4);

/// The south side keeps what the builders left: jars for oil and grain along the wall, two of them broken.
fn stores(b: &mut Builder) {
    for (k, (x, z, size, lean)) in [
        (4.1, -6.25, 1., 0.), (4.95, -6.4, 0.78, 0.), (7.75, -6.28, 1.08, 0.), (8.75, -6.42, 0.84, 0.), (9.4, -6.1, 0.62, 0.),
        (11.75, -6.3, 1., 0.), (16.02, -6.5, 0.72, 0.), (16.75, -6.45, 0.95, 0.), (-1.55, -6.15, 1.05, 0.), (-0.6, -6.35, 0.8, 0.),
    ].into_iter().enumerate() {
        let p = vec3(x, FLOOR, z);
        let tone = [CLAY, LIME, SEA, RED, CLAY][k % 5];
        let at = |r: f32, y: f32| (r * size, (y + lean) * size);
        turn(b, Mat::Marble, tone, p, &[
            at(0.17, 0.), at(0.2, 0.05), at(0.34, 0.32), at(0.39, 0.56), at(0.34, 0.8), at(0.2, 0.96), at(0.16, 1.06), at(0.21, 1.16), at(0.23, 1.2), at(0.17, 1.2), at(0.13, 1.05),
        ], 20);
        hoop(b, p + Y * 0.67 * size, Y, 0.383 * size, 0.018, Mat::Trim, if k % 2 == 0 { CREAM } else { PINE });
        for s in [-1., 1.] {
            let g = b.buf(Mat::Marble, p);
            g.tint = tone;
            g.tube(&[vec3(0.17 * s, 1.1, 0.), vec3(0.3 * s, 1.07, 0.), vec3(0.33 * s, 0.93, 0.), vec3(0.28 * s, 0.84, 0.)].map(|v| p + v * size), 0.026 * size, 0.026 * size, 7);
            g.tint = Vec3::ONE;
        }
        round(b, p, 0.4 * size, 1.15 * size, Surface::Stone);
    }
    // A bench of stone between two half columns, to sit and listen.
    block(b, Mat::Marble, vec3(13.6, FLOOR + 0.44, -6.5), vec3(0.95, 0.07, 0.34), LIME);
    for s in [-1., 1.] {
        block(b, Mat::Marble, vec3(13.6 + 0.66 * s, FLOOR + 0.18, -6.52), vec3(0.14, 0.2, 0.28), SEA);
    }
}

pub(super) fn build(b: &mut Builder) {
    let (area, grass) = (std::mem::replace(&mut b.area, Area::Vault), b.footprints.len());
    shaft(b);
    passage(b);
    vaults(b);
    walls(b);
    quays(b);
    dais(b);
    balcony(b);
    yard(b);
    stores(b);
    for x in [WEST + 1.5 * WIDE, WEST + 3.5 * WIDE] {
        for s in [-1., 1.] {
            let crown = SPRING + RISE;
            hanging_lamp(b, vec3(x, crown - 2.15, AXIS + DEEP * s), 2.06, 0.34);
        }
    }
    // The lawn grows over all of this.
    b.footprints.truncate(grass);
    b.area = area;
    shed(b);
    for (lo, hi, dir, dist) in [
        (vec3(19.9, -4.2, -4.4), vec3(26.1, 2.4, -0.6), Vec3::ZERO, 2.9),
        (vec3(26.1, -4.3, -4.5), vec3(29.6, -1.5, 3.2), Vec3::ZERO, 2.7),
        (vec3(19.7, -6., AXIS - 1.3), vec3(26.2, -1.5, AXIS + 1.3), Vec3::ZERO, 2.7),
        (vec3(FRONT - 0.3, BALCONY - 0.3, AXIS - 1.6), vec3(19.7, BALCONY + 1., AXIS + 1.6), vec3(-1., -0.2, 0.), 3.4),
    ] {
        b.level.camera_hints.push(crate::world::CameraHint { min: lo, max: hi, dir, dist, fov: 0.983 });
    }
}

#[test]
fn the_floor_keeps_the_cistern_from_the_house() {
    let (hall, stair, quay) = (vec3(5., 1.7, 0.5), vec3(22., 1.6, SHAFT), vec3(1., -7.6, -5.));
    let shaft = |eye, open| hides(Area::Vault, vec3(23., -2., SHAFT), 3.5, eye, open);
    let basin = |eye, open| hides(Area::Vault, vec3(8., -9., AXIS), 6., eye, open);
    assert!(shaft(hall, false) && !shaft(hall, true) && basin(hall, true));
    assert!(!shaft(quay, true) && !basin(quay, true) && hides(Area::Highlands, Vec3::ZERO, 5., quay, true));
    assert!(!hides(Area::Highlands, Vec3::ZERO, 5., stair, true));
    let lit = |pos, eye, open| {
        let mut l = [PointLight { pos, color: Vec3::ONE, radius: 5. }];
        part(&mut l, eye, open);
        if l[0].radius == 0. { 0. } else { l[0].color.x }
    };
    let (table, sun, niche) = (vec3(0., 2., -3.), vec3(0.6, -5., AXIS), vec3(28.7, -2.5, SHAFT));
    assert_eq!([lit(table, hall, true), lit(sun, hall, true), lit(niche, hall, false)], [1., 0., 0.]);
    assert_eq!([lit(table, quay, true), lit(sun, quay, true), lit(niche, stair, true)], [0., 1., 1.]);
}
