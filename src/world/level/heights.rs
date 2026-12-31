//! Shared construction for the open-air expeditions. Survey coordinates
//! are east, south, elevation. In game +Z points north and Y is elevation.
use super::{build::*, shapes::Frame3};
use crate::{
    types::*,
    world::{
        SpawnKind, UseKind, Watch,
        physics::Surface,
        terrain::{self, Island},
    },
};
use std::collections::BTreeSet;
const Y: Vec3 = Vec3::Y;
const X: Vec3 = Vec3::X;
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
    let mut m = Model::new();
    let g = buf(&mut m, Mat::Wood);
    g.lathe(
        Frame3 {
            at: Vec3::ZERO,
            rot,
        },
        &[(0., 0.), (0.55, 0.), (0.63, 0.1), (0.54, 0.25), (0., 0.25)],
        16,
        false,
    );
    let spoke = buf(&mut m, Mat::Trim);
    for i in 0..4 {
        let a = i as f32 * std::f32::consts::FRAC_PI_4;
        let v = (side * a.cos() + Y * a.sin()) * 0.72;
        spoke.tube(&[-v - dir * 0.02, v - dir * 0.02], 0.052, 0.052, 8);
    }
    moving(
        b,
        m,
        hub + Y * 0.98 - dir * 0.34,
        vec3(0.58, 0.11, 0.58),
        rot,
        Y * 0.67,
        sets,
    );
}

pub(super) fn exit(b: &mut Builder, p: Vec3, award: Flag) {
    let q = p + X * 8.;
    for sign in [-1., 1.] {
        b.column(q + Z * sign * 2., 5., 0.55);
    }
    b.solid(
        Mat::Stone,
        q - vec3(0.82, -5., 2.8),
        q + vec3(0.82, 5.6, 2.8),
    );
    b.usable(
        UseKind::Device(Device {
            prompt: "prompt.exit_trip",
            needs: Some(award),
            sets: None,
        }),
        q,
        -X,
        false,
    );
}

pub(super) fn post(b: &mut Builder, p: Vec3, dir: Vec3, kind: SpawnKind, zone: u32) {
    let a = p + dir * 6.;
    b.sentry(kind, a, zone, Watch::Round(a, p - dir * 6.));
    b.trigger(Aabb::around(p, vec3(18., 5., 18.)), Action::Wake(zone));
}

pub(super) fn terrace(b: &mut Builder, p: Vec3, dir: Vec3, seed: u32, cover: bool, green: bool) {
    let mut g = super::shapes::Buf::default();
    g.tint = if b.level.chapter == crate::chapter::Chapter::Basalt {
        vec3(0.34, 0.33, 0.41)
    } else if green {
        vec3(0.65, 0.79, 0.59)
    } else {
        vec3(0.89, 0.93, 1.)
    };
    g.lathe(
        Frame3::at(p),
        &[
            (12., -p.y - 30.),
            (14., -9.),
            (17., -2.),
            (16., 0.),
            (0., 0.),
        ],
        24,
        false,
    );
    b.mesh_hull(&g, Surface::Stone);
    b.buf(
        if green || b.level.chapter == crate::chapter::Chapter::Basalt {
            Mat::Rock
        } else {
            Mat::Marble
        },
        p,
    )
    .append(&g, Mat4::IDENTITY);
    b.checkpoint_after(p, dir_yaw(dir), Aabb::around(p, vec3(9., 1., 9.)), None);
    if green || cover {
        let bed = Island {
            depth: 1.1,
            bumps: 0.07,
            grass: 0.63,
            seed: seed as f32,
            ..Default::default()
        };
        for sign in [-1., 1.] {
            let mut bed = bed.clone();
            let bed_height = if b.level.chapter == crate::chapter::Chapter::Keep {
                0.34
            } else {
                0.13
            };
            let q = p + vec3(sign * 8., bed_height, -6.);
            bed.discs.push((q, 4.5));
            if cover {
                bed.thickets.push((vec2(q.x, q.z), 2.5));
            }
            super::cliffs::finish_island(b, &bed, 2);
        }
    }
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
    let half = vec3(width * 0.5, 0.43, a.distance(c) * 0.5 + 0.055);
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
        moving(b, m, p + Y * 8., half, rot, -Y * 8., flag);
    } else {
        let frame = Frame3 { at: p, rot };
        b.buf(mat, p).bevel_box(frame, half, 0.);
        b.hull_at(frame, half, Surface::Stone);
    }
}

