# Kaia · Alternate outfits

These eight original sheets describe seven proposed outfits for the adult explorer. The [expedition outfit](../README.md) remains available and unchanged. The sheets are art references, outside the shipped asset bundle.

| Look | Design to preserve | First fitting |
|---|---|---|
| [Sport](sport.png) | Olive training top, drawstring shorts, ankle socks and running shoes | Start, stride, landing and toe roll |
| [Field vest](field-vest.png) | Cropped utility vest over white cotton, canvas shorts and belt pocket | Shoulder aim, overhead grip and crouch |
| [Winter](winter.png) · [with beanie](winter-beanie.png) | One insulated coat, trousers and snow boots. The hat version tucks the ponytail away and keeps the fringe. | Hood clearance, elbows, knees, goggles and the back of the neck |
| [Casual](casual.png) | Olive jacket, white shirt, rolled denim, watch and canvas shoes | Seated pose, hip bend and holster clearance |
| [Dive](dive.png) | Navy neoprene with blue inserts, front zip, wrist gauge and water shoes | Swim kick, dive, wall exit, reflected silhouette and drying in sunlight |
| [Tracksuit](tracksuit.png) | Open ivory and navy hooded jacket, blue training top, striped joggers, waist pouch and trainers | Pull-ups, arm swings, boxing guard and pouch clearance in a deep crouch |
| [Heavy rain](rain.png) | Red and orange waterproof shell, charcoal trousers, gloves, sealed pouches and boots | Hood under the ponytail, shoulder aim, bent knees, runoff on seams and the wet silhouette against dark foliage |

## Player choice

Optional suggestions could include winter at the pass, dive in the flooded harbour, the tracksuit for practice at home and the rain shell in the canopy. Keep the player's explicit pick when they change rooms, retry or reload. Offer a separate hat toggle for winter. Secret rewards could add trims, colours or patches. Neither the discovery system nor a chapter default has been chosen. Keep traversal, air supply, warmth, weapons and collision independent of clothing.

## What the existing rig supports

The current [character file](../../../assets/kaia/kaia.bin) uses one skeleton with 102 joints and 23 facial shapes. Its 13 draw parts have disjoint vertex sets. Facial changes never touch the outfit, equipment, hair or elastic. The [model test](../../../src/character/model.rs) checks this boundary against the shipped mesh.

The [builder](../../../tools/build_kaia.py) keeps the hands and back of the head from the body source. The dressed sculpt supplies the rest of the body below the neck, including exposed skin and shoes. The outfit accounts for 18,399 of the 37,807 triangles. A palette change alone cannot add a jacket or reveal skin beneath the shorts. The existing [material cache](../../../src/character/look.rs) resolves named surfaces. It does not assemble outfits.

1. Keep one bind pose, joint table, animation set, face, eyes, hands and equipment anchors. Start with an optional replacement for the dressed section fitted to the same skeleton. Supply exposed skin with that section. Reuse the existing [fit and weighting tools](../../../tools/kaia_outfit.py) where the source proportions match.
2. Assemble the selected pieces before uploading the mesh. Preserve the vertex IDs referenced by face shapes or remap their sparse indices when rebuilding. Source files can be shared without loading every outfit on the GPU. Keep the active character within the existing 38,000 triangle budget.
3. Keep the compass, two pistol attachment points and the launcher functional. Refit cuffs, straps and equipment as needed. Check clearances at both ends of the draw animation. The knife on the dive sheet is a visual reference.
4. For the beanie, bind the cap to the head, select tucked hair and omit the elastic and loose tail. Keep the fringe outside the rim and adjust the hood and hair contacts. Restore the normal ponytail when the cap is removed.
5. Validate each combination in the [studio poses and water checks](../README.md#reviewing-the-result), then in the actual levels. Check wet fabric, hair, gear and reflection on both graphics presets. These references do not yet include fitted replacement meshes or a player-facing selector.
