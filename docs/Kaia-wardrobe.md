# Kaia's wardrobe

Use the wardrobe in [Kaia's house](campaign/Kaia-home.md), to the right of the map table as she arrives. The house opens after the prologue. Use left and right on the selected row, or tap its arrows. Drag Kaia with the mouse or a finger to turn her. On a gamepad use the right stick; Page Up, Page Down and the shoulder buttons turn her by an eighth. There are three poses. Reduced motion holds the selected pose still.

| Choice | Fit | What to look for |
|---|---|---|
| Field vest (default) | Open utility vest over a cotton top, with the shorts, belt and boots of the expedition | Armholes during overhead grips and while aiming, collar under the ponytail |
| Expedition | The model as shipped, and its materials | Baseline for the face, ponytail and weapons |
| Trail | Racer top with mesh sides, drawstring shorts close at the hips, and trainers | Landing, sole roll, the straps with the arms up and the edge of the shorts |
| Winter | Field parka with a fur-trimmed hood, belt, goggles, knee pads and lined boots | Turn **Beanie** on to tuck away the ponytail. Check the hem over a raised thigh, the armpits with the arms up, and the wet sleeves |
| Off duty | Open overshirt with turned cuffs over a tee, jeans and a watch | Wrist bend, toe flexion and the off-hand pistol |
| Dive | One-piece neoprene shorty, taut all over, with a front zip and glued panels, high boots, gloves and a dive computer | Swimming, vaulting out and drying, the seams over a raised thigh |
| Reef | The same neoprene as a two-piece: zipped racer top and full briefs | The edge at the legs while sliding and hanging, the armholes while aiming |
| Training | Zipped jacket with ribbed edges over a short top, and joggers close at the hips and thighs | Boxing, sprinting and sliding |
| Storm | Two-tone shell, waterproof zips and cargo trousers | Shoulder seams while aiming, wet highlights and silhouettes in foliage |

**Choker** adds a silver compass on a leather strap to any of them. It is off at first and stays on from one outfit to the next. See [the choker](#the-choker).

The choice belongs to player preferences. It stays through travel, retries and loading another save. Playtest sessions keep preferences in memory only. All outfits are available immediately. Clothing has no effect on health, air, detection, weapon access, movement or collision.

The [nine design sheets](../art/kaia/outfits/README.md) include a second view of Winter with its beanie. They pair each outfit with the poses most likely to reveal fitting problems.

## Fit a new outfit

1. Keep `assets/kaia/kaia.bin` and the expedition textures intact. The generator takes its measurements from the shipped bind pose. It does not need the private source sculpt or the original reference sheets.
2. Write a module next to `tools/kaia_trail.py` with a `sew` function: cut the garments, let them fall, then add seams, edges and hardware. Work in millimetres. Name the look in `STYLES` and the module in `SEWN` in `tools/kaia_clothes.py`. Rigid accessories can use an existing named joint.
3. Run `python tools/kaia_clothes.py` with NumPy, Pillow, SciPy and Numba. Supply a pattern key to rebuild only one look. Rebuild all of them after changing the source mesh or UV layout.
4. Add the variant, key, hands (`Outfit::skin`) and menu order in `src/character/outfit.rs` and its displayed name under `wear.*` in each locale. Existing preferences use stable names. Saves from before the wardrobe start with the field vest.
5. Inspect every angle in the renderer, then exercise the fitting room and replay the relevant route. Include a full switch back to Expedition in the same session.

The field vest works differently. `tools/kaia_vest.py` lays out the vest and the cotton top as separate grids, pulls them taut over the body, and adds lining, piping, collar and pockets. It then rehearses several arm positions and takes in the skin that would show through. The whole character must stay under 50,500 triangles, and under 53,000 with the choker.

All the others go one step further: their clothes are separate garments, sewn and draped by a small cloth simulation.

- `tools/kaia_sew.py` is the workshop. It joins grids of cloth along their seams, lets them fall over her body in a relaxed pose and bakes the fine result into two sheets: `<outfit>_cloth.png` for the colour and `<outfit>_relief_map.png` for folds, seams and stitches. The blue channel of the relief names the thread: twill, nylon, wool or hide.
- `tools/kaia_patterns.py` holds the patterns every look can cut its own clothes from: loose trousers, coats and tight garments read off her body, plus the strands that swing a hem. Cut close-fitting bottoms on `Mannequin(bare=True)`. After the drape, `level` evens out the step between hips and thighs, `seat` makes the cloth follow the two volumes of her behind, and `hide_hips` leaves out the body right under it. Each look says how many millimetres of each: thin, taut cloth goes deep into the fold, heavy cloth spans it. Do not draw that fold with a groove or a centre seam. It has to come from the shape, so that it fades towards the waist and changes with the pose. `fall_in` lets the back of a coat fall straight instead of standing out. Keep all of it at what the sheets show.
- `tools/kaia_finish.py` holds the finishing: woven and sewn tiles, pockets, zips, cuffs, belts, hoods and bindings. It also leaves out the body and the cloth that nobody can see.
- Each look keeps only its own cut, colours and parts: `tools/kaia_parka.py` is the winter coat, `tools/kaia_storm.py` the storm shell, `tools/kaia_denim.py` the jeans and overshirt, `tools/kaia_track.py` the training jacket, `tools/kaia_trail.py` the racer top and shorts, `tools/kaia_tide.py` the wetsuit with the neoprene, boots and cuffs that both dive looks share, and `tools/kaia_reef.py` the two-piece. `SEWN` in `tools/kaia_clothes.py` lists them.
- In `mesh.wgsl`, `cloth_normal` applies the relief and `fibres` adds the weave, sheen and fuzz of each thread. Outfits without a relief map take the thread from the alpha of their atlas.
- Loose hems hang from strands of their own, ten to twelve of them, and so do drawstrings. They follow the same spring simulation as the hair, with wind and contact against the thighs.

## Change her figure

`tools/kaia_body.py` adjusts the bust, waist and behind of `kaia.bin` without moving joints, weights or UVs. The shipped model has `--bust 0.20 --waist 0.08 --seat 12` applied to the output of `tools/build_kaia.py`. Amounts add up, so start from the unadjusted model. Without the private sources, take it from history: commit `91e1db291c` is the last one with that body. `tools/kaia_face.py` then gives her the face, starting from a folder with that model and the textures from before this step, which are in commit `c0b6b4a`. It moves the hairline too, and the beanie rests on it. Fit every outfit again afterwards:

```sh
mkdir -p target/before
git archive c0b6b4a assets/kaia | tar x --strip-components=2 -C target/before
git show 91e1db291c:assets/kaia/kaia.bin > target/unadjusted.bin
python tools/kaia_body.py --bust 0.20 --waist 0.08 --seat 12 --source target/unadjusted.bin --out target/before/kaia.bin
python tools/kaia_face.py --source target/before --out assets/kaia
python tools/kaia_choker.py
python tools/kaia_clothes.py
```

### The choker

`tools/kaia_choker.py` takes the choker of the first sculpt off the model, closes her neck with one smooth skin and paints it, so that every outfit starts from the same bare neck. It also writes the accessory: `wear/choker.fit` and `wear/choker.png`. `--fit-only` rebuilds only these two.

The accessory has 18 joints of its own: 16 links around the strap, the link of the pendant and the compass. `src/character/choker.rs` moves them. The strap cannot stretch, grips the skin and settles on whatever closes around her neck, be it skin or the collar of a pullover. The compass is a rigid body with the weight of silver. It swings with every start, stop and turn, slides over her chest, her clothes or the goggles, and falls towards her chin when she hangs head down. Both read the skinned surface, so a new outfit needs no work. Check it with `KAIA_FIT=dive+choker` and the shots `throat`, `throat_side`, `throat_back`, `throat_run`, `throat_hang` and `throat_kick` of `character::demo`.

To compare figures first, write them to another folder and pass `--source` and `--out` to `kaia_clothes.py`.

## What is shared

The KAIF file stores offsets and normals for the affected vertices, hidden triangle runs and only the extra trim geometry. Version 2 adds the separate garment, together with the joints and springs that only this garment uses. The `hat.fit` accessory refers to the winter atlas, moves the roots beneath the cuff and hides whole ponytail locks by connectivity. Head shape, expressions, eyes, skinning joints, finger articulation, pickup reach and weapon sockets stay with the original model.

The PNG uses the existing UVs. Its final 64 rows are swatches for details. The alpha channel selects the material response for metal, leather or neoprene, fabric and skin. The renderer rebinds the selected texture and replaces the skinned mesh in the same GPU slot. Contact probes follow the new surface while accumulated moisture stays with Kaia. A preview uses its own animation state and the same mesh handle, leaving paused gameplay untouched.

## Reproduce the visual checks

On Windows, run these from the repository root in PowerShell. Captures go under `target`. Close the shell when finished to clear the capture settings.

```powershell
cargo test --release --lib --locked
$env:PLAY_LANG = "es-419"
$env:KAIA_STUDIO = "target/wardrobe"
cargo test --release --lib ui::tests::photo_fitting_room -- --ignored --exact
$env:KAIA_FIT = "winter+hat"
$env:KAIA_LIGHT = "studio"
$env:KAIA_SHOTS = "view0,view45,view90,view180,aim,hang_front,slide,run_side,wet_back"
$env:KAIA_DEMO = "target/coat"
New-Item -ItemType Directory -Force $env:KAIA_DEMO
cargo test --release --lib character::demo::renders_portraits -- --exact
$env:KAIA_FIT = "dive"
$env:TOUR = "pool"
$env:SHOTS = "target/dive"
cargo test --release --lib game::voyage::bot_home_voyage -- --ignored --exact
```

To look at one outfit from close up, set `KAIA_OUTFIT` to its key (`winter+hat` with the beanie, `field+choker` with the choker) and `KAIA_CLOSE` to a height in metres for `photo_fitting_room`. `KAIA_WET=1` soaks it and `FIT_WIDTH` sets the width of the picture. In the game, `--outfit winter`, `--outfit winter+hat` or `--outfit dive+choker` dresses her from the command line.

To look at new clothes without building the game again, write them with `--out <dir>/kaia/wear` and set `ASSETS_FROM=<dir>` for the test.

The capture keys in display order are `field`, `expedition`, `sport`, `winter`, `casual`, `dive`, `reef`, `track` and `rain`. The additional key `hat` selects the winter coat with its beanie. These variables affect the test harness only.
