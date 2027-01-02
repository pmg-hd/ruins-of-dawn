//! The dawn lens and the gate that its light opens. She turns the lens in the upper hall, and the sun in it reaches over the nest to the
//! gate of the treasury. It has hardly moved when the bird brings the storm: no light, no gate. When the bird is free and the sky clear,
//! the light comes back by itself, and the bird shows her where. And when the relic is hers, she sees the way home open.
use super::{arena::NEST, *};
use terrain::smooth;

/// Across the floor of the hall, towards the gate.
pub(super) fn aim() -> Vec3 {
    (gate() - H).with_y(0.).normalize()
}
/// Threshold of the treasury, on the eastern rim of the nest.
pub(super) fn gate() -> Vec3 {
    NEST + X * 17.9
}
pub(super) fn handle() -> Vec3 {
    H + aim() * 4.6
}
pub(super) fn lens() -> Vec3 {
    H + aim() * 7.3 + Y * 3.15
}
/// The sun on the two leaves of the gate.
pub(super) fn emblem() -> Vec3 {
    gate() + vec3(0.18, 2.55, 0.)
}
/// How far a leaf slides, and how wide the crack is that the first light opens.
pub(super) const SLIDE: f32 = 1.72;
const CRACK: f32 = 0.34;
const GILT: Vec3 = vec3(1., 0.84, 0.5);

/// Seconds after she has turned the lens: the light is on its way, arrives, the bird cries, the gate falls shut, and it is over.
const SHOOTS: f32 = 1.6;
const ARRIVES: f32 = 2.2;
const CRIES: f32 = 4.6;
const SLAMS: f32 = 4.85;
const OVER: f32 = 7.0;
/// Seconds after the bird is free: it flies to its perch over the gate, the light returns, the lock turns, the leaves open.
const CUTS: f32 = 3.5;
const LANDS: f32 = 5.5;
const RETURNS: f32 = 5.9;
const OPENS: f32 = 7.1;
const SEEN: f32 = 9.6;
/// Seconds after the relic is hers in which she watches the grate sink and the garden rise.
const HOMEWARD: f32 = 2.9;

#[derive(Clone, Debug, Default)]
pub struct Dawn {
    turned: bool,
    /// Running times of the three moments, and whether she still watches.
    first: Option<f32>,
    second: Option<f32>,
    third: Option<f32>,
    watching: bool,
    opened: bool,
    left: bool,
    /// Head of the freed bird, where she stood, and the camera for both of them.
    bird: Option<Vec3>,
    her: Vec3,
    eye: Option<Vec3>,
}

