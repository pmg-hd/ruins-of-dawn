# Working brief: what the player asked for after playing "The Sky in Pieces"

Game: "Ruins of Dawn", third-person action adventure. Rust 2024, SDL3 + wgpu, rapier3d, WGSL, fixed deterministic 60 Hz step. You work in your own git worktree on your own branch. Read AGENTS.md and the parts of docs/ARCHITECTURE.md that touch your task, then the code.

## The player's words (translated)
1. Do not give so many hints. Not the signs that say something when you press E, but the stupid popups such as "you cannot reach it by hand but your pistols can" or "light up this part". Let the player discover it instead of being led like a fool; those hints are on the level of the yellow paint that he hates in current games. "The charm of mechanics and riddles is that the player learns on their own." Even the one about having to light up the Simurgh: one can guess it because everything goes dark at that moment.
2. There is no coherence between the relic (the treasure at the end of the level) and the fight with the Simurgh. The game gives you the relic in your face and you could simply leave if it did not force you to fight. Redesign the level and its order: first face the Simurgh, then it drops the relic or opens a way to a place where the relic lies in a chest or the like, and only then Kaia can go back and complete the level (at the mechanical bird as now, or move it to suit the changes).
3. When Kaia lies down on the lounger of her house there is an animation in which she bends her foot far too much, almost breaking it.
4. Kaia's house: add realistic rooms that are missing: a bathroom, a living/dining room and a bedroom, with the wardrobe in the bedroom. Improve the geometry and the design of the house notably so that it looks much more professional.
5. The minigame of following the bird with parkour: she should not have to keep touching the bird to get ahead. Several times the bird stayed behind because he had not touched it although he was doing the parkour perfectly.
6. Better close combat in the style of a beat'em up: F for punches and G for the kicks that F does now, allowing very animated, beautiful and useful combos. If G is used for something else, move that to another key. Consider more enemies with more health to make use of it, and give her the mobility of Batman Arkham while she does these combos, useful against crowds.
7. The fight with the Simurgh is very good. Redesign professionally the effect of tearing off plates from the bosses: one does not understand whether it is already torn off because there is no clear animation, and sometimes a tip still tells you to do it although you already did. There a light tip that it has to be done is acceptable.
8. In the bed of the new bedroom: an option to lie on her back or turn over (on her front she plays with her feet and so on), with thoughts like on the lounger, and she can sleep to recover health. Soft, pretty and very feminine animations.

## Who does what (all at the same time, in separate worktrees; merge conflicts are solved by the integrator, so stay inside your part and keep edits to shared files small)
- `feel`: hints in the whole game (1), and the new ending of the orrery (2).
- `blows`: close combat (6).
- `rip`: tearing plates, shields and tails off with the grapple (7).
- `house`: architecture and rooms of the house (4), wardrobe included.
- `rest`: lounger foot (3), the bed with everything in it (8), and the swallow course (5).
Others are rebuilding level 10 (src/world/level/roots*) and adding loose physics objects: do not touch these files.

## Rules
- English in code, comments, docs and commits; comments and line length like the neighbouring code. Text for the player only through assets/i18n in en.json, es.json (Rioplatense, voseo) and es-419.json (neutral, tú).
- Deterministic: no wall clock, no hash map order. Saves of today must keep working: flags, items, checkpoints and spawns are only appended.
- Tasteful: Kaia is an adult adventurer; the animations are tender, graceful and natural, never sexual.
- Phones: the Lowest preset must hold 30 fps on a weak device; compare draws and triangles with `CHAPTER=x <bin> cost_of_every --ignored --nocapture` against the same test of $S/bin_three (the state you start from).

## Machine (shared: 4 cores, 16 GB, about 15 GB of disk for everybody)
- S=$S. First `$S/seed2.sh PART` (target directory with shared dependencies), `mkdir -p $S/b10/PART` for scratch files. Compile ONLY with `$S/cc.sh PART check|build` (timeout 600000 or in the background; waits for its turn). The test binary is linked as `$S/t_PART/bin`; run it from the root of your worktree with `nice`. Write a lot between compiles. If `df -h /` shows under 3 GB free, delete only your own `$S/t_PART/release/incremental`.
- Tests by name: `nice $S/t_PART/bin filter [--ignored] --test-threads 2 [--nocapture]`; CHAPTER=orrery|home|harbour|... chooses the chapter of the level tests. Controller replays: `bot_orrery_voyage`, `bot_home_voyage`, `bot_marenza_voyage`, `bot_keep_voyage`, ... with `--ignored`; routes are in docs/campaign/routes.
- Look at what you make: `CHAPTER=x VIEWS="name:ex,ey,ez>tx,ty,tz;name2:cp3" VIEWS_OUT=dir VIEWS_FILM="0,10,30" <bin> level::views --ignored`; enemies::gallery and enemies::studio, game::ring::film, character::demo and `camera_tour` make other pictures. Join them with `python3 $S/grid.py OUT.jpg COLS WIDTH files...` and read the picture. Judge it like an art director of a stylised adventure game and improve it in several rounds.
- Body animations are authored in tools/build_anims.py (numpy only; `pip install numpy` if missing) and baked into assets/anims. Blender is not installed.
- At the end: the whole default suite once (`--test-threads 2`), the replays your work touches, and the gaps tests of the chapters you changed (also `nobody_jumps_out_of_a_room --ignored`). Report real results, also failures.

## Report (your final text, data for the integrator)
Branch and last commit; what changed for the player; API and files; tests loosened or changed and why; what was verified with its result and on which commit; cost on Lowest; pictures; honestly what is unfinished or doubtful.
