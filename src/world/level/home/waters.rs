//! A lion's head fills the swimming court. The blue mosaic continues through
//! a fully submerged arch, beneath the lavender beds, to the rock spring.
use super::*;
const DEPTH: f32 = -4.762;
const LINE: f32 = -0.237;
const TILE: Vec3 = vec3(0.374, 0.787, 0.896);

fn basin(b: &mut Builder, min: Vec2, max: Vec2, m: Mat, tone: Vec3) {
    let lo = vec3(min.x, DEPTH - 0.41, min.y);
    let hi = vec3(max.x, DEPTH, max.y);
    floor(b, lo, hi, m, tone);
    b.water_rect(min, max, LINE, LINE - DEPTH);
    b.level.pools.push(Aabb::new(lo, hi.with_y(LINE)));
}

/// Ends are the top edge, and the normal always points into the pool.
fn coping(b: &mut Builder, a: Vec3, c: Vec3, n: Vec3, style: bool) {
    let axis = (c - a).normalize().abs();
    let span = axis * (a.distance(c) * 0.5);
    let q = (a + c) * 0.5;
    let stone = if style { Mat::PavingDeep } else { Mat::Rock };
    // Meet the underside of the terrace without an invisible step at either end.
    let p = q - n * 0.163;
    floor(
        b,
        p - span - n.abs() * 0.193 + Y * DEPTH - Y * 0.082,
        p + span + n.abs() * 0.193 + Y * (-0.125),
        stone,
        if style { MINT } else { SHADE },
    );
    let inset = n * 0.071 - Y * 0.037;
    let d = (c - a).normalize() * 0.184;
    b.ledge(a + inset + d, c + inset - d, n, true);
    if style {
        for (y, r, mat, tone) in [
            (-0.317, 0.057, Mat::Trim, SEA),
            (-0.885, 0.094, Mat::Trim, SEA),
            (-1.161, 0.064, Mat::Marble, CREAM),
            (-4.453, 0.127, Mat::Marble, MINT),
        ] {
            trim(
                b,
                mat,
                q + Y * y + n * 0.064,
                span * 0.984 + Y * r + n.abs() * 0.044,
                tone,
            )
        }
        let step = (a.distance(c) * 0.72).round() as usize;
        for j in 0..step {
            let v = a.lerp(c, (j as f32 + 0.5) / step as f32);
            let lens = Quat::from_rotation_y(dir_yaw(n)) * Quat::from_rotation_z(0.786);
            for (k, r, tone) in [
                (0.082, 0.265, SEA),
                (0.119, 0.171, LIME),
                (0.156, 0.097, BLUE),
            ] {
                angled(
                    b,
                    Mat::Marble,
                    v + Y * (-2.45) + n * k,
                    vec3(r, r, 0.017),
                    lens,
                    tone,
                    0.012,
                );
            }
        }
    }
}

fn stairs(b: &mut Builder, p: Vec3, n: Vec3, a: f32) {
    let span = n.cross(Y).abs() * a;
    let depth = n.abs() * 0.36;
    for i in 0..7 {
        let end = p + n * (0.36 + 0.72 * i as f32) - Y * (0.222 + i as f32 * 0.274);
        floor(
            b,
            end - span - depth - Y * 0.53,
            end + span + depth,
            Mat::Marble,
            TILE.lerp(CREAM, 0.72 - 0.067 * i as f32),
        );
        let lip = end + n * 0.385 - Y * 0.085;
        trim(
            b,
            Mat::Trim,
            lip,
            span * 0.961 + Y * 0.051 + n.abs() * 0.024,
            if i % 2 == 0 { SEA } else { MINT },
        );
    }
}

