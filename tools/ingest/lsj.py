#!/usr/bin/env python3
"""Ingest LSJ (PerseusDL/lexica, CC BY-SA 4.0) into a sense seed list.

    python3 tools/ingest/lsj.py <path to lexica/CTS_XML_TEI/perseus/pdllex/grc/lsj> .

Writes grammar/lexicon/lsj/senses.jsonl. Each line has:
  lemma, key (Beta Code), itype (inflection hint), gen (article), pos (hint)
  senses: [{n, level, tr: [English equivalents in LSJ order]}]

Only lemmas the engine knows (grammar/lexicon/wikt) or that the dev
treebank uses are kept. LSJ's <tr> elements are its own English
equivalents; citations and Greek quotations are not copied.
"""
import glob
import json
import os
import re
import sys
import unicodedata
import xml.etree.ElementTree as ET

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from betacode import to_unicode  # noqa: E402

MAX_SENSES = 12
MAX_TR = 6


def plain(s):
    d = unicodedata.normalize("NFD", s)
    return unicodedata.normalize("NFC", "".join(c for c in d if c not in "̄̆"))


def text(el):
    return re.sub(r"\s+", " ", "".join(el.itertext())).strip()


def wanted_lemmas(root):
    keep = set()
    for name in ("verbs", "nouns", "adjectives", "other", "listed"):
        with open(os.path.join(root, "grammar/lexicon/wikt", f"{name}.jsonl"), encoding="utf-8") as f:
            for line in f:
                keep.add(plain(json.loads(line)["lemma"]))
    dev = os.path.join(root, "data/build/treebank/attic.dev.tsv")
    if os.path.exists(dev):
        with open(dev, encoding="utf-8") as f:
            for line in f:
                keep.add(plain(line.split("\t")[3].rstrip("0123456789")))
    # The non-Attic training treebank (never the test split).
    other = os.path.join(root, "data/build/treebank/other.conll")
    if os.path.exists(other):
        with open(other, encoding="utf-8") as f:
            for line in f:
                cols = line.split("\t")
                if len(cols) > 3 and not line.startswith("#"):
                    keep.add(plain(cols[2].rstrip("0123456789")))
    # Lemmas the corpus attestation pass chose (tools/ingest/attest.py).
    attested = os.path.join(root, "grammar/lexicon/supplement/attested.txt")
    if os.path.exists(attested):
        with open(attested, encoding="utf-8") as f:
            keep.update(line.strip() for line in f if line.strip() and not line.startswith("#"))
    return keep


POS_HINTS = [
    (r"^\s*,?\s*Adv\b", "adv"), (r"^\s*,?\s*Conj\b", "conj"), (r"^\s*,?\s*Prep\b", "prep"),
    (r"^\s*,?\s*Particle\b", "particle"), (r"^\s*,?\s*Interj\b", "intj"),
]


def main(src, root, out_path=None):
    """With out_path, write every entry there (the attestation pass's
    candidate list); otherwise the wanted ones to senses.jsonl."""
    keep = None if out_path else wanted_lemmas(root)
    out_path = out_path or os.path.join(root, "grammar/lexicon/lsj/senses.jsonl")
    n = kept = 0
    with open(out_path, "w", encoding="utf-8") as out:
        for path in sorted(glob.glob(os.path.join(src, "grc.lsj.perseus-eng*.xml")),
                           key=lambda p: int(re.search(r"eng(\d+)", p).group(1))):
            for _, el in ET.iterparse(path, events=("end",)):
                if el.tag != "entryFree":
                    continue
                n += 1
                key = el.get("key", "")
                lemma = plain(to_unicode(key))
                if keep is not None and lemma not in keep:
                    el.clear()
                    continue
                senses = []
                for s in el.iter("sense"):
                    trs = []
                    for tr in s.iter("tr"):
                        t = text(tr).strip(" ,;:.")
                        if t and t not in trs and len(t) < 60:
                            trs.append(t)
                    if trs:
                        senses.append({"n": s.get("n", ""), "level": int(s.get("level", "1")),
                                       "tr": trs[:MAX_TR]})
                    if len(senses) == MAX_SENSES:
                        break
                itype = el.find("itype")
                gen = el.find("gen")
                # text between the headword and the first sense: "Adv.", "Conj." …
                head = (el.text or "") + "".join(
                    (c.tail or "") for c in list(el)[:3] if c.tag != "sense")
                pos = next((p for rx, p in POS_HINTS if re.search(rx, head)), "")
                rec = {"lemma": lemma, "key": key,
                       "itype": to_unicode(text(itype)) if itype is not None else "",
                       "gen": to_unicode(text(gen)) if gen is not None else "",
                       "pos": pos, "senses": senses}
                out.write(json.dumps(rec, ensure_ascii=False) + "\n")
                kept += 1
                el.clear()
    print(f"LSJ entries: {n}, kept: {kept} → {out_path}")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], sys.argv[3] if len(sys.argv) > 3 else None)
