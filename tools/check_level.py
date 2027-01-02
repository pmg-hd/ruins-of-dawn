#!/usr/bin/env python3
"""Check the campaign graph, then optionally play and photograph a route."""
import argparse
import csv
import json
import os
import re
import shutil
import subprocess
import tempfile
from collections import defaultdict
from datetime import datetime
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
BOOK = ROOT / "docs/campaign"


def check_graph(level):
    """Visit every (room, earned flags) pair, then flood backwards from home."""
    awards, needs = level["awards"], level["requires"]
    rooms, links = set(level["rooms"]), set(level["links"])
    all_flags = frozenset(awards.values())

    def choices(key):
        return [set(term.split("+")) for term in needs[key].split("/")]

    def open_now(key, flags):
        return key not in needs or any(group <= flags for group in choices(key))

    assert set(needs) <= rooms | links and set(awards) <= rooms
    assert all(len(edge) == 2 and set(edge) <= rooms for edge in links)
    assert all(group <= all_flags for key in needs for group in choices(key))
    assert awards[level["final_relic"]["room"]] == level["final_relic"]["flag"]
    queue = [("A", frozenset())]
    seen = set(queue)
    reverse = defaultdict(set)
    for room, flags in queue:
        nxt = [(edge.replace(room, ""), flags) for edge in links if room in edge and open_now(edge, flags)]
        if room in awards and open_now(room, flags):
            nxt.append((room, flags | {awards[room]}))
        for node in nxt:
            reverse[node].add((room, flags))
            if node not in seen:
                queue.append(node)
                seen.add(node)
    assert {room for room, _ in seen} == rooms, "unreachable room"
    assert ("H", all_flags) in seen, "no complete finish"
    home = [s for s in seen if s[0] == "A"]
    safe = set(home)
    for node in home:
        for prev in reverse[node] - safe:
            home.append(prev)
            safe.add(prev)
    assert safe == seen, f"no way back from {next(iter(seen - safe))}"
    for room in rooms & needs.keys():
        for group in choices(room):
            assert any(r == room and flags & set.union(*choices(room)) == group for r, flags in seen), (room, group)
    print(f'{level["id"]}  {len(seen):3} states, all rooms, full finish and return')


def build():
    args = ["cargo", "test", "--release", "--locked", "--lib", "--no-run", "--message-format=json-render-diagnostics"]
    out = subprocess.check_output(args, cwd=ROOT, text=True, encoding="utf8")
    return next(m["executable"] for m in map(json.loads, out.splitlines())
                if m.get("executable") and m["profile"]["test"])


def check_play(level, full):
    chapter = level["chapter"]
    root = ROOT / "target" / ("marenza" if chapter == "harbour" else chapter)
    run = root / datetime.now().strftime("%Y%m%d-%H%M%S")
    run.mkdir(parents=True)
    print(f"Review files in {run}", flush=True)
    # Keep one build for every take and let the editor recompile even
    # while Windows holds the running executable open.
    source = Path(build())
    with tempfile.TemporaryDirectory(dir=root) as tmp:
        exe = shutil.copy2(source, tmp)
        review_build(level, full, run, exe)