pub(super) fn road(b: &mut Builder, a: Vec3, c: Vec3, lock: Option<Flag>, bow: f32, green: bool) {
    let dir = (c - a).with_y(0.).normalize();
    let side = Y.cross(dir);
    let mat = if green { Mat::Rock } else { Mat::Marble };
    let start = a + dir * 15.88;
    let end = c - dir * 15.88;
    let mid = (start + end) * 0.5 + Y * bow;
    let pitch = (end - start).normalize();
    let swing = matches!(lock, Some(Flag::Perch | Flag::Cloth | Flag::BellStop));
    let offset = if swing { dir * 5. } else { pitch * 8. };
    let u = mid - offset;
    let v = mid + offset;
    for (from, to) in [(start, u), (v, end)] {
        let n = (from.distance(to) / 24.).ceil() as usize;
        for i in 0..n {
            let at = |j| from.lerp(to, j as f32 / n as f32);
            let (x, y) = (at(i), at(i + 1));
            let q = (x + y) * 0.5;
            let seed = (q.x * 11. + q.z * 23.).abs() as u32;
            let mix = terrain::hash(seed as i32, 7, 3);
            let width = 7. + mix * 4.;
            span(
                b,
                x,
                y,
                width,
                if i % 3 == 1 { Mat::Wood } else { mat },
                if swing && from == start && i == 0 {
                    lock
                } else {
                    None
                },
            );
            let support = q - Y * 0.6;
            if bow == 0. || q.distance(mid) > 64. {
                let r = width * 0.35;
                b.buf(Mat::Rock, q).lathe(
                    Frame3::at(support),
                    &[(r * 1.1, -q.y - 32.), (r * 0.8, -8.), (r, -2.), (r, 0.)],
                    8,
                    false,
                );
            }
            let out = side * if mix < 0.5 { 1. } else { -1. };
            let foot = q + out * (width * 0.5 - 0.95);
            if green && i % 2 == 0 {
                terrain::tree(b, foot - Y * 0.32, 4. + mix * 4., 3.8, 0.21, seed);
            } else {
                b.broken_column(foot - Y * 0.55, 2.4 + mix * 6., 0.65, seed as i32);
            }
        }
    }
    if swing {
        crossing(b, mid, dir);
    } else {
        span(b, u, v, 6., Mat::Wood, lock);
    }
}

