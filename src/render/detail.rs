//! Coarser versions of meshes, for whatever is small on the screen and for shadows. They are index lists into the vertices of the original.
use super::store::GpuMaterial;
use crate::types::*;
use meshopt::{DecodePosition, SimplifyOptions as Options, SimplifyVertex};
use std::{borrow::Cow, ops::Range};

/// One version of a mesh. The parts are ranges in the index buffer that all versions share.
pub struct Level {
    /// Metres by which its surface may be off.
    pub error: f32,
    pub parts: Vec<Part>,
}

/// A vertex as the simplifier sees it: position, and what else shows: normal, texture coordinates and colour.
pub struct Corner {
    pub pos: [f32; 3],
    pub look: [f32; 8],
}
impl DecodePosition for Corner {
    fn decode_position(&self) -> [f32; 3] { self.pos }
}

/// What matters besides the shape.
pub struct Care {
    /// How much a change by 1 counts, in units of the error: normal, texture coordinates, colour.
    look: [f32; 8],
    /// Whether the seams between the pieces of a texture may go.
    seams: bool,
    /// Whether small things that touch nothing may go altogether.
    crumbs: bool,
}
/// Rock and walls: their textures repeat, and nobody can tell which part of one shows.
pub const SCENERY: Care = Care { look: [0.7, 0.7, 0.7, 1.5, 1.5, 5.0, 5.0, 5.0], seams: true, crumbs: true };
/// The middle of a crown, below the leaves.
const CORE: Care = Care { look: [0.4, 0.4, 0.4, 1.0, 1.0, 0.8, 0.8, 0.8], seams: true, crumbs: true };
/// Pots are painted with triangles: the pattern goes last.
const PAINTED: Care = Care { look: [0.5, 0.5, 0.5, 0.4, 0.4, 9.0, 9.0, 9.0], seams: false, crumbs: false };
/// Farther away its colours are enough.
const FADED: Care = Care { look: [0.4, 0.4, 0.4, 0.0, 0.0, 3.0, 3.0, 3.0], seams: true, crumbs: true };
/// Awnings and washing. Their texture coordinates say how they hang, in steps that mean nothing here.
const CLOTH: Care = Care { look: [0.25, 0.25, 0.25, 0.0, 0.0, 4.0, 4.0, 4.0], seams: true, crumbs: false };
/// Clothes are painted to the pixel.
pub const CHARACTER: Care = Care { look: [0.9, 0.9, 0.9, 90.0, 90.0, 0.0, 0.0, 0.0], seams: false, crumbs: false };
/// A version that saves less than this share is not worth another draw call.
const WORTH: f32 = 0.82;

/// The coarsest version whose error does not exceed `error`.
pub fn pick(levels: &[Level], error: f32) -> usize { levels.iter().rposition(|l| l.error <= error).unwrap_or(0) }

