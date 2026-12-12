"""Check the recordings' names against the library (audio/README.md).

    python3 tools/audio/check.py [extracted library dir]

Each audio/aac/<name>.m4a must name a work in library/works.toml and a
passage whose first and last citations exist in it; each audio/align/<name>.json
must belong to a recording and point at words that exist. The extracted
library (tools/library/extract.py, default data/build/library) gives the
citations; word counts follow the engine's tokenizer closely enough here
(letters-first tokens), and the app checks again when it loads.
"""
import json
import os
import re
import sys
import tomllib

ROOT = os.path.join(os.path.dirname(__file__), "../..")


def end_ref(start, end):
    """'1.1' and '7' → '1.7': a short end keeps the start's leading parts."""
    s, e = start.split("."), end.split(".")
    return ".".join(s[: len(s) - len(e)] + e) if len(e) < len(s) else end


def parse(name, works):
    """Split 'homer.iliad.1.1-7' into (work id, first ref, last ref)."""
    for w in sorted(works, key=len, reverse=True):
        if name.startswith(w + "."):
            rest = name[len(w) + 1 :]
            a, _, b = rest.partition("-")
            return w, a, end_ref(a, b) if b else a
    return None


def unit_of(ref, refs):
    """The unit a citation falls in: itself, or its page without the letter."""
    if ref in refs:
        return refs.index(ref)
    bare = re.sub(r"[a-e]$", "", ref)
    return refs.index(bare) if bare in refs else None


def main():
    lib = sys.argv[1] if len(sys.argv) > 1 else os.path.join(ROOT, "data/build/library")
    works = [w["id"] for w in tomllib.load(open(os.path.join(ROOT, "library/works.toml"), "rb"))["work"]]
    errors = 0
    total = 0
    aac = os.path.join(ROOT, "audio/aac")
    names = sorted(f[:-4] for f in os.listdir(aac) if f.endswith(".m4a"))
    for name in names:
        total += os.path.getsize(os.path.join(aac, name + ".m4a"))
        p = parse(name, works)
        if not p:
            print(f"{name}: no work in library/works.toml starts this name")
            errors += 1
            continue
        work, a, b = p
        path = os.path.join(lib, work + ".json")
        if not os.path.exists(path):
            print(f"{name}: {work} is not extracted ({path})")
            errors += 1
            continue
        units = json.load(open(path, encoding="utf-8"))["units"]
        refs = [u["ref"] for u in units]
        ia, ib = unit_of(a, refs), unit_of(b, refs)
        if ia is None or ib is None or ib < ia:
            print(f"{name}: passage {a}–{b} not found in {work}")
            errors += 1
            continue
        align = os.path.join(ROOT, "audio/align", name + ".json")
        state = "not aligned"
        if os.path.exists(align):
            words = json.load(open(align, encoding="utf-8"))["words"]
            for x in words:
                i = unit_of(x["ref"], refs)
                n = sum(1 for t in units[i]["text"].split() if t[:1].isalpha()) if i is not None else 0
                if i is None or not (ia <= i <= ib) or x["word"] >= n + 2:
                    print(f"{name}: alignment points at {x['ref']} word {x['word']}, outside the passage")
                    errors += 1
                    break
            times = [x["t"] for x in words]
            if times != sorted(times):
                print(f"{name}: alignment times go backwards")
                errors += 1
            state = f"{len(words)} words aligned"
        print(f"{name}: {work} {a}–{b} ({ib - ia + 1} units), {state}")
    for f in sorted(os.listdir(os.path.join(ROOT, "audio/align"))):
        if f.endswith(".json") and f[:-5] not in names:
            print(f"{f}: alignment without a recording")
            errors += 1
    print(f"{len(names)} recordings, {total / 1e6:.1f} MB")
    sys.exit(1 if errors else 0)


if __name__ == "__main__":
    main()
