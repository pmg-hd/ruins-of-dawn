//! Her bed, and what she takes into her hands there: a plush fox and the book she never finishes. See `tools/build_bed.py`.
use super::*;
use crate::{assets, player::Resting, world::level::craft::fixtures::lamp};
use std::{collections::BTreeMap, sync::LazyLock};

static ALL: LazyLock<BTreeMap<String, Model>> =
    LazyLock::new(|| pieces::unpack(assets::load("home/bed.bin")).expect("home/bed.bin is damaged"));

/// Top of the mattress, and the line she lies on from the middle of the bed. Like MATTRESS and BERTH in build_anims.py.
const TOP: f32 = 0.53;
const BERTH: f32 = 0.36;
/// Everything in the clips happens this much further from the headboard than they say, see `player::bed::BESIDE`.
const FURTHER: f32 = 0.1;
/// Bedside tables, like TABLES in build_bed.py.
const TABLE: Vec3 = vec3(1.17, 0., -0.9);

/// What moves on the bed.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Thing {
    Fox,
    /// The book: both halves, its back, and the page that turns.
    Verso,
    Recto,
    Spine,
    Leaf,
}

/// The bed with its tables. `at` is the middle of it on the floor and +Z leads from the head to the foot; it takes 2 x 2.3 m,
/// and the tables reach 1.4 m to each side. She needs a free place 1.2 m from the middle on at least one side.
pub(super) fn place(b: &mut Builder, home: &mut House, at: Vec3, yaw: f32) {
    home.bed = Some((at, yaw));
    let turn = Quat::from_rotation_y(yaw);
    for name in ["frame", "bedding", "quilt", "throw", "near", "far"] {
        for (mat, g) in &ALL[name] {
            b.buf(*mat, at).append(g, Mat4::from_rotation_translation(turn, at));
        }
    }
    for s in [-1., 1.] {
        // The bulb below the shade, and its light on the wall and the pillows.
        let p = at + turn * vec3(s * (TABLE.x + 0.055), 0.755, TABLE.z - 0.065);
        let g = b.buf(Mat::Ember, p);
        g.tint = CREAM;
        rivet(g, p, Y, 0.03);
        g.tint = Vec3::ONE;
        lamp(b, p + Y * 0.06, vec3(1.32, 0.77, 0.36), 2.6);
    }
    let mut stop = |c: Vec3, half: Vec3| {
        b.hull_at(Frame3 { at: at + turn * c, rot: turn }, half, Surface::Wood);
    };
    stop(vec3(0., 0.265, 0.), vec3(0.86, 0.265, 1.05));
    stop(vec3(0., 0.53, -1.085), vec3(0.94, 0.53, 0.045));
    stop(vec3(0., 0.34, 1.075), vec3(0.94, 0.34, 0.035));
    for s in [-1., 1.] {
        stop(vec3(s * TABLE.x, 0.263, TABLE.z), vec3(0.2, 0.263, 0.17));
        stop(vec3(s * (TABLE.x + 0.055), 0.69, TABLE.z - 0.065), vec3(0.07, 0.17, 0.07));
    }
    for (name, thing) in [("fox", Thing::Fox), ("verso", Thing::Verso), ("recto", Thing::Recto), ("spine", Thing::Spine), ("leaf", Thing::Leaf)] {
        home.put(b, ALL[name].clone(), at, Motion::Bedside(thing));
    }
}

/// Where something lies, from the middle of the bed.
#[derive(Clone, Copy, Debug)]
struct Lie {
    at: Vec3,
    rot: Quat,
}
impl Lie {
    fn mix(self, o: Self, k: f32) -> Self {
        Self { at: self.at.lerp(o.at, k), rot: self.rot.slerp(o.rot, k) }
    }
    /// From the line she lies on to the bed. On its other side everything she does is the mirror image.
    fn beside(self, side: f32) -> Self {
        let q = self.rot;
        let rot = if side < 0. { Quat::from_xyzw(q.x, -q.y, -q.z, q.w) } else { q };
        Self { at: vec3((self.at.x + BERTH) * side, self.at.y, self.at.z + FURTHER), rot }
    }
}

/// Between the pillows, and in front of them.
const FOX: Vec3 = vec3(0., TOP + 0.045, -0.80 + FURTHER);
const BOOK: Vec3 = vec3(-0.055, TOP + 0.004, -0.50 + FURTHER);

fn home_of(fox: bool) -> Lie {
    if fox {
        Lie { at: FOX, rot: Quat::from_rotation_x(-0.16) }
    } else {
        Lie { at: BOOK, rot: Quat::from_rotation_y(0.2) }
    }
}

fn ease(a: f32, b: f32, t: f32) -> f32 {
    let u = ((t - a) / (b - a)).clamp(0., 1.);
    u * u * (3. - 2. * u)
}

