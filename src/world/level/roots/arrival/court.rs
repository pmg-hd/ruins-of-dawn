//! The court before the city wall: the lake under the fall, and the gate that two stone weights hold shut.
use super::{super::kit::*, crag::*, *};
use std::f32::consts::PI;

const WALL: f32 = -91.;
/// The slab stands in front of the portal, in its grooves.
const SLAB: Vec3 = vec3(0., COURT, -94.2);
const SLAB_HIGH: f32 = 5.3;
/// Where the cords of the weights are tied, and where the cut comes.
const KNOTS: [Vec3; 2] = [vec3(-13.5, 32.2, -96.2), vec3(17., 32.2, -103.)];
/// From the knot down to the middle of the weight, and half its height.
const SLING: f32 = 1.25;
const WEIGHT: f32 = 0.72;

/// What moves here: the slab, and for each weight the stone with its piece of cord.
#[derive(Default)]
pub(super) struct Gate {
    slab: Piece,
    weights: [Piece; 2],
}
/// How far the slab has sunk, and how far each weight has come down.
#[derive(Default, Clone, Copy, Debug)]
pub(super) struct Fall {
    pub slab: f32,
    pub weights: [f32; 2],
    speed: [f32; 3],
}
const CORDS: [Flag; 2] = [CordWest, CordEast];
const DROP: f32 = 32.2 - SLING - WEIGHT - COURT;
impl Fall {
    fn goal(f: &Keys) -> f32 {
        let cut = CORDS.iter().filter(|c| f.contains(c)).count();
        if f.contains(&CityGate) { SLAB_HIGH + 0.04 } else { 0.55 * cut as f32 }
    }
    pub(super) fn settle(&mut self, f: &Keys) {
        *self = Self { slab: Self::goal(f), weights: CORDS.map(|c| if f.contains(&c) { DROP } else { 0. }), speed: [0.; 3] };
    }
    pub(super) fn tick(&mut self, now: &mut Now) {
        let goal = Self::goal(now.flags);
        if self.slab < goal {
            if self.speed[2] == 0. {
                now.ev.push(Event::Sfx(Sfx::DoorOpen, SLAB));
                if goal > 1. {
                    now.look.show(vec3(7.5, COURT + 2.6, -107.), SLAB + Y * 2.4, 3.2);
                }
            }
            // Stone on stone: it goes down heavily, in no hurry.
            self.speed[2] = (self.speed[2] + now.dt * 1.1).min(1.7);
            self.slab = (self.slab + self.speed[2] * now.dt).min(goal);
            now.ev.push(Event::Rumble(0.08, 0.05));
            if self.slab >= goal {
                self.speed[2] = 0.;
                now.ev.extend([Event::Sfx(Sfx::BossSlam, SLAB), Event::Shake(0.25), Event::Burst(Burst::Dust, SLAB + Z * -0.5, Y), Event::Burst(Burst::Dust, SLAB + vec3(1.5, 0.2, -0.5), Y), Event::Burst(Burst::Dust, SLAB + vec3(-1.5, 0.2, -0.5), Y)]);
            }
        }
        for k in 0..2 {
            if !now.flags.contains(&CORDS[k]) || self.weights[k] >= DROP { continue }
            self.speed[k] += 15. * now.dt;
            self.weights[k] = (self.weights[k] + self.speed[k] * now.dt).min(DROP);
            if self.weights[k] >= DROP {
                let at = KNOTS[k].with_y(COURT);
                now.ev.extend([Event::Sfx(Sfx::BossSlam, at), Event::Shake(0.35), Event::Rumble(0.5, 0.3), Event::Burst(Burst::Dust, at, Y), Event::Burst(Burst::Impact, at + Y * 0.2, Y)]);
            }
        }
    }
    pub(super) fn pose(&self, g: &Gate, time: f32, put: &mut dyn FnMut(Piece, Vec3, Quat)) {
        // With one weight gone it hangs a little askew.
        let lean = if self.slab > 0.05 && self.slab < 0.6 { (self.weights[0] - self.weights[1]).signum() * 0.012 } else { 0. };
        put(g.slab, SLAB - Y * self.slab, Quat::from_rotation_z(lean));
        for k in 0..2 {
            let sway = if self.weights[k] == 0. { (time * 0.9 + k as f32 * 2.).sin() * 0.03 } else { 0. };
            let rot = Quat::from_rotation_z(sway) * Quat::from_rotation_x(sway * 0.6);
            put(g.weights[k], KNOTS[k] - Y * self.weights[k], rot);
        }
    }
}

