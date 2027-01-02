//! Soft parts of her body: springs that give a little when she lands, runs or stops. What she wears holds them more or less firmly,
//! and the player can turn them off.
use super::{
    model::{Chain, Joint, Model},
    outfit::Outfit,
};
use crate::{render::MAX_JOINTS, types::*};

const BUST: [&str; 2] = ["leftBust", "rightBust"];
const GLUTE: [&str; 2] = ["leftGlute", "rightGlute"];
/// Left is +X.
const SIDES: [f32; 2] = [1.0, -1.0];

/// Units as in `Chain`.
struct Spring {
    stiffness: f32,
    damping: f32,
    limit: f32,
    /// Share of a jolt that reaches it.
    give: f32,
}
const BUST_SPRING: Spring = Spring { stiffness: 300.0, damping: 10.0, limit: 0.15, give: 0.10 };
const GLUTE_SPRING: Spring = Spring { stiffness: 420.0, damping: 12.0, limit: 0.11, give: 0.09 };

/// Left hip joint to the middle of the cheek, in model space; the right one is its mirror image.
const PIVOT: Vec3 = vec3(0.060, 0.932, -0.020);
const APEX: Vec3 = vec3(0.062, 0.922, -0.122);
/// Half the size of what moves, sideways, up and back.
const REACH: Vec3 = vec3(0.085, 0.090, 0.095);
/// Half the width of the strip in the middle that both sides share.
const SEAM: f32 = 0.018;

pub(super) fn is_soft(joint: &str) -> bool {
    BUST.contains(&joint) || GLUTE.contains(&joint)
}

/// How much of the motion the clothes leave to (bust, glutes).
fn freedom(outfit: Outfit) -> (f32, f32) {
    match outfit {
        Outfit::Expedition | Outfit::Reef | Outfit::Casual => (1.0, 1.0),
        Outfit::Field => (0.95, 1.0),
        Outfit::Track => (0.75, 0.85),
        Outfit::Sport => (0.7, 0.85),
        // Neoprene, and padded or stiff coats.
        Outfit::Dive => (0.55, 0.6),
        Outfit::Winter | Outfit::Rain => (0.6, 0.75),
    }
}

/// Last step of dressing her, over whatever she wears: nothing in the files of the clothes needs to know of it.
pub(super) fn soften(m: &mut Model, outfit: Outfit) {
    let (bust, glute) = freedom(outfit);
    for name in BUST {
        let Some(j) = m.joint(name) else { continue };
        for c in m.chains.iter_mut().filter(|c| c.joints == [j]) {
            tune(c, &BUST_SPRING, bust);
        }
    }
    let Some(hips) = m.joint("hips") else { return };
    if m.joint(GLUTE[0]).is_some() || m.joints.len() + GLUTE.len() > MAX_JOINTS {
        return;
    }
    let first = m.joints.len();
    for (name, side) in GLUTE.into_iter().zip(SIDES) {
        let mirror = vec3(side, 1.0, 1.0);
        let mut chain = Chain { joints: vec![m.joints.len()], tip: APEX * mirror, stiffness: 0.0, damping: 0.0, gravity: 0.8, radius: 0.01, air: 0.0, limit: 0.0, carry: 0.0, sewn: false };
        tune(&mut chain, &GLUTE_SPRING, glute);
        m.chains.push(chain);
        m.joints.push(Joint { name: name.into(), parent: Some(hips), pos: PIVOT * mirror });
    }
    bind(m, hips, first);
}

fn tune(c: &mut Chain, s: &Spring, freedom: f32) {
    (c.stiffness, c.damping, c.limit, c.carry) = (s.stiffness, s.damping, s.limit * freedom, 1.0 - s.give * freedom);
}

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// How much of the surface at `p` moves with the glute on that `side`.
fn share(p: Vec3, side: f32) -> f32 {
    let near = 1.0 - ((p - APEX * vec3(side, 1.0, 1.0)) / REACH).length_squared();
    smooth(1.6 * near) * smooth(0.5 + 0.5 * side * p.x / SEAM)
}

