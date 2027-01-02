//! The way in: the forest on the rim, the broken stair down the wall, the painted tunnel and the gate of the city.
//!
//! She comes along a hollow way, sees the whole basin from the overlook and climbs down the northern wall to the west. A tunnel takes her
//! back to the east, behind the fall, and down into the court before the city wall. The gate there hangs on two weights.
use super::*;
use crate::world::marks::{How, Mark};
#[allow(unused_imports)]
use super::super::shapes::Frame3;

mod court;
mod crag;
mod descent;
mod life;
mod rim;
mod tunnel;

/// Floor of the court and level of the lake in it.
const COURT: f32 = 26.;
const LAKE: f32 = 25.5;
/// Guardians that only answer to where she is.
const CUBS_ZONE: u32 = 1400;
/// What wakes in the court when the cord in the west is cut, and the one in the east.
const CORD_ZONES: [u32; 2] = [1401, 1402];

#[derive(Default, Clone, Debug)]
pub(super) struct Arrival {
    gate: court::Fall,
    /// The two cubs have left their niches.
    awake: bool,
}
#[derive(Default)]
pub(super) struct Works {
    gate: court::Gate,
}
impl Part for Arrival {
    type Works = Works;
    const GROUND: Quarter = Quarter {
        pads: &[
            disc(24., -190., 7., RIM_PATH, 9., Grass),
            plot(20.5, -144., 9., 11., 0., RIM_PATH, 9., Floor),
            plot(-12., -109., 46., 18., 0., COURT, 7., Grass),
            disc(-22.8, -121., 4.6, 22.4, 6., Earth),
            disc(-30.4, -118.2, 3.6, 22.5, 6.5, Earth),
        ],
        roads: &[Road { pts: &[vec3(24., 64., -214.), vec3(24., 64., -188.), vec3(25.4, 64., -178.), vec3(20., 64., -161.), vec3(21., 64., -146.)], half: 1.7, soft: 8., cover: Earth }],
        cuts: &[],
        holes: &[],
        mouths: &[
            Aabb { lo: vec3(-55., 51., -128.5), hi: vec3(-51.8, 55.5, -124.) },
            Aabb { lo: vec3(-20.9, 38.5, -133.), hi: vec3(-18.9, 42.8, -129.) },
        ],
        clear: &[
            Shape2::Box(vec2(20.5, -146.), vec2(13., 16.), 0.),
            Shape2::Box(vec2(24., -182.), vec2(13., 24.), 0.),
            Shape2::Box(vec2(-12., -108.), vec2(50., 22.), 0.),
        ],
    };
    const KEYS: &'static [Flag] = &[];
    fn build(b: &mut Builder) -> Works {
        rim::build(b);
        b.area = Area::Cliffs;
        descent::build(b);
        tunnel::build(b);
        descent::foot(b);
        let gate = court::build(b);
        life::wall(b);
        life::court(b);
        b.area = Area::Clearing;
        life::tunnel(b);
        b.area = Area::Highlands;
        life::rim(b);
        Works { gate }
    }
    fn reset(&mut self, f: &Keys) {
        self.gate.settle(f);
        self.awake = false;
    }
    fn tick(&mut self, now: &mut Now) {
        self.gate.tick(now);
        let hall = now.player - tunnel::MIDDLE;
        if !self.awake && hall.x.abs() < 5. && hall.z.abs() < 6.5 && (-0.5..3.).contains(&hall.y) {
            // Dust and splinters of stone as the two come to life.
            self.awake = true;
            for k in (0..6).filter(|k| tunnel::CUBS[*k].2) {
                let at = tunnel::niche(k) + Y * 0.4;
                now.ev.extend([Event::Burst(Burst::Shards, at, Y), Event::Burst(Burst::Dust, at, Y), Event::Sfx(Sfx::Shatter, at)]);
            }
        }
    }
    fn pose(&self, w: &Works, time: f32, _f: &Keys, put: &mut dyn FnMut(Piece, Vec3, Quat)) {
        self.gate.pose(&w.gate, time, put);
    }
    fn objective(f: &Keys) -> Option<&'static str> {
        [(CityGate, "objective.roots_gate")]
            .into_iter()
            .find(|(key, _)| !f.contains(key))
            .map(|(_, text)| text)
    }
}

