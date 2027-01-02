//! Shared construction for the open-air expeditions. Survey coordinates
//! are east, south, elevation. In game +Z points north and Y is elevation.
use super::{build::*, shapes::Frame3};
use crate::{
    types::*,
    world::{
        UseKind,
        physics::Surface,
    },
};
use std::collections::BTreeSet;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Device {
    pub prompt: &'static str,
    pub needs: Option<Flag>,
    pub sets: Option<Flag>,
}
impl Device {
    pub fn ready(self, f: &BTreeSet<Flag>) -> bool {
        self.needs.is_none_or(|k| f.contains(&k)) && self.sets.is_none_or(|k| !f.contains(&k))
    }
    pub fn activate(self, f: &mut BTreeSet<Flag>, at: Vec3, ev: &mut Vec<Event>) -> bool {
        if !self.ready(f) {
            return false;
        }
        let Some(flag) = self.sets else {
            ev.push(Event::RelicTaken);
            return false;
        };
        // A wrong inscription springs back. Earlier stones remain seated.
        if matches!(flag, Flag::LeafStone) && !f.contains(&Flag::Wave)
            || flag == Flag::NamesLift && !f.contains(&Flag::LeafStone)
            || flag == Flag::Brake && !f.contains(&Flag::ArchivePower)
        {
            ev.push(Event::Sfx(Sfx::BlockPush, at));
            return false;
        }
        f.insert(flag);
        let sound = match self.prompt {
            "prompt.collect" => Sfx::Relic,
            "prompt.drum" | "prompt.rope" | "prompt.bellstop" => Sfx::Bell,
            _ => Sfx::Lever,
        };
        ev.push(Event::Sfx(sound, at));
        ev.push(Event::Rumble(0.15, 0.22));
        true
    }
}

/// Moving geometry and its collider share local space, including the
/// heading of sloping spans. Gate poses translate the pair together.
pub(super) fn moving(
    b: &mut Builder,
    model: Model,
    at: Vec3,
    half: Vec3,
    rot: Quat,
    travel: Vec3,
    flag: Flag,
) {
    let mut shape = super::shapes::Buf::default();
    shape.bevel_box(
        Frame3 {
            at: Vec3::ZERO,
            rot,
        },
        half,
        0.,
    );
    let col = b.mesh_hull(&shape, Surface::Wood);
    let model = b.model(model);
    b.level.gates.push(Gate {
        model,
        col,
        pos: at,
        travel,
        open_when: Some(flag),
        shut_when: None,
        secs: 1.45,
    });
}

pub(super) fn lift(b: &mut Builder, at: Vec3, half: Vec3, mat: Mat, travel: Vec3, flag: Flag) {
    let mut m = Model::new();
    buf(&mut m, mat).bevel_box(Frame3::at(Vec3::ZERO), half, 0.04);
    moving(b, m, at, half, Quat::IDENTITY, travel, flag);
}

pub(super) fn device(
    b: &mut Builder,
    p: Vec3,
    dir: Vec3,
    prompt: &'static str,
    needs: Option<Flag>,
    sets: Flag,
) {
    b.usable(
        UseKind::Device(Device {
            prompt,
            needs,
            sets: Some(sets),
        }),
        p,
        -dir,
        needs.is_none(),
    );
    if prompt == "prompt.collect" {
        let at = p + dir * 0.76;
        b.column(at, 0.89, 0.55);
        let mut m = Model::new();
        buf(&mut m, Mat::Gold).lathe(
            Frame3::at(Vec3::ZERO),
            &[
                (0., -0.21),
                (0.15, -0.15),
                (0.19, 0.),
                (0.09, 0.18),
                (0., 0.25),
            ],
            12,
            false,
        );
        moving(
            b,
            m,
            at + Y * 1.16,
            Vec3::splat(0.15),
            Quat::IDENTITY,
            -Y * 1.8,
            sets,
        );
        return;
    }
    let hub = p + dir * 0.86;
    let side = Y.cross(dir);
    let rot = Quat::from_rotation_arc(Y, dir);
    for sign in [-1., 1.] {
        let foot = hub + side * sign * 0.88;
        b.solid(
            Mat::Wood,
            foot - vec3(0.13, 0., 0.13),
            foot + vec3(0.13, 1.55, 0.13),
        );
    }
    b.buf(Mat::Wood, hub).tube(
        &[hub - side * 0.89 + Y, hub + side * 0.89 + Y],
        0.16,
        0.16,
        10,
    );
    let m = super::gears::bake(super::gears::VALVE, dir, 0.65);
    b.hull_at(
        Frame3 {
            at: hub + Y * 0.99,
            rot,
        },
        vec3(0.88, 0.15, 0.16),
        Surface::Wood,
    );
    moving(
        b,
        m,
        hub + Y * 0.98 - dir * 0.34,
        vec3(0.64, 0.13, 0.64),
        rot,
        Y * 0.67,
        sets,
    );
}

