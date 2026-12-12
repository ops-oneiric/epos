#!/usr/bin/env python3
"""Extract the reader's texts (PLAN §5.5, D14) from pinned TEI sources into
one JSON file per work.

    python3 -I tools/library/extract.py <sources dir> <out dir>

<sources dir> is where tools/library/fetch.sh put the pinned checkouts.
The works and their files are listed in library/works.toml.

Each output file, <out dir>/<work id>.json:
    {"id", "author", "title", "source", "levels": ["book", "line"],
     "units": [{"ref": "1.1", "text": "...", "marks": [[offset, kind, label]]}]}

A unit is the smallest citable piece: a line of verse, a section of prose
(Stephanus page, Bekker chapter section), a verse of the Bible. Marks are
positions inside the unit's text: "para" (paragraph break), "page" and
"line" (Stephanus and Bekker numbers), "speaker" (drama).
"""
import json
import os
import re
import sys
import tomllib
import xml.etree.ElementTree as ET

TEI = "{http://www.tei-c.org/ns/1.0}"
# Elements whose text is not part of the Greek: apparatus, editorial notes,
# headings, citations, deleted text.
SKIP = {"note", "bibl", "head", "del", "sic", "orig", "speaker", "figure", "ref", "label"}
SPACE = re.compile(r"\s+")


def local(tag):
    return tag.rsplit("}", 1)[-1] if isinstance(tag, str) else ""


class Unit:
    def __init__(self, ref):
        self.ref = ref
        self.parts = []
        self.marks = []

    def mark(self, kind, label):
        self.marks.append([len(self.text_so_far()), kind, label])

    def text_so_far(self):
        return SPACE.sub(" ", "".join(self.parts)).lstrip()

    def add(self, s):
        if s:
            self.parts.append(s)

    def done(self):
        text = SPACE.sub(" ", "".join(self.parts)).strip()
        marks = [[min(o, len(text)), k, l] for o, k, l in self.marks]
        # a mark at the very start of a unit only matters for pages and speakers
        return {"ref": self.ref, "text": text, "marks": marks} if text else None


def milestone(el, unit):
    u, resp, n = el.get("unit"), el.get("resp", ""), el.get("n")
    if u == "para":
        unit.mark("para", "")
    elif n and resp in ("Stephanus", "Bekker"):
        unit.mark("line" if u == "line" else "page", n)


def text_of(el, unit):
    """Append the Greek text under el to unit, recording marks."""
    tag = local(el.tag)
    if tag in SKIP:
        unit.add(" ")
        return
    if tag == "milestone":
        milestone(el, unit)
    elif tag == "gap":
        unit.add(" … ")
    elif tag == "lb":
        unit.add(" ")
    elif tag == "choice":
        # prefer the corrected or regularised reading
        pick = next((c for c in el if local(c.tag) in ("corr", "reg")), None)
        if pick is not None:
            text_of(pick, unit)
        unit.add(el.tail or "")
        return
    unit.add(el.text or "")
    for c in el:
        text_of(c, unit)
        unit.add(c.tail or "")


def cref_steps(root):
    """The deepest citation pattern of a CTS TEI file as steps after the
    edition div: [(tag, descendant)]. Perseus and First1KGreek both write
    them as #xpath(/tei:TEI/tei:text/tei:body/tei:div/tei:div[@n='$1']//tei:l[@n='$2'])."""
    best = None
    for p in root.iter(TEI + "cRefPattern"):
        rp = p.get("replacementPattern", "")
        m = re.search(r"#xpath\((.*)\)", rp)
        if m and (best is None or rp.count("$") > best.count("$")):
            best = m.group(1)
    if best is None:
        raise ValueError("no cRefPattern")
    # drop the fixed prefix up to the edition div
    tail = best.split("tei:body/tei:div", 1)[1]
    steps = []
    for sep, tag in re.findall(r"(//|/)tei:(\w+)\[@n='\$\d'\]", tail):
        steps.append((tag, sep == "//"))
    return steps