fn tunnel(b: &mut Builder) {
    // Swim from right under the sundial across to a second, open-air pool.
    let lo = vec3(9., DEPTH, 20.);
    let hi = vec3(16., -0.898, 24.);
    floor(b, lo - Y * 0.41, hi.with_y(DEPTH), Mat::PavingDeep, BLUE);
    b.level
        .pools
        .push(Aabb::new(lo - Y * 0.277, hi.with_y(LINE)));
    floor(
        b,
        lo.with_y(-1.294) + X * 0.071,
        hi.with_y(-0.498) - X * 0.071,
        Mat::StoneDeep,
        COVE,
    );
    for z in [20., 24.] {
        let d = (22. - z) * 0.5;
        let edge = z - d * 0.183;
        floor(
            b,
            vec3(9.077, DEPTH - 0.088, edge - 0.21),
            vec3(15.919, -0.569, edge + 0.21),
            Mat::StoneDeep,
            vec3(0.643, 0.801, 0.891),
        );
        for j in 0..7 {
            let p = vec3(9.5 + j as f32, -3.748, z);
            let q = Quat::from_rotation_z(PI * 0.25);
            angled(b, Mat::Trim, p, vec3(0.225, 0.225, 0.068), q, MINT, 0.027);
            angled(
                b,
                Mat::Glow,
                p + Z * d * 0.071,
                vec3(0.104, 0.104, 0.016),
                q,
                CREAM,
                0.012,
            );
        }
    }
    for x in [9.187, 12.5, 15.813] {
        for s in [-1., 1.] {
            block(
                b,
                Mat::Marble,
                vec3(x, -3.897, 22. + 1.824 * s),
                vec3(0.209, 0.926, 0.146),
                TILE,
            );
        }
        let mid = vec3(x, -3.062, 22.);
        stone_arch(b, mid, X, 1.702, 0.461, 0.296, MINT);
        lamp(b, mid - Y * 0.239, vec3(0.281, 1.394, 1.836), 4.967);
        for z in [20.586, 23.414] {
            turn(
                b,
                Mat::Glow,
                MINT,
                vec3(x, DEPTH + 0.041, z),
                &[(0.21, -0.038), (0.144, 0.091), (0., 0.154)],
                10,
            );
        }
    }
    for (x, n) in [(9., -X), (16., X)] {
        let center = vec3(x, 0., 22.);
        b.ledge(
            center + Z * 2. + n * 0.057 - Y * 0.049,
            center - Z * 2. + n * 0.057 - Y * 0.049,
            n,
            true,
        );
        let edge = x - n.x * 0.144;
        floor(
            b,
            vec3(edge - 0.175, -1.272, 20.),
            vec3(edge + 0.175, -0.11, 24.),
            Mat::Marble,
            MINT,
        );
        trim(
            b,
            Mat::Trim,
            center - Y * 0.27,
            n.abs() * 0.155 + Z * 1.994 + Y * 0.1,
            SEA,
        );
        for j in -2..=2 {
            let p = vec3(x, -0.783, 22. + 0.702 * j as f32);
            let q = Quat::from_rotation_y(dir_yaw(n)) * Quat::from_rotation_z(0.77);
            angled(
                b,
                Mat::Trim,
                p + n * 0.024,
                vec3(0.205, 0.205, 0.028),
                q,
                SEA,
                0.016,
            );
            stud(b, p + n * 0.055, n, 0.072);
        }
    }
}

