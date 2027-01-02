# Kaia · Character design

Kaia is the adult explorer the player controls in *Ruins of Dawn*. Use the two original sheets for design decisions and the render below to check what ships.

[Eight views at 45° intervals](turnaround.png) · [Modelling, expression and rigging sheet](model-sheet.png) · [Head without hair](head.png) and [with hair](head-hair.png), every 45° · [Source credits](../../assets/kaia/CREDITS.txt)

The [nine alternate outfit sheets](outfits/README.md) cover eight outfits and the optional winter hat. All use the same rig. She starts the game in the field vest. The expedition outfit is the base model for the rest. See the [wardrobe guide](../../docs/Kaia-wardrobe.md) for the selector, fitting tools and camera checks.

![Kaia from eight angles and with nine expressions, rendered with the game camera in studio lighting](in-engine.jpg)

## Silhouette and materials

- Keep a single high, golden ponytail. A dark elastic frames the raised root. Taper the locks at different lengths down to the lower back. Leave both green irises readable beneath the fringe.
- The fitted olive halter has slim shoulder straps, a crossed back and a dark underband. Match the cargo shorts to the top. Keep the seams, back pockets, belt pouches, buckles and laces visible in the side and rear views.
- A silver compass hangs from a dark choker. In the game it is an accessory: off at first, and it goes with any outfit. The armband and thigh strap are on **her right**. Fingerless gloves leave the fingertips free to curl around a ledge, a weapon or a grapple.
- The combat kit adds the second pistol behind the belt and the launcher on her left forearm. Draw the right pistol from the thigh. Leave the left leg free. The studio sheet hides the detachable equipment.
- In the bind pose she faces +Z, with +X on her left. Check skinning with the arms extended, then in the game’s relaxed stance. The soles should touch the floor as the foot rolls onto the toes.

## Face

The two head sheets set the proportions: a fine jaw with a short, pointed chin, almond eyes with a wing at the outer corner, a faint crease above the lid, long thin brows and a nose that is little more than a short line from the front. The eyes keep a thick, tapered upper line and only a hint of the lower one. Closed lids meet on a single arc: almost flat for a blink, raised for a wink and a laugh.

Her irises run from deep emerald under the lid to a green with a golden reflection below. Keep the large highlight and the smaller reflected glint on the same side in both eyes. A little blush follows the cheekbones. The closed mouth is a thin line in two strokes over a soft rose lower lip. An open mouth is dark, with a pale tongue low in it. The painted shade under her chin stays put as the sun moves. The shade of the fringe fades out above the brows. The brows show through the locks in front of them, so that every expression reads from a distance. Her hair runs close around the ears and ends at the nape in short tips, with one loose wisp on each side.

## Acting and secondary motion

The face combines 23 sparse shapes for eyelids, brows and mouth. Keep a neutral gaze, a slight smile, a one-sided wink, surprise, annoyance, thought, joy, sadness and resolve distinct at portrait distance. The eyes track targets independently of the head. A blink can interrupt a smile without stopping speech.

| In play | Acting direction |
|---|---|
| Waiting | Small glances and irregular blinks. Occasionally raise the right index finger towards the chin, look up, then lower the arm. Both weight-bearing stances have a take. |
| Aiming and kicking | Draw in the brows, narrow the eyes and open the mouth briefly with effort. |
| Falling and catching a ledge | Widen the eyes on a long drop and show strain under load. |
| Hurt or low on health | Lower the gaze and soften the inner brows. |
| Victory | Smile, wink, then close both eyes in a laugh. |
| Dialogue | Blend five vowel shapes around the current character of Kaia’s localised subtitle. Close on punctuation, M, P and B. This approximates speech from text. There is no recorded phoneme track. |
| Spray | Narrow the eyelids when the stream hits her eyes. Reopen them quickly as she moves away, even if her hair remains wet. |

The tied crest follows the skull. Three linked ten-joint chains drive sixteen overlapping locks. Shorter chains move the fringe and the two side locks. Inertia, wind and contacts with the body, floor and ledge drive the motion. A checkpoint reset clears stored velocity. The fitted top shares the torso weights and two bust joints; two more at the glutes join them when she is dressed. They respond to changes of velocity, ignore wind and bend by 0.15 radians at most. `src/character/soft.rs` sets how much of that each outfit allows, and the option *Body physics* turns them off.

## Clothing and water

The halter and shorts follow the body with no loose panels. Their pattern, seams and pockets come from the sculpt. GarmentCode can simulate sewing from flat patterns. These fitted pieces already have their shape and move with the body, so they use the existing skeleton.

The engine samples the animated surface against actual water depth, active canals and the spray of waterfalls. Moisture travels with the surface, wicks a short distance at the hems and dries faster in wind. Cotton darkens, leather takes a narrower highlight and skin sheds its film sooner. All pieces stay opaque. Water can reach the ends of the ponytail independently of the crown. Wet locks darken and cling together: the ponytail grows a third narrower, hangs lower, by about 6 cm in a light breeze, and swings slowly, in wind and on a run. It gets its volume back as it dries. Drops fall from saturated tips, hems, cuffs and boots for a short time after leaving the water.

![Dry, partially wet and soaked materials in studio lighting, followed by three shots in the prologue](materials.jpg)

