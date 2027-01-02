//! Water carried on the animated surface. Sample four sides of each band in
//! the bind pose once. Each tick only these vertices need CPU skinning.
use super::{model::Model, skeleton::Skeleton};
use crate::types::*;

/// Same ranges as `wetness` in mesh.wgsl. Six cm up the legs and torso,
/// then seven cm along the arms. Each row holds front/back on both sides.
const ARMS: usize = 24;
/// The last row follows the crown, face-framing locks, upper and lower tail.
const HAIR: usize = WET_BANDS - 1;
const LOCKS: [Vec3; 4] = [
    vec3(0.0, 1.65, 0.075), vec3(0.091, 1.43, 0.058), vec3(0.05, 1.52, -0.21), vec3(0.08, 1.13, -0.22),
];

fn position(rig: &Skeleton, v: SkinVertex) -> Vec3 {
    let mut p = Vec3::ZERO;
    for (j, w) in v.joints.into_iter().zip(v.weights) {
        if w > 0.0 {
            p += rig.point(j as usize, v.pos.into()) * w;
        }
    }
    p
}

#[derive(Default)]
pub(super) struct Wet {
    samples: [[Option<SkinVertex>; 4]; WET_BANDS],
    amount: Moisture,
    active: bool,
}

impl Wet {
    pub fn new(model: &Model) -> Self {
        let mut wet = Self::default();
        let mut best = [[f32::INFINITY; 4]; WET_BANDS];
        for part in model.parts.iter().filter(|p| matches!(p.material.as_str(), "outfit" | "garment" | "skin" | "hair")) {
            for &index in &model.indices[part.start as usize..(part.start + part.count) as usize] {
                let v = model.verts[index as usize];
                if part.material == "hair" {
                    for (lane, at) in LOCKS.iter().enumerate() {
                        let cost = at.distance_squared(v.pos.into());
                        if cost < best[HAIR][lane] {
                            best[HAIR][lane] = cost;
                            wet.samples[HAIR][lane] = Some(v);
                        }
                    }
                    continue;
                }
                let [x, y, z] = v.pos;
                if y > 1.42 {
                    continue;
                }
                let arm = x.abs() > 0.17 && y > 1.23;
                let row = if arm {
                    ARMS as f32 + ((x.abs() - 0.17) / 0.07).min((HAIR - ARMS - 1) as f32)
                } else {
                    (y / 0.06).clamp(0.0, 23.0)
                };
                let k = row.round() as usize;
                let lane = (x > 0.0) as usize + 2 * (z > -0.015) as usize;
                // Stay near the centre of the band and favour faces looking
                // directly forward or back over the edge of a limb.
                let cost = (row - k as f32).abs() + 0.33 * (1.0 - v.normal[2].abs());
                if cost < best[k][lane] {
                    best[k][lane] = cost;
                    wet.samples[k][lane] = Some(v);
                }
            }
        }
        wet
    }

    /// Move the contact probes with the new hem without drying her off.
    pub fn fit(&mut self, model: &Model) { self.samples=Self::new(model).samples; }

    pub fn reset(&mut self) {
        self.amount.fill([0.0; 4]);
        self.active = false;
    }

    pub fn hair(&self) -> [f32; 4] {
        self.amount[HAIR]
    }

    pub fn update(&mut self, dt: f32, rig: &Skeleton, wind: f32, contact: Option<impl Fn(Vec3) -> f32>) {
        if contact.is_none() && !self.active { return }
        self.active = false;
        let uptake = 1.0 - (-13.0 * dt).exp();
        let air = 1.0 + 0.14 * wind.min(6.0);
        let before = self.amount;
        for (k, row) in self.samples.iter().enumerate() {
            // Exposed skin sheds its water faster than leather or the two fitted cotton garments.
            let seconds = match k {
                HAIR => 21.0,
                0..=4 | 29.. => 17.0,
                14..=16 | 19..=22 => 29.0,
                _ => 8.0,
            };
            for (side, probe) in row.iter().enumerate() {
                let Some(v) = probe else { continue };
                let exposure = contact.as_ref().map_or(0.0, |sample| sample(position(rig, *v)));
                let prev = before[k][side];
                // Damp hems wick a little moisture. Never wick across a joint
                // between unrelated garments or from one leg to the other.
                let wick = if matches!(k, 15..=16 | 20..=22) {
                    (before[k - 1][side] - prev).max(0.0) * 0.16 * dt
                } else {
                    0.0
                };
                let soaked = (exposure - prev).max(0.0) * uptake;
                self.amount[k][side] = (prev + soaked + wick - dt * air / seconds).clamp(0.0, 1.0);
                self.active |= self.amount[k][side] > 0.0;
            }
        }
    }

