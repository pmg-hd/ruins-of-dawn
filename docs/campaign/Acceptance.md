# Acceptance contract

**A level is ready for a blind playtest when the build passes the mechanical checks. It is ready for content lock only after human evidence is attached.** This document defines proposed thresholds for the ten long expeditions. The existing prologue remains a short introduction. Preserve the existing Court and run the same regression checks when changing it.

## Kinds of play and length

The [pillars](Pillars.md) come first. A candidate lists its scenes with their kind, arrives through a threshold, ends with a boss, gives the relic after it and has its own weather. A first visit takes at least 25 minutes, also for somebody who reads the clues fairly quickly, and two or three chapters may take 45 to 60. The controller replay, which knows every answer, needs 18 minutes or more. Fights fill between 15 and 30 percent of a median run, boss included.

## Why the design changed

The reported 5:54 clear of The Weight of Noon and 15:45 clear of Marenza are useful warnings from one player on earlier builds. On 2 January 2027 the same player finished The Hanging Rain in 12:08 on a first visit, without knowing the answers. The earlier 33 and 36 minute estimates described intentions. Neither timer shows what a fully blind visitor will do. A plausible door graph, more triangles, a long bot route or a larger bounding box alone cannot pass this review.

### A · Greybox and scale

| ID | Pass condition | Evidence and remedy |
|---|---|---|
| A1 | Survey the built circuit in metres from entry through its required interactions to departure. Give each new space a traversal, observation, experiment, threat or reveal that benefits from its size. Remove empty mileage even when this shrinks a paper plan. | Cross-check surveyed coordinates with the game. Report actual active travel separately from projected anchor distances, rides, detours, waits, mistakes and cutscenes. Validate the first visit of at least 25 minutes with blind runs. |
| A2 | Let a turn, a change in elevation, a threshold, a sound or a sightline announce the next instrument. Preserve space for the entire puzzle and for readable approach, failure and return views. | Check what the player can learn in each direction. Keep a switch near its feedback when distance adds no decision. Retain a long approach only with fresh playable content along it. |
| A3 | Provide at least two route choices, two post-action returns and one distant consequence per expedition. At least one choice must change how the player moves, what they see or whether they face a threat. | Capture both ways in, and the changed return. Reuse existing architecture when a courtyard can gain an upper and lower route. A fork around one crate fails. |
| A4 | Include three distinct terrain bands, two playable changes of elevation of at least 8 m each and one view over a space visited earlier. Check every climb in reverse or provide a reliable return. | Capture the same landmark from below and above. On coastal levels use roofs, galleries and canals. Dunes, snow and uneven hills must affect movement or visibility. |
| A5 | No more than 20 seconds of uninterrupted mandatory travel without a fresh observation, decision, execution challenge or state change at normal movement speed. No more than 45 seconds of unchanged compulsory retracing. | Record the longest dead stretch. A prop, one rat or a switch whose only effect is the next door does not qualify. Fold or shorten dead segments. Do not slow Kaia, inflate HP, remove sprint, multiply lever pulls or add a wait to meet a timer. |

The XY figures are provisional blockout targets. The sector graph reports a straight segment sum, independent of height. It is a design check. The release measure is actual traversable path length. For an exceptional existing layout that passes human pacing and recall with a shorter route, document a specific design waiver instead of padding. Hidden mastery shortcuts that require skill can stay if they preserve story flags and do not trivialize a first visit. Count an obvious unintentional skip as the main route until corrected.

### B · No local map

The expedition selector shows a world, one destination pin and its summary. Leaving for it is a save-and-return action. **During play there is no level map, minimap, revealed floor plan, journal route, GPS, compass arrow to a goal, breadcrumb trail, ghost path, next-door marker, highlighted solution or secret radar.** No local map appears at pause, after death, on difficulty change, on mobile or in the gallery. A decorative globe, railway switch model or relief must never depict a usable plan of the level. Ship no SVG, route graph, diagnostic screenshot or debug planner in the game package.

