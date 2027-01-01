//! Tiled materials for the house. Keep the grain light enough to read the
//! green paint before the normal, oil and damp layers are applied in Timber.
use super::*;
use crate::world::terrain::hash;
use std::f32::consts::TAU;

fn repeat(gpu: &Gpu, r: &mut Renderer, f: impl Fn(i32, i32) -> Vec3) -> TexId {
    const SIDE: i32 = 512;
    let mut rgba = Vec::with_capacity((4 * SIDE * SIDE) as usize);
    for y in 0..SIDE {
        for x in 0..SIDE {
            let p = f(x, y);
            rgba.extend([p.x as u8, p.y as u8, p.z as u8, 255]);
        }
    }
    r.add_texture(
        gpu,
        &TextureData {
            w: SIDE as u32,
            h: SIDE as u32,
            rgba,
            srgb: true,
            repeat: true,
        },
    )
}

pub(super) fn pine(gpu: &Gpu, r: &mut Renderer) -> TexId {
    repeat(gpu, r, |x, y| {
        let board = x / 32;
        let u = (x % 32) as f32 + 0.5;
        let v = (y as f32 / 512. + hash(board, 12, 419)).fract();
        let dye = hash(board, 3, 56);
        let eye = vec2(u - 8. - 16. * hash(board, 17, 23), (v - 0.5) * 357.);
        let knot = (0.118 * eye.length()).min(1.);
        let sweep = TAU * (v + 0.43 * dye);
        let line = u * 1.73 + sweep.sin() * 1.58 + 0.51 * (sweep * 3.).cos() + 6. * (1. - knot);
        let grain = line.cos() * 8. + (line * 2.73).sin() * 3. + 8. * (hash(x, y, 94) - 0.5);
        let chip = (14. * v - 7.).abs().min(1.);
        let joint = u.min(32. - u).min(455. * v.min(1. - v));
        let tone = (172. + 37. * dye + grain - 37. * (1. - knot) + chip * 4.)
            * (0.59 + 0.41 * (joint * 0.62).min(1.));
        vec3(tone + 14., tone + 5., tone - 7.)
    })
}

pub(super) fn terrazzo(gpu: &Gpu, r: &mut Renderer) -> TexId {
    repeat(gpu, r, |x, y| {
        // One small eight-pointed star at every other join of four cut stones.
        let (i, j) = ((x + 32) / 64, (y + 32) / 64);
        let v = vec2((x % 64) as f32 + 0.5, (y % 64) as f32 + 0.5);
        let p = (v - Vec2::splat(32.)).abs();
        let edge = 32. - p.max_element();
        let corner = (Vec2::splat(32.) - p).element_sum();
        let stone = hash(x / 64, y / 64, 87);
        let light = vec3(203., 186., 158.).lerp(vec3(249., 233., 199.), stone);
        let dark = if (i + j) % 2 == 0 {
            vec3(68., 133., 128.)
        } else {
            vec3(193., 110., 72.)
        };
        let star = (16. - corner).abs() < 1.2
            || (i + j) % 2 == 0 && (p.x - p.y).abs().min(edge * 1.29) < 0.89 && corner < 10.;
        let mut tone = if star {
            vec3(241., 195., 119.)
        } else if corner < 16. {
            dark
        } else {
            light
        };
        let line = (corner - 14.)
            .abs()
            .min(if corner > 14. { edge } else { 8. });
        let fleck = hash(x / 2, y / 2, 89);
        let shell = if fleck > 0.93 {
            19.
        } else if fleck < 0.057 {
            -29.
        } else {
            0.
        };
        tone *= 0.68 + 0.32 * (line * 0.734).min(1.);
        tone + Vec3::splat(shell + (hash(x, y, 483) - 0.5) * 13.)
    })
}
