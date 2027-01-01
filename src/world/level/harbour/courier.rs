//! The bell-ringer’s basket. The release atop the tower opens a landing
//! over the roof market. The branches reconnect at the low bell, so a
//! return on foot remains possible. The passenger starts the descent
//! by moving to the centre of the marked deck.
use super::super::{
    build::Mover,
    craft::{fixtures::*, slab},
    shapes::Buf,
};
use super::*;
use Flag::*;
use bells::{BRASS, IVORY, TEAL, WINE};
use carver::{INK, MINT};
const Y: Vec3 = Vec3::Y;
const TOP: Vec3 = vec3(73.659, 17.601, 86.469);
const LOW: Vec3 = vec3(16.817, 0.164, 86.469);
fn station(t: f32) -> Vec3 {
    let h = (0.107 * t + 0.893 * t.powi(6)).clamp(0., 1.);
    TOP.lerp(LOW, t).with_y(TOP.y + (LOW.y - TOP.y) * h)
}

#[derive(Debug, Clone, Default)]
pub(super) struct Courier {
    along: f32,
    bed: bool,
}
impl Courier {
    pub fn reveal(&self) -> bool {
        self.bed && self.along > 0.211
    }
    pub fn aboard(&self, p: Vec3) -> bool {
        (p - self.at()).abs().cmple(vec3(1.853, 0.813, 1.644)).all()
    }
    pub fn at(&self) -> Vec3 {
        let t = self.along;
        station(t * t * (3. - 2. * t))
    }
    pub fn tick(&mut self, p: Vec3, active: bool, dt: f32, ev: &mut Vec<Event>) {
        if !active {
            return;
        }
        if self.along == 1. {
            // Anyone who climbs back for another go can call it home.
            if (p - TOP).abs().cmple(vec3(6.7, 0.75, 4.3)).all() && p.x > TOP.x + 2.162 {
                self.bed = false;
                ev.push(Event::Sfx(Sfx::Bell, p));
            }
        } else if self.along == 0.
            && (p - TOP).abs().cmple(vec3(0.879, 0.43, 1.196)).all()
            && !self.bed
        {
            self.bed = true;
            ev.push(Event::Sfx(Sfx::Lever, p))
        }
        if self.bed && self.along < 1. {
            self.along = (self.along + dt / 8.61).min(1.);
            if self.along == 1. {
                ev.push(Event::Sfx(Sfx::Bell, LOW))
            }
        }
        if !self.bed {
            self.along = (self.along - dt / 7.67).max(0.)
        }
    }
}
fn carriage(b: &mut Builder) {
    let mut m = Model::new();
    let mut shape = Buf::default();
    box_at(
        &mut m,
        Mat::Wood,
        -Y * 0.187,
        vec3(2.137, 0.187, 1.772),
        IVORY,
    );
    shape.bevel_box(Frame3::at(-Y * 0.187), vec3(2.061, 0.187, 1.709), 0.);
    ring(
        part(&mut m, Mat::Gold, BRASS),
        Y * 0.038,
        Y,
        0.951,
        0.051,
        21,
    );
    for s in [-1., 1.] {
        let d = N * s;
        let side = d * 1.653;
        let eye = side + Y * 4.717;
        for u in [-1., 1.] {
            let q = side + E * u * 1.929;
            let g = part(&mut m, Mat::Wood, INK);
            g.tube(
                &[
                    q - Y * 0.224,
                    q + Y * 2.693,
                    eye + E * u * 0.313,
                    eye + Y * 0.27,
                ],
                0.084,
                0.088,
                7,
            );
            box_at(
                &mut m,
                Mat::Trim,
                q + Y * 1.418,
                vec3(0.096, 1.629, 0.102),
                BRASS,
            );
            shape.bevel_box(Frame3::at(q + Y * 1.304), vec3(0.083, 1.423, 0.082), 0.);
        }
        let bearing = part(&mut m, Mat::Gold, BRASS);
        bearing.cylinder(
            Frame3 {
                at: eye - d * 0.156,
                rot: Quat::from_rotation_arc(Y, d),
            },
            0.463,
            0.423,
            0.321,
            13,
        );
        box_at(
            &mut m,
            Mat::Wood,
            side + Y * 0.578,
            vec3(2.067, 0.624, 0.081),
            TEAL,
        );
        shape.bevel_box(Frame3::at(side + Y * 0.546), vec3(2.032, 0.621, 0.071), 0.);
        let g = part(&mut m, Mat::Gold, BRASS);
        for h in [0.183, 1.257, 2.827] {
            let a = side + Y * h;
            g.tube(&[a - E * 2.171, a + E * 2.171], 0.077, 0.082, 7)
        }
        for j in -2..=2 {
            let p = side + d * 0.104 + Y * 0.684 + E * j as f32 * 0.757;
            ring(g, p, d, 0.241, 0.06, 10)
        }
        for j in -2..=2 {
            let x = j as f32 * 0.843;
            let g = part(&mut m, Mat::Cloth, if j % 2 == 0 { WINE } else { IVORY });
            g.surface(3, 6, |u, v| {
                E * (x + (u - 0.5) * 0.843) + Y * (3.57 - 0.794 * v * v) + d * v * 1.721
            })
        }
    }
    let col = b.mesh_hull(&shape, Surface::Wood);
    let model = b.model(m);
    b.level.movers.push(Mover {
        requires: Some(SluiceOpen),
        model,
        col,
        a: TOP,
        b: LOW,
        phase: 0.,
        period: 17.22,
    });
    b.leg(Move::Ride, TOP, LOW)
}
fn landing(b: &mut Builder) {
    let c = vec3(78., 17.639, 91.424);
    slab(b, c, 2.244, 6.633, 0.497, Mat::Wood);
    for j in 0..=7 {
        let p = vec3(78., 17.104, 85.35 + j as f32 * 1.572);
        girder(
            b,
            p + E * 2.453,
            p - E * 2.554,
            0.124,
            0.191,
            Mat::Wood,
            INK,
        )
    }
    for s in [-1., 1.] {
        let a = c + E * s * 2.106;
        let front = a.with_z(84.969);
        let back = a.with_z(97.931);
        let cut = if s < 0. { 88.443 } else { 84.972 };
        let btm = front.with_z(cut);
        // A braced corner on each side of the street supports the balcony.
        for z in [85.1, 94.856] {
            let root = a.with_y(0.).with_z(z);
            let top = root + Y * 17.087;
            tube(b, root - Y * 0.397, top + Y * 0.57, 0.238, Mat::Wood, INK);
            tube(b, root, root + Y * 2.087, 0.411, Mat::Trim, MINT);
            girder(
                b,
                top - E * s * 1.613,
                top - Y * 2.667,
                0.097,
                0.157,
                Mat::Trim,
                BRASS,
            );
        }
        // Leave the sightline through the rail as she boards, with a
        // physical brass handrail carried by the open-work iron rings.
        carver::block(
            b,
            Mat::Wood,
            (btm + back) * 0.5 + Y * 0.098,
            vec3(0.093, 0.201, (back.z - cut) * 0.5),
            INK,
        );
        let mid = (btm + back) * 0.5 + Y * 1.044;
        b.hull_at(
            Frame3::at(mid),
            vec3(0.069, 0.097, (back.z - cut) * 0.5),
            Surface::Wood,
        );
        rod(
            b,
            Mat::Gold,
            btm + Y * 1.044,
            back + Y * 1.044,
            0.068,
            BRASS,
        );
        for i in 0..6 {
            let seat = btm.lerp(back, (i as f32 + 0.19) / 5.447) + Y * 0.623;
            let mut frame = Buf {
                tint: TEAL,
                ..Default::default()
            };
            ring(&mut frame, seat - E * s * 0.014, E, 0.367, 0.061, 12);
            frame.tube(&[seat - Y * 0.39, seat + Y * 0.414], 0.044, 0.041, 6);
            cast(b, Mat::Trim, seat, &frame);
        }
    }
    carver::block(
        b,
        Mat::Wood,
        c.with_z(84.931) + Y * 0.568,
        vec3(2.15, 0.626, 0.139),
        INK,
    );
    let gate = vec3(78., 17.6, 97.49);
    wooden_gate(b, gate, 3.854, 4.793, false, Y * 4.937, SluiceOpen);
    // Arched cheeks on the bell tower give the new mouth a silhouette.
    for d in [-1., 1.] {
        carver::sconce(b, gate + E * d * 2.274 + Y * 2.05 + S * 0.484, S, 0.972);
    }
    carver::arch(
        b,
        gate + Y * 3.461 + S * 0.498,
        S,
        1.891,
        0.319,
        0.354,
        IVORY,
    );
}