/// All versions of a mesh, the original first. Their triangles are added to `indices`.
pub fn levels(indices: &mut Vec<u32>, parts: &[Part], corners: &[Corner], materials: &[GpuMaterial], errors: &[f32], care: &Care) -> Vec<Level> {
    let mut levels = vec![Level { error: 0.0, parts: parts.to_vec() }];
    let shading = |p: &Part| materials[p.mat.0 as usize].shading;
    let solid = |p: &Part| !matches!(shading(p), Shading::Foliage | Shading::Water);
    /// Small things are cheap as they are.
    const SMALL: usize = 200 * 3;
    if indices.len() < SMALL || !parts.iter().any(solid) {
        return levels;
    }
    let triangles = |parts: &[Part]| parts.iter().map(|p| p.count).sum::<u32>() as f32;
    let size = |p: &Part| extent(&indices[range(p)], corners);
    let sizes: Vec<f32> = parts.iter().map(size).collect();
    // Every version starts from the original. They do not depend on each other, and loading must not take long on a slow phone.
    let source: &[u32] = indices;
    let made: Vec<Vec<Cow<[u32]>>> = std::thread::scope(|s| {
        let version = |error: f32| {
            let sizes = &sizes;
            move || {
                let part = |(p, size): (&Part, &f32)| {
                    let whole = &source[range(p)];
                    match shading(p) {
                        Shading::Foliage => Cow::Owned(thin_crowns(whole, corners, error, *size)),
                        Shading::Water => Cow::Borrowed(whole),
                        // Each side of a cloth only shows from its own side, so that it does no harm when they run into each other.
                        Shading::Cloth => Cow::Owned(simplify(whole, corners, error, *size, &CLOTH)),
                        Shading::Ware => Cow::Owned(simplify(whole, corners, error, *size, if error < *size * 0.03 { &PAINTED } else { &FADED })),
                        _ => Cow::Owned(simplify(whole, corners, error, *size, care)),
                    }
                };
                parts.iter().zip(sizes).map(part).collect()
            }
        };
        let work: Vec<_> = errors.iter().map(|e| s.spawn(version(*e))).collect();
        work.into_iter().map(|w| w.join().expect("simplified")).collect()
    });
    let mut added: Vec<u32> = vec![];
    for (error, lists) in errors.iter().zip(made) {
        let start = |added: &Vec<u32>| (source.len() + added.len()) as u32;
        let before = added.len();
        let mut parts: Vec<Part> = parts.to_vec();
        for (p, list) in parts.iter_mut().zip(&lists) {
            (p.start, p.count) = (start(&added), list.len() as u32);
            added.extend_from_slice(list);
        }
        if triangles(&parts) > triangles(&levels[levels.len() - 1].parts) * WORTH {
            added.truncate(before);
            continue;
        }
        parts.retain(|p| p.count > 0);
        levels.push(Level { error: *error, parts });
    }
    indices.extend(added);
    levels
}

/// From afar the closed cores of the crowns do most of the work: fewer clusters of leaves around them are enough. See `Cluster` in terrain.rs.
fn thin_crowns(indices: &[u32], corners: &[Corner], error: f32, size: f32) -> Vec<u32> {
    let every = match error {
        e if e < 0.05 => 1,
        e if e < 0.1 => 2,
        e if e < 0.3 => 3,
        e if e < 0.8 => 5,
        _ => 9,
    };
    let (cards, rest): (Vec<&[u32]>, Vec<&[u32]>) = indices.chunks_exact(3).partition(|t| corners[t[0] as usize].look[3] >= 2.0);
    let rest = rest.concat();
    // Every core is a ball, which stays round enough.
    let mut kept = if every > 1 && !rest.is_empty() { simplify(&rest, corners, error, size, &CORE) } else { rest };
    // A card is two triangles.
    kept.extend(cards.chunks(2).step_by(every).flatten().copied().flatten());
    kept
}

fn range(p: &Part) -> Range<usize> { p.start as usize..(p.start + p.count) as usize }

/// Longest side of the box around the triangles.
fn extent(indices: &[u32], corners: &[Corner]) -> f32 {
    let at = indices.iter().map(|i| Vec3::from(corners[*i as usize].pos));
    let (lo, hi) = at.fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(lo, hi), p| (lo.min(p), hi.max(p)));
    (hi - lo).max_element().max(1e-6)
}

/// Removes triangles as long as no surface moves by more than about `error`. `size`: see `extent`.
fn simplify(indices: &[u32], corners: &[Corner], error: f32, size: f32, care: &Care) -> Vec<u32> {
    let look: Vec<f32> = corners.iter().flat_map(|c| c.look).collect();
    // The library measures everything but the limit in sizes of the mesh.
    let weights = care.look.map(|w| w * error / size);
    let free = vec![SimplifyVertex::None; corners.len()];
    let options = Options::ErrorAbsolute | Options::Sparse | if care.seams { Options::Permissive } else { Options::None } | if care.crumbs { Options::Prune } else { Options::None };
    meshopt::simplify_with_attributes_and_locks_decoder(indices, corners, &look, &weights, 32, &free, 0, error, options, None)
}