fn fountain(b: &mut Builder) {
    let c = vec3(0., 0., 31.057);
    let at = c + Y * 2.197 - Z * 0.826;
    block(
        b,
        Mat::Stone,
        c + Y * 1.093,
        vec3(2.192, 1.288, 0.918),
        LIME,
    );
    block(
        b,
        Mat::Stone,
        c + Y * 2.761,
        vec3(1.081, 0.658, 0.861),
        WALL,
    );
    for s in [-1., 1.] {
        let p = c + X * (s * 2.163);
        block(b, Mat::Marble, p + Y * 1.53, vec3(0.51, 1.57, 1.02), LIME);
        block(
            b,
            Mat::Marble,
            p + Y * 3.143,
            vec3(0.616, 0.116, 1.146),
            SEA,
        );
        turn(
            b,
            Mat::Gold,
            BRASS,
            p + Y * 3.253,
            &[
                (0.374, 0.),
                (0.168, 0.19),
                (0.283, 0.407),
                (0.22, 0.609),
                (0., 0.861),
            ],
            12,
        );
        trim(
            b,
            Mat::Trim,
            p + Y * 1.513 - Z * 1.017,
            vec3(0.193, 1.243, 0.067),
            SEA,
        );
    }
    stone_arch(b, c + Y * 2.207, -Z, 1.09, 2.043, 0.354, LIME);
    hoop(b, at - Z * 0.144, -Z, 0.976, 0.067, Mat::Trim, SEA);
    // The mane is assembled from individual gilt shells.
    let oval = |b: &mut Builder, m, c, q, r, rot| {
        let g = b.buf(m, at);
        g.tint = c;
        ellipse(g, q, r, rot, 12);
        g.tint = Vec3::ONE;
    };
    for k in 0..15 {
        let a = k as f32 * TAU / 15.;
        let r = Quat::from_rotation_z(a);
        oval(
            b,
            Mat::Gold,
            if k % 2 == 0 { BRASS } else { CLAY },
            at + r * Y * 0.78 - Z * 0.223,
            vec3(0.179, 0.364, 0.183),
            r,
        );
    }
    oval(
        b,
        Mat::Marble,
        LIME,
        at - Z * 0.337,
        vec3(0.676, 0.775, 0.488),
        Quat::IDENTITY,
    );
    for s in [-1., 1.] {
        let d = s * X;
        oval(
            b,
            Mat::Gold,
            BRASS,
            at + d * 0.561 + Y * 0.58 - Z * 0.366,
            vec3(0.174, 0.231, 0.147),
            Quat::from_rotation_z(-s * 0.56),
        );
        oval(
            b,
            Mat::Trim,
            PINE,
            at + d * 0.244 + Y * 0.147 - Z * 0.774,
            vec3(0.123, 0.066, 0.067),
            Quat::from_rotation_z(s * 0.35),
        );
        oval(
            b,
            Mat::Marble,
            CREAM,
            at + d * 0.184 - Y * 0.208 - Z * 0.763,
            vec3(0.214, 0.212, 0.184),
            Quat::IDENTITY,
        );
    }
    oval(
        b,
        Mat::Trim,
        PINE,
        at - Y * 0.091 - Z * 0.922,
        vec3(0.166, 0.115, 0.085),
        Quat::IDENTITY,
    );
    let mouth = at - Y * 0.483 - Z * 0.743;
    hoop(b, mouth, -Z, 0.189, 0.062, Mat::Gold, BRASS);
    terrain::waterfall(b, mouth, -Z, 0.268, mouth.y - LINE, 1.191);
    lamp(
        b,
        at - Z * 1.819 - Y * 0.513,
        vec3(1.113, 1.091, 0.913),
        5.4,
    );
}

fn spring(b: &mut Builder) {
    basin(b, vec2(16., 18.), vec2(23., 26.), Mat::Rock, SEA);
    for (a, c, n) in [
        (vec3(16., 0., 18.), vec3(16., 0., 20.), X),
        (vec3(16., 0., 24.), vec3(16., 0., 26.), X),
        (vec3(23., 0., 18.), vec3(23., 0., 26.), -X),
        (vec3(16., 0., 18.), vec3(23., 0., 18.), Z),
        (vec3(16., 0., 26.), vec3(23., 0., 26.), -Z),
    ] {
        coping(b, a - Y * 0.081, c - Y * 0.081, n, false);
    }
    stairs(b, vec3(20.294, 0., 18.), Z, 1.297);
    for (k, (x, y, z, rx, ry, rz)) in [
        (15.817, 0., 25.167, 2.029, 3.335, 2.239),
        (16.092, 0., 28.22, 2.143, 4.687, 2.592),
        (19.473, 0., 27.856, 2.241, 4.093, 2.021),
        (22.724, 0., 27.914, 2.791, 5.524, 2.282),
        (24.463, 0., 25.107, 2.147, 3.846, 2.837),
        (24.877, 0., 21.577, 2.039, 2.947, 2.314),
        (17.4, -3.92, 18.628, 1.422, 1.874, 0.941),
        (22.272, -3.392, 25.422, 1.325, 1.971, 1.293),
    ]
    .into_iter()
    .enumerate()
    {
        let at = vec3(x, y, z);
        terrain::rock(b, at, vec3(rx, ry, rz), 72 + k as i32 * 11);
        if y == 0. {
            terrain::bush(b, at + Y * ry * 0.849, 1.634, 0.33, 712 + k as u32 * 26);
        }
    }
    terrain::waterfall(
        b,
        vec3(19.773, 3.187, 26.813),
        -Z,
        1.079,
        3.187 - LINE,
        2.013,
    );
    terrain::hanging_vines(
        b,
        vec3(21.81, 3.292, 25.514),
        vec3(23.113, 3.294, 24.911),
        -Z,
        2.591,
        828,
    );
    lamp(b, vec3(19., -2.134, 22.), vec3(0.166, 0.839, 1.375), 6.617);
}

