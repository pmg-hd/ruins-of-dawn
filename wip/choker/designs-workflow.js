export const meta = {
  name: 'calm-choker-designs',
  description: 'Three independent fixes for the restless choker compass, each measured with the same harness',
  phases: [{ title: 'Design', detail: 'one agent per approach, each in its own copy' }],
}
const S = '/tmp/claude-0/s/582567604436/scratchpad'
const common = (k) => `
You are fixing a physics bug in a Rust game (Ruins of Dawn). Work ONLY in the git worktree ${S}/w${k}, ONLY in the file src/character/choker.rs. Do not commit, do not touch git state, do not touch any other directory (other agents work in sibling copies; /home/user/ruins-of-dawn is the user's checkout: read only, leave alone).

PROBLEM. Kaia's choker = a leather strap of 16 beads + a silver compass (rigid body) hanging by a link, simulated by position-based dynamics in Choker::advance (7 substeps per 1/60 s). With the Rain coat the compass keeps trembling while she stands still, and with many held poses several outfits never settle (a few even flail at 10-50 rad/s for ever). It must come to rest on every outfit in every held pose, and still swing when she moves.

WHAT IS KNOWN (measured, but question it if your data disagree):
1. On thick collars (Rain, Winter) the compass lies pitched about 58 degrees on the ledge of the collar, rocking between tips 4, 7 and 8. Penetration that lean_on corrects becomes velocity ((pos-was)/dt, with dt=1/420 s). For the linear speed of the centre, leave() caps that; for the spin nothing does, nor at the tip itself. Friction (SLIDE, scaled by leftover depth) is almost nil.
2. In some poses (Sport/Winter spine 0.25 + chest 0.2 rad forward; Rain with head turned) there is an endless limit cycle between strap and compass: the eye (bead 0 + axes(0)*eye) bobs up and down by 15 mm, chain length goes slack and taut. Suspects: hold()'s bulge moves only bead i without reaction on its neighbours (momentum not conserved), the eye moves with bead 0's lagging normal without reaction, the ground plane of beads is discontinuous in height, the last chain correction after the contacts, penetration velocities of the beads, the restoring torque in spin towards 'face' and untwist().
3. tests: on this commit 'survives_anything_she_does' already FAILS for Rain (strap sinks 5.04 mm, limit 4 mm). It must pass in the end too.

YOUR LINE OF ATTACK: ${ {
a: `"Minimal and local". Keep the structure. Find the smallest set of well-justified changes that removes the energy that corrections inject: velocity-level contact handling for the rigid body (for a tip that was pushed out, the normal velocity at the tip after the solve may not be more than what it had or a small value; remove the excess with an impulse that affects both speed and spin through the inertia), plausible Coulomb friction at the contact, and whatever the strap needs for the same reason.`,
b: `"Energy audit". First instrument: log the kinetic + potential energy (and its change by each sub-stage: integrate, hang, hold, ground, lean_on, final chain fix, flatten, damping) in the worst cases, to find which stage pumps energy in. Then fix exactly those stages (e.g. reciprocal bending constraint, a consistent lever for the eye, smoother relief/normals, ordering), rather than adding damping everywhere. Remove the instrumentation in the end.`,
c: `"Proper rigid-body XPBD". Restructure advance() along the lines of Mueller et al. 2020 'Detailed Rigid Body Simulation with Extended Position Based Dynamics': accumulate the multipliers of each contact during the position solve, static friction at position level, then a velocity pass after deriving velocities (restitution 0, dynamic friction limited by the normal impulse, joint damping at the link). More smaller substeps with fewer passes are allowed if the cost stays the same. Keep the code about as short as it is now; do not build a general engine.` }[k]}

HARNESS. ${S}/m.sh builds and runs tests; always call it as: D=${S}/w${k} T=${S}/tgt_${k} ${S}/m.sh <test filter>   (first build takes about 2-4 minutes, run it with a 10 min timeout; later ones 10 s). Filters:
- zz_measure : every outfit in 5 still poses, and with the real animator: run, stop, idle. Each line: shake rms (deg per step / mm per step), max = worst change of turn between steps in deg, peak spin rad/s, sway = rms wander in mm (still poses may show slow drift of a few mm), strap = fastest bead mm/s.
- zz_poses : 24 held pseudo-random poses per outfit, counting those with a peak spin over 0.3 rad/s 6 to 12 s after starting. Env SEED=n picks other poses (try several, 1..9, do not overfit), VERBOSE=1 lists the bad ones.
- choker:: : the real tests (plus the above). lies_on_her..., swings_when_she_stops..., follows_gravity..., survives_anything..., a_cut_leaves...
Cost: cd ${S}/w${k} && CARGO_TARGET_DIR=${S}/tgt_${k} CARGO_PROFILE_RELEASE_LTO=off CARGO_INCREMENTAL=1 cargo test --release --lib --locked choker::tests::cost -- --ignored --nocapture
Baseline results are in ${S}/base.txt. Baseline cost is 260-370 us a step (noisy: 3 agents share 4 cores).

GOALS
- zz_poses: 0 restless poses for every outfit with every seed; aim at a worst peak under 0.1 rad/s. zz_measure still poses equally calm, and no visible pops.
- It must still be alive: swings_when_she_stops must pass with a first swing similar to now (28 mm, then about -14 mm), run sway comparable to the baseline (the same order, no frozen pendant), and it must hang by gravity when she leans over. No cheating: no 'sleep' that freezes it in the air or snaps, no global heavy damping of free swinging, no special case by outfit or pose.
- All the choker tests pass WITHOUT loosening a single limit (tightening is fine). Strap and compass must not sink into the clothes more than now (see 'buried' mm).
- Cost within +15 % of the baseline.
- Code style of the file: compact, doc comments in plain English that say why, named constants. No new dependencies, no leftovers, no dead code.
Leave the zz_ tests and struct Shake in the file as they are, so that I can compare. Work empirically: change one thing, measure, keep what helps, and drop what turns out not to be needed (ablate at the end). Your final state must be in the file.

Return: a precise account of the root causes you confirmed (with numbers), what each change does and its ablation result, what you tried that did not work, final numbers (restless counts for seeds 1-9, worst peak, swing test numbers, run sway per outfit against the baseline, cost) and any weakness you know of.`
const SCHEMA = { type: 'object', required: ['causes', 'changes', 'failed_attempts', 'numbers', 'weaknesses', 'all_tests_pass'], properties: {
  causes: { type: 'string' }, changes: { type: 'string' }, failed_attempts: { type: 'string' }, numbers: { type: 'string' }, weaknesses: { type: 'string' }, all_tests_pass: { type: 'boolean' } } }
phase('Design')
const r = await parallel(['a', 'b', 'c'].map(k => () => agent(common(k), { label: 'design:' + k, phase: 'Design', schema: SCHEMA }).then(x => ({ k, ...x }))))
return r.filter(Boolean)