    /// Free water runs off long before the fibres dry. Visit the tips, cuffs,
    /// hems and boots in turn, with at most one extra skinning query per step.
    pub fn drip(&self, rig: &Skeleton, time: f32, dt: f32) -> Option<Vec3> {
        const EDGES: [(usize, usize); 12] = [
            (HAIR, 3), (14, 2), (30, 1), (19, 0), (3, 3), (14, 1),
            (HAIR, 1), (30, 0), (19, 3), (3, 2), (HAIR, 3), (14, 0),
        ];
        let tick = (time * 18.0) as usize;
        if !self.active || tick == ((time - dt) * 18.0) as usize { return None }
        let (k, lane) = EDGES[tick % EDGES.len()];
        if self.amount[k][lane] < 0.88 { return None }
        self.samples[k][lane].map(|v| position(rig, v))
    }

    pub fn draw(&self) -> Option<Box<Moisture>> {
        self.active.then(|| Box::new(self.amount))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const DT: f32 = 1.0 / 60.0;

    fn rig() -> (Skeleton, Wet) {
        let model = Model::parse(crate::assets::load("kaia/kaia.bin")).unwrap();
        (Skeleton::new(&model), Wet::new(&model))
    }

    #[test]
    fn only_the_planted_boot_gets_wet() {
        let (mut rig, mut wet) = rig();
        let mut pose = Pose::default();
        let thigh = BONE_NAMES.iter().position(|n| *n == "leftUpperLeg").unwrap();
        pose.rot[thigh] = Quat::from_rotation_x(-1.2);
        rig.pose(Vec3::ZERO, Quat::IDENTITY, &pose);
        assert!(wet.draw().is_none());
        for _ in 0..30 {
            wet.update(DT, &rig, 0.0, Some(|p: Vec3| if p.y < 0.22 { 1.0 } else { 0.0 }));
        }
        for [right, left, front_r, front_l] in &wet.amount[..3] {
            assert!(*right > 0.96 && *front_r > 0.96, "contact missed the boot");
            assert_eq!((*left, *front_l), (0.0, 0.0));
        }
        assert!(wet.amount[5..].iter().flatten().all(|x| *x == 0.0));
        wet.reset();
        assert!(wet.draw().is_none());
    }

    #[test]
    fn a_low_spray_can_catch_the_ponytail_without_wetting_the_head() {
        let (rig, mut wet) = rig();
        for _ in 0..30 {
            wet.update(DT, &rig, 0.0, Some(|p: Vec3| if p.y < 1.24 && p.z < -0.14 { 1.0 } else { 0.0 }));
        }
        let [crown, sides, upper, lower] = wet.hair();
        assert_eq!([crown, sides, upper], [0.0; 3]);
        assert!(lower > 0.95);
        wet.reset();
        assert_eq!(wet.hair(), [0.0; 4]);
    }

    #[test]
    fn drops_follow_the_moving_surface_and_stop_before_the_clothes_dry() {
        let (mut rig, mut wet) = rig();
        for _ in 0..30 { wet.update(DT, &rig, 0.0, Some(|_| 1.0)) }
        let drops = |wet: &Wet, rig: &Skeleton| (1..=60).filter_map(|k| wet.drip(rig, k as f32 * DT, DT)).collect::<Vec<_>>();
        let start = drops(&wet, &rig);
        assert!((16..=20).contains(&start.len()));
        rig.pose(Vec3::X, Quat::IDENTITY, &Pose::default());
        for (a, b) in start.into_iter().zip(drops(&wet, &rig)) {
            assert!(b.distance(a + Vec3::X) < 1e-5);
        }
        for _ in 0..240 { wet.update(DT, &rig, 0.0, None::<fn(Vec3) -> f32>) }
        assert!(wet.draw().is_some() && drops(&wet, &rig).is_empty());
    }

    #[test]
    fn water_stays_on_the_garment_and_evaporates_in_the_wind() {
        let (rig, mut wet) = rig();
        for _ in 0..30 {
            wet.update(DT, &rig, 0.0, Some(|_| 1.0));
        }
        for (i, row) in wet.amount.iter().enumerate() {
            assert!(row.iter().all(|v| *v > 0.97), "missing surface sample in row {i}: {row:?}");
        }
        for _ in 0..600 {
            wet.update(DT, &rig, 3.0, None::<fn(Vec3) -> f32>);
        }
        assert_eq!(wet.amount[10][0], 0.0);
        assert!(wet.amount[1][0] > 0.0 && wet.amount[1][0] < 0.26);
        assert!(wet.amount[14][0] > 0.45 && wet.amount[20][0] > 0.45);
        for _ in 0..720 {
            wet.update(DT, &rig, 3.0, None::<fn(Vec3) -> f32>);
        }
        assert!(wet.draw().is_none());
    }
}
