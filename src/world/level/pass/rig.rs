//! Instrument frames stay in the world. Animate the working parts in
//! local space. The same detent arrays also drive the hint lights.
use super::*;
use craftwork::{beam, gold, lantern, rod, roof};

pub(crate) struct Loft {
    elbow: usize,
    fire: usize,
    silk: [usize; 2],
    plunger: [usize; 2],
    bell: [usize; 4],
    choir: wings::Spirit,
    pennon: usize,
    clapper: usize,
    works: drives::Works,
}
pub(super) fn dot(b: &mut Builder, at: Vec3, n: usize) {
    for i in 0..n {
        let c = at + X * (i as f32 - (n - 1) as f32 * 0.5) * 0.305;
        let bead = b.buf(Mat::Ember, c);
        bead.tube(&[c + Z * 0.13, c - Z * 0.016], 0.107, 0.106, 8);
    }
}

fn support(b: &mut Builder, p: Vec3, w: f32, h: f32, dye: Vec3) {
    let at = p + Z * 10.71;
    // At the firebox and bellows the bronze working parts come
    // all the way down to the sill. Keep those out of reach even
    // from a lever standing on top of its ceramic housing.
    let sill = p + Z * 8.07;
    let width = w - 0.41;
    let y = if p == K || p == E { 2.78 } else { 1.41 };
    let edge = Frame3::at(sill + Y * (y * 0.5 - 0.13));
    let half = vec3(width, y * 0.5 + 0.13, 1.83);
    b.show_at(Mat::Wood, edge, half, CEDAR);
    b.hull_at(edge, half - vec3(0.074, 0., 0.069), Surface::Wood);
    for h in [0.19, y - 0.047] {
        let f = sill + Y * h - Z * 1.86;
        gold(b, f - X * width, f + X * width, 0.106);
    }
    for j in -3..=3 {
        let q = sill + X * (j as f32 * width * 0.26) + Y * y * 0.47 - Z * 1.84;
        craftwork::circle(b.buf(Mat::Gold, q), q, Z, 0.42, 0.082, 12);
    }
    let panel = Frame3::at(at + Y * h * 0.5);
    b.show_at(Mat::PavingDeep, panel, vec3(w, h * 0.5, 0.84), dye);
    b.hull_at(panel, vec3(w - 0.051, h * 0.5, 0.78), Surface::Stone);
    for k in [-1., 1.] {
        let q = at + X * k * (w - 0.18) - Z * 1.22;
        beam(b, q - Y * 1.66, q + Y * (h + 1.48), 0.67, RED);
        for y in [0.71, h - 0.41, h + 0.44] {
            gold(b, q + Y * y, q + Y * (y + 0.27), 0.756);
        }
        let top = q + Y * (h + 0.42) - Z * 2.02;
        rod(b, top, q + Y * (h + 0.06), 0.18, Mat::Wood, CEDAR);
        rod(b, top, top - Y * 1.05, 0.047, Mat::Wood, CEDAR);
        lantern(b, top - Y * 1.21, 0.69, true);
    }
    for y in [0.67, h - 0.42] {
        let end = at + Y * y - Z;
        gold(b, end - X * w, end + X * w, 0.16);
    }
    roof(b, at + Y * (h + 0.81), w + 2.25, 4.4, 2.74, BLUE);
}

pub(super) fn build(b: &mut Builder) -> Loft {
    support(b, K, 8.64, 11.97, vec3(1., 0.61, 0.38));
    support(b, L, 11.44, 8.66, TEAL);
    support(b, E, 9.81, 12.08, BLUE);
    support(b, O, 9.12, 9.23, vec3(0.43, 0.72, 0.87));
    let elbow = stove::build(b);
    let silk = loom::build(b);
    let plunger = balance::build(b);
    let bell = chimes::build(b);
    let choir = wings::build(b);
    let mut fire = Model::new();
    buf(&mut fire, Mat::Ember).lathe(
        Frame3::at(Vec3::ZERO),
        &[
            (0., -0.27),
            (0.246, -0.14),
            (0.27, 0.),
            (0.21, 0.19),
            (0., 0.27),
        ],
        8,
        true,
    );
    let fire = b.model(fire);
    let pennon = storm::strip(b);
    let clapper = chimes::tongue(b);
    Loft {
        elbow,
        fire,
        silk,
        plunger,
        bell,
        choir,
        pennon,
        clapper,
        works: drives::build(b),
    }
}
impl Loft {
    pub(crate) fn draw(
        &self,
        c: &Choir,
        t: f32,
        f: &BTreeSet<Flag>,
        mut put: impl FnMut(usize, Vec3, Quat),
    ) {
        let mut reaches = true;
        for (i, elbow) in stove::SOCKET.into_iter().enumerate() {
            put(
                self.elbow,
                elbow,
                Quat::from_rotation_z(c.angle[i] * PI * 0.5),
            );
            reaches &= c.elbow[i] == choir::HEARTH[i];
            if reaches {
                put(self.fire, elbow - Z * 0.76, Quat::IDENTITY);
            }
        }
        for i in 0..6 {
            let q = loom::position(i);
            put(self.silk[i % 2], q, Quat::from_rotation_y(c.sash[i] * PI));
            if ((c.silk ^ choir::SILK_PATTERN) >> i) & 1 == 0 {
                put(self.fire, q - Y * 2.15, Quat::IDENTITY);
            }
        }
        for k in 0..2 {
            let foot = balance::port(k);
            put(
                self.plunger[k],
                foot + Y * (c.piston[k] * balance::STEP),
                Quat::IDENTITY,
            );
            if c.jammed() {
                put(self.fire, foot + Y * 7.41, Quat::IDENTITY);
            }
        }
        for (i, id) in self.bell.iter().enumerate() {
            let pos = c.places[i];
            let rest = chimes::centre(pos);
            let swing = (pos * PI).sin().abs();
            let q = rest - Z * (swing * (0.52 + i as f32 * 0.91)) - Y * (0.27 * swing);
            put(
                *id,
                q,
                Quat::from_rotation_z(0.033 * (t * 2.31 + i as f32).sin()),
            );
            if c.bells[i] == i as u8 {
                put(
                    self.fire,
                    chimes::centre(i as f32) - Y * 2.48,
                    Quat::IDENTITY,
                );
            }
        }
        for (idx, p) in storm::STREAMERS.into_iter().enumerate() {
            let flutter = 0.073 * (t * 4.12 + idx as f32 * 0.72).sin();
            put(
                self.pennon,
                p,
                Quat::from_rotation_z(0.28 + 1.19 * storm::gust(t) + flutter),
            );
        }
        let angle = if f.contains(&BellRope) {
            0.7 * (t * 2.76).sin() * storm::gust(t)
        } else {
            0.
        };
        put(
            self.clapper,
            J + vec3(-5.64, 5.98, 0.),
            Quat::from_rotation_z(angle),
        );
        self.works.draw(f, c, &mut put);
        self.choir.draw(c, t, &mut put);
    }
}
