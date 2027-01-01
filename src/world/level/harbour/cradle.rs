//! Removing the stop pin releases the cradle and drops a heat shield.
//! The player can ride under it or walk round either end. The bed is
//! only a little higher than the rails so stepping off is always safe.
use super::super::{build::Mover, craft::fixtures::*, shapes::Buf};
use super::*;
use Flag::*;
use bells::{BRASS, IVORY, WINE};
use carver::{INK, MINT};
const Y: Vec3 = Vec3::Y;
const HOME: Vec3 = vec3(-105.216, 4.976, 99.217);
const END: Vec3 = vec3(-54.44, 4.976, 99.217);
const TIME: f32 = 4.737;
#[derive(Clone, Debug, Default)]
pub(super) struct Cradle {
    progress: f32,
    engaged: bool,
}
impl Cradle {
    pub fn at(&self) -> Vec3 {
        let t = self.progress;
        HOME.lerp(END, t * t * (3. - 2. * t))
    }
    pub fn tick(&mut self, p: Vec3, free: bool, dt: f32, ev: &mut Vec<Event>) {
        if !free {
            return;
        }
        if self.progress == 1. && p.x < HOME.x - 1.97 && (p.z - HOME.z).abs() < 3.3 {
            self.engaged = false;
        }
        if self.progress == 0.
            && !self.engaged
            && (p - HOME).abs().cmple(vec3(0.837, 0.184, 0.981)).all()
        {
            self.engaged = true;
            ev.push(Event::Sfx(Sfx::Lever, p));
        }
        if self.engaged && self.progress < 1. {
            self.progress = (self.progress + dt / TIME).min(1.);
            if self.progress == 1. {
                ev.push(Event::Sfx(Sfx::Bell, END))
            }
        } else if !self.engaged {
            self.progress = (self.progress - dt / (TIME + 1.55)).max(0.)
        }
    }
}
fn shield(b: &mut Builder) {
    let apex = vec3(-70.863, 10.24, 99.217);
    let mut guard = Model::new();
    let half = vec3(0.216, 0.806, 2.788);
    box_at(&mut guard, Mat::Wood, Vec3::ZERO, half, INK);
    for k in [-1., 1.] {
        box_at(
            &mut guard,
            Mat::Trim,
            Y * k * 0.728,
            vec3(0.253, 0.106, 2.826),
            MINT,
        );
        let d = E * k;
        for i in -5i32..=5 {
            let q = d * 0.213 + N * (i as f32 * 0.493);
            box_at(
                &mut guard,
                Mat::Trim,
                q,
                vec3(0.039, 0.598, 0.237),
                if i % 2 == 0 { WINE } else { IVORY },
            );
            let g = part(&mut guard, Mat::Gold, BRASS);
            for h in [-0.486, 0.486] {
                ball(g, q + Y * h + d * 0.057, 0.06);
            }
        }
        let rail = apex + N * k * 2.932;
        solid(
            b,
            Mat::Trim,
            rail - Y * 0.829,
            vec3(0.223, 4.948, 0.169),
            MINT,
        );
        let wheel = rail + Y * 3.396;
        ring(b.buf(Mat::Gold, rail), wheel, N, 0.661, 0.104, 16);
        tube(
            b,
            wheel - N * 0.227,
            wheel + N * 0.221,
            0.283,
            Mat::Wood,
            INK,
        );
        for h in [-4.528, -0.814, 2.218] {
            let q = rail + Y * h;
            solid(b, Mat::Trim, q, vec3(0.317, 0.176, 0.291), BRASS);
        }
    }
    girder(
        b,
        apex + Y * 3.984 - S * 3.674,
        apex + Y * 3.984 + S * 3.674,
        0.299,
        0.316,
        Mat::Wood,
        IVORY,
    );
    district::lift(b, guard, apex, half, -Y * 3.147, PinTaken, 2.68);
}
pub(super) fn build(b: &mut Builder) {
    shield(b);
    // The clockmaker's rose above the buffers carries the outline of
    // the same brass pin the player picked up on the other side.
    let rose = vec3(-47.124, 6.969, 99.214);
    let mut face = Buf {
        tint: MINT,
        ..Default::default()
    };
    face.cylinder(
        Frame3 {
            at: rose,
            rot: Quat::from_rotation_arc(Y, W),
        },
        1.817,
        1.727,
        0.185,
        27,
    );
    cast(b, Mat::Trim, rose, &face);
    let lip = rose + W * 0.199;
    for r in [1.038, 1.48, 1.829] {
        ring(b.buf(Mat::Gold, rose), lip, W, r, 0.079, 27);
    }
    for i in 0..12 {
        let t = i as f32 * PI / 6.;
        let d = N * t.cos() + Y * t.sin();
        let q = lip + d * 1.738;
        ball(b.buf(Mat::Gold, q), q + W * 0.078, 0.104);
        rod(b, Mat::Trim, q - d * 0.637, q, 0.055, BRASS);
    }
    let handle = lip + W * 0.123;
    tube(
        b,
        handle - Y * 0.789,
        handle + Y * 0.522,
        0.129,
        Mat::Trim,
        BRASS,
    );
    tube(
        b,
        handle + Y * 0.41,
        handle + Y * 0.697,
        0.297,
        Mat::Trim,
        IVORY,
    );
    for z in [94.887, 103.581] {
        let base = rose.with_z(z).with_y(4.722);
        carver::light(b, base + Y * 0.658, W, 1.13, 2.195, true);
        carver::sconce(
            b,
            base + Y * 2.398 + N * if z > 99. { -1.983 } else { 2.007 },
            W,
            0.942,
        );
        goods(b, "barrel", base + W * 1.211, 0., 0.871);
    }
    for k in [-1., 1.] {
        let q = END + E * 4.621 + N * 1.593 * k;
        solid(
            b,
            Mat::Wood,
            q + Y * 0.191,
            vec3(0.419, 0.617, 0.427),
            IVORY,
        );
        tube(
            b,
            q - W * 0.739 + Y * 0.336,
            q + Y * 0.336,
            0.358,
            Mat::Trim,
            MINT,
        );
    }
    lamp(b, rose + W * 1.689, vec3(0.894, 0.437, 0.237), 5.718);

    let mut cart = Model::new();
    let mut shape = Buf::default();
    let half = vec3(1.877, 0.113, 1.297);
    shape.bevel_box(Frame3::at(-Y * half.y), half, 0.);
    box_at(&mut cart, Mat::Wood, -Y * half.y, half, IVORY);
    for k in [-1., 1.] {
        let side = N * k * 1.233;
        let cap = side + Y * 0.117;
        let h = vec3(1.91, 0.237, 0.108);
        box_at(&mut cart, Mat::Trim, cap, h, MINT);
        shape.bevel_box(Frame3::at(cap), h, 0.);
        box_at(
            &mut cart,
            Mat::Trim,
            side + Y * 0.329,
            vec3(1.991, 0.064, 0.137),
            BRASS,
        );
        for i in [-1., 1.] {
            let ax = side + E * i * 1.372;
            ring(
                part(&mut cart, Mat::Gold, BRASS),
                ax + N * k * 0.123,
                N,
                0.201,
                0.062,
                11,
            );
        }
        let track = (HOME + END) * 0.5 + N * k * 1.164 - Y * 0.269;
        painted(b, Mat::Trim, track, vec3(27.52, 0.066, 0.062), BRASS, 0.014);
        for i in 0..27 {
            let q = track.with_x(END.x + 0.722 - i as f32 * 2.014);
            painted(
                b,
                Mat::Trim,
                q - Y * 0.022,
                vec3(0.097, 0.049, 0.284),
                MINT,
                0.013,
            );
        }
    }
    let g = part(&mut cart, Mat::Gold, BRASS);
    ring(g, Y * 0.031, Y, 0.819, 0.051, 24);
    for k in [-1., 1.] {
        g.tube(
            &[
                -E * 0.304 + Y * 0.026 + N * k * 0.431,
                E * 0.417 + Y * 0.038,
            ],
            0.081,
            0.083,
            6,
        );
    }
    let col = b.mesh_hull(&shape, Surface::Wood);
    let model = b.model(cart);
    b.level.movers.push(Mover {
        requires: Some(PinTaken),
        model,
        col,
        a: HOME,
        b: END,
        period: TIME * 2.,
        phase: 0.,
    });
    b.leg(Move::Ride, HOME, END);
    b.inscription(vec3(-108.074, 4.7, 101.453), S, "reading.cradle");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pin_and_centre_of_the_cradle_are_both_needed_and_the_return_is_reversible() {
        let mut c = Cradle::default();
        let mut ev = Vec::new();
        c.tick(HOME, false, 1., &mut ev);
        c.tick(HOME + E * 1.24, true, 1., &mut ev);
        assert_eq!(c.at(), HOME);
        c.tick(HOME, true, 0.25, &mut ev);
        assert!(c.at().x > HOME.x);
        c.tick(HOME + N * 5., true, 5., &mut ev);
        assert!(c.at().distance(END) < 0.0001);
        c.tick(HOME - W * 0.45, true, 1., &mut ev);
        assert!(c.at().distance(END) < 0.0001);
        c.tick(HOME + W * 2.5, true, 8., &mut ev);
        assert_eq!(c.at(), HOME);
    }
}
