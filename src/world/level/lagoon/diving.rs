//! Change the section of the street, not just the colour of its paving.
//! The bath has a breathing court. The low customs ceiling is underwater
//! until the three valves have made enough room for a head above the tide.
use super::*;
use stone::*;

#[derive(Clone, Copy)]
pub(super) struct Reach {
    pub bank: Vec3,
    pub d: Vec3,
    pub len: f32,
    pub w: f32,
    pub bed: f32,
}
pub(super) const HULL: Reach = Reach {
    bank: vec3(10., 2., -49.),
    d: Z,
    len: 37.,
    w: 14.,
    bed: -5.54,
};
pub(super) const BATH: Reach = Reach {
    bank: vec3(-55., 5.5, 0.),
    d: Vec3::NEG_X,
    len: 45.,
    w: 16.,
    bed: -3.11,
};
pub(super) const SCHOOL: Reach = Reach {
    bank: vec3(59., 2., 13.),
    d: Z,
    len: 49.,
    w: 16.5,
    bed: -6.89,
};
pub(super) const CUSTOMS: Reach = Reach {
    bank: vec3(-56., 8., 137.),
    d: Vec3::NEG_X,
    len: 45.,
    w: 14.5,
    bed: -1.35,
};
pub(super) const LOCK: Reach = Reach {
    bank: vec3(-113., 8., 149.),
    d: Z,
    len: 44.,
    w: 17.,
    bed: -1.27,
};
pub(super) const DRAIN: Reach = Reach {
    bank: vec3(44., 2., 88.),
    d: Z,
    len: 30.,
    w: 8.54,
    bed: -4.9,
};
pub(super) const DISTRICTS: [Reach; 7] = [HULL, BATH, SCHOOL, CUSTOMS, LOCK, DRAIN, airworks::SALT];
impl Reach {
    pub fn side(self) -> Vec3 {
        Y.cross(self.d)
    }
    pub fn p(self, t: f32, x: f32) -> Vec3 {
        self.bank + self.d * t + self.side() * x
    }
    pub fn shape(self, along: f32, up: f32, across: f32) -> Vec3 {
        self.d.abs() * along + Y * up + self.side().abs() * across
    }
    pub fn wall(
        self,
        b: &mut Builder,
        t: f32,
        x: f32,
        h: f32,
        l: f32,
        w: f32,
        m: Mat,
        color: Vec3,
    ) {
        let height = (h - self.bed + 0.57) * 0.5;
        solid(
            b,
            m,
            self.p(t, x).with_y(h - height),
            self.shape(l, height, w),
            color,
        );
    }
    pub fn pool(self, b: &mut Builder, well: bool) {
        let a = self.p(0., -self.w);
        let c = self.p(self.len, self.w);
        let top = self.bank.y - 0.49;
        let lo = a.min(c).with_y(self.bed - 0.24);
        let hi = a.max(c).with_y(top);
        slab(
            b,
            self.p(self.len * 0.5, 0.).with_y(self.bed),
            ((hi.x - lo.x) * 0.5) + 0.13,
            ((hi.z - lo.z) * 0.5) + 0.16,
            1.63,
            Mat::PavingDeep,
        );
        if well {
            let mut tide = Model::new();
            buf(&mut tide, Mat::Water).quad(
                [
                    vec3(lo.x, top, hi.z),
                    hi,
                    vec3(hi.x, top, lo.z),
                    vec3(lo.x, top, lo.z),
                ],
                Y,
                [[top - self.bed, 0.]; 4],
                [1.; 4],
            );
            let id = b.model(tide);
            b.level.well = Some((b.level.pools.len(), id));
        } else {
            b.water_rect(vec2(lo.x, lo.z), vec2(hi.x, hi.z), top, top - self.bed);
        }
        b.level.pools.push(Aabb::new(lo, hi));
    }
    fn mouth(self, b: &mut Builder, exit: bool) {
        let inward = if exit { -1. } else { 1. };
        let t = if exit { self.len } else { 0. };
        let height = self.bank.y;
        let q = self.p(t, 0.);
        let width = if self.len <= 30. { 7.58 } else { 9.56 };
        let length = (height - self.bed) * 1.27;
        stair(
            b,
            q,
            q.with_y(self.bed) + self.d * inward * length,
            width,
            Mat::Stone,
        );
        for sign in [-1., 1.] {
            let k = width * 0.5;
            self.wall(
                b,
                t - 1.02 * inward,
                (self.w + k) * 0.5 * sign,
                height + 3.21,
                1.06,
                (self.w - k) * 0.5 + 0.09,
                Mat::Stone,
                WHITE,
            );
            let cap = self.p(t - 1.02 * inward, (self.w + k) * 0.5 * sign) + Y * 3.12;
            painted(
                b,
                Mat::Marble,
                cap,
                self.shape(1.138, 0.126, (self.w - k) * 0.5 + 0.165),
                SEA,
                0.031,
            );
            let p = self.p(t + inward * 0.41, (k + 0.65) * sign);
            let post = p.with_y(self.bed);
            beam(b, post, p + Y * 2.65, 0.36, WHITE);
            buoy(b, p + Y * 2.43, true);
            for y in [-3.41, -2.6, 0.05, 1.96] {
                ring(b.buf(Mat::Trim, p), p + Y * y, Y, 0.378, 0.061, 12);
            }
            // Full cheeks protect the outer edges of the submerged steps.
            // A thin inclined rail here could catch a swimmer by the feet.
            let run = length / 6.;
            for j in 0..6 {
                let x = t + inward * (j as f32 + 0.5) * run;
                let rise = (height - self.bed) / 6.;
                let top = height - j as f32 * rise + 0.32;
                let offset = (k + 0.46) * sign;
                self.wall(
                    b,
                    x,
                    offset,
                    top,
                    run * 0.5 + 0.017,
                    0.57,
                    Mat::StoneDeep,
                    WHITE,
                );
                painted(
                    b,
                    Mat::Marble,
                    self.p(x, offset).with_y(top - 0.13),
                    self.shape(run * 0.5, 0.183, 0.605),
                    SEA,
                    0.046,
                );
            }
        }
    }
    fn bank_walls(self, b: &mut Builder, side: f32, lo: f32, hi: f32) {
        let t = (lo + hi) * 0.5;
        let half = (hi - lo) * 0.5;
        let height = self.bank.y;
        // The long parapets beside the drain are reachable from the
        // quay. Fit the corners of the hull inside the 9 cm chamfer.
        let top = height + if self.len == 20. { 4.43 } else { 4.14 };
        let h = (top - self.bed + 0.57) * 0.5;
        let center = self.p(t, (self.w + 0.95) * side).with_y(top - h);
        let size = self.shape(half + 0.12, h, 1.01);
        let frame = Frame3::at(center);
        b.show_at(Mat::StoneDeep, frame, size, WHITE);
        b.hull_at(frame, size - vec3(0.056, 0.024, 0.056), Surface::Stone);
        for (y, r, shade) in [(1.67, 0.24, SEA), (-1.55, 0.16, BLUE), (-5.46, 0.24, SEA)] {
            let q = self.p(t, (self.w - 0.05) * side) + Y * y;
            painted(b, Mat::Marble, q, self.shape(half, r, 0.21), shade, 0.042);
        }
        let n = ((hi - lo) / 6.5).round().max(1.) as i32;
        for i in 0..n {
            let s = lo + (hi - lo) * (i as f32 + 0.5) / n as f32;
            let q = self.p(s, (self.w - 0.17) * side);
            let base = q.with_y(self.bed);
            let mut block = Buf {
                tint: WHITE,
                ..Default::default()
            };
            block.lathe(
                Frame3::at(base),
                &[
                    (1.06, -0.46),
                    (1.05, 0.71),
                    (0.73, 1.16),
                    (0.61, q.y - self.bed + 2.7),
                    (1., q.y - self.bed + 3.5),
                    (1., q.y - self.bed + 4.25),
                    (0., q.y - self.bed + 4.25),
                ],
                8,
                false,
            );
            b.mesh_hull(&block, Surface::Stone);
            b.buf(Mat::Stone, q).append(&block, Mat4::IDENTITY);
            ring(b.buf(Mat::Trim, q), q - Y * 1.31, Y, 0.74, 0.092, 10);
        }
    }
    fn tunnel(self, b: &mut Builder, t: f32, x: f32, w: f32, d: f32, gate: Option<Flag>) {
        let floor = self.bed;
        let h = self.bank.y;
        let soffit = h - d;
        let p = self.p(t, x).with_y(soffit);
        for (a, c) in [(-self.w - 0.13, x - w), (x + w, self.w + 0.13)] {
            self.wall(
                b,
                t,
                (a + c) * 0.5,
                h + 4.73,
                1.8,
                (c - a) * 0.5 + 0.02,
                Mat::Stone,
                WHITE,
            );
        }
        let half = (h + 5.61 - soffit) * 0.5;
        solid(
            b,
            Mat::StoneDeep,
            p + Y * half,
            self.shape(1.81, half, w + 0.09),
            WHITE,
        );
        for k in [-1., 1.] {
            let a = p + self.d * k * 1.91;
            let r = a + self.d * k * 0.21;
            painted(
                b,
                Mat::Marble,
                a + Y * 0.48,
                self.shape(0.179, 0.57, w + 1.),
                SEA,
                0.045,
            );
            b.hull_at(
                Frame3::at(a + Y * 0.48),
                self.shape(0.163, 0.548, w + 0.958),
                Surface::Stone,
            );
            for s in [-1., 1.] {
                let u = a + self.side() * (w + 0.48) * s;
                let height = (soffit - floor) * 0.5;
                painted(
                    b,
                    Mat::Marble,
                    u - Y * height,
                    self.shape(0.131, height + 0.13, 0.43),
                    BLUE,
                    0.052,
                );
                b.hull_at(
                    Frame3::at(u - Y * height),
                    self.shape(0.164, height + 0.11, 0.415),
                    Surface::Stone,
                );
                for j in 0..4 {
                    let z = u - Y * (0.52 + j as f32 * 0.94) + self.d * 0.14 * k;
                    rod(
                        b,
                        Mat::Gold,
                        z - self.side() * 0.36,
                        z + self.side() * 0.36,
                        0.053,
                        WHITE,
                    );
                }
                buoy(b, u + Y * 0.27 + self.d * k * 0.42, false);
            }
            // The shell above each lintel reads even with effects off.
            for i in -3..=3 {
                let a = i as f32 * 0.29;
                let outer = r + self.side() * a.sin() * 1.06 + Y * 0.85 * a.cos();
                rod(b, Mat::Trim, r + Y * 0.03, outer, 0.072, WHITE);
            }
            lamp(b, r - Y * 1.47, vec3(0.14, 1.31, 1.95), 8.7);
        }
        if let Some(key) = gate {
            let height = (soffit - floor + 0.31) * 0.5;
            let mut m = Model::new();
            buf(&mut m, Mat::Wood).bevel_box(
                Frame3::at(Vec3::ZERO),
                self.shape(0.278, height, w + 0.12),
                0.09,
            );
            for i in -4..=4 {
                let q = self.side() * (i as f32 * w / 4.21);
                buf(&mut m, Mat::Gold).bevel_box(
                    Frame3::at(q),
                    self.shape(0.36, height, 0.076),
                    0.021,
                );
            }
            for k in [-1., 1.] {
                ring(
                    buf(&mut m, Mat::Trim),
                    self.d * 0.419 * k,
                    self.d,
                    1.17,
                    0.097,
                    24,
                );
            }
            heights::moving(
                b,
                m,
                p - Y * (height - 0.10),
                self.shape(0.297, height, w + 0.07),
                Quat::IDENTITY,
                Y * (height * 2. + 0.35),
                key,
            );
        }
        b.item(Pickup::Gem, p - Y * 1.76);
    }
}