// A lower service walk and ramps return a missed swing to either side.
pub(super) fn crossing(b: &mut Builder, p: Vec3, dir: Vec3) {
    let side = Y.cross(dir);
    let pivot = p + Y * 7.7;
    let head = pivot + Y * 1.65;
    for s in [-1., 1.] {
        let foot = head + side * s * 5.2;
        b.buf(Mat::Wood, foot)
            .tube(&[foot - Y * 14., foot], 0.3, 0.3, 9);
        let ramp = p + side * 3.7 + dir * s * 5.;
        span(b, ramp, p + side * 3.7 - Y * 2.5, 2.5, Mat::Wood, None);
    }
    b.buf(Mat::Wood, head)
        .tube(&[head - side * 5.5, head + side * 5.5], 0.27, 0.27, 9);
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

// The gate's mechanism sits on the dry bank beyond a short dive.
pub(super) fn bath(b: &mut Builder, p: Vec3) {
    inlet(
        b,
        p,
        if b.level.chapter == crate::chapter::Chapter::Pass {
            -1.
        } else {
            1.
        },
        false,
    );
}

pub(super) fn inlet(b: &mut Builder, p: Vec3, sign: f32, well: bool) {
    let bank_wall = |b: &mut Builder, mat, lo: Vec3, hi: Vec3| b.solid(mat, lo.min(hi), hi.max(lo));
    let bank = |x: f32, y, z| vec3(x * sign, y, z);
    let lo = p + bank(14., -5., -5.);
    let hi = p + bank(31., -0.36, 5.);
    bank_wall(b, Mat::Stone, lo - Y, hi.with_y(lo.y));
    if well {
        let mut m = Model::new();
        let mut corners = [
            vec3(lo.x, hi.y, hi.z),
            hi,
            vec3(hi.x, hi.y, lo.z),
            lo.with_y(hi.y),
        ];
        if sign < 0. {
            corners.reverse();
        }
        buf(&mut m, Mat::Water).quad(corners, Y, [[4.64, 0.]; 4], [1.; 4]);
        let id = b.model(m);
        b.level.well = Some((b.level.pools.len(), id));
    } else {
        b.water_rect(
            vec2(lo.x.min(hi.x), lo.z),
            vec2(lo.x.max(hi.x), hi.z),
            hi.y,
            4.64,
        );
    }
    b.level.pools.push(Aabb::new(lo - Y * 0.1, hi));
    bank_wall(
        b,
        Mat::Stone,
        p + bank(21., -2., -5.),
        p + bank(22., 4., 5.),
    );
    for z in [-5.5, 5.5] {
        let q = p + Z * z;
        bank_wall(
            b,
            Mat::Rock,
            q + bank(14., -6., -0.5),
            q + bank(36., 1.9, 0.5),
        );
    }
    span(
        b,
        p + X * sign * 16.,
        if well && sign < 0. {
            p + bank(20.28, -3.1, 0.)
        } else {
            p + bank(19.45, -2.35, 0.)
        },
        8.,
        Mat::Stone,
        None,
    );
    span(
        b,
        p + X * sign * 22.6 - Y * 4.5,
        p + X * sign * 31.,
        8.,
        Mat::Stone,
        None,
    );
    bank_wall(
        b,
        Mat::Stone,
        p + bank(31., -6., -5.),
        p + bank(38., 0., 5.),
    );
    bank_wall(
        b,
        Mat::Stone,
        p + bank(14., -6., -5.),
        p + bank(16., 0., 5.),
    );
}

// A secondary way around the exposed patrol, joining both ends on dry ground.
pub(super) fn bypass(b: &mut Builder, a: Vec3, c: Vec3, width: f32, rise: f32, mat: Mat) {
    let f = (c - a).with_y(0.).normalize();
    let side = Y.cross(f) * width.signum();
    let u = if matches!(
        b.level.chapter,
        crate::chapter::Chapter::Pass | crate::chapter::Chapter::Basalt
    ) {
        a + side * 6. + f * 11.
    } else {
        a + side * 12. + f * 4.
    };
    let v = c + side * 12. - f * 4.;
    let bend = side * width.abs() + Y * rise;
    let from = a.lerp(c, 0.28) + bend;
    let to = a.lerp(c, 0.72) + bend;
    for (start, end) in [(u, from), (from, to), (to, v)] {
        span(
            b,
            start,
            end,
            4.,
            mat,
            match b.level.chapter {
                crate::chapter::Chapter::Keep if start == from => Some(Flag::BoarScreen),
                crate::chapter::Chapter::Lagoon if start == from => Some(Flag::BathShutter),
                _ => None,
            },
        );
    }
    for at in [from, to] {
        b.buf(Mat::Rock, at)
            .tube(&[at.with_y(-29.), at - Y * 0.5], 3.3, 1.8, 8);
        for s in [-1., 1.] {
            let foot = at + side * s * 1.85;
            b.buf(Mat::Wood, foot)
                .tube(&[foot - Y, foot + Y * 3.], 0.14, 0.11, 7);
        }
        b.buf(Mat::Wood, at).tube(
            &[at + Y * 3. - side * 2., at + Y * 3. + side * 2.],
            0.2,
            0.2,
            8,
        );
    }
}

// Visible mechanical parts. Their angles follow the same persistent
// circuit as the clutch. Traversable machinery has its own collider.
pub struct Rotor {
    pub model: usize,
    pub hub: Vec3,
    pub axis: Vec3,
    pub drive: Flag,
    pub speed: f32,
}

pub(super) fn wheel(b: &mut Builder, hub: Vec3, axis: Vec3, r: f32, drive: Flag, blades: bool) {
    let side = Y.cross(axis);
    let mut m = Model::new();
    let mut rim = Vec::new();
    for i in 0..=16 {
        let a = i as f32 * std::f32::consts::TAU / 16.;
        let v = (side * a.cos() + Y * a.sin()) * r;
        rim.push(v);
        if i % 2 != 0 || i == 16 {
            continue;
        }
        buf(&mut m, Mat::Wood).tube(&[Vec3::ZERO, v], r * 0.064, r * 0.034, 9);
        let rot = Quat::from_mat3(&glam::Mat3::from_cols(
            v.normalize(),
            axis.cross(v).normalize(),
            axis,
        ));
        let (at, half) = if blades {
            (v * 0.61, vec3(0.36, 0.12, 0.02) * r)
        } else {
            (v, vec3(0.07, 0.09, 0.24) * r)
        };
        buf(&mut m, Mat::Trim).bevel_box(Frame3 { at, rot }, half, 0.014);
    }
    buf(&mut m, Mat::Wood).tube(&rim, r * 0.059, r * 0.059, 9);
    buf(&mut m, Mat::Trim).tube(&[-axis * r * 0.33, axis * r * 0.33], 0.18 * r, 0.18 * r, 12);
    let model = b.model(m);
    b.level.rotors.push(Rotor {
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
    let side = Y.cross(dir) * offset;
    let a = from + dir * 15. + side - Y * 0.28;
    let c = to - dir * 15. + side - Y * 0.28;
    let half = vec3(2.9, 0.28, 2.9);
    let mut cab = Model::new();
    buf(&mut cab, Mat::Wood).bevel_box(Frame3::at(Vec3::ZERO), half, 0.07);
    for k in [-1., 1.] {
        let p = side.normalize() * k * 2.45;
        buf(&mut cab, Mat::Wood).tube(&[p, p + Y * 4.], 0.14, 0.12, 8);
        b.buf(Mat::Trim, a)
            .tube(&[a + p + Y * 4., c + p + Y * 4.], 0.078, 0.078, 7);
    }
    let col = b.hull_at(Frame3::at(a), half, Surface::Wood);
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
