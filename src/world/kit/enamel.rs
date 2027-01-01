//! Kiln-fired, overlapping fish-scale tiles. Use the same repeat and mip
//! chain as other masonry so the height derivative softens in the distance.
use super::*;
use crate::world::terrain;

pub(super) fn glaze(gpu: &Gpu, renderer: &mut Renderer) -> TexId {
    const SIZE: u32 = 512;
    let mut pixels = Vec::with_capacity((SIZE * SIZE * 4) as usize);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let u = x as f32 / 64.;
            let v = y as f32 / 64.;
            let mut j = v.floor() as i32;
            let mut t = v.fract();
            let mut s = u + (j & 1) as f32 * 0.5;
            let edge = |s: f32| (1. - (s.fract() - 0.5).powi(2) * 3.65).sqrt() * 0.52;
            if t < edge(s) {
                j -= 1;
                t += 1.;
                s += 0.5;
            }
            let k = s.floor() as i32;
            let joint = (1. + edge(s) - t).min(s.fract().min(1. - s.fract()) * 1.45);
            let kiln = terrain::hash(k.rem_euclid(8), j.rem_euclid(8), 127);
            let grain = terrain::hash(x as i32, y as i32, 582);
            let cobalt = vec3(36., 79., 142.).lerp(vec3(44., 147., 157.), kiln * 0.62);
            let lip = (1. - (joint - 0.047).abs() * 26.).max(0.);
            let speckle = (grain - 0.5) * 10.;
            let tile = cobalt * (0.68 + 0.19 * t + 0.25 * kiln) + Vec3::splat(lip * 51. + speckle);
            let color = vec3(19., 38., 67.).lerp(tile, (joint * 39.).clamp(0., 1.));
            pixels.extend([color.x as u8, color.y as u8, color.z as u8, 255]);
        }
    }
    renderer.add_texture(
        gpu,
        &TextureData {
            w: SIZE,
            h: SIZE,
            rgba: pixels,
            srgb: true,
            repeat: true,
        },
    )
}