/// What the rim, the rock around the tunnel and the city wall keep from view. The hollow way is built in `Exterior`, the wall with the
/// court below it in `Cliffs` and the rooms in the rock in `Clearing`.
pub(super) fn hides(area: Area, eye: Vec3, center: Vec3, radius: f32, flags: &Keys) -> bool {
    let (dx, dz) = (center.x - eye.x, center.z - eye.z);
    let far = vec2(dx, dz).length();
    match area {
        // The edge of the wall hides the forest from below, unless she is far out in the basin.
        Area::Exterior if eye.y < 58. && far < 60. => return true,
        Area::Cliffs if eye.y > 62.5 && eye.z < -143. => return true,
        Area::Clearing if !((-72. ..-14.).contains(&eye.x) && (-156. ..-128.5).contains(&eye.z) && (36. ..56.).contains(&eye.y)) => return true,
        _ => {}
    }
    // From the forest she looks over the edge: whatever lies deeper than that line is out of sight.
    if eye.y > RIM_PATH {
        // Between the banks of the hollow way she sees crowns close by, and what the bends leave open ahead of her.
        const GAPS: [(f32, f32, f32); 3] = [(-172., 14.5, 34.), (-163., 11., 29.), (-140., 8., 32.5)];
        let near = far - radius;
        if eye.z < -141.5 && near > 42. {
            let (bearing, half) = (dx.atan2(dz), (radius / far).min(1.).asin());
            let shut = |&(z, x0, x1): &(f32, f32, f32)| {
                let gap = z - eye.z;
                gap > 1. && gap * 1.15 < near && ((x1 - eye.x).atan2(gap) < bearing - half || (x0 - eye.x).atan2(gap) > bearing + half)
            };
            if GAPS.iter().any(shut) { return true }
        }
        let back = -land::inside(vec2(eye.x, eye.z)) - 6.;
        if back > 3. && land::inside(vec2(center.x, center.z)) > radius + 1. {
            return center.y + radius < eye.y - (eye.y - 62.6) * (far + radius) / back;
        }
        return false;
    }
    // In the hall and the gallery there is nothing but the tunnel.
    if (42. ..55.5).contains(&eye.y) && (-58. ..-27.).contains(&eye.x) && eye.z < -136.6 {
        let (lo, hi) = (vec3(-66., 36., -153.), vec3(-15., 58., -124.));
        return (center.clamp(lo, hi) - center).length() > radius;
    }
    // From the court the city lies behind its wall, except for what the gate shows.
    const WALL: f32 = -91.9;
    let gap = WALL - eye.z;
    if gap > 0.8 && (-56. ..34.).contains(&eye.x) && center.z - radius > WALL + 4. {
        let t = [gap / (dz - radius), gap / (dz + radius)];
        let over = t.iter().any(|t| eye.y + (center.y + radius - eye.y) * t > 32.8);
        let x = |s: f32| t.map(|t| eye.x + (dx + s * radius) * t);
        let (west, east) = (x(-1.).into_iter().fold(f32::MAX, f32::min), x(1.).into_iter().fold(f32::MIN, f32::max));
        let through = flags.contains(&CityGate) && west < 2.3 && east > -2.3;
        return !over && !through && west > -58. && east < 36.;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What there is to draw from a point of this part, by material and distance, to find what costs the most.
    #[test]
    #[ignore = "prints a table"]
    fn what_is_drawn_from_the_camps() {
        let level = crate::world::level::build(crate::chapter::Chapter::Roots);
        let flags = Keys::default();
        for (name, eye, at) in [("camp", vec3(24., 66., -192.), vec3(24.4, 65., -182.)), ("bend", vec3(24., 66., -174.), vec3(20., 65., -160.)), ("overlook", vec3(21., 66., -138.), vec3(20.8, 65., -130.)), ("court", vec3(0., 28., -114.), vec3(0., 27.5, -100.))] {
            let (dir, mut sum) = ((at - eye).normalize(), std::collections::BTreeMap::<(String, i32), (usize, usize)>::new());
            let (mut draws, mut all) = (0, 0);
            for c in &level.chunks {
                let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
                c.model.values().flat_map(|g| &g.verts).for_each(|v| (lo, hi) = (lo.min(v.pos.into()), hi.max(v.pos.into())));
                let (center, radius) = ((lo + hi) * 0.5, lo.distance(hi) * 0.5);
                let v = center - eye;
                let along = v.dot(dir);
                let side = (v.length_squared() - along * along).max(0.).sqrt();
                let wide = (0.45f32.tan() * 2.6).atan();
                if !c.area.shows_from(eye) || hides(c.area, eye, center, radius, &flags) || side * wide.cos() - along * wide.sin() > radius && v.length() - radius > 36. { continue }
                for (mat, g) in &c.model {
                    let e = sum.entry((format!("{:?} {mat:?}", c.area), (v.length() / 30.) as i32 * 30)).or_default();
                    e.0 += 1;
                    e.1 += g.idx.len() / 3;
                    draws += 1;
                    all += g.idx.len() / 3;
                }
            }
            println!("{name}: {draws} draws, {all} triangles");
            let mut list: Vec<_> = sum.into_iter().collect();
            list.sort_by_key(|e| std::cmp::Reverse(e.1.1));
            list.iter().take(22).for_each(|((m, d), (n, t))| println!("  {m:28} {d:4} m {n:4} draws {t:7}"));
        }
    }
}