pub(super) fn span(b: &mut Builder, a: Vec3, c: Vec3, width: f32, mat: Mat, lock: Option<Flag>) {
    deck(b, a, c, width, mat, lock);
    b.leg(Move::Walk, a, c);
}

pub(super) fn deck(b: &mut Builder, a: Vec3, c: Vec3, width: f32, mat: Mat, lock: Option<Flag>) {
    let dir = (c - a).normalize();
    let side = Y.cross(dir).normalize();
    let up = dir.cross(side);
    let rot = Quat::from_mat3(&glam::Mat3::from_cols(side, up, dir));
    let p = (a + c) * 0.5 - up * 0.43;
    let half = vec3(width * 0.5, 0.43, a.distance(c) * 0.5);
    // Only collision extends through seams. Coincident textured faces shimmer.
    let collision = if b.level.chapter == crate::chapter::Chapter::Orrery {
        // These decks have exposed broken ends over the ravine.
        half + Z * 0.002
    } else { half + Z * 0.055 };
    if let Some(flag) = lock {
        let mut m = Model::new();
        buf(&mut m, Mat::Wood).bevel_box(
            Frame3 {
                at: Vec3::ZERO,
                rot,
            },
            half,
            0.018,
        );
        for sign in [-1., 1.] {
            for end in [-1., 1.] {
                let foot = side * sign * (half.x - 0.24) + dir * end * (half.z - 0.54);
                buf(&mut m, Mat::Wood).tube(&[foot, foot + Y * 11.], 0.085, 0.085, 8);
            }
            let beam = p + dir * sign * (half.z - 0.54) + Y * 11.;
            b.buf(Mat::Wood, beam).tube(
                &[beam - side * (half.x + 1.), beam + side * (half.x + 1.)],
                0.29,
                0.29,
                10,
            );
            for end in [-1., 1.] {
                let post = beam + side * end * (half.x + 0.5);
                b.buf(mat, post)
                    .tube(&[post.with_y(-26.), post + Y * 0.6], 0.68, 0.4, 9);
            }
        }
        moving(b, m, p + Y * 8., collision, rot, -Y * 8., flag);
    } else {
        let frame = Frame3 { at: p, rot };
        b.buf(mat, p).bevel_box(frame, half, 0.019);
        if b.level.chapter == crate::chapter::Chapter::Orrery {
            for s in [-1.,1.] {
                let heel=if dir.x.abs()>0.5 {0.098} else {0.149};
                let foot = p + dir * s * (half.z - 0.087) - up * heel;
                b.show_at(Mat::Wood,Frame3{at:foot,rot},vec3(half.x+0.143,0.16,0.169),vec3(0.7,0.59,0.52));
            }
        }
        b.hull_at(frame, collision, Surface::Stone);
    }
}

