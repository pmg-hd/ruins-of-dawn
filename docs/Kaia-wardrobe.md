# Kaia's wardrobe

Open **Options → Kaia** from the title screen or the pause menu. Use left and right on the selected row, or tap its arrows. On a gamepad the shoulder buttons switch tabs. The wardrobe lets you inspect eight angles and three poses. Reduced motion holds the selected pose still.

| Choice | Fit | What to look for |
|---|---|---|
| Expedition | The original model and materials | Baseline for the face, ponytail, compass and weapons |
| Trail | Olive training top, drawstring shorts and trainers | Landing, sole roll and the edge of the shorts |
| Field vest | Open utility vest, light cotton underneath and canvas shorts | Pocket flaps and armholes during overhead grips |
| Winter | Insulated parka, goggles, knee pads and lined boots | Turn **Beanie** on to tuck away the ponytail. Check the fringe and the bent knee |
| Off duty | Rolled jacket, denim cuffs and a watch | Wrist bend, toe flexion and the off-hand pistol |
| Dive | Navy neoprene, side inserts, gauge and water shoes | Swimming, vaulting out and drying |
| Training | Hooded jacket, joggers and a hip pocket | Boxing, sprinting and sliding |
| Storm | Two-tone shell, waterproof zips and cargo trousers | Shoulder seams while aiming, wet highlights and silhouettes in foliage |

The choice belongs to player preferences. It stays through travel, retries and loading another save. Playtest sessions keep preferences in memory only. All outfits are available immediately. Clothing has no effect on health, air, detection, weapon access, movement or collision.

The [eight original design sheets](../art/kaia/outfits/README.md) include a second view of Winter with its beanie. They pair each outfit with the poses most likely to reveal fitting problems.

## Fit a new outfit

1. Keep `assets/kaia/kaia.bin` and the expedition textures intact. The generator takes its measurements from the shipped bind pose. It does not need the private source sculpt or the original reference sheets.
2. In `tools/kaia_clothes.py`, add a pattern to `STYLES`. Shape it in `alter`, draw the panels in `Dye` and attach hardware and seams with `Tailor`. Fit in millimetres. Derive weights on a moving fold from the triangle below it. Rigid accessories can use an existing named joint.
3. Run `python tools/kaia_clothes.py` with NumPy and Pillow. Supply a pattern key to rebuild only one look. Rebuild all of them after changing the source mesh or UV layout.
4. Add the variant, key and menu order in `src/character/outfit.rs` and its displayed name under `wear.*` in each locale. Existing preferences use stable names. Older saves continue with Expedition.
5. Inspect every angle in the renderer, then exercise the fitting room and replay the relevant route. Include a full switch back to Expedition in the same session.

## What is shared

The KAIF file stores offsets and normals for the affected vertices, hidden triangle runs and only the extra trim geometry. It has no skeleton or animation. The `hat.fit` accessory refers to the winter atlas, moves the roots beneath the cuff and hides whole ponytail locks by connectivity. Head shape, expressions, eyes, skinning joints, finger articulation, pickup reach and weapon sockets stay with the original model.

The PNG uses the existing UVs. Its final 64 rows are swatches for details. The alpha channel selects the material response for metal, leather or neoprene, fabric and skin. The renderer rebinds the selected texture and replaces the skinned mesh in the same GPU slot. Contact probes follow the new surface while accumulated moisture stays with Kaia. A preview uses its own animation state and the same mesh handle, leaving paused gameplay untouched.

## Reproduce the visual checks

On Windows, run these from the repository root in PowerShell. Captures go under `target`. Close the shell when finished to clear the capture settings.

```powershell
cargo test --release --lib --locked
$env:PLAY_LANG = "es-419"
$env:KAIA_STUDIO = "target/wardrobe"
cargo test --release --lib ui::tests::photo_fitting_room -- --ignored --exact
$env:KAIA_FIT = "hat"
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

The capture keys in display order are `expedition`, `sport`, `field`, `winter`, `casual`, `dive`, `track` and `rain`. The additional key `hat` selects the winter coat with its beanie. These variables affect the test harness only.
