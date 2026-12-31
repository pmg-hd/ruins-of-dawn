"""Check the staged tree and optionally all new objects in a push, in bytes."""

import argparse
import subprocess
import sys

LIMIT = 50_000_000


def git(*args, stdin=None):
    return subprocess.check_output(["git", *args], input=stdin)


def objects(revisions):
    # Git quotes tabs and newlines in paths. Ask for the uncompressed blob size.
    index = git("ls-files", "--format=%(objectsize) %(path)")
    for line in index.splitlines():
        size, path = line.split(b" ", 1)
        if size.isdigit():  # Submodules have no blob size.
            yield int(size), path
    if revisions:
        # Include intermediate versions, even if the final commit removed them.
        changes = git("rev-list", "--objects", "--end-of-options", revisions, "--")
        info = git("cat-file", "--batch-check=%(objecttype) %(objectsize) %(rest)", stdin=changes)
        for line in info.splitlines():
            kind, size, path = line.split(b" ", 2)
            if kind == b"blob":
                yield int(size), path
            elif kind not in (b"tree", b"commit", b"tag"):
                raise ValueError(f"Unknown Git object: {line!r}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("revisions", nargs="?", help="e.g. origin/main..HEAD")
    files = set(objects(parser.parse_args().revisions))
    for size, path in sorted(files, reverse=True):
        if size < LIMIT:
            break
        print(f"Too large for Git ({size:,} bytes): {path.decode(errors='replace')}", file=sys.stderr)
    size, path = max(files, default=(0, b"(empty)"))
    print(f"Largest file: {size:,} bytes, {path.decode(errors='replace')}. Keep below {LIMIT:,}.")
    return int(size >= LIMIT)


if __name__ == "__main__":
    sys.exit(main())