// A lower service walk and ramps return a missed swing to either side.
pub(super) fn crossing(b: &mut Builder, p: Vec3, dir: Vec3) {
    let side = Y.cross(dir);
    let pivot = p + Y * 7.7;
    let head = pivot + Y * 1.65;
    let frame = if b.level.chapter == crate::chapter::Chapter::Orrery { 5.79 } else { 5.2 };
    if b.level.chapter == crate::chapter::Chapter::Orrery {
        let c = p + side*3.7-Y*3.07;
        b.show_at(Mat::Wood,Frame3::yaw(c,dir_yaw(dir)),vec3(1.52,0.36,0.45),Vec3::ONE);
        for side_sign in [-1.,1.] {
            let post = head + side * side_sign * frame;
            let base=post.with_y(-15.);
            b.buf(Mat::PavingDeep,post).column(base,p.y-4.2-base.y,0.719);
            let root=post-Y*13.47;
            b.buf(Mat::Gold,post).lathe(Frame3::at(root),&[(0.7,-0.24),(0.72,0.26),(0.42,0.39),(0.4,0.56)],9,false);
            for s in [-1.,1.] {
                b.buf(Mat::Wood,root).tube(&[root,p+side*4.91*side_sign+dir*4.87*s-Y*1.43],0.216,0.18,9);
            }
            b.buf(Mat::Wood,post).tube(&[post-Y*3.1,post-side*side_sign*3.23],0.2,0.172,9);
        }
    }
    for s in [-1., 1.] {
        let foot = head + side * s * frame;
        if b.level.chapter == crate::chapter::Chapter::Orrery {
            // The lower sundial stair runs next to the foot of this bent.
            super::craft::fixtures::beam(b, foot - Y * 14., foot, 0.3, Vec3::ONE);
        } else {
            b.buf(Mat::Wood, foot)
                .tube(&[foot - Y * 14., foot], 0.3, 0.3, 9);
        }
        let ramp = p + side * 3.7 + dir * s * 5.;
        span(b, ramp, p + side * 3.7 - Y * 2.5, 2.5, Mat::Wood, None);
    }
    b.buf(Mat::Wood, head)
        .tube(&[head - side * (frame + 0.3), head + side * (frame + 0.3)], 0.27, 0.27, 9);
    b.level.grapples.push(crate::world::GrapplePoint {
        pos: pivot,
        rope: 5.5,
    });
    let hoop: Vec<_> = (0..=20)
        .map(|i| {
            let a = i as f32 * std::f32::consts::TAU / 20.;
            pivot + (side * a.cos() + Y * a.sin()) * 0.45
        })
        .collect();
    let iron = b.buf(Mat::Trim, pivot);
    iron.tube(&[head, pivot + Y * 0.45], 0.08, 0.08, 8);
    iron.tube(&hoop, 0.084, 0.084, 9);
    span(
        b,
        p - dir * 5. - Y * 2.5,
        p + dir * 5. - Y * 2.5,
        6.1,
        Mat::Wood,
        None,
    );
    b.leg(Move::Swing, p - dir * 5.3, p + dir * 5.3);
}

// Visible mechanical parts. Their angles follow the same persistent
// circuit as the clutch. Traversable machinery has its own collider.
impl Rotor {
    pub(in crate::world) fn rotation(&self, time: f32, state: &crate::world::puzzles::State) -> Quat {
        // The two faces in the Court share the actual lever countdown.
        // ClockSun latches the gate open, even after the clock runs out.
        let seconds = if self.drive == Flag::ClockRuns {
            super::court::seconds_left(state)
        } else if state.has(self.drive) { time } else { 0. };
        Quat::from_axis_angle(self.axis, seconds * self.speed)
    }
}
pub struct Rotor {
    pub col: usize,
    pub model: usize,
    pub hub: Vec3,
    pub axis: Vec3,
    pub drive: Flag,
    pub speed: f32,
}