Use a fixed landmark, a smaller neighborhood marker and a local trace of function at every important junction. A good composition has one skyline break, a material change at the foot of the player and a cause they can see or hear from the branch. Keep at least two of these cues legible with muted audio, low foliage and no reflections. Allow a player to see a destination well before reaching it. Hide portions behind relief and reveal the same landmark from a surprising angle. Place a reorientation opening after a long dive, dark interior, lift or death. Keep the camera free.

The HUD may name an intention, such as restoring water to the garden. Avoid naming an unseen control, the direction to it, the input sequence or the next room. Keep remappable action prompts local to a usable object. Let the prologue teach inputs. Never trigger a solution voice line because someone waits. The player may form an inaccurate hypothesis, test it, see why it failed and change their mind.

### C · Blind pacing and memory

Run at least five first visits per expedition on the same candidate build. For desktop prioritize three keyboard/mouse sessions and two gamepad sessions. Before mobile release run two extra touch sessions. Keep separate cohorts and record build IDs. The designer, automated route, returning players and anyone who read a solution belong in a separate regression log. A first untutored run by the owner is a useful pilot while gathering the cohort.

- Start the timer on first control. End at first confirmed normal exit. Exclude load, pauses, capture interruptions, AFK and measured optional branches. Record gross, net main-route, optional, retries and boss times separately. Include genuine uncertainty and execution. Annotate any deaths or repeated failures that dominate a run.
- Target a median of 30–45 minutes, up to 60 in the two or three long chapters. Require the lower quartile to be at least 25 minutes, with zero unexplained first clears under 20. Use linear interpolation at rank 0.25 × (n − 1). Investigate unusually fast or slow clears. Never hide failed runs. If anyone abandons because the layout is unreadable, fix the cause and retest before signoff.
- At least four in five must complete unassisted, explain the central cause and effect and pass the chapter’s specific recall test. Count the intersection of these outcomes. On a natural pause after a shortcut opens ask the player to point toward an earlier landmark, then find the earlier station without a hint. Accept a different valid return path. Afterward ask for three remembered landmarks in route order. No map is shown. Record failures and repeated wrong turns.
- If two players stall at the same junction for over four minutes without making a new experiment, adjust the opening, silhouette or response. A visually smothered cue deserves a clearer angle. A puzzle solved mostly by random inputs needs better relationships between clues. Test again on fresh eyes. If the route is short, add a meaningful dependency across two districts, not a delay.
- Between 15 and 30 percent of active play should be fighting in the median run, boss included. Record the boss separately as well. Note fights that were over in seconds and enemies that seemed to come from nowhere. Enemy-free, base and alternate fauna variants all reach the exit. Enemies cannot grant mandatory control flags or stop a mechanism from settling.

### D · Ship checklist

1. Record a normal route with core kit, a reverse branch order where possible and a revisit with each individual sun still missing. Start after the prologue without a trabuco, except for its own post-boss grant. Get a sun and leave before finishing. Death and reload cannot erase or duplicate it.
2. Load before and after every irreversible step, including rides, drains, high returns and the captain reward. Restore a dry stable footing. A wrong local attempt resets the affected piece only. Save migration uses canonical IDs and maps retired checkpoints to safe reached spaces. Never give an unearned quest flag to bypass a broken migration.
3. Sweep sprint, slide, walk, ordinary jump, side-entry swing, deliberate falls, camera obstruction, steep slopes, ceilings, swim exits and scaled collision at 30 and 60 fps. Use the controller calibration in the README. No invisible bridge, gap in a solid wall, floating support or tall foliage covering an interactive hand.
4. Verify short and tall grass independently. Check line of sight standing versus crouched on both sides of each cover patch, including re-emergence and the lowest graphics preset. Verify decorative fauna cannot change a puzzle, trigger alert, deal damage or steal aim.
5. Check complete localization in English, neutral Spanish and Argentine Spanish. Preserve the map picker, travel, item counts and history. Confirm the prologue and La Corte Enterrada remain accessible. Check desktop first. Keep mobile acceptance pending until tested on physical hardware.
6. Deliver a dated report with build hash, unresolved risks, shortest witnessed run, annotated deaths, recall responses, performance sample, screenshot pairs and a screenshot-free release package. Mark each result PASS, FAIL or UNTESTED. Automated checks cannot award human acceptance.