fn vault(b: &mut Builder, r: Reach, at: f32, sun: Vec3) {
    let pocket = Reach {
        bank: r.p(at, r.w),
        d: r.side(),
        len: sun.x - r.bank.x - r.w,
        w: 5.7,
        bed: r.bed,
    };
    pocket.pool(b, false);
    for side in [-1., 1.] {
        pocket.bank_walls(b, side, 0., pocket.len);
    }
    pocket.tunnel(b, 4., 0., 3.71, 3.04, None);
    pocket.mouth(b, true);
    // The brass rim of a dry diving bell is just higher than the tide.
    let pad = sun + X * 3.7;
    slab(b, pad, 3.79, 5.67, 10.44, Mat::Marble);
    slab(b, pad + Y * 0.29, 1.16, 1.16, 0.35, Mat::Stone);
    b.item(Pickup::Secret, pad + Y * 0.92);
    b.leg(Move::Walk, pad - Z * 3., pad);
    for i in 0..8 {
        let a = TAU * i as f32 / 8.;
        let p = pad + vec3(a.cos(), 0., a.sin()) * 5.3;
        if p.x < pad.x - 2.1 {
            continue;
        }
        beam(b, p - Y * 8.1, p + Y * 4.36, 0.23, WHITE);
    }
    let roof = pad + Y * 3.9;
    let mut bell = Buf::default();
    bell.lathe(
        Frame3::at(roof),
        &[
            (5.97, -0.19),
            (6., 0.24),
            (4.67, 0.81),
            (4.31, 2.3),
            (3.21, 3.22),
            (1.23, 4.06),
            (0., 4.37),
        ],
        20,
        true,
    );
    let mut brim = Buf::default();
    ring(&mut brim, roof, Y, 5.89, 0.19, 24);
    b.mesh_hull(&brim, Surface::Stone);
    b.mesh_hull(&bell, Surface::Stone);
    b.buf(Mat::Gold, roof).append(&bell, Mat4::IDENTITY);
    b.buf(Mat::Trim, roof).append(&brim, Mat4::IDENTITY);
    buoy(b, pad + Y * 2.66, true);
    chain(b, pad + Y * 7.1, pad + Y * 3.26);
}