## Model and build

The game embeds the files under [assets/kaia](../../assets/kaia/) and [assets/anims](../../assets/anims/). Building or playing the game requires no source models or Python tools.

| Asset | Shipped data |
|---|---|
| Dressed body, including boots | 18,399 triangles. One connected surface with openings at the neck and the two cuffs. [The choker step](../../tools/kaia_choker.py) closes the neck with a skin of its own. |
| Whole character, before detachable combat gear | 25,909 vertices, 37,673 triangles, 102 joints, up to four weights per vertex |
| Body atlas | 2048 × 2048, indexed PNG. Alpha carries a material mask for steel, leather, cloth and skin. |
| Animation library | 57 clips, including both contemplative idles, the three-kick combo, guard, counter, flying kick and slide |

### Rebuilding the assets

Keep the following inputs in the ignored `art/kaia/source/` directory. The full-resolution sculpt stays available for future reductions. Keep it out of the game's embedded assets.

| Local filename | Source |
|---|---|
| `meshy-f3aea7be.glb` | Project owner's textured Meshy task `01a2cb76-2b25-70b3-ad25-e281f3aea7be`. The full export has 720,164 vertices and 1,281,844 triangles. |
| `Vita.vrm` | [VRoid Vita at the pinned commit](https://github.com/madjin/vrm-samples/blob/e16eb187100149a315ad92c3c9968f1d5baa6c7d/vroid/beta/Vita.vrm) |
| `Sendagaya_Shino.vrm` | [VRoid Sendagaya Shino at the pinned commit](https://github.com/madjin/vrm-samples/blob/e16eb187100149a315ad92c3c9968f1d5baa6c7d/vroid/beta/Sendagaya_Shino.vrm) |

From the repository root, in a Python 3.12 environment, run the character builder before the animation baker. The latter reads the new contact hulls from `kaia.bin`.

```sh
python -m pip install numpy==2.5.4 Pillow==13.0.0 scipy==1.18.1 pymeshlab==2025.7.post1 xatlas==0.0.11 numba==0.68.1
python tools/build_kaia.py --src art/kaia/source
mkdir -p target
cp assets/kaia/kaia.bin target/unadjusted.bin
mkdir -p target/face
cp assets/kaia/*.png target/face
python tools/kaia_body.py --bust 0.115 --waist 0.035 --seat 17 --source target/unadjusted.bin --out target/face/kaia.bin
python tools/kaia_face.py --source target/face --out assets/kaia
python tools/kaia_choker.py
python tools/kaia_clothes.py
python tools/build_anims.py
cargo test --locked --lib -- character:: anim:: world::water::
```

[The outfit builder](../../tools/kaia_outfit.py) welds texture seams before a topology-preserving reduction. It checks the openings and connectivity before unwrapping, then transfers colour from the original 8K atlas. The animated head, hands and eyes replace the corresponding regions of the static sculpt. [The face step](../../tools/kaia_face.py) brings the head to the two head sheets: it reshapes the jaw, eyes, nose and ears, sets the closed lids, the mouths and the brows of every expression, paints the features again and combs the hairline around her ears and her nape. [The hair builder](../../tools/kaia_hair.py) generates the strands and binds them to their own chains. It also paints where a lock falls into shade, where the pen draws a stroke and where a gleam sits; the `hair` function of [the mesh shader](../../src/render/shaders/mesh.wgsl) turns that into the flat tones of the sheets, following the light and the camera. The hair stays cheap enough that it has no option of its own. The clips, including the toe contact during the spinning kick, are authored in [build_anims.py](../../tools/build_anims.py).

The [launcher portrait](../icon_kaia.png) is a transparent 1536 × 1536 render of the smiling rig in the field vest, her first outfit. Render it again after a change to her face, then rebuild the Windows and Android icons and preview the crops in `target/icons.png`:

```powershell
$env:KAIA_ICON = 'art/icon_kaia.png'
cargo test --locked --lib photo_icon -- --ignored
python tools/build_icon.py target/icons.png
```

The smallest sizes and the Android monochrome icon retain the star.

### Reviewing the result

In PowerShell, capture the eight views and expressions using the same renderer as the game.

```powershell
$env:KAIA_DEMO = 'target/kaia/review'
New-Item -ItemType Directory -Force -Path $env:KAIA_DEMO | Out-Null
$env:KAIA_LIGHT = 'studio'
$env:KAIA_SHOTS = 'view0,view45,view90,view135,view180,view225,view270,view315,neutral,smile,wink,surprise,annoyed,thoughtful,happy,sad,determined'
cargo test --locked --lib character::demo
```

For the motion review, set `KAIA_GEAR=1` and choose `idle,idle_back,run_side,hang,aim,attack,roundhouse,spin_side`. To compare materials as above, omit the combat attachments and capture `idle,wade,wet,idle_back,wet_back`. The wet studio shots apply controlled water levels, then let the surface drain for a third of a second. In play only contact with level water or spray wets Kaia.

Run `cargo test --locked --lib game::tests::wading` to replay a walk from the start of the prologue to the first waterfall. The test checks both the shallow crossing and the spray, the moisture retained on leaving the water and the reset at a checkpoint.