const RED: Vec3 = vec3(0.86, 0.2, 0.14);
/// Twisted cord wrapped in red cloth.
fn cord(b: &mut Builder, pts: &[Vec3]) {
    let g = b.buf(Mat::Cloth, pts[0]);
    g.tint = RED;
    g.tube(pts, 0.05, 0.05, 7);
    g.tint = Vec3::ONE;
}
fn pulley(b: &mut Builder, at: Vec3, axis: Vec3) {
    let f = Frame3 { at: at - axis * 0.07, rot: Quat::from_rotation_arc(Y, axis) };
    b.buf(Mat::Gold, at).lathe(f, &[(0.06, 0.), (0.27, 0.), (0.27, 0.03), (0.21, 0.07), (0.27, 0.11), (0.27, 0.14), (0.06, 0.14)], 16, false);
}

fn weight(b: &mut Builder) -> Piece {
    let mut m = Model::new();
    let g = buf(&mut m, Mat::Marble);
    g.tint = vec3(0.88, 0.84, 0.74);
    g.lathe(Frame3::at(-Y * SLING), &[(0., -WEIGHT), (0.42, -WEIGHT), (0.56, -0.56), (0.62, -0.1), (0.58, 0.34), (0.36, 0.6), (0.2, 0.68), (0., 0.7)], 20, true);
    let g = buf(&mut m, Mat::Gold);
    for y in [-0.42, 0.24] {
        g.lathe(Frame3::at(-Y * SLING), &[(0.56, y - 0.07), (0.655, y - 0.05), (0.655, y + 0.05), (0.56, y + 0.07)], 20, false);
    }
    g.arch(Frame3::at(-Y * (SLING - 0.74)), 0.24, 0.05, 0.06, 0., TAU);
    let mut hull = Buf::default();
    m.values().for_each(|g| hull.append(g, Mat4::IDENTITY));
    let col = Some(b.mesh_hull(&hull, Surface::Stone));
    b.level.slopes.push(col.unwrap());
    let g = buf(&mut m, Mat::Cloth);
    g.tint = RED;
    g.tube(&[Vec3::ZERO, -Y * (SLING - 0.74)], 0.05, 0.05, 7);
    // The place to shoot at: a thick knot wound many times.
    g.lathe(Frame3::at(-Y * 0.34), &[(0.05, 0.), (0.15, 0.05), (0.19, 0.16), (0.15, 0.28), (0.05, 0.34)], 12, true);
    for s in [-1., 1.] {
        g.tube(&[vec3(0.08 * s, -0.3, 0.), vec3(0.2 * s, -0.52, 0.05), vec3(0.24 * s, -0.78, 0.)], 0.035, 0.02, 5);
    }
    Piece { model: Some(b.model(m)), col }
}

fn slab(b: &mut Builder) -> Piece {
    let mut m = Model::new();
    let g = buf(&mut m, Mat::Marble);
    g.tint = vec3(0.84, 0.8, 0.7);
    let h = SLAB_HIGH * 0.5;
    let block = |g: &mut Buf, x: f32, y: f32, hx: f32, hy: f32, z: f32, hz: f32| g.bevel_box(Frame3::at(vec3(x, y, z)), vec3(hx, hy, hz), 0.04);
    block(g, 0., h, 1.98, h, 0., 0.2);
    for s in [-1., 1.] {
        block(g, s * 1.72, h, 0.22, h - 0.03, -0.22, 0.08);
        block(g, 0., h + s * (h - 0.25), 1.48, 0.22, -0.22, 0.08);
    }
    // The open hand of the city in a ring.
    g.arch(Frame3::at(vec3(0., h + 0.1, -0.24)), 1.28, 0.18, 0.16, 0., TAU);
    g.tint = vec3(0.3, 0.66, 0.62);
    block(g, 0., h - 0.28, 0.4, 0.42, -0.26, 0.1);
    for (k, x) in [-0.3, -0.1, 0.1, 0.3].into_iter().enumerate() {
        block(g, x, h + 0.5, 0.085, [0.34, 0.44, 0.42, 0.32][k], -0.26, 0.09);
    }
    g.bevel_box(Frame3 { at: vec3(0.56, h - 0.06, -0.26), rot: Quat::from_rotation_z(-0.7) }, vec3(0.09, 0.3, 0.09), 0.03);
    g.tint = Vec3::ONE;
    let g = buf(&mut m, Mat::Gold);
    for s in [-1., 1.] {
        g.arch(Frame3::at(vec3(s * 1.5, SLAB_HIGH + 0.1, 0.)), 0.2, 0.045, 0.06, 0., TAU);
    }
    Piece::solid(b, m, Surface::Stone)
}

