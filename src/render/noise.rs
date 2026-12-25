//! Tileable noise texture shared by clouds, water, foliage and effects.
use crate::types::*;
use glam::IVec2;

const SIZE: u32 = 256;

/// r = soft fbm, g = billows (inverted cells), b = distance to cell edges, a = fine grain.
pub fn texture() -> TextureData {
    let mut rgba = Vec::with_capacity((SIZE * SIZE * 4) as usize);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let p = vec2(x as f32 + 0.5, y as f32 + 0.5) / SIZE as f32;
            let soft = fbm(4, p, |q, period| gradient(q, period) * 0.5 + 0.5);
            let billow = fbm(4, p, |q, period| 1.0 - cells(q, period).0);
            let (first, second) = cells(p * 8.0, 8);
            let grain = gradient(p * 96.0, 96) * 0.7 + 0.5;
            let bytes = [(soft - 0.5) * 2.0 + 0.5, (billow - 0.35) * 1.6, second - first, grain];
            rgba.extend(bytes.map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8));
        }
    }
    TextureData { w: SIZE, h: SIZE, rgba, srgb: false, repeat: true }
}

/// Weighted sum of octaves; each one doubles the period so that the result still tiles.
fn fbm(base: i32, p: Vec2, octave: impl Fn(Vec2, i32) -> f32) -> f32 {
    let (mut sum, mut weight, mut total) = (0.0, 1.0, 0.0);
    for k in 0..4 {
        let period = base << k;
        sum += octave(p * period as f32, period) * weight;
        total += weight;
        weight *= 0.5;
    }
    sum / total
}

/// Two decorrelated values in 0..1 for a lattice point.
pub fn hash2(p: IVec2) -> Vec2 {
    let mut h = (p.x as u32).wrapping_mul(0x9E37_79B1) ^ (p.y as u32).wrapping_mul(0x85EB_CA77);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    vec2((h & 0xFFFF) as f32, (h >> 16) as f32) / 65535.0
}

fn wrap(p: IVec2, period: i32) -> IVec2 { IVec2::new(p.x.rem_euclid(period), p.y.rem_euclid(period)) }

/// Gradient noise in about -0.7..0.7.
pub fn gradient(p: Vec2, period: i32) -> f32 {
    let cell = p.floor();
    let f = p - cell;
    let corner = |o: Vec2| {
        let angle = hash2(wrap((cell + o).as_ivec2(), period)).x * std::f32::consts::TAU;
        Vec2::from_angle(angle).dot(f - o)
    };
    let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
    mix(mix(corner(Vec2::ZERO), corner(Vec2::X), u.x), mix(corner(Vec2::Y), corner(Vec2::ONE), u.x), u.y)
}

/// Distance to the closest and second closest feature points.
fn cells(p: Vec2, period: i32) -> (f32, f32) {
    let cell = p.floor();
    let (mut first, mut second) = (f32::MAX, f32::MAX);
    for y in -1..=1 {
        for x in -1..=1 {
            let c = cell + vec2(x as f32, y as f32);
            let d = (c + hash2(wrap(c.as_ivec2(), period)) - p).length();
            if d < first {
                (first, second) = (d, first);
            } else {
                second = second.min(d);
            }
        }
    }
    (first, second)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noise_tiles_and_uses_the_range() {
        for i in 0..20 {
            let y = i as f32 * 0.37;
            assert!((gradient(vec2(0.0, y), 8) - gradient(vec2(8.0, y), 8)).abs() < 1e-4);
            assert!((cells(vec2(0.01, y), 8).0 - cells(vec2(8.01, y), 8).0).abs() < 1e-4);
        }
        let t = texture();
        for channel in 0..4 {
            let values = || t.rgba.iter().skip(channel).step_by(4);
            let (lo, hi) = values().fold((255, 0), |(lo, hi), &v| (v.min(lo), v.max(hi)));
            assert!(lo < 70 && hi > 185, "channel {channel}: {lo}..{hi}");
        }
    }
}