def cited(el, steps, path, out, parents):
    """Walk the citation tree: at the last step, each element is a unit."""
    tag, deep = steps[0]
    found = el.iter(TEI + tag) if deep else (c for c in el if c.tag == TEI + tag)
    for c in found:
        if c is el or c.get("n") is None:
            continue
        ref = path + [c.get("n")]
        if len(steps) == 1:
            unit = Unit(".".join(ref))
            sp = parents.get(c)
            if sp is not None and local(sp.tag) == "sp":
                who = sp.find(TEI + "speaker")
                first = next((x for x in sp if local(x.tag) == local(c.tag)), None)
                if who is not None and first is c:
                    unit.mark("speaker", SPACE.sub(" ", "".join(who.itertext())).strip())
            unit.add(c.text or "")
            for k in c:
                text_of(k, unit)
                unit.add(k.tail or "")
            if (u := unit.done()) is not None:
                out.append(u)
        else:
            cited(c, steps[1:], ref, out, parents)


def tei_units(path):
    root = ET.parse(path).getroot()
    steps = cref_steps(root)
    body = root.find(f"{TEI}text/{TEI}body")
    edition = next(c for c in body if local(c.tag) == "div")
    parents = {c: p for p in edition.iter() for c in p}
    units = []
    cited(edition, steps, [], units, parents)
    levels = [d.get("subtype") for d in edition.iter(TEI + "div") if d.get("subtype")]
    names = []
    for s in levels:
        if s not in names:
            names.append(s)
    if steps[-1][0] == "l":
        names = names[: len(steps) - 1] + ["line"]
    return names[: len(steps)], units


def nestle_units(path):
    """biblicalhumanities Nestle 1904 XML: <chapter>, verse milestones,
    <w> words and <pc> punctuation."""
    root = ET.parse(path).getroot()
    units = []
    unit = None

    def close():
        if unit is not None and (u := unit.done()) is not None:
            units.append(u)

    para = False
    for el in root.iter():
        if el.tag == "p":
            para = True
        elif el.tag == "milestone" and el.get("unit") == "verse":
            close()
            _, c, v = el.get("id").split(".")
            unit = Unit(f"{c}.{v}")
            if para:
                unit.mark("para", "")
                para = False
        elif el.tag == "w" and unit is not None:
            unit.add(" " + (el.text or ""))
        elif el.tag == "pc" and unit is not None:
            unit.add(el.text or "")
    close()
    return ["chapter", "verse"], units


def main(src, out, only=None):
    cfg = tomllib.load(open(os.path.join(os.path.dirname(__file__), "../../library/works.toml"), "rb"))
    os.makedirs(out, exist_ok=True)
    words = 0
    for w in cfg["work"]:
        if only and w["id"] not in only:
            continue
        path = os.path.join(src, w["source"], w["file"])
        levels, units = nestle_units(path) if w.get("format") == "nestle" else tei_units(path)
        if not units:
            print(f"{w['id']}: no units", file=sys.stderr)
            continue
        n = sum(len(u["text"].split()) for u in units)
        words += n
        rec = {"id": w["id"], "author": w["author"], "title": w["title"],
               "source": w["source"], "levels": w.get("levels", levels), "units": units}
        with open(os.path.join(out, w["id"] + ".json"), "w", encoding="utf-8") as fh:
            json.dump(rec, fh, ensure_ascii=False)
        print(f"{w['id']:28} {len(units):6} units {n:8} words  {'.'.join(rec['levels'])}")
    print(f"total {words} words")


if __name__ == "__main__":
    # extract.py SRC OUT [--only id,id,...]
    only = None
    if "--only" in sys.argv:
        only = set(sys.argv[sys.argv.index("--only") + 1].split(","))
    main(sys.argv[1], sys.argv[2], only)
