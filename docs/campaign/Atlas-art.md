# The painted archipelago

[The chart](../../assets/ui/atlas/archipelago.png) is a 1402 × 1122 original illustration generated with the built-in OpenAI ImageGen tool for the expedition table. The PNG contains only geography. The game draws names, the compass, glassy water, a cutter, seabirds, glints, embers and the player's own progress.

## Placement and motion

- [Destinations](../../src/ui/atlas/mod.rs) use normalized coordinates measured from the top left. Keep each pin beside its landmark so it remains visible. The same transform drives drawing and input. Preserve the destination keys in existing saves.
- [Chart](../../src/ui/atlas/chart.rs) positions animated details in illustration pixels. Reduced motion freezes the scenery and changes selections immediately. The [flight](../../src/ui/atlas/flight.rs) uses the same chart after the previous scene is released.
- [Font atlas](../../src/ui/font.rs) packs the illustration, portrait, twelve in-engine views and glyphs in a single texture. Check the 2048-pixel limit at standard density when replacing an image.
- Run `cargo test --lib ui::atlas::tests::atlas_screenshots -- --ignored --test-threads 1` to render the desktop, compact, gamepad and touch layouts under `target/levels`. Check the positions again at the minimum resolution and with long translated titles.

## In-engine postcards

The eleven expedition cards use fresh 480 × 270 captures of the playable scenes. The prologue retains its existing photograph. The positions below use `x,y,z` world coordinates. Render to a scratch directory and check the photo at card size before copying it into [the atlas folder](../../assets/ui/atlas/). Keep collectibles, clues and solutions out of the frame.

| Chapter | Eye | Target |
| --- | --- | --- |
| roots | 1,36,-30 | 0,37,12 |
| canopy | 9,46,130 | -1,36,108 |
| harbour | 22,11,141 | -4,9,167 |
| necropolis | 0,16,-90 | 0,20,-69 |
| pass | 19,32,-55 | -9,19,2 |
| lagoon | 24,13,-9 | -7,5,5 |
| mine | 143,50,240 | 135,48,268 |
| keep | 25,35,-129 | -1,36,-63 |
| basalt | -40,15,-147 | -19,12,-115 |
| orrery | -28,38,-38 | 0,33,1 |
| court | 8,7,11 | 0,5,27 |

Run the existing level view test with `CHAPTER`, `POSTCARD`, `VIEWS_OUT` and `VIEWS` set in the environment. This example uses PowerShell.

```powershell
$env:CHAPTER = 'orrery'
$env:POSTCARD = '1'
$env:VIEWS_OUT = (New-Item -ItemType Directory -Force 'target/postcards').FullName
$env:VIEWS = 'orrery:-28,38,-38>0,33,1'
cargo test --lib world::level::views::views -- --ignored --test-threads 1
```

Set `ATLAS_REEL=1` when running the selector screenshot test to record the change of focus, a zoom, the journal, the gallery and the departure for Marenza under `target/levels/reel`. These tests use a disposable save. Times in their sample result panels are fixtures.

## Generation prompt

```text
Create an original, exceptionally beautiful, richly painted fantasy adventure world atlas for an interactive game, as a single clean edge-to-edge background illustration. Landscape 5 to 4 aspect, almost square. Flat map viewed from overhead with slightly raised isometric miniature landmarks, colored gouache and fine copperplate pen drawing on lightly worn cream vellum. A cartographer who loves the natural world painted it. Strong designed silhouettes, crisp little architectural details, bold readable forms at small size. Turquoise coastal shelves dissolving into deep peacock teal seas, jade and olive forest canopy, warm ochre desert, coral roof tiles, snow-white luminous high country, hints of gold at sunrise, fine hand-inked coastlines, two thin cream surf lines, rivers, dramatic cliff shadows. Clear negative space between landmasses. The whole archipelago visible with sea extending to every edge, generous uncluttered open sea in the extreme corners. Unified plausible coastlines. No perspective horizon. Balanced, restrained, jewel-like.
Geography inside the picture. One green western continent with a red-roofed castle on cliffs in the northwest, a gigantic broad tree with buildings beneath it in its east near the center-left, and a waterfall sanctuary in the south on its west coast. Two separate small southern islands, a dense jungle with a stepped ruin at lower left, a turquoise ring lagoon with stilt houses below center-left. At the top center a snowy chain of alpine peaks with a stone viaduct. To the right of the snowy peaks a tiny floating rocky island with a golden armillary observatory far above the clouds. In the middle of the sea a tiny Venetian-style lagoon port with a tall red brick bell tower and boats. A separate small black volcanic island with a glowing orange crater in the upper right. The big southeastern desert landmass has a red-rock mine with a trestle bridge to its north and east, an oasis with a palm-lined sandstone courtyard in its western valley, and pyramids by a river near its southern tip. Keep every landmark distinct and surrounded by its biome.
Absolutely no text of any kind, no names, letters or numbers, no compass, no pins or markers, no paths or dotted routes, no user interface, no legend, no border or margins, no outlines of real countries. NO outer frame, NO objects over the map. A painted geographic illustration that fills the entire canvas.
```