pub(super) fn build(b: &mut Builder) -> Gate {
    // ---------- The city wall, from rock to rock ----------
    let thick = Wall { thick: 1.7, course: 0.72, batter: 0.03, moss: 1., top: Top::Coping, ..Wall::default() };
    let west = Line::new(&[vec2(-6.4, WALL), vec2(-23., WALL), vec2(-40., -98.), vec2(-51., -109.5), vec2(-58.5, -117.4)], 2.5, false);
    let east = Line::new(&[vec2(35.5, -125.), vec2(33., -106.), vec2(22., WALL), vec2(6.4, WALL)], 2.5, false);
    for (k, line) in [west, east].iter().enumerate() {
        wall_along(b, line, COURT, 33., &Wall { seed: 61 + k as i32, ..thick.clone() });
    }
    gate_house(b, vec3(0., COURT, WALL), PI, 62);
    for s in [-1., 1.] {
        // Grooves for the slab.
        b.solid(Mat::Stone, vec3(s * 2.02, COURT - 0.3, SLAB.z - 0.42), vec3(s * 2.5, COURT + 5.9, SLAB.z + 0.5));
    }
    b.solid(Mat::Stone, vec3(-2.5, COURT - 0.5, SLAB.z + 0.22), vec3(2.5, COURT + 0.01, SLAB.z + 0.6));

    // ---------- The tower in the east ----------
    let tower = vec2(KNOTS[1].x, KNOTS[1].z);
    let ring = Line::arc(tower, 3.7, PI * 0.72, PI * 2.28);
    wall_along(b, &ring, COURT, 32.4, &Wall { thick: 0.9, course: 0.55, top: Top::Broken(1.6), seed: 63, moss: 1., ..Wall::default() });
    trunk(b, &[(vec3(13., 33.1, -104.2), 0.2), (vec3(17., 33.25, -103.1), 0.19), (vec3(21., 33.1, -102.), 0.17)], 0.05, false);
    // The arm in the west.
    trunk(b, &[(vec3(-13.5, 32.8, WALL + 0.9), 0.24), (vec3(-13.5, 33.1, -93.), 0.22), (vec3(-13.5, 33.3, -96.7), 0.15)], 0.05, false);

    // ---------- Cords ----------
    let heads = [vec3(-13.5, 33.02, KNOTS[0].z), vec3(17., 33.03, KNOTS[1].z)];
    let cords = [0, 1].map(|k| {
        let s = if k == 0 { -1. } else { 1. };
        let up = vec3(s * 1.5, 33.5, SLAB.z);
        cord(b, &[vec3(s * 1.5, COURT + SLAB_HIGH + 0.2, SLAB.z), up]);
        pulley(b, up, Z);
        b.solid(Mat::Wood, vec3(s * 1.5 - 0.09, 33.3, SLAB.z + 0.08), vec3(s * 1.5 + 0.09, 33.6, WALL - 2.));
        let sag = (up + heads[k]) * 0.5 - Y * 0.35;
        cord(b, &smoothed(&[up + Y * 0.2, sag, heads[k] + Y * 0.2], 6));
        pulley(b, heads[k], if k == 0 { X } else { Z });
        cord(b, &[heads[k], KNOTS[k]]);
        b.level.marks.push(Mark { pos: KNOTS[k] - Y * 0.17, radius: 0.34, how: How::Shot, needs: None, sets: CORDS[k], facing: Vec3::ZERO, hint: Some("hint.roots_cord") });
        weight(b)
    });
    b.level.rules.joins.push((CORDS.to_vec(), CityGate));

    // ---------- The guards ----------
    use crate::world::SpawnKind::{Cub, Warrior};
    let all = Aabb::new(vec3(-50., COURT - 2., -128.), vec3(34., COURT + 9., -92.5));
    for (k, pack) in [[(Cub, -4.6, -97.4), (Cub, 4.6, -97.4)], [(Warrior, 2.4, -98.4), (Cub, -6.2, -98.6)]].into_iter().enumerate() {
        b.trigger_after(all, Action::Wake(CORD_ZONES[k]), Some(CORDS[k]));
        for (kind, x, z) in pack {
            b.spawn(kind, vec3(x, COURT, z), PI, CORD_ZONES[k]);
        }
    }

    // ---------- Ground ----------
    pave(b, &Plan::disc(vec2(0., -106.), 9.), COURT, &Paving { sign: Motif::Hand, ..Paving::new(Style::Radial, 0.45, Rim::Ragged, 64) });
    land::water(b, vec2(-42., -130.), vec2(-9., -109.), LAKE);
    b.go(Move::Vines, vec3(-14., COURT, -125.2));
    for p in [vec3(-10., COURT, -119.), vec3(0., COURT, -106.), vec3(0., COURT, -96.), vec3(0., COURT, -86.)] {
        b.go(Move::Walk, p);
    }
    Gate { slab: slab(b), weights: cords }
}
