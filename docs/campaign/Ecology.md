# Landscape, cover and living scenery

The [pillars](Pillars.md) come first: ground with relief instead of flat rectangles, no islands outside The Sky in Pieces, water and plants that belong to the place.

## Terrain that changes a decision

Use a rough collision surface in the first playable build. Set Kaia’s standing capsule height as Hc. Mark the actual walkable slope, slide threshold, step height and grip boundaries in the debug build. For every designed climb verify a stable level area at least 2 × 2 m before each takeoff. Include an alternate way up any deliberate slide. Round the collision crest so a normal sprint cannot catch a hidden lip. Retain visual grit under shoes as a surface detail. Mesh relief that changes the silhouette also needs collision.

For a long connector use small traversable spaces. First frame the next skyline against open light, then let terrain hide the goal while the player chooses a route. Reintroduce it above, below or through a different opening. Place a side inspection point, recovery path or optional ledge where a vista rewards leaving the direct line. Draw a navigable floor before adding buildings. Preserve breathing room near each mechanic. Avoid giant halls whose entire contents are visible from the door.

A shelf can separate a climb above a river from a lower swim. A broken aqueduct can hide one side of a switchback while framing the basin on the other. A dune can briefly erase the horizon and let a player rediscover the obelisk at its crest. A slope may feed a slide under a falling shutter only if a blocked attempt has a benign local recovery. No mandatory slide should depend on animation alone. Check capsule height throughout the sweep and safe standing space at the far side.

## Ground cover

Use the project's existing short grass and tall grass systems. Short cover, about 0.08–0.25 Hc high, is decorative. Place irregular patches along moisture, sheltered borders and the outside of worn paths. The center of a used step stays bare. Tall cover, roughly 0.6–0.85 Hc depending on crouch height, needs a contiguous stealth volume inset from the visible edges. Match the crouched head and sight lines in the actual controller. Keep stems out of landing lips, clue silhouettes, ropes and panel text. Preserve 1.5 m clear around a handle or climb exit. Let broken edges taper to short growth. Never conceal a void with grass that suggests solid ground.

Define one tested exposure lane beside every designated hiding patch. Record standing approach, crouched approach, emerging in sight, leaving by the far side and returning after the alert. At least one real enemy per biome must have a usable line of sight across one of these patches. Shift a patrol fringe or an optional pack into view of that strip if necessary. Respect distinct dog and predator senses. Give a visible stone bypass where stealth alone is insufficient. Retain coarse tufts even at minimum quality so active cover never looks empty. A decorative grass patch must never promise stealth through identical visuals.

## Ambient animal direction

| Type | Staging and motion | Boundaries and performance fallback |
|---|---|---|
| Swifts, gulls and raptors | One to five on a distant authored arc. Enter the view beside a tower, bank once and disappear behind terrain. | Use a silhouette pair on low. Keep off the aiming axis and never always fly toward a solution. |
| Ground birds and waders | One or two roosts. Idle, turn, take off away from Kaia, return only after she leaves the sector. | Keep a quiet cooldown after respawn. Separate silhouettes and sounds from combat bats. |
| Small fish | Three to six per school. Turn around rocks, dart away from splash, slow under cover. | Bind to a connected water volume. Set depth below its actual waterline. Retreat to a deep refuge before a drain or suspend out of sight. |
| Rays, swans and large fish | One slow landmark animal following a wide loop outside traversal lines. | No push collision, nav blocking, aim assist, pickup glow or gameplay trigger. Keep above the bottom mesh. |
| Lizards, insects, crabs and frogs | Tiny local bursts near shelter, foliage or warm stone. Place a retreat crevice. | Never tint or animate like a sun or weapon pickup. Silence decoration while important audio plays. |

Use pooled render instances, deterministic habitat seeds and lightweight splines or steering limited to a single sector. Start with 16 near decorative individuals and two distant flocks visible on desktop, eight near and one distant flock on the low mobile preset. These are profiling starting points. Cull or simplify distant detail before cover and landmarks. Test species at the right time and place. No tropical fish in glacial pools, no birds flying through cavern roofs and no deer grazing on hot clinker.

## Encounter staging

Each chapter specifies two separated encounter pockets and any canonical scripted threats, in addition to the big fight, the cover fight and the boss of the [pillars](Pillars.md). Vary the primary, retain the secondary for an avoidable tension beat and keep one quiet sector between threats wherever feasible. Where two pockets share a connector, give the intervening path a calm lookout and end pursuit at the first pocket. A mandatory boss never replaces a discovery test. Preserve the existing captain and guard dogs. Only use the live game's canonical combat values for shipped actors.

- **Desert scorpion** · A raised tail and scrape precede a straight 1.3 m sting. Start at two ordinary hits to defeat, 1 second tell and 1.8 seconds of recovery. No lingering poison in the first version. A burial runner provides safe elevation.
- **Pirate lookout** · Survey open quay and towpath. Telegraph suspicion with a turn and a call before using the existing attack. Keep a retreat behind the wall and a water option. Ignore Kaia when outside the authored patrol volume and out of sight under existing rules.
- **Guard dog** · Preserve coat variants and crouch-before-leap tell. Use a staggered patrol so the first pass shows the animal turning back. A dry stair exits the chase. Do not permit a dog to launch from outside the loaded sector.

Record median and p95 CPU and GPU frame times over an identical 90 second route with foliage, wildlife and water independently disabled and enabled. Log frame spikes when crossing a streaming boundary. Compare against the current baseline on desktop and at 30 fps on a physical low-end Android device. A locked FPS counter does not establish headroom. Check first that removing decorative groups does not change gameplay state.
