#!/usr/bin/env python3
"""Fill lexicon gaps from LSJ for lemmas the dev treebank uses but the
Wiktionary lexicon lacks (ADR-002, "lexicon gaps").

    python3 tools/ingest/supplement.py .

Reads grammar/lexicon/lsj/senses.jsonl and data/build/treebank/attic.dev.tsv
(the dev split only: the test split stays unseen). Writes
grammar/lexicon/supplement/{nouns,adjectives,other}.jsonl in the same
format as grammar/lexicon/wikt, with src "lsj":
  - uninflected words (gold part of speech adverb, conjunction, particle,
    preposition, interjection) whose treebank form equals the lemma;
  - nouns with LSJ's genitive ending and article (Τίμαρχος, -ου, ὁ);
  - adjectives with LSJ's feminine/neuter endings (-α, -ον).
"""
import collections
import json
import os
import sys
import unicodedata

UNINFLECTED = {"d": "adv", "c": "conj", "g": "particle", "r": "prep", "i": "intj", "e": "intj"}
ARTICLE = {"ὁ": "masculine", "ἡ": "feminine", "τό": "neuter"}


def nfc(s):
    return unicodedata.normalize("NFC", s)


def plain(s):
    d = unicodedata.normalize("NFD", s)
    return nfc("".join(c for c in d if c not in "̄̆"))


def fold(s):
    d = unicodedata.normalize("NFD", s)
    return "".join(c for c in d if not unicodedata.combining(c)).lower()


def full_genitive(lemma, ending):
    """Θράσων + -ωνος → Θράσωνος; κόραξ + -ακος → κόρακος. Endings of the
    1st/2nd declension (-ου, -ης, -ας) are kept as they are."""
    e = fold(ending)
    if len(e) < 3 or not e.endswith("ος"):
        return ending
    fl = fold(lemma)
    i = fl.rfind(e[0], max(0, len(fl) - 5))
    if i <= 0:
        return ending
    # fold() keeps one char per base letter, so indices match the NFD
    # base letters of the lemma; rebuild from NFD clusters.
    clusters, cur = [], ""
    for c in unicodedata.normalize("NFD", lemma):
        if unicodedata.combining(c) and cur:
            cur += c
        else:
            if cur:
                clusters.append(cur)
            cur = c
    clusters.append(cur)
    return nfc("".join(clusters[:i]) + ending)


def main(root):
    known = set()
    for name in ("verbs", "nouns", "adjectives", "other", "listed"):
        with open(os.path.join(root, "grammar/lexicon/wikt", f"{name}.jsonl"), encoding="utf-8") as f:
            for line in f:
                known.add(plain(json.loads(line)["lemma"]))
    lsj = {}
    with open(os.path.join(root, "grammar/lexicon/lsj/senses.jsonl"), encoding="utf-8") as f:
        for line in f:
            r = json.loads(line)
            lsj.setdefault(r["lemma"], r)
    pos_of = collections.defaultdict(collections.Counter)
    same_form = collections.Counter()
    with open(os.path.join(root, "data/build/treebank/attic.dev.tsv"), encoding="utf-8") as f:
        for line in f:
            _, _, form, lemma, tag = line.rstrip("\n").split("\t")
            lemma = plain(lemma.rstrip("0123456789"))
            pos_of[lemma][tag[0]] += 1
            if fold(form) == fold(lemma):
                same_form[lemma] += 1
    out = {k: open(os.path.join(root, f"grammar/lexicon/supplement/{k}.jsonl"), "w", encoding="utf-8")
           for k in ("nouns", "adjectives", "other")}
    counts = collections.Counter()
    for lemma, posc in sorted(pos_of.items()):
        if lemma in known or lemma not in lsj:
            continue
        entry = lsj[lemma]
        gloss = next((s["tr"][0] for s in entry["senses"] if s["tr"]), "")
        pos = posc.most_common(1)[0][0]
        itype = entry["itype"].strip(" ,")
        if pos in UNINFLECTED and same_form[lemma]:
            rec = {"lemma": lemma, "head": lemma, "pos": UNINFLECTED[pos], "gloss": gloss, "src": "lsj"}
            kind = "other"
        elif pos == "n" and itype and entry["gen"] in ARTICLE:
            gen_end = full_genitive(lemma, itype.split(",")[0].strip())
            rec = {"lemma": lemma, "head": lemma, "proper": lemma[:1].isupper(),
                   "decl": [{"1": lemma, "2": gen_end}], "gen": None,
                   "genders": [ARTICLE[entry["gen"]]], "tables": [], "gloss": gloss, "src": "lsj"}
            kind = "nouns"
        elif pos == "a" and itype:
            parts = [p.strip() for p in itype.split(",")]
            rec = {"lemma": lemma, "head": lemma, "decl": [{"1": lemma, "2": parts[0]}],
                   "heads": [], "tables": [], "gloss": gloss, "src": "lsj"}
            kind = "adjectives"
        else:
            continue
        out[kind].write(json.dumps(rec, ensure_ascii=False) + "\n")
        counts[kind] += 1
    for f in out.values():
        f.close()
    print(dict(counts))


if __name__ == "__main__":
    main(sys.argv[1])
