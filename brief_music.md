# A theme for every level

The player asked (translated): "Improve the music so that there is a theme per level, keeping the dynamic effect by context. The theme that is there nearly all the time, leave it for Marenza and at most for the level of the sky, but with variations."

Today: `src/music/compose` holds the score as code (pieces Title, Explore, Temple, Combat, Boss, Victory and 39 cues), recorded with the Tono synthesis engine into `assets/music`. The `director` picks piece and layers from a `Mood` (motion, danger, peril, wounded, wonder, boss phase). All levels share the same six pieces. That reactive system is good and stays.

## Result
- Every level has its own **Explore** (outdoors), **Temple** (indoors, same melody in another light) and **Combat** piece. `harbour` (Marenza) keeps the present Explore, Temple and Combat untouched. `orrery` (the sky) gets *variations* on that Marenza theme: recognisable, other metre, mode, orchestra and accompaniment. Everybody else gets a new melody, and the present theme is heard nowhere else.
- Two levels get their own **Boss** in three phases: `orrery` (Simurgh) and `roots` (Jaguar of the Well). The others fall back on the shared Boss. Title, Victory, the shared Boss and the bridges stay shared.
- Calm cues (gems, checkpoint, secret, puzzle solved, narrow escape) sound in the key of the level.

## What makes it good
- **A melody somebody hums on the way home.** One idea of two bars, sung in phrases of 4 or 8 with a question and an answer, a clear high point, room to breathe. Write the tune first, test it alone over its chords, then arrange. Inner voices move by step. The bass has a line. No endless arpeggio over pads: that is wallpaper.
- **It may not tire.** People stay 25 to 60 minutes. Explore lasts about three minutes before it repeats, in clearly different sections (one without the tune, one that modulates or changes its light, one nearly empty). Use `pass` so that the tune is taken by another instrument, ornamented or left out from one round to the next. Leave real silence. Never a loud hook every 20 seconds.
- **The context is heard.** Standing still: one or two instruments alone. Running: pulse and drums join. Height, hunters, wounds and wonder have their own layers as in the present pieces, written for THIS level (its drums and its scale), not copied. Exploration flows into the fight: the same tempo family or a clear relation, motifs of the level in its Combat.
- **One world.** The Dawn motif (degrees `1 2 3 - 5 3 2 -`) may be hinted at once in each level, hidden in a middle voice or stretched: a relative, not a quote.
- **Different from each other.** No two levels share metre + tempo + mode + leading instrument. A listener who hears five seconds must be able to tell which level it is.
- Real musical traditions are an inspiration for scale, rhythm and colour, treated with respect. Everything is original: never quote an existing melody, game or film.

## The levels
Read the sheet `docs/campaign/levels/NN.md` and the level code for its places before you write.

| Theme | Level | Character | Colour to start from |
|---|---|---|---|
| `prologue` | The climb to the Heart of Dawn, a memory; it teaches the moves | morning, curiosity, a first adventure told by someone who remembers | D lydian, 6/8, moderate; warm piano or nylon guitar with wooden flute, small drum |
| `court` | sunken court, hub, quiet and puzzling (read which number it has) | riddle, patience, water that stands | slow 5/4, whole-tone shades over a minor mode; glass, harp harmonics, low clarinet-like reed |
| `harbour` | Marenza | the present theme | unchanged |
| `necropolis` | tombs in the eastern desert | heat, distance, respect for the dead | phrygian dominant, slow 4/4 with a limping 3+3+2; reed flute, oud, hand drum with jingles, low voices |
| `canopy` | the hanging rain, giant trees and rivers | alive, playful, drops | pentatonic with one surprise note, 12/8; kalimba, marimba, wooden flutes, rain shaker |
| `pass` | mountain pass, snow and wind | wide, lonely, brave | dorian, 3/2 or slow 9/8; fiddle, drone, jaw-harp-like twang, big frame drum, far horn |
| `roots` | city under the roots, jaguars | old, warm, secret, then fierce | 7/8 (2+2+3), minor pentatonic with flat second; clay flutes, slit drum, seed rattles, deep drums |
| `mine` | mine with hoists and carts | work, dark humour, echo | 4/4 swing with a lurch, mixolydian flat 6; plucked bass, muted brass, hammer on metal, squeeze-box |
| `basalt` | basalt forge, steam, heat | power held back | 5/8 or 10/8 drive, aeolian with sharp fourth; low brass, metal percussion, bowed metal, organ-like pad |
| `orrery` | the sky in pieces, observatory | the Marenza theme seen from above the clouds | theme in 7/4 or slow 4/4, lydian and then minor; hammered dulcimer, long-necked lute, high strings, glass |
| `lagoon` | reef, tides, diving | floating, light on sand | major with added sixth, gentle 4/4 around 84; steel-pan-like tongue drum, harp, soft choir, bass that rocks |
| `keep` | a real castle | noble, melancholic, hidden smile | G or A dorian, 6/4 dance and a slow air; lute, recorder, hurdy-gurdy drone, field drum, bells |
| `home` | Kaia's house, free time | sun, rest, somebody she likes | major seventh chords, lazy 4/4 with a bossa-like lilt around 92; nylon guitar, soft electric piano, brushes, bass. Combat only for the training yard: playful |

These are starting points. Improve on them, keep them apart.

## Limits
- Each theme file: at most 2.6 MB of recordings, all themes and shared files together at most 33 MB. Long sections are cheap when cells repeat: equal cells are recorded once. Dark instruments use `Rate::Low`.
- The callback may not get slower than today (`cost` test), may not allocate, lock or free. A phone (ZTE Blade class) plays this.
- Loudness: Explore and Temple of all levels within 1.5 LU of each other and of the present Explore; Combat as today.
- Nobody here can listen. Therefore *measure*: harmony on paper (existing checks), loudness per layer and mood, how clear the melody stands over the accompaniment in its band, spectral balance (nothing harsh in 2 to 5 kHz, no mud below 150 Hz), onset density, silence. Look at spectrograms and piano rolls of your own music as pictures (ffmpeg `showspectrumpic`, or draw with Python/PIL) and correct what you see. Say clearly that nobody has listened.

## Workshop
The game need not be compiled. `$S/score_<part>` is a small crate around `src/music` alone (stubs for `types` and `assets`). Link your worktree: `ln -sfn <worktree>/src/music score_<part>/src/music`, then in that folder `SCORE_ASSETS=<worktree>/assets cargo test --release --offline music::`: half a minute. Use `MUSIC_CACHE=<own folder>` for baking, in the background with `nice -n 5`.