impl Dawn {
    pub(super) fn restore(keys: &Keys) -> Self {
        Self { turned: keys.contains(&DawnLens), opened: keys.contains(&VaultOpen), left: keys.contains(&SkyOpen), ..Self::default() }
    }
    pub(super) fn looking(&self) -> bool {
        self.watching && (self.first.is_some() || self.second.is_some() || self.third.is_some())
    }
    pub(crate) fn cries(&self) -> bool {
        self.first.is_some_and(|t| (CRIES - 0.15..OVER - 0.7).contains(&t))
    }
    pub(super) fn look_away(&mut self) {
        // Long enough to see that something happens.
        if self.first.is_some_and(|t| t > 0.8) || self.second.is_some_and(|t| t > 0.8) || self.third.is_some_and(|t| t > 0.8) {
            self.watching = false;
        }
    }
    /// The freed bird, if there is one, and where she stands.
    pub(crate) fn mind(&mut self, bird: Option<Vec3>, her: Vec3) {
        (self.bird, self.her) = (bird, her);
    }
    pub(crate) fn tick(&mut self, dt: f32, keys: &mut Keys, ev: &mut Vec<Event>) {
        if keys.contains(&DawnLens) && !self.turned {
            (self.turned, self.watching) = (true, true);
            self.first = Some(0.);
            ev.push(Event::Sfx(Sfx::BlockPush, lens()));
        }
        if keys.contains(&SimurghFallen) && !keys.contains(&VaultOpen) && self.second.is_none() {
            (self.first, self.second, self.watching, self.eye) = (None, Some(0.), true, None);
        }
        if keys.contains(&SkyOpen) && !self.left {
            (self.left, self.third, self.watching) = (true, Some(0.), true);
            ev.extend([Event::Sfx(Sfx::DoorOpen, treasury::HALL - Z * 6.), Event::Rumble(0.3, 0.5)]);
        }
        let step = |t: &mut f32| {
            let before = *t;
            *t += dt;
            let now = *t;
            move |at: f32| before < at && now >= at
        };
        if let Some(t) = &mut self.first {
            let passed = step(t);
            if passed(SHOOTS) { ev.extend([Event::Sfx(Sfx::Chime, lens()), Event::Burst(Burst::Sparkle, lens(), Y)]); }
            if passed(ARRIVES) { ev.extend([Event::Sfx(Sfx::Relic, emblem()), Event::Burst(Burst::Magic, emblem(), -X)]); }
            if passed(3.1) { ev.push(Event::Sfx(Sfx::DoorOpen, emblem())); }
            if passed(CRIES) { ev.extend([Event::Sfx(Sfx::BossRoar, NEST + vec3(0., 8., 14.)), Event::Shake(0.5), Event::Rumble(0.7, 0.6)]); }
            if passed(SLAMS) { ev.extend([Event::Sfx(Sfx::BossSlam, emblem()), Event::Burst(Burst::Dust, gate(), -X)]); }
            if *t >= OVER { self.first = None; }
        }
        if let Some(t) = &mut self.second {
            if *t == 0. { self.eye = self.bird.map(|b| seat(b, self.her)); }
            let passed = step(t);
            if passed(RETURNS) { ev.extend([Event::Sfx(Sfx::Relic, emblem()), Event::Burst(Burst::Magic, emblem(), -X)]); }
            if passed(OPENS) { ev.extend([Event::Sfx(Sfx::DoorOpen, emblem()), Event::Burst(Burst::Dust, gate(), Y), Event::Rumble(0.5, 0.9)]); }
            if *t >= OPENS && keys.insert(VaultOpen) { self.opened = true; }
            if *t >= SEEN { self.second = None; }
        } else if keys.contains(&VaultOpen) {
            self.opened = true;
        }
        if let Some(t) = &mut self.third {
            let passed = step(t);
            if passed(1.1) { ev.push(Event::Sfx(Sfx::BlockPush, treasury::HALL - Z * 14.)); }
            if *t >= HOMEWARD { self.third = None; }
        }
    }

    /// How far the lens has turned, 0..1.
    fn lens_turn(&self) -> f32 {
        self.first.map_or(if self.turned { 1. } else { 0. }, |t| smooth(0.1, SHOOTS, t))
    }
    /// How far the light reaches from the lens to the gate, and how strong it is.
    fn light(&self) -> (f32, f32) {
        match (self.first, self.second) {
            (Some(t), _) => (smooth(SHOOTS, ARRIVES, t), 1. - smooth(CRIES, CRIES + 0.5, t)),
            (_, Some(t)) => (smooth(RETURNS - 0.5, RETURNS, t), smooth(RETURNS - 0.5, RETURNS, t)),
            _ => (1., if self.opened { 0.8 } else { 0. }),
        }
    }
    fn leaves(&self) -> f32 {
        match (self.first, self.second) {
            (Some(t), _) => CRACK * smooth(3.1, 4.1, t) * (1. - smooth(SLAMS - 0.16, SLAMS, t)),
            (_, Some(t)) => SLIDE * smooth(OPENS, OPENS + 1.6, t),
            _ => if self.opened { SLIDE } else { 0. },
        }
    }
    /// The lock on the gate, in radians.
    fn lock(&self) -> f32 {
        let run = |from: f32, t: f32| PI * 0.5 * smooth(from, from + 1.1, t);
        match (self.first, self.second) {
            (Some(t), _) => run(ARRIVES, t) - PI * 0.5 * smooth(SLAMS - 0.1, SLAMS + 0.15, t),
            (_, Some(t)) => run(RETURNS, t),
            _ => if self.opened { PI * 0.5 } else { 0. },
        }
    }

