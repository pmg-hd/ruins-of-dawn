# The hook as part of the fight

The player asked (translated): "In fights, make the hook serve combos too, and pull in some enemies, but without being able to spam it."
What was promised: the hook catches light enemies and brings them to Kaia in the middle of a combo, to go on with fists or kicks. A short recharge. Big ones, and those who are covering themselves, do not let themselves be dragged.

Read first: brief_common.md, src/combat.rs, src/combat/{moves,flow,rip,trials}.rs, src/enemies/{reel,guardian,pack,tear,wits}.rs, src/game/{ring,hunter}.rs, docs/ARCHITECTURE.md (combat), docs/campaign/Encounters.md.

## Design
- **Key.** The grapple key that exists. Order of what it takes: a ring to swing on that she looks at, a loose plate or a shield that can be torn off, a `Mark`, and only then an enemy. What worked before works the same. Outside of a fight nothing changes.
- **Whom.** Light ones: sentinel, thug, gunner, archer, hound, cub, stalker, spider, and a warrior that has lost his shield. From about 3 to 11 m, chosen like her blows (stick first, then the middle of the view), with a free line, awake, not already falling. Gunners and archers who shoot from afar are the best prey: bringing them in is what makes this useful.
- **Who resists.** Brute, captain and bosses never. Whoever holds a shield towards her, stands behind cover or is in the middle of a heavy blow: the hook glances off with sparks and a metal sound, and half of the recharge is gone. The world shows why.
- **The pull.** The hook flies (reuse rope, drawing, `HookBite`, the haul clip of `rip.rs`), bites, the rope goes taut for a moment, she heaves with her whole body and the enemy is torn off his feet, flies low in a shallow arc and lands stumbling a good step in front of her, open for about half a second more than after a punch. 0.55 s in all at most, and it answers at once. A little damage, never the kill by itself. Whoever stands in his way is knocked over (see how `reel` bowls people over).
- **In the combo.** It can begin from any blow as soon as that blow may be followed, keeps the chain and its count alive, counts as one link, and is never the same link twice in a row. What she presses during the pull is remembered: a punch meets him with the uppercut that launches, a kick with the side kick that sends him flying back. Both are worth more than usual because they are earned. Parry and dodge break the pull off at any time. While she pulls she is open.
- **No spam.** A recharge of about 7 s, which only runs while nobody is on the rope. Every blow that lands of a kind she has not used in the last few takes a little off it, so varied fighting brings the hook back sooner and standing around does not. An enemy who has been pulled digs his heels in for about 12 s: the hook glances off him. With nobody left to pull, no prompt.
- **Shown without words.** The icon of the hook on the HUD fills up again like a clock, with one glint and a small sound when it is ready. The prompt at the enemy that would be taken looks like the existing ones (`combat.prompt_*`), small, only in a fight and only when it is ready. Touch: the grapple button appears and fills the same way. Once, the first time it could be used, a short text names the button.
- **Never unfair.** Nobody is pulled over an edge, through a wall, or onto a level that differs by more than about 1.5 m: sweep his body along the way first, and if it is not free there is no prompt. Never into the void. An enemy above her at most 3 m with free air between may be pulled down. Turns to attack (`Tokens`) are released when he is taken. Scripts that wait for an enemy (encounters, hit counts) must not break.
- **Balance.** Against ten in the yard it makes the fight better to play, not shorter: the time and the hits of `game::ring` stay within about 10 %, measured with and without the hook.

## Prove it
- Tests in the style of the existing ones: order of targets, who resists, recharge and its shortening, no second pull on the same one, never over an edge or through a wall, breaks off with a dodge, follow-ups with fists and feet, deterministic.
- The hunter that plays `ring` uses it, so the rings measure it. Existing tests, `cargo test` filters combat:: enemies:: player:: game:: ui:: and the voyages orrery and keep all pass.
- Film it with `RING=folder RING_CAST=... RING_EVERY=...` and LOOK at the frames (rope from her wrist to his chest, his flight, her pose, no rope through her body). Fix what looks wrong.
- Docs: ARCHITECTURE.md (combat), Encounters.md, README controls if they list them.

Build with `bash $S/quick.sh hook <worktree> hook combat:: enemies:: ...` in the background (it waits for a compile slot) and run voyages as `suite3.sh` does.
