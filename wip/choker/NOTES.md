# Work in progress: calm the choker compass

Temporary branch, a safety copy. Not for merging: the finished fix goes to `develop` and this branch can be deleted.
Based on `ee1c00f`.

## The problem

The compass of the choker never comes to rest on thick collars. Held still in 24 poses each, these outfits stay restless
(peak spin over 0.3 rad/s, 6 to 12 s after starting): Rain 22, Winter 15, Casual 13, Dive 9, Track 5, Expedition 1, Reef 1,
Sport 0, Field 0. The worst keep flailing at 18 to 29 rad/s. `lies_on_her_with_any_outfit` reads a single instant of the
neutral pose, so it does not see it. `survives_anything_she_does` fails on `ee1c00f`: Rain, strap 5.04 mm deep, limit 4 mm.

## Suspected causes

1. In `advance`, penetration corrected by `lean_on` becomes velocity. `leave` caps the linear speed, nothing caps the spin.
   The compass lies pitched about 58 degrees on the ledge of the collar and rocks between tips 4, 7 and 8.
2. Strap and compass feed each other: the eye bobs by about 15 mm in an endless cycle (Sport bowing, Winter bowing, Rain with
   the head turned). Suspects: the one-sided bulge in `hold`, the lagging normal of bead 0, the chain fix after the contacts.

## Goals

No restless pose with any outfit and seed, the compass still swings when she runs and stops (first swing about 28 mm), no limit
of a test loosened, cost within 15 %. Then `lies_on_her_with_any_outfit` has to check the peak over a window of time.

## Files

- `src/character/choker.rs` here is `develop` plus the measuring tests `zz_measure` and `zz_poses` (`SEED=n`, `VERBOSE=1`).
  They come out of the final version.
- `a.rs`, `b.rs`, `c.rs`: latest snapshots of three independent attempts at `src/character/choker.rs`, perhaps half done.
  a: minimal contact fix. b: energy audit. c: rigid-body XPBD.
- `designs-workflow.js`: the brief of each attempt. `baseline.txt`: measurements before any fix. `measure.sh`: how they were run.

## Status: solved on top of `develop` at `c119b75`

`final.rs` is the version to ship as `src/character/choker.rs`; a, b and c are superseded. `develop` had meanwhile fixed the largest
cause in `5cde23f` (lagging normals). Three small things were left: corrections of a contact turned into spin, the push did not
match the slope of the surface, and the map of the clothes jumped when a collar edge crossed a cell. Still to do: full test suite,
review, commit to `develop`.