    pub(super) fn view(&self, c: &mut Camera, reduced: bool) {
        if !self.looking() { return; }
        let pan = |t: f32| if reduced { 0. } else { t };
        let door = |c: &mut Camera, t: f32| {
            c.eye = NEST + vec3(2.6 + pan(t) * 0.35, 2.5, 0.35);
            c.target = gate() + Y * 3.2;
            c.fov_y = 0.72;
        };
        if let Some(t) = self.first {
            if t < SHOOTS + 0.35 {
                let side = Y.cross(aim());
                c.eye = lens() - aim() * (6.4 - pan(t) * 0.2) + side * 3.4 - Y * 1.1;
                c.target = lens() + Y * 0.15 - side * 0.3;
                c.fov_y = 0.86;
            } else if t < CRIES - 0.1 {
                door(c, t - SHOOTS);
            } else {
                // The bird on its perch, before the sky goes dark.
                c.eye = NEST + vec3(-3.4, 2.1, 1.5 + pan(t - CRIES) * 0.5);
                c.target = NEST + vec3(0., 7.4, 14.);
                c.fov_y = 0.8;
            }
        } else if let Some(t) = self.third {
            let run = pan(smooth(0., HOMEWARD, t));
            c.eye = treasury::HALL + vec3(-3.3 + 0.5 * run, 2.35, 4.3 - 0.9 * run);
            c.target = treasury::HALL + vec3(0.3, 0.55 - 0.35 * run, -9.);
            c.fov_y = 0.84;
        } else if let Some(t) = self.second {
            match (self.eye, self.bird) {
                (Some(eye), Some(bird)) if t < CUTS => {
                    c.eye = eye;
                    c.target = bird.with_y(bird.y.clamp(NEST.y + 1.1, NEST.y + 5.)) ;
                    c.fov_y = 0.9;
                }
                _ => {
                    door(c, t - CUTS);
                    // Up to where it lands first, then down to what opens.
                    let high = if reduced { 0. } else { 1. - smooth(LANDS, LANDS + 0.9, t) };
                    c.target.y += 2.6 * high;
                    c.fov_y = 0.72 + 0.16 * high;
                }
            }
        }
    }

    /// Everything about the two moments that is light.
    pub(crate) fn shine(&self, f: &mut Frame, keys: &Keys) {
        let eye = f.camera.eye;
        if eye.distance(lens()) > 90. { return; }
        let mut sprite = |pos: Vec3, size: f32, color: Vec4, sprite: Sprite, stretch: Vec3| {
            f.particles.push(Particle { pos, size, rot: 0., color, sprite, additive: true, stretch });
        };
        let (reach, strong) = self.light();
        let storm = keys.contains(&DawnLens) && !keys.contains(&SimurghFallen) && self.first.is_none_or(|t| t > CRIES);
        let sun = if storm { self.first.map_or(0., |t| 1. - smooth(CRIES, CRIES + 0.5, t)) } else { 1. };
        // The sun falls through the slit of the dome into the glass.
        if sun > 0. {
            let way = vec3(1.1, 9.5, -1.3);
            sprite(lens() + way, 0.62, vec4(1., 0.9, 0.66, 0.3 * sun), Sprite::Beam, -way);
            sprite(lens(), 1.5, GILT.extend(0.22 * sun), Sprite::Soft, Vec3::ZERO);
        }
        let turn = self.lens_turn();
        if turn < 1. && sun > 0. {
            // Without an aim the glass only throws a spot on the floor of the hall.
            let k = 1. - turn;
            let spot = H + aim() * (6.1 + 1.4 * turn) + Y.cross(aim()) * 1.1 * k + Y * 0.1;
            sprite(lens(), 0.34, GILT.extend(0.24 * k), Sprite::Beam, spot - lens());
            sprite(spot, 0.9, GILT.extend(0.4 * k), Sprite::Soft, Vec3::ZERO);
        }
        if reach > 0. && strong > 0. && turn > 0.9 {
            let way = emblem() - X * 0.1 - lens();
            let pulse = 0.94 + 0.06 * (f.time * 3.1).sin();
            sprite(lens(), 0.16, vec4(1., 0.97, 0.85, 0.95 * strong), Sprite::Beam, way * reach);
            sprite(lens(), 0.5 * pulse, GILT.extend(0.42 * strong), Sprite::Beam, way * reach);
            // Dust that drifts through it.
            for n in 0..26 {
                let h = |s: i32| terrain::hash(n, s, 733);
                let k = (h(1) + f.time * 0.013 * (0.5 + h(2))).fract();
                if k > reach { continue; }
                let off = vec3(h(3) - 0.5, h(4) - 0.5, h(5) - 0.5) * 0.7;
                sprite(lens() + way * k + off, 0.035, vec4(1., 0.95, 0.8, 0.8 * strong * (f.time * (0.7 + h(6)) + 9. * h(7)).sin().max(0.)), Sprite::Spark, Vec3::ZERO);
            }
            if reach > 0.98 {
                let open = self.leaves() / SLIDE;
                let fire = strong * (1. - 0.65 * open);
                sprite(emblem() - X * 0.14, 2.4 * pulse, GILT.extend(0.55 * fire), Sprite::Soft, Vec3::ZERO);
                sprite(emblem() - X * 0.16, 1.7, vec4(1., 0.95, 0.8, 0.5 * fire), Sprite::Star, Vec3::ZERO);
                f.lights.push(PointLight { pos: emblem() - X * 1.3, color: GILT * 2.4 * fire, radius: 9. });
            }
        }
        // The bird answers the light with a stroke of lightning behind it.
        if let Some(t) = self.first {
            let age = t - CRIES;
            let glow = if age < 0. { 0. } else { (-age * 5.).exp() + 0.8 * if age > 0.22 { (-(age - 0.22) * 6.).exp() } else { 0. } };
            if glow > 0.02 {
                let top = NEST + vec3(7., 30., 31.);
                let bend = |k: i32| top + vec3(-7.5, -24., 0.) * (k as f32 / 7.) + vec3(terrain::hash(k, 3, 515) - 0.5, 0., 0.) * 4.5;
                for k in 0..7 {
                    for (size, a) in [(0.16, 1.), (0.9, 0.35)] {
                        f.particles.push(Particle { pos: bend(k), size, rot: 0., color: vec4(0.72, 0.95, 1., a * glow.min(1.)), sprite: Sprite::Beam, additive: true, stretch: bend(k + 1) - bend(k) });
                    }
                }
                f.lights.push(PointLight { pos: NEST + vec3(0., 9., 16.5), color: vec3(0.6, 0.9, 1.) * 4. * glow, radius: 22. });
            }
        }
        // What lies behind the gate shines through the gap.
        let gap = self.leaves();
        if gap > 0.01 && !keys.contains(&Astrolabe) {
            let wide = (gap / SLIDE).sqrt();
            // Soft at both ends: each starts as far behind the gate as it reaches out of it.
            for n in -3..=3 {
                let k = n as f32;
                let to = vec3(-6.2 - 0.7 * (k * 2.3).sin(), -1.5 - 0.25 * (k * 1.7).cos(), k * (0.3 + 1.1 * wide));
                let breath = 0.8 + 0.2 * (f.time * 0.7 + k * 1.9).sin();
                let mid = gate() + vec3(0.2, 1.75, k * gap * 0.22);
                f.particles.push(Particle { pos: mid - to * 0.9, size: 0.35 + 0.55 * wide, rot: 0., color: GILT.extend((0.16 * wide + 0.07) * breath), sprite: Sprite::Spark, additive: true, stretch: to * 1.8 });
            }
            f.lights.push(PointLight { pos: gate() + vec3(-0.5, 1.7, 0.), color: GILT * 1.5 * wide, radius: 7. });
        }
    }

