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

MAX_SENSES = 16
MAX_TR = 6


def plain(s):
    d = unicodedata.normalize("NFD", s)
    return unicodedata.normalize("NFC", "".join(c for c in d if c not in "̄̆"))


def text(el):
    return re.sub(r"\s+", " ", "".join(el.itertext())).strip()


# An etymology starts "(From …"; nothing after it is a meaning.
ETYM = re.compile(r"\(From\s")
# A <tr> right after a language label is a foreign cognate (Skt. aśvas).
COGNATE = re.compile(r"\b(Skt|Lat|Goth|Lith|OHG|Ir|Germ|Engl)\.\s*$")


def walk(el):
    """(tag, text) pieces of a sense in reading order; nested senses skipped."""
    yield None, el.text or ""
    for c in el:
        if c.tag == "sense":
            continue
        if c.tag == "tr":
            yield "tr", text(c)
        else:
            yield from walk(c)
        yield None, c.tail or ""


def lead(sense):
    """A sense LSJ gives no <tr> for: its opening English phrase, if it is
    plain English ("the constellation Pegasus")."""
    t = re.sub(r"\s+", " ", "".join(t for _, t in walk(sense))).strip()
    phrase = re.split(r"[,;:]", t, maxsplit=1)[0].strip()
    if not (3 <= len(phrase) <= 80) or not re.match(r"[a-z]", phrase):
        return None
    # "of persons", "in indirect questions", "at Athens": usage, not meaning
    if re.match(r"(of|in|at|with|without|after|before|for|from|on|by|to|freq|esp|abs|metaph|later|rarely|also|so|but|and|or|the same|as|when|where|c)\b", phrase):
        return None
    if re.search(r"[.()/=\\*|+0-9]", phrase) or not re.fullmatch(r"[A-Za-z' -]+", phrase):
        return None
    return phrase


def sense_trs(sense):
    trs, before, etym = [], "", 0
    for kind, t in walk(sense):
        if kind == "tr" and not etym and not COGNATE.search(before):
            t2 = t.strip(" ,;:.")
            if t2 and t2 not in trs and len(t2) < 60:
                trs.append(t2)
        if kind != "tr":
            # Skip <tr> inside a bracketed etymology, "(From … )".
            if not etym and (m := ETYM.search(t)):
                etym, t = 1, t[m.end():]
            if etym:
                etym += t.count("(") - t.count(")")
                etym = max(etym, 0)
        before += t
    if not trs and (p := lead(sense)):
        trs.append(p)
    return trs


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
                    trs = sense_trs(s)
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
