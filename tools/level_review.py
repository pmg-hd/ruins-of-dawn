#!/usr/bin/env python3
"""Turn check_level camera tables into a portable, offline review of matching shots."""
import argparse
import csv
import html
import json
import os
import re
from pathlib import Path
from urllib.parse import quote


def collect(run, root, prefix=""):
    def url(path):
        # Each gallery remains movable with its folders. Never embed images in Git.
        return quote(Path(os.path.relpath(path, root)).as_posix(), safe="/")

    def order(path):
        name = path.parent.name
        return ({"direct": 0, "return": 1}.get(name, 2), name)

    tables = sorted(run.glob("*/cameras.csv"), key=order)
    if not tables:
        raise ValueError(f"No camera tables in {run}. Use check_level.py with --play or --full")
    for path in tables:
        folder = path.parent
        log = folder.with_name(folder.name + ".log")
        text = log.read_text(encoding="utf8", errors="replace") if log.exists() else ""
        costs = dict(re.findall(r"^meter (\S+) .*?median (.+)$", text, re.M))
        shots = []
        names = set()
        with path.open(newline="", encoding="utf-8-sig") as f:
            for row in csv.DictReader(f):
                name = row["name"]
                if name in names or not re.fullmatch(r"[\w.-]+", name):
                    raise ValueError(f"Invalid or repeated marker {name!r} in {path}")
                names.add(name)
                image = folder / (name + ".png")
                if not image.is_file():
                    raise FileNotFoundError(image)
                strip = folder / (name + "-sequence.png")
                shots.append(dict(name=name, tick=int(row["tick"]), image=url(image),
                                  view=name + ":" + row["eye"] + ">" + row["target"],
                                  cost=costs.get(name), strip=url(strip) if strip.is_file() else None))
        if not shots:
            raise ValueError(f"No shots recorded in {path}")
        yield dict(id=prefix + folder.name, shots=shots)


def gallery(run, before=None, sheet=None):
    """Match markers by name, never by order or absolute time. Input tables are read only."""
    runs = list(collect(run, run))
    if before:
        runs.extend(collect(before, run, "before/"))
    data = json.dumps(runs, ensure_ascii=False, separators=(",", ":")).replace("<", "\\u003c")
    page = Path(__file__).with_suffix(".html").read_text(encoding="utf8")
    if sheet:
        locale = Path(__file__).resolve().parents[1] / "assets/i18n/es.json"
        strings = json.loads(locale.read_text(encoding="utf8"))
        prefix = "home." if sheet == "home" else f"destination.{sheet}."
        levels = [strings.get(prefix + key) for key in ("region", "title")]
        title = " · ".join(filter(None, levels))
        if title:
            page = page.replace("Cuaderno de campo", html.escape(title))
    out = run / "index.html"
    out.write_text(page.replace("/*CAMERAS*/[]", data), encoding="utf8")
    return out


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("run", type=Path, help="directory printed by check_level.py")
    p.add_argument("--before", type=Path, help="another capture to compare with this one")
    p.add_argument("--sheet", help="two-digit sheet ID for the heading")
    args = p.parse_args()
    print(gallery(args.run, args.before, args.sheet))