    pub(super) fn pose(&self, m: &Works, mut put: impl FnMut(usize, Vec3, Quat)) {
        let rest = Quat::from_rotation_arc(Z, (emblem() - lens()).normalize());
        let away = 1. - self.lens_turn();
        put(m.glass, lens(), rest * Quat::from_rotation_x(0.9 * away) * Quat::from_rotation_z(2.4 * away));
        let gap = self.leaves();
        for (k, s) in [-1., 1.].into_iter().enumerate() {
            put(m.leaves[k], gate() + vec3(0.32, 0., s * gap), Quat::IDENTITY);
        }
        // The lock sits on the northern leaf.
        put(m.lock, emblem() + Z * gap, Quat::from_rotation_x(self.lock()));
    }
}

/// A place from which both can be seen, clear of the piers.
fn seat(bird: Vec3, her: Vec3) -> Vec3 {
    let flat = (her - bird).with_y(0.);
    let back = flat.normalize_or(-Z);
    let far = (flat.length() + 1.5).clamp(5.2, 8.2);
    let clear = |eye: Vec3| {
        let way = (bird - eye).with_y(0.);
        (eye - NEST).with_y(0.).length() < 15.5
            && (0..8).all(|k| {
                let pier = NEST + yaw_dir((k as f32 + 0.5) * PI * 0.25) * 12.6;
                let t = ((pier - eye).with_y(0.).dot(way) / way.length_squared()).clamp(0., 1.);
                (pier - eye - way * t).with_y(0.).length() > 1.7
            })
    };
    let all = [0.42_f32, -0.42, 0.8, -0.8, 1.3, -1.3, 1.9, -1.9, 2.6].map(|a| bird + Quat::from_rotation_y(a) * back * far);
    let eye = all.into_iter().find(|e| clear(*e)).unwrap_or(all[0]);
    eye.with_y(NEST.y + 1.75)
}