pub(super) fn wheel(b: &mut Builder, hub: Vec3, axis: Vec3, r: f32, drive: Flag, blades: bool) {
    use super::gears;
    let mut m = gears::bake(if blades { gears::FAN } else { gears::MILL }, axis, r);
    if matches!(b.level.chapter, crate::chapter::Chapter::Orrery | crate::chapter::Chapter::Court) && !blades {
        // The square spindle projects through both cheeks of the mill.
        // Cap its tenon all the way out to the edge of the turning hull.
        let rot = Quat::from_rotation_arc(Vec3::Z, axis);
        for s in [-1., 1.] {
            let at = axis * (r * 0.287 * s);
            buf(&mut m, Mat::Trim).bevel_box(Frame3 { at, rot }, vec3(0.194, 0.194, 0.042) * r, r * 0.009);
        }
    }
    let col = b.mesh_hull(&gears::proxy(axis, r, blades), Surface::Wood);
    let model = b.model(m);
    b.level.rotors.push(Rotor {
        col,
        model,
        hub,
        axis,
        drive,
        speed: if blades { 1.8 } else { 0.55 },
    });
}

// A reversible counterweighted car beside the maintenance walk.
// Endpoints overlap the banks. A locked carriage rests at its first stop.
pub(super) fn shuttle(b: &mut Builder, from: Vec3, to: Vec3, drive: Flag, offset: f32) {
    let dir = (to - from).with_y(0.).normalize();
    let across = Y.cross(dir);
    let side = across * offset;
    let orrery = b.level.chapter == crate::chapter::Chapter::Orrery;
    let drop = if orrery { 0.345 } else { 0.28 };
    let a = from + dir * 15. + side - Y * drop;
    let c = to - dir * 15. + side - Y * drop;
    let half = vec3(2.9, 0.28, 2.9);
    if b.level.chapter == crate::chapter::Chapter::Orrery {
        // The two cables enter visible sheaves. Cross bracing connects
        // the outrigger to the masonry just below the boarding ledge.
        for (p, face) in [(a,dir),(c,-dir)] {
            let station=p-face*2.71;
            let head=station+Y*4.;
            b.show_at(Mat::Wood,Frame3::yaw(head,dir_yaw(dir)),vec3(4.38,0.23,0.32),Vec3::ONE);
            for k in [-1.,1.] {
                let end=head+across*k*4.05;
                let base=station+across*k*4.05-Y*2.76;
                b.solid_at(Mat::Wood,Frame3::at(base.lerp(end,0.5)),vec3(0.196,3.52,0.196));
                b.buf(Mat::Wood,base).tube(&[base,station-face*5.41-Y*5.08],0.236,0.321,9);
                b.buf(Mat::Wood,base).tube(&[end-Y*2.3,end-across*k*2.1],0.143,0.147,9);
                let axle=head+across*k*2.45;
                let pulley=Frame3 { at:axle-across*0.23, rot:Quat::from_rotation_arc(Y,across) };
                b.buf(Mat::Gold,axle).cylinder(pulley,0.61,0.61,0.46,14);
                b.buf(Mat::Trim,axle).tube(&[axle,p+across*k*2.45+Y*4.],0.083,0.083,7);
            }
        }
    }
    let mut cab = Model::new();
    buf(&mut cab, Mat::Wood).bevel_box(Frame3::at(Vec3::ZERO), half, 0.07);
    for k in [-1., 1.] {
        let p = across * k * 2.45;
        buf(&mut cab, Mat::Wood).tube(&[p, p + Y * 4.], 0.14, 0.12, 8);
        b.buf(Mat::Trim, a)
            .tube(&[a + p + Y * 4., c + p + Y * 4.], 0.078, 0.078, 7);
    }
    let mut body = super::shapes::Buf::default();
    body.bevel_box(Frame3::at(Vec3::ZERO), if orrery { half - vec3(0.054,0.,0.054) } else { half }, 0.);
    for sign in [-1., 1.] {
        body.bevel_box(
            Frame3::at(across * sign * 2.45 + Y * 2.),
            vec3(0.13, 2., 0.13),
            0.,
        );
    }
    let col = b.mesh_hull(&body, Surface::Wood);
    let model = b.model(cab);
    b.level.movers.push(Mover {
        requires: Some(drive),
        model,
        col,
        a,
        b: c,
        period: 16. + a.distance(c) * 0.29,
        phase: 0.,
    });
}