/// Hands the surface around both glutes over to the joints `first` and `first + 1`. They only take what hangs from the hips: the fold
/// at the top of the leg still follows the leg, and at rest nothing moves.
fn bind(m: &mut Model, hips: usize, first: usize) {
    let mut seen = vec![false; m.verts.len()];
    for p in m.parts.iter().filter(|p| matches!(p.material.as_str(), "outfit" | "garment" | "skin")) {
        for &i in &m.indices[p.start as usize..(p.start + p.count) as usize] {
            let i = i as usize;
            if std::mem::replace(&mut seen[i], true) {
                continue;
            }
            let v = &mut m.verts[i];
            let Some(from) = (0..4).find(|&k| v.joints[k] as usize == hips && v.weights[k] > 0.0) else { continue };
            let had = v.weights[from];
            for (k, side) in SIDES.into_iter().enumerate() {
                let part = had * share(v.pos.into(), side);
                // With all four places taken, the weakest one goes back to the hips.
                let to = (0..4).filter(|&k| k != from).min_by(|&a, &b| v.weights[a].total_cmp(&v.weights[b])).unwrap();
                if part < 0.01 || v.weights[to] > 0.05 {
                    continue;
                }
                v.weights[from] += v.weights[to] - part;
                v.weights[to] = part;
                v.joints[to] = (first + k) as u16;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::character::Clothes;

    #[test]
    fn every_outfit_gets_both_sides_and_keeps_its_shape() {
        for outfit in Outfit::ALL {
            let mut hard = Model::parse(crate::assets::load("kaia/kaia.bin")).unwrap();
            Clothes { outfit, ..Clothes::MODEL }.apply(&mut hard).unwrap();
            let mut soft = hard.clone();
            soften(&mut soft, outfit);
            assert_eq!(soft.joints.len(), hard.joints.len() + 2);
            assert_eq!(soft.chains.len(), hard.chains.len() + 2);
            let hips = hard.joint("hips").unwrap();
            let bound: Vec<_> = GLUTE.iter().map(|name| {
                let j = soft.joint(name).unwrap();
                soft.verts.iter().filter(|v| v.joints.iter().zip(v.weights).any(|(&k, w)| k as usize == j && w > 0.3)).count()
            }).collect();
            assert!(bound.iter().all(|n| *n > 20), "{outfit:?}: {bound:?}");
            for (a, b) in hard.verts.iter().zip(&soft.verts) {
                assert_eq!((a.pos, a.normal), (b.pos, b.normal));
                assert!((b.weights.iter().sum::<f32>() - 1.0).abs() < 1e-3 && b.weights.iter().all(|w| *w >= 0.0));
                // Whatever the glutes take, the hips had before.
                let on = |v: &SkinVertex, of: &dyn Fn(usize) -> bool| v.joints.iter().zip(v.weights).filter(|(j, _)| of(**j as usize)).map(|(_, w)| w).sum::<f32>();
                let rear = |j: usize| j == hips || j >= hard.joints.len();
                assert!((on(a, &|j| j == hips) - on(b, &rear)).abs() < 0.051);
            }
            // Dressing her again must not add more of them.
            soften(&mut soft, outfit);
            assert_eq!(soft.joints.len(), hard.joints.len() + 2);
        }
    }

    #[test]
    fn both_sides_share_the_middle() {
        for (y, z) in [(0.90, -0.10), (0.95, -0.11)] {
            let at = |x: f32, side| share(vec3(x, y, z), side);
            assert!((at(0.0, 1.0) - at(0.0, -1.0)).abs() < 1e-6 && at(0.0, 1.0) < 0.5);
            for x in [0.0, 0.01, 0.03, 0.06, 0.1] {
                assert!((at(x, 1.0) - at(-x, -1.0)).abs() < 1e-6);
                assert!(at(x, 1.0) + at(x, -1.0) <= 1.0);
            }
        }
    }

    #[test]
    fn they_leave_room_for_everything_she_can_wear() {
        for outfit in Outfit::ALL {
            let m = crate::character::dressed(Clothes { outfit, hat: true, choker: true }).unwrap();
            assert!(m.joint(GLUTE[1]).is_some() && m.joints.len() <= MAX_JOINTS, "{outfit:?}: {} joints", m.joints.len());
            assert!(crate::character::spring::Springs::new(&m).choker().is_some(), "{outfit:?}: the choker hangs still");
        }
    }
}