pub(super) fn build(b: &mut Builder) {
    for r in DISTRICTS {
        r.pool(b, r.bank == CUSTOMS.bank);
        r.mouth(b, false);
        r.mouth(b, true);
        r.bank_walls(b, -1., 0., r.len);
        if r.bank == HULL.bank || r.bank == LOCK.bank {
            let t = if r.bank == HULL.bank { 18. } else { 21.8 };
            r.bank_walls(b, 1., 0., t - 5.74);
            r.bank_walls(b, 1., t + 5.74, r.len);
            vault(b, r, t, r.p(t, r.w + 20.));
        } else {
            r.bank_walls(b, 1., 0., r.len);
        }
        b.level.shafts.push((
            r.p(r.len * 0.45, 0.) + Y * 16.,
            r.p(r.len * 0.54, 1.2).with_y(r.bed),
            3.12,
        ));
    }
    airworks::SALT.tunnel(b, 14.4, 0., 4.221, 3.123, None);
    HULL.tunnel(b, 13., 0., 5.13, 2.81, None);
    HULL.tunnel(b, 24., -2.44, 5.12, 2.94, None);
    BATH.tunnel(b, 15., 3.3, 4.58, 3.21, Some(JarVent));
    BATH.tunnel(b, 30., -3.3, 4.5, 3.84, None);
    SCHOOL.tunnel(b, 15., -3.71, 5.12, 3.3, Some(FerryRudder));
    SCHOOL.tunnel(b, 33., 3.91, 5.16, 3.75, None);
    DRAIN.tunnel(b, 13.5, 0., 4.34, 2.43, Some(SchoolBell));
    CUSTOMS.tunnel(b, 15., 2.4, 4.41, 5.15, Some(AirLock));
    CUSTOMS.tunnel(b, 30., -2.2, 4.96, 5.11, None);
    let roof = CUSTOMS.p(22.5, 0.);
    solid(
        b,
        Mat::Marble,
        roof + Y * 0.21,
        vec3(6.11, 1.31, 14.83),
        SEA,
    );
    for side in [-1., 1.] {
        let q = roof + Z * 4.81 * side - Y * 1.21;
        rod(b, Mat::Ember, q - X * 5.56, q + X * 5.56, 0.071, WHITE);
        lamp(b, q - Y * 0.78, vec3(1.41, 0.68, 0.29), 7.71);
    }
    LOCK.tunnel(b, 14.69, -2.41, 4.61, 3.84, Some(TailPin));
    LOCK.tunnel(b, 29.41, 3.38, 4.7, 3.69, None);
    // The submerged classroom has its own low door to the shell arcade.
    slab(b, vec3(40., 2., 81.78), 6.12, 6.24, 10.56, Mat::Paving);
    slab(b, vec3(44., 2., 120.), 6.29, 2.065, 9.74, Mat::Stone);
    stair(
        b,
        vec3(44., 2., 122.),
        vec3(44., 8., 133.84),
        6.08,
        Mat::Stone,
    );
}