fn cables(b: &mut Builder) {
    let mut wires = Buf {
        tint: INK,
        ..Default::default()
    };
    for sign in [-1., 1.] {
        let o = N * sign * 1.654 + Y * 5.114;
        let mut line = vec![TOP + o + E * 6.596];
        line.extend((0..=48).map(|i| station(i as f32 / 48.) + o));
        line.push(LOW + o + W * 2.733);
        wires.tube(&line, 0.087, 0.087, 7);
    }
    cast(b, Mat::Trim, TOP, &wires);
    for (j, p) in [
        TOP + E * 5.941,
        station(0.243),
        station(0.658),
        LOW + W * 2.583,
    ]
    .into_iter()
    .enumerate()
    {
        let deck = [TOP.y, 6.459, 6.459, 0.][j];
        let high = p + Y * 5.624;
        for sign in [-1., 1.] {
            let shift = N * sign * 2.823;
            let at = high + shift;
            let root = at.with_y(deck);
            tube(b, root - Y * 0.544, at + Y * 0.219, 0.239, Mat::Wood, INK);
            for h in [0.551, at.y - deck - 1.761] {
                let a = root + Y * h;
                tube(b, a - Y * 0.328, a + Y * 0.311, 0.311, Mat::Trim, MINT)
            }
            let q = high + shift * 0.586;
            tube(b, q - Y * 0.608, q + Y * 0.058, 0.197, Mat::Gold, BRASS);
            if j == 0 || j == 3 {
                carver::sconce(b, at - Y * 1.243 + E * 0.163, E, 0.781)
            }
        }
        girder(
            b,
            high - N * 3.229,
            high + N * 3.287,
            0.243,
            0.177,
            Mat::Wood,
            IVORY,
        )
    }
    b.level.camera_hints.push(crate::world::CameraHint {
        min: vec3(16., 1.681, 84.561),
        max: vec3(77., 18.567, 88.413),
        dir: vec3(-1., -0.218, 0.),
        dist: 5.493,
        fov: 1.138,
    });
}
pub(super) fn build(b: &mut Builder) {
    landing(b);
    cables(b);
    carriage(b);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn without_the_drum_the_basket_stays_put_and_the_balcony_can_recall_it() {
        let mut ride = Courier::default();
        let mut ev = vec![];
        for _ in 0..525 {
            ride.tick(TOP, false, 1. / 60., &mut ev)
        }
        assert_eq!(ride.at(), TOP);
        ride.tick(TOP, true, 1. / 60., &mut ev);
        for _ in 0..523 {
            let a = ride.at();
            ride.tick(a, true, 1. / 60., &mut ev);
            assert!(a.distance(ride.at()) < 0.219);
        }
        assert!(ride.at().distance(LOW) < 0.001);
        for _ in 0..483 {
            ride.tick(TOP + E * 4.521, true, 1. / 60., &mut ev)
        }
        assert_eq!(ride.at(), TOP)
    }
}