def review_build(level, full, run, exe):
    if __package__:
        from .level_review import gallery
    else:
        from level_review import gallery

    spec, chapter = level["review"], level["chapter"]
    route = BOOK / "routes" / (level["id"] + ".txt")
    switches = "LOW WATER SUNS ALBUM SHED VISIT_SHED MISS METER PLAY_LANG PAD ROUTE TOUR SHOTS STRIPS VOYAGE_CLIPS ONLY ADAPT PORTRAITS REDUCED".split()
    env = {k: v for k, v in os.environ.items() if k not in switches}
    env.update(CHAPTER=chapter, ROUTE=str(route))

    def test(name, pattern, ignored=True, **options):
        # Rust module paths use ::, which Windows reserves in file names.
        log = run / (name.replace("::", "-") + ".log")
        args = [exe, pattern, "--nocapture"] + (["--ignored"] if ignored else [])
        with log.open("wb") as stream:
            result = subprocess.run(args, cwd=ROOT, env={**env, **options}, stdout=stream, stderr=subprocess.STDOUT)
        text = log.read_text(encoding="utf8", errors="replace")
        if result.returncode or not re.search(r"test result: ok\. [1-9]", text):
            raise SystemExit(f"{log}\n{text[-1600:]}")
        print(name, next((s for s in text.splitlines() if s.startswith("finished at")), "ok"), flush=True)
        return text

    def play(name, **settings):
        folder = run / name
        text = test(name, spec["test"], SHOTS=str(folder), **settings)
        rows = re.findall(r"^shot (\S+) frame (\d+) eye \[(.*?)\] target \[(.*?)\] fov (.*)$", text, re.M)
        if not rows or not all((folder / (r[0] + ".png")).exists() for r in rows):
            raise SystemExit(f"Missing shots in {folder}")
        with (folder / "cameras.csv").open("w", newline="", encoding="utf8") as f:
            csv.writer(f).writerows([["name", "tick", "eye", "target", "fov_y"], *rows])
        views = ";".join(f"{name}:{eye}>{target}" for name, _, eye, target, _ in rows)
        (folder / "views.txt").write_text(views, encoding="utf8")

    # A supply added early in any map can change what old saves put in
    # the gallery. Catch it before recording a full set of camera runs.
    if full:
        test("suns", "gallery_tracks_every_actual_sun_id", ignored=False)

    if chapter == "home":
        # The house never grants campaign suns. Exercise the same circuit
        # against two different shelves, then check the optional detours.
        play("direct", ALBUM="empty", WATER="high", PLAY_LANG="es-AR", METER="1",
             STRIPS="bell,launch,ropes,deck,bookcase,wheel,cascade,entry" if full else "")
        play("return", ALBUM="full", LOW="1", WATER="lowest", PLAY_LANG="es-419", PAD="touch", METER="1",
             STRIPS="chart,copy,page1,arch,guard,range,springboard" if full else "")
        if full:
            play("gallery", TOUR="gallery", ALBUM="full", PLAY_LANG="es-AR")
            play("mixed", ALBUM="mixed", PAD="pad", PLAY_LANG="en", WATER="medium")
            play("pool", TOUR="pool", ALBUM="mixed", PAD="full", REDUCED="1", STRIPS="bob,play")
            play("stones", TOUR="stones", ALBUM="empty", PLAY_LANG="en", STRIPS="steps")
            play("yard", TOUR="yard", ALBUM="mixed", PLAY_LANG="es-AR")
            play("lounger", TOUR="lounger", ALBUM="full", PLAY_LANG="es-419")
            play("bed", TOUR="bed", ALBUM="full", PLAY_LANG="es-AR")
        print(f'Open {gallery(run, sheet=chapter)} to compare the visits', flush=True)
        if full:
            test("gaps", "level::gaps", ignored=False)
            test("jumps", "nobody_jumps_out_of_a_room")
            test("profiles", "home::tests::an_afternoon", ignored=False)
            test("album", "home_album_follows", ignored=False)
            test("menus", "home_bookmarks_labels", ignored=False)
            test("budget", "budget::cost_of_every_checkpoint")
        return

    n = len(level["secrets"])
    play("direct", SUNS="0", WATER="high", PLAY_LANG="es-AR", METER="1",
         STRIPS=",".join(spec["water"]) if full else "")
    play("return", SUNS=str(n), LOW="1", WATER="lowest", PLAY_LANG="es-419", PAD="touch", METER="1",
         STRIPS=",".join(spec["turns"]) if full else "")
    if full:
        for k in range(1, n):
            play(f"sun-{k}", SUNS=str(k), WATER="low" if k == 1 else "medium", PLAY_LANG="en", PAD="pad",
                 STRIPS=",".join(spec.get("sun_turns", {}).get(str(k), [])))
        for name in spec.get("tours", []):
            play("tour-" + name, TOUR=name, SUNS="0", PAD="full", PLAY_LANG="es-AR")
        for name in spec.get("all_suns_tours", []):
            play("tour-" + name, TOUR=name, SUNS=str(n), PAD="pad", PLAY_LANG="es-419")
        for group in spec.get("populations", []):
            play(group, VISIT_SHED="1", SHED=group, SUNS="0", PAD="full")
        play("recovery", MISS="1", SUNS="0")
        if spec.get("reduced_motion"):
            play("steady", REDUCED="1", SUNS="0", PAD="full", PLAY_LANG="es-AR")
    print(f'Open {gallery(run, sheet=level["id"])} to compare the shots', flush=True)
    if full:
        test("gaps", "level::gaps", ignored=False)
        test("jumps", "nobody_jumps_out_of_a_room")
        test("reach", spec["gate_test"])
        for pattern in spec.get("mechanics", []):
            test(pattern, pattern)
        for pattern in spec.get("contracts", []):
            test(pattern, pattern, ignored=False)
        test("water", "water_can_change_without_reloading")
        test("budget", "budget::cost_of_every_checkpoint")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("sheet", nargs="?", help="two-digit sheet ID (e.g. 02), court or home")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--play", action="store_true", help="direct and all-suns controller runs with stills")
    mode.add_argument("--full", action="store_true", help="all branches, camera strips, geometry and budget")
    args = parser.parse_args()
    if args.sheet == "court":
        if not (args.play or args.full):
            parser.error("The Court uses its own itinerary. Choose --play or --full.")
        check_play(json.loads((BOOK / "routes" / "court.json").read_text(encoding="utf8")), args.full)
        return
    if args.sheet == "home":
        if not (args.play or args.full):
            parser.error("The house has no campaign graph. Choose --play or --full.")
        check_play({"id": "home", "chapter": "home", "review": {"test": "bot_home_voyage"}}, args.full)
        return
    levels = json.loads((BOOK / "campaign.json").read_text(encoding="utf8"))
    selected = [l for l in levels if not args.sheet or args.sheet == l["id"]]
    if not selected:
        parser.error("Unknown sheet")
    if (args.play or args.full) and (not args.sheet or "review" not in selected[0]):
        parser.error("Select a playable sheet with a review entry")
    for level in selected:
        check_graph(level)
        if args.play or args.full:
            check_play(level, args.full)


if __name__ == "__main__":
    main()