/// What moves.
pub(super) struct Works {
    glass: usize,
    leaves: [usize; 2],
    lock: usize,
}

/// The relic, one metre from its middle to its longest point.
pub(super) fn astrolabe() -> Model {
    let mut m = Model::new();
    for j in 0..3 {
        let tilt = Quat::from_rotation_y(j as f32 * PI / 3.);
        let path: Vec<_> = (0..=48).map(|i| { let a = i as f32 * TAU / 48.; tilt * vec3(a.sin(), a.cos(), 0.) * (0.8 - j as f32 * 0.09) }).collect();
        buf(&mut m, Mat::Gold).tube(&path, 0.043, 0.043, 9);
    }
    for a in 0..12 {
        let d = Quat::from_rotation_z(a as f32 * PI / 6.) * Y;
        buf(&mut m, Mat::Trim).tube(&[d * 0.59, d], 0.075, 0.017, 8);
    }
    buf(&mut m, Mat::Ember).lathe(Frame3::at(Vec3::ZERO), &[(0., -0.48), (0.32, -0.1), (0.26, 0.17), (0., 0.48)], 8, false);
    m
}

pub(super) fn build(b: &mut Builder) -> Works {
    let (d, side) = (aim(), Y.cross(aim()));
    let c = lens();
    // The glass in its ring, with the sun around the rim. Its axis is Z.
    let mut glass = Model::new();
    let lie = Frame3 { at: Vec3::ZERO, rot: Quat::from_rotation_x(PI / 2.) };
    buf(&mut glass, Mat::Gold).lathe(lie, &[(1.5, -0.13), (1.72, -0.13), (1.78, 0.), (1.72, 0.13), (1.5, 0.13), (1.47, 0.), (1.5, -0.13)], 40, false);
    let curve: Vec<_> = (0..=7).map(|k| { let r = 1.48 * k as f32 / 7.; (r, -0.27 * (1. - (r / 1.48).powi(2)) - 0.02) }).collect();
    for turn in [0., PI] {
        let face = Frame3 { at: Vec3::ZERO, rot: Quat::from_rotation_y(turn) * lie.rot };
        let g = buf(&mut glass, Mat::Shaft);
        g.tint = vec3(0.9, 1., 1.);
        g.lathe(face, &curve, 32, true);
    }
    for k in 0..24 {
        let a = k as f32 * TAU / 24.;
        let r = vec3(a.cos(), a.sin(), 0.);
        buf(&mut glass, Mat::Gold).tube(&[r * 1.74, r * if k % 2 == 0 { 2.06 } else { 1.92 }], 0.055, 0.012, 6);
        if k % 6 == 0 {
            buf(&mut glass, Mat::Glow).lathe(Frame3::at(r * 1.62 - Z * 0.13), &[(0., -0.09), (0.09, 0.), (0., 0.09)], 8, false);
        }
    }
    // A fork of bronze carries it, on a drum with a toothed ring.
    let foot = c.with_y(H.y);
    b.hull_at(Frame3::yaw(foot + Y * 0.3, dir_yaw(d)), vec3(1.5, 0.36, 0.62), Surface::Stone);
    b.show_at(Mat::PavingDeep, Frame3::yaw(foot + Y * 0.12, dir_yaw(d)), vec3(2.5, 0.16, 0.72), Vec3::ONE);
    b.buf(Mat::Marble, foot).lathe(Frame3::at(foot), &[(1.02, 0.2), (1.02, 0.42), (0.86, 0.5), (0.86, 0.66), (0., 0.66)], 24, false);
    ring(b, foot + Y * 0.56, X, Z, 0.95, 0.07, Mat::Gold);
    for k in 0..24 {
        let out = yaw_dir(k as f32 * TAU / 24.);
        b.show_at(Mat::Gold, Frame3::yaw(foot + Y * 0.56 + out * 1.04, k as f32 * TAU / 24.), vec3(0.05, 0.06, 0.07), Vec3::ONE);
    }
    for s in [-1., 1.] {
        let hub = c + side * 2.16 * s;
        let mut arm = Buf::default();
        arm.tube(&[foot + Y * 0.45 + side * 0.5 * s, foot + Y * 0.85 + side * 1.35 * s, foot + Y * 1.9 + side * 2.02 * s, hub], 0.16, 0.11, 10);
        b.buf(Mat::Gold, foot).append(&arm, Mat4::IDENTITY);
        b.hull_at(Frame3::yaw(foot + Y * 1.9 + side * 2.1 * s, dir_yaw(d)), vec3(0.16, 1.5, 0.18), Surface::Metal);
        b.buf(Mat::Gold, hub).tube(&[hub - side * 0.35 * s, hub + side * 0.16 * s], 0.13, 0.2, 12);
        b.buf(Mat::Ember, hub).lathe(Frame3 { at: hub + side * 0.16 * s, rot: Quat::from_rotation_arc(Y, side * s) }, &[(0.13, 0.), (0.09, 0.07), (0., 0.1)], 12, true);
    }
    // A chain runs from the wheel to the drum, and a line of brass in the floor on to the gate.
    for s in [-1., 1.] {
        b.buf(Mat::Gold, foot).tube(&[handle() + d * 1.3 + side * 0.16 * s + Y * 0.1, foot - d * 0.7 + side * 0.3 * s + Y * 0.3], 0.035, 0.035, 6);
    }
    let leaves = [-1., 1.].map(|s| {
        let mut m = Model::new();
        let half = vec3(0.1, 2.25, 0.89);
        let mid = vec3(0., 2.25, s * 0.885);
        buf(&mut m, Mat::PavingDeep).bevel_box(Frame3::at(mid), half, 0.03);
        for (y, h) in [(0.16, 0.13), (4.36, 0.13), (1.02, 0.045), (4.08, 0.045)] {
            buf(&mut m, Mat::Gold).bevel_box(Frame3::at(mid.with_y(y) - X * 0.03), vec3(0.11, h, 0.88), 0.02);
        }
        for z in [0.05, 1.72] {
            buf(&mut m, Mat::Gold).bevel_box(Frame3::at(vec3(-0.03, 2.25, s * z)), vec3(0.11, 2.22, 0.045), 0.02);
        }
        // Half of the great astrolabe on each.
        let center = vec3(-0.15, 2.55, 0.);
        for (r, w) in [(1.42, 0.075), (1.22, 0.035), (0.96, 0.05)] {
            let arc: Vec<_> = (0..=24).map(|k| { let a = PI * k as f32 / 24.; center + vec3(0., a.cos(), s * a.sin()) * r }).collect();
            buf(&mut m, Mat::Gold).tube(&arc, w, w, 8);
        }
        for k in 0..12 {
            let a = PI * (k as f32 + 0.5) / 12.;
            let r = vec3(0., a.cos(), s * a.sin());
            buf(&mut m, Mat::Gold).tube(&[center + r * 1.24, center + r * 1.4], 0.03, 0.03, 5);
            if k % 2 == 0 && center.y + a.cos() * 1.62 < 4.0 {
                buf(&mut m, Mat::Trim).tube(&[center + r * 1.5, center + r * if k % 4 == 0 { 1.68 } else { 1.6 }], 0.05, 0.01, 5);
            }
        }
        // Stars around it.
        for (y, z) in [(0.55, 0.5), (0.7, 1.25), (3.9, 1.35), (1.35, 1.52)] {
            buf(&mut m, Mat::Gold).lathe(Frame3 { at: vec3(-0.11, y, s * z), rot: Quat::from_rotation_z(PI / 2.) }, &[(0.075, 0.), (0.02, 0.03), (0., 0.05)], 5, false);
        }
        b.model(m)
    });
    // The lock: a sun of eight rays over the seam. Its axis is X.
    let mut lock = Model::new();
    let face = Frame3 { at: -X * 0.02, rot: Quat::from_rotation_z(PI / 2.) };
    buf(&mut lock, Mat::Gold).lathe(face, &[(0.44, 0.), (0.44, 0.07), (0.36, 0.12), (0.2, 0.12), (0.17, 0.17), (0., 0.19)], 28, false);
    buf(&mut lock, Mat::Ember).lathe(face, &[(0.17, 0.165), (0.12, 0.22), (0., 0.25)], 16, true);
    for k in 0..8 {
        let a = k as f32 * PI / 4.;
        let r = vec3(0., a.cos(), a.sin());
        buf(&mut lock, Mat::Gold).tube(&[-X * 0.08 + r * 0.42, -X * 0.06 + r * if k % 2 == 0 { 0.86 } else { 0.66 }], 0.085, 0.012, 6);
    }
    Works { glass: b.model(glass), leaves, lock: b.model(lock) }
}