fn board(b: &mut Builder) {
    let a = vec3(-10.571, 0., 24.374);
    for j in 0..6 {
        let q = a - X * (2.26 - 0.414 * j as f32) + Y * (0.146 + j as f32 * 0.264);
        block(b, Mat::Wood, q, vec3(0.231, 0.151, 0.861), NUT);
        for s in [-1., 1.] {
            block(
                b,
                Mat::Wood,
                q.with_y(q.y * 0.5) + Z * (0.775 * s),
                vec3(0.084, 0.5 * q.y, 0.061),
                PINE,
            );
        }
    }
    let end = a + X * 4.173;
    floor(
        b,
        a + X * 0.017 - Z * 0.831 + Y * 1.423,
        end + Z * 0.831 + Y * 1.827,
        Mat::Wood,
        SEA,
    );
    for s in [-1., 1.] {
        girder(
            b,
            a + Z * 0.793 * s,
            a + Z * 0.793 * s + X * 1.221 + Y * 1.45,
            0.096,
            0.101,
            Mat::Wood,
            NUT,
        );
        trim(
            b,
            Mat::Trim,
            a + X * 2.08 + Y * 1.841 + Z * (0.714 * s),
            vec3(2.085, 0.023, 0.041),
            BRASS,
        );
    }
    for i in 0..4 {
        trim(
            b,
            Mat::Cloth,
            end - X * (0.168 + i as f32 * 0.205) + Y * 1.848,
            vec3(0.061, 0.018, 0.607),
            CREAM,
        );
    }
    b.ledge(
        end + Y * 1.792 - Z * 0.749,
        end + Y * 1.792 + Z * 0.749,
        X,
        true,
    );
    for s in [-1., 1.] {
        let start = vec3(-9.534, 0., 19.62 + s * 0.806);
        let path = [
            start,
            start + Y * 0.78,
            start + Y * 0.956 + X * 0.153,
            start + Y * 0.956 + X * 0.781,
            start + Y * 0.77 + X * 0.946,
            start - Y * 2.217 + X * 0.946,
        ];
        let mut rail = Buf {
            tint: BRASS,
            ..Default::default()
        };
        rail.tube(&path, 0.052, 0.052, 9);
        cast(b, Mat::Trim, start, &rail);
    }
    for k in 1..=5 {
        let p = vec3(-8.588, -0.397 * k as f32, 19.62);
        tube(b, p - Z * 0.824, p + Z * 0.824, 0.059, Mat::Trim, MINT)
    }
}

// The beach ball is too light to block swimming. Its bottom displaces water
// and the rim of the pool reflects its horizontal velocity. Positions and
// impulses are in metres and seconds, on the same fixed tick as Kaia.
const RADIUS: f32 = 0.349;
const AFLOAT: f32 = LINE + RADIUS - 0.091;

pub(crate) struct Ball {
    pub pos: Vec3,
    vel: Vec3,
    pub twist: Quat,
    pub tapped: bool,
}
impl Default for Ball {
    fn default() -> Self {
        Self {
            pos: vec3(-3.421, AFLOAT, 21.786),
            vel: Vec3::ZERO,
            twist: Quat::from_rotation_z(0.857),
            tapped: false,
        }
    }
}
impl Ball {
    pub(crate) fn reach(&self, chest: Vec3) -> bool {
        chest.distance(self.pos) < 1.733
    }

    pub(crate) fn flick(&mut self, dir: Vec3) {
        self.vel = dir * 6.836 + Y * 4.918;
        self.tapped = true;
    }

    pub(crate) fn advance(&mut self, dt: f32, chest: Vec3, movement: Vec3) -> bool {
        let old = self.pos;
        let d = (self.pos - chest).with_y(0.);
        let len = d.length();
        if len < 0.751 && (self.pos.y - chest.y).abs() < 0.593 {
            let away = d.normalize_or(Z);
            let rel = (movement - self.vel).dot(away);
            self.vel += away * (rel * 1.191 + (0.751 - len) * 13.).max(0.);
        }
        // Progressive buoyancy as the lower cap submerges, drag only in water.
        let wet = ((LINE + RADIUS - self.pos.y) / 0.091).clamp(0., 3.616);
        self.vel.y += dt * (12. * (wet - 1.) - 6.457 * wet.min(1.) * self.vel.y);
        let damping = (-dt * (0.228 + 1.107 * wet.min(1.))).exp();
        self.vel.x *= damping;
        self.vel.z *= damping;
        self.pos += self.vel * dt;
        for (k, lo, hi) in [(0, -9., 9.), (2, 14., 30.)] {
            let min = if k == 0 && (18.419..20.86).contains(&self.pos.z) {
                -8.49
            } else {
                lo
            };
            let limit = self.pos[k].clamp(min + RADIUS, hi - RADIUS);
            if limit != self.pos[k] {
                self.pos[k] = limit;
                self.vel[k] *= -0.711;
            }
        }
        let axis = Y.cross(self.vel);
        self.twist = (Quat::from_scaled_axis(axis * dt * 1.27) * self.twist).normalize();
        old.y > LINE + RADIUS && self.pos.y <= LINE + RADIUS && self.vel.y < -1.879
    }
}

