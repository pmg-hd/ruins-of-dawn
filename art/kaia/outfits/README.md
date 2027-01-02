# Kaia · Alternate outfits

These nine sheets describe eight playable outfits for the adult explorer. The [expedition outfit](../README.md) remains available. The sheets are art references, outside the shipped asset bundle.

| Look | Design to preserve | Check in motion |
|---|---|---|
| [Sport](sport.png) | Olive training top with mesh sides, piping and a wide elastic band, drawstring shorts with notched hems, ankle socks and running shoes | Start, stride, landing and toe roll |
| [Field vest](field-vest.png) | Cropped utility vest over white cotton. In the game it keeps the belt, olive shorts and boots of the expedition | Shoulder aim, overhead grip and crouch |
| [Winter](winter.png) · [with beanie](winter-beanie.png) | One insulated coat, trousers and snow boots. The hat version tucks the ponytail away and keeps the fringe. | Hood clearance, elbows, knees, goggles and the back of the neck |
| [Casual](casual.png) | Olive bomber jacket with ribbed collar, cuffs and waist, white shirt, rolled denim, watch and canvas shoes. In the game she leaves the shoulder bag at home | Seated pose, hip bend and holster clearance |
| [Dive](dive.png) | One-piece royal blue neoprene with sky blue raglan sleeves and sides, charcoal at the waist and back, standing collar, front zip, high boots, gloves and a dive computer. In the game it has a slim belt and a marine case for each sidearm | Swim kick, dive, wall exit, reflected silhouette and drying in sunlight |
| [Reef](reef.png) | Two-piece of the same neoprene: zipped racer top with a wide underband, and full briefs with a belt. It shares boots, gloves and computer with Dive | Stride, slide and hang: no gap at the legs, armholes smooth with the arms up |
| [Tracksuit](tracksuit.png) | Open ivory and navy hooded jacket, blue training top, striped joggers gathered at ribbed cuffs, white socks and trainers. In the game it has no waist pouch | Pull-ups, arm swings, boxing guard and a deep crouch |
| [Heavy rain](rain.png) | Red and orange waterproof shell, charcoal trousers, gloves, sealed pouches and boots | Hood under the ponytail, shoulder aim, bent knees, runoff on seams and the wet silhouette against dark foliage |

## Trying them in the game

Use the wardrobe in Kaia's house, which opens after the prologue. All eight alternatives are available there from the first visit. Winter has a separate beanie switch. The player keeps their choice across chapters and saves. Playtest launches keep it for the current session. Clothing leaves air supply, traversal, stealth, weapons and collision unchanged.

## Fitting and preservation

The [original character](../../../assets/kaia/kaia.bin) supplies the skeleton, animation, face, expressions and attachment points. The [builder](../../../tools/kaia_clothes.py) derives each fit from the dressed mesh. It stores local changes to the cloth, trim geometry and new surface details in [wear](../../../assets/kaia/wear/). The hat tucks the ponytail inside the cuff. Switching back to Expedition restores the original mesh.

The [rig test](../../../src/character/model.rs) checks that facial expressions and clothing use separate vertices. The [fit tests](../../../src/character/outfit.rs) check original weights and joints, head and hand geometry, hat visibility and the unchanged expedition mesh. To adjust a fit, follow the [wardrobe guide](../../../docs/Kaia-wardrobe.md) and compare the in-game views with the sheets above.