/// What the clips of `bedding()` in build_anims.py do with the two, by the same seconds.
fn fox(r: &Resting) -> Lie {
    use crate::player::bed::*;
    let rest = home_of(true);
    let t = r.t;
    // On her chest with its face to the ceiling.
    let chest = |lean: f32| {
        Lie { at: vec3(-0.012 - 0.03 * lean, TOP + 0.285, -0.335), rot: Quat::from_rotation_z(-0.10 * lean) * Quat::from_rotation_x(-FRAC_PI_2 + 0.1) }.beside(r.side)
    };
    // In her arms, nose to nose.
    let arms = Lie { at: vec3(-0.262, TOP + 0.075, -0.385), rot: Quat::from_mat3(&glam::Mat3::from_cols(-Y, -Z, X)) }.beside(r.side);
    let hop = |a: Lie, b: Lie, k: f32, lift: f32| {
        let mut l = a.mix(b, k);
        l.at.y += lift * (PI * k).sin();
        l
    };
    match r.clip {
        CUDDLE => {
            let sway = (ease(2.6, 3.4, t) - 2. * ease(3.4, 4.3, t) + 2. * ease(4.3, 5.2, t) - 1.6 * ease(5.2, 6.1, t) + 0.6 * ease(6.1, 7.2, t)) * 0.9;
            if t < 4. { hop(rest, chest(sway), ease(1.05, 1.95, t), 0.07) } else { hop(chest(sway), rest, ease(7.25, 8.15, t), 0.07) }
        }
        CURL => hop(rest, arms, ease(1.7, 2.6, t), 0.05),
        SLEEP => {
            let breath = 0.5 - 0.5 * (TAU * t / 4.4).cos();
            Lie { at: arms.at + Y * 0.006 * breath, ..arms }
        }
        WAKE => hop(arms, rest, ease(0.75, 1.5, t), 0.05),
        _ => rest,
    }
}

/// The book, how far it is open, and the page on its way over.
fn book(r: &Resting) -> (Lie, f32, Option<f32>) {
    use crate::player::bed::*;
    let rest = home_of(false);
    if r.clip != READ {
        return (rest, 0., None);
    }
    let t = r.t;
    let held = Lie { at: vec3(0., TOP + 0.008, -0.515), rot: Quat::from_rotation_x(0.07) }.beside(r.side);
    let k = ease(0.95, 1.65, t) * (1. - ease(10.9, 11.6, t));
    let open = ease(1.25, 1.95, t) * (1. - ease(10.4, 11.0, t));
    let leaf = [3.85, 8.35].iter().find(|a| (**a..*a + 0.75).contains(&t)).map(|a| {
        let k = ease(*a, a + 0.75, t);
        if r.side < 0. { 1. - k } else { k }
    });
    (rest.mix(held, k), open, leaf)
}

/// The two as the picture shows them. If she lets go in the middle of something, they glide to where they belong.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Keepers {
    fox: Lie,
    book: Lie,
    open: f32,
    leaf: Option<f32>,
}
impl Default for Keepers {
    fn default() -> Self {
        Self { fox: home_of(true), book: home_of(false), open: 0., leaf: None }
    }
}
impl Keepers {
    pub(super) fn tick(&mut self, dt: f32, r: Option<&Resting>) {
        let (fox, (book, open, leaf)) = match r {
            Some(r) => (fox(r), book(r)),
            None => (home_of(true), (home_of(false), 0., None)),
        };
        // Quick enough to stay in her hands.
        let k = 1. - (-dt * 22.).exp();
        (self.fox, self.book, self.leaf) = (self.fox.mix(fox, k), self.book.mix(book, k), leaf);
        self.open += (open - self.open) * k;
    }
    /// From the middle of the bed.
    pub(super) fn pose(&self, thing: Thing) -> Option<(Vec3, Quat)> {
        /// Of the fold, like HINGE in build_bed.py.
        const HINGE: f32 = 0.0195;
        let shut = PI * (1. - self.open);
        let on = |l: &Lie, p: Vec3, r: Quat| (l.at + l.rot * p, l.rot * r);
        Some(match thing {
            Thing::Fox => (self.fox.at, self.fox.rot),
            Thing::Recto => on(&self.book, Vec3::ZERO, Quat::IDENTITY),
            Thing::Verso => {
                let r = Quat::from_rotation_z(-shut);
                on(&self.book, Y * HINGE - r * (Y * HINGE), r)
            }
            Thing::Spine => on(&self.book, vec3(-0.0035, HINGE, 0.) * (1. - self.open), Quat::from_rotation_z(-0.5 * shut)),
            Thing::Leaf => on(&self.book, Y * 0.019, Quat::from_rotation_z(PI * self.leaf?)),
        })
    }
}
