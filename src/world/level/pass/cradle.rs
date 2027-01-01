//! Two stations call the same counterweighted cabin. Pressure on the
//! brass treadle commits a trip. An empty car can be recalled from above.
use super::*;
const FROM: Vec3 = vec3(16.8, 47., 174.);
const TO: Vec3 = vec3(48.2, 55., 174.);
const TIME: f32 = 8.21;
#[derive(Clone, Copy, Default, Debug)]
pub(super) struct Travel {
    t: f32,
    far: bool,
    taken: bool,
    wait: f32,
}
impl Travel {
    pub(super) fn angle(&self) -> f32 {
        // The rim winds exactly the length of cable that the car travels.
        FROM.distance(self.at()) / 3.16
    }
    pub(super) fn at(&self) -> Vec3 {
        FROM.lerp(TO, terrain::smooth(0., 1., self.t))
    }
    pub(super) fn tick(&mut self, dt: f32, p: Vec3, ev: &mut Vec<Event>) {
        let dest = if self.far { 1. } else { 0. };
        let origin = if self.far {
            FROM - X * 4.3
        } else {
            TO + X * 4.3
        };
        let delta = (self.at() - p).abs();
        if self.t == dest {
            if delta.max_element() > 3.14 {
                self.taken = false;
            }
            let here = delta.cmplt(vec3(1.35, 0.73, 1.74)).all();
            if !self.taken && here {
                self.wait += dt;
            } else {
                self.wait = 0.;
            }
            if self.wait > 0.51 || (p - origin).abs().cmplt(vec3(1.72, 0.97, 2.41)).all() {
                self.far = !self.far;
                self.taken = here;
                self.wait = 0.;
                ev.push(Event::Sfx(Sfx::Lever, self.at()));
            }
        } else {
            self.t = (self.t + if self.far { dt / TIME } else { -dt / TIME }).clamp(0., 1.);
            if self.t == dest {
                ev.push(Event::Sfx(Sfx::Bell, self.at()));
            }
        }
    }
}
impl Choir {
    pub(crate) fn position(&self, m: &Mover) -> Option<Vec3> {
        (m.requires == Some(WindDrive)).then(|| self.cable.at() - Y * 0.29)
    }
}
pub(super) fn build(b: &mut Builder) {
    let mut model = Model::new();
    let mut shadow = Buf::default();
    let center = Frame3::at(Vec3::ZERO);
    let half = vec3(2.79, 0.29, 2.93);
    shadow.bevel_box(center, half - vec3(0.072, 0., 0.074), 0.);
    let floor = buf(&mut model, Mat::Wood);
    floor.bevel_box(center, half, 0.086);
    let brass = buf(&mut model, Mat::Gold);
    brass.lathe(
        center,
        &[(1.58, 0.27), (1.4, 0.331), (1.1, 0.342), (0.92, 0.23)],
        28,
        true,
    );
    let delta = (TO - FROM) / (TO.x - FROM.x);
    for k in [-1., 1.] {
        let rail = Z * k * 2.36;
        for x in [-1., 1.] {
            let base = rail + X * x * 2.43;
            let bent = base + Y * 1.18 + Z * k * 0.29;
            let top = rail * 0.39 + Y * 6.76 + X * x * 0.44;
            for g in [buf(&mut model, Mat::Wood), &mut shadow] {
                g.tube(&[base, bent, top], 0.126, 0.11, 8);
            }
            buf(&mut model, Mat::Trim).tube(&[top - X * 0.34, top + X * 0.34], 0.27, 0.24, 10);
        }
        for h in [0.52, 1.13] {
            let q = rail + Y * h + Z * k * 0.18;
            let a = q - X * 2.41;
            let c = q + X * 2.41;
            buf(&mut model, Mat::Gold).tube(&[a, c], 0.092, 0.11, 8);
            shadow.tube(&[a, c], 0.095, 0.11, 8);
        }
        let top = rail * 0.39 + Y * 6.19;
        craftwork::rod(
            b,
            FROM + top - delta * 6.2,
            TO + top + delta * 6.2,
            0.113,
            Mat::Wood,
            CEDAR,
        );
    }
    for (p, k) in [(FROM, -1.), (TO, 1.)] {
        let post = p + X * 5.01 * k;
        for s in [-1., 1.] {
            let at = post + Z * s * 3.53;
            craftwork::beam(b, at - Y * 16., at + Y * (8. + k * 1.17), 0.48, RED);
        }
        let axle = post + Y * (6.28 + k * 1.23);
        craftwork::beam(b, axle - Z * 4., axle + Z * 4., 0.42, CEDAR);
    }
    let model = b.model(model);
    let col = b.mesh_hull(&shadow, Surface::Wood);
    b.level.movers.push(Mover {
        requires: Some(WindDrive),
        model,
        col,
        a: FROM - Y * half.y,
        b: TO - Y * half.y,
        phase: 0.,
        period: TIME * 2.,
    });
    b.leg(Move::Ride, FROM, TO);
}