fn beach_ball(b: &mut Builder, h: &mut House) {
    let mut model = Model::new();
    let tones = [CREAM, RED, CREAM, BLUE, CREAM, SAFFRON, CREAM, SEA];
    for (k, c) in tones.into_iter().enumerate() {
        let g = part(&mut model, Mat::Cloth, c);
        g.surface(5, 16, |u, v| {
            let a = TAU * ((k as f32 + u) / 8.);
            let t = PI * (v - 0.5);
            let pinch = 1. - 0.028 * (PI * u).cos().powi(8);
            (yaw_dir(a) * (t.cos() * pinch) + Y * t.sin()) * RADIUS
        });
    }
    for s in [-1., 1.] {
        let at = Y * (0.335 * s);
        ellipse(
            part(&mut model, Mat::Trim, SAFFRON),
            at,
            vec3(0.106, 0.023, 0.106),
            Quat::IDENTITY,
            12,
        );
    }
    h.put(b, model, Vec3::ZERO, Motion::Ball)
}

pub(super) fn build(b: &mut Builder, h: &mut House) {
    beach_ball(b, h);
    basin(b, vec2(-9., 14.), vec2(9., 30.), Mat::Paving, TILE);
    for (a, c, n) in [
        (vec3(-9., 0., 14.), vec3(9., 0., 14.), Z),
        (vec3(-9., 0., 30.), vec3(9., 0., 30.), -Z),
        (vec3(-9., 0., 14.), vec3(-9., 0., 30.), X),
        (vec3(9., 0., 14.), vec3(9., 0., 20.), -X),
        (vec3(9., 0., 24.), vec3(9., 0., 30.), -X),
    ] {
        coping(b, a, c, n, true)
    }
    stairs(b, vec3(0., 0., 14.), Z, 2.184);
    tunnel(b);
    spring(b);
    let p = vec3(0., DEPTH + 0.032, 22.);
    for (r, w, c) in [
        (3.255, 0.061, BLUE),
        (2.983, 0.073, MINT),
        (1.785, 0.042, SEA),
    ] {
        hoop(b, p, Y, r, w, Mat::Marble, c)
    }
    for j in 0..16 {
        let a = j as f32 * PI * 0.125;
        let r = if j % 2 == 0 { 1.293 } else { 0.823 };
        let g = b.buf(Mat::Trim, p);
        g.tint = if j % 2 == 0 { MINT } else { SEA };
        let pt = |w: f32| p + yaw_dir(a + w) * r;
        g.quad(
            [p, pt(-0.182), p + yaw_dir(a) * r * 2.1, pt(0.182)],
            Y,
            [[0., 0.], [0.02, 0.4], [0.5, 1.], [0.918, 0.413]],
            [1., 1., 1., 1.],
        );
        g.tint = Vec3::ONE;
    }
    for sign in [-1., 1.] {
        for z in [17., 27.] {
            lamp(
                b,
                vec3(7.145 * sign, -1.353, z),
                vec3(0.327, 1.441, 1.562),
                6.184,
            );
        }
        for x in [-1., 1.] {
            let q = vec3(8.757 * x, 0., 22. + 8.327 * sign);
            turn(
                b,
                Mat::Marble,
                LIME,
                q,
                &[
                    (0., 0.),
                    (0.397, 0.042),
                    (0.298, 0.191),
                    (0.188, 0.513),
                    (0.388, 0.627),
                    (0., 0.732),
                ],
                12,
            );
            round(b, q, 0.331, 0.681, Surface::Stone);
            turn(
                b,
                Mat::Ember,
                CREAM,
                q,
                &[(0.274, 0.681), (0.224, 0.991), (0., 1.146)],
                9,
            );
            hoop(b, q + Y * 0.973, Y, 0.241, 0.043, Mat::Trim, SEA);
        }
    }
    fountain(b);
    board(b);
}
