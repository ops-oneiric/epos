"""Build the Greek → English evaluation set (PLAN §12.1): section-aligned
Attic prose and its public-domain English translation from the Perseus
canonical-greekLit repository (Greek and English TEI share CTS section
numbers). Evaluation only: the set is never used for training or shipped.

Sections that overlap the treebanks (any shared run of 5 words) are left
out, so the tagger and parser have not seen them.

Usage: python3 -I tools/eval/parallel.py CANONICAL_GREEKLIT_DATA REPO_ROOT [N]
Writes data/build/parallel/attic.tsv: id, greek, english.
"""

import random
import re
import sys
import unicodedata
import xml.etree.ElementTree as ET
from pathlib import Path

TEI = "{http://www.tei-c.org/ns/1.0}"

WORKS = [
    ("tlg0032/tlg006", "Xenophon, Anabasis"),
    ("tlg0032/tlg002", "Xenophon, Memorabilia"),
    ("tlg0059/tlg002", "Plato, Apology"),
] + [(f"tlg0540/tlg{n:03d}", f"Lysias {n}") for n in range(1, 35)]


def text_of(el):
    """Text of an element without notes, bibliographic and milestone content."""
    parts = []

    def walk(e):
        tag = e.tag.replace(TEI, "")
        if tag in ("note", "bibl", "head", "label", "ref", "del"):
            if e.tail:
                parts.append(e.tail)
            return
        if e.text:
            parts.append(e.text)
        for c in e:
            walk(c)
        if e.tail:
            parts.append(e.tail)

    walk(el)
    s = " ".join("".join(parts).split())
    return unicodedata.normalize("NFC", s)


def sections(path):
    root = ET.parse(path).getroot()
    out = {}

    def walk(e, prefix):
        for d in e.findall(f"{TEI}div"):
            if d.get("type") != "textpart":
                walk(d, prefix)
                continue
            key = prefix + [d.get("n") or "?"]
            if d.find(f"{TEI}div[@type='textpart']") is None:
                out[".".join(key)] = text_of(d)
            else:
                walk(d, key)

    body = root.find(f".//{TEI}body")
    if body is not None:
        walk(body, [])
    return out


def words(s):
    return re.findall(r"\w+", unicodedata.normalize("NFC", s).lower())


def main(data, root, n=500):
    n = int(n)
    seen = set()
    for split in ("dev", "test"):
        cur = []
        for line in open(Path(root) / f"data/build/treebank/attic.{split}.tsv", encoding="utf-8"):
            cols = line.rstrip("\n").split("\t")
            if len(cols) < 5:
                continue
            cur.append(cols[2].lower())
            if len(cur) >= 5:
                seen.add(tuple(cur[-5:]))
    rows = []
    for work, name in WORKS:
        d = Path(data) / work
        grc = sorted(d.glob("*-grc*.xml"))
        eng = sorted(d.glob("*-eng*.xml"))
        if not grc or not eng:
            continue
        g, e = sections(grc[0]), sections(eng[0])
        for k, gt in g.items():
            et = e.get(k)
            if not et:
                continue
            w = words(gt)
            if re.search(r"[A-Za-z]", gt):
                continue  # notes or apparatus in the Greek text
            if not 5 <= len(w) <= 60:
                continue
            if any(tuple(w[i:i + 5]) in seen for i in range(len(w) - 4)):
                continue
            rows.append((f"{work.replace('/', '.')}:{k}", name, gt, et))
    rng = random.Random(11)
    rng.shuffle(rows)
    # Stratify: at most 40% from any one work.
    by_work, out = {}, []
    for r in rows:
        if by_work.get(r[1], 0) < 0.4 * n:
            by_work[r[1]] = by_work.get(r[1], 0) + 1
            out.append(r)
        if len(out) == n:
            break
    out.sort()
    dest = Path(root) / "data/build/parallel"
    dest.mkdir(parents=True, exist_ok=True)
    with open(dest / "attic.tsv", "w", encoding="utf-8") as f:
        for id_, _, gt, et in out:
            f.write(f"{id_}\t{gt}\t{et}\n")
    print(f"{len(out)} sections from {len(rows)} candidates:",
          ", ".join(f"{k} {v}" for k, v in sorted(by_work.items())))


if __name__ == "__main__":
    main(*sys.argv[1:])
