#!/usr/bin/env python3
"""Measure the morphology engine against the Attic treebank split and the
Wiktionary paradigm oracle.

    python3 tools/eval/coverage.py [--split dev|test] [--oracle] [--misses N]

Treebank metrics (per token, punctuation already removed):
  recognised      the analyzer returns at least one reading
  lemma           some reading has the gold lemma (compared folded)
  lemma+tag       some reading has the gold lemma and a tag agreeing with gold

Oracle metrics (per Wiktionary table cell of a lemma we generate):
  found           we generate the cell's form for that lemma (folded match)
  accent exact    of those, our surface equals the oracle's exactly
"""
import argparse
import collections
import os
import subprocess
import sys
import unicodedata

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
BIN = os.path.join(ROOT, "core", "target", "release", "epos-morph")

ACCENTS = {"̀": "́"}  # grave → acute


def strip_marks(s):
    d = unicodedata.normalize("NFD", s)
    d = "".join(c for c in d if not unicodedata.combining(c))
    return d.lower().replace("ς", "σ")


def norm(s):
    """Our surface convention: NFC, grave→acute, no length marks."""
    d = unicodedata.normalize("NFD", s)
    d = "".join(ACCENTS.get(c, c) for c in d if c not in "̄̆")
    return unicodedata.normalize("NFC", d)


def lemma_key(l):
    """Lemmas compare without diacritics or homograph numbers, and with
    Attic ττ/ρρ/ξυν- spellings folded into σσ/ρσ/συν- (the treebanks mix
    them: τετταράκοντα under τεσσαράκοντα)."""
    k = strip_marks(l.rstrip("0123456789")).replace("ττ", "σσ").replace("ρρ", "ρσ")
    return "συ" + k[2:] if k.startswith("ξυ") else k


def load_equivalences():
    eq = {}
    path = os.path.join(ROOT, "grammar", "lexicon", "lemma-equivalences.tsv")
    with open(path, encoding="utf-8") as f:
        for line in f:
            if line.startswith("#") or not line.strip():
                continue
            names = [lemma_key(x) for x in line.rstrip("\n").split("\t")]
            for n in names:
                eq.setdefault(n, set()).update(names)
    return eq


def tag_ok(ours, gold):
    """Mirror of Tag::matches_gold in core/epos-morph/src/tag.rs."""
    for i, (a, g) in enumerate(zip(ours, gold)):
        if g in "-_" or a == g:
            continue
        if i == 0 and {a, g} <= {"a", "n", "p"} and "a" in (a, g):
            continue
        if i == 0 and a in "dgc" and g in "dgc":
            continue
        if i in (1, 6) and a == "-" and ours[0] == "p":
            continue
        if i == 5 and a == "e" and g in "mp":
            continue
        return False
    return True


def query_form(form):
    """Gorman's trees split crasis and clitics with hyphens (κ- ἀγαθός,
    -τε): the leading hyphen is dropped and a trailing one read as elision."""
    f = form.strip().lstrip("-")
    if f.endswith("-"):
        f = f[:-1] + "’"
    return f


def build():
    subprocess.run(["cargo", "build", "--release", "-q", "--bin", "epos-morph"],
                   cwd=os.path.join(ROOT, "core"), check=True)


def treebank(split, misses):
    path = os.path.join(ROOT, "data", "build", "treebank", f"attic.{split}.tsv")
    toks = []
    with open(path, encoding="utf-8") as f:
        for line in f:
            doc, sid, form, lemma, tag = line.rstrip("\n").split("\t")
            toks.append((form, lemma, tag))
    words = sorted({query_form(t[0]) for t in toks})
    out = subprocess.run([BIN, "batch"], input="\n".join(words), capture_output=True,
                         text=True, check=True).stdout
    an = collections.defaultdict(list)
    for line in out.splitlines():
        w, lemma, tag, exact, src = line.split("\t")
        if lemma != "-":
            an[w].append((lemma_key(lemma), tag))
    eq = load_equivalences()
    n = rec = lem = full = lem_strict = full_strict = 0
    miss = collections.Counter()
    wrong = collections.Counter()
    wrong_lemma = collections.Counter()
    for form, lemma, tag in toks:
        n += 1
        hits = an.get(query_form(form), [])
        if not hits:
            miss[(form, lemma)] += 1
            continue
        rec += 1
        lk = lemma_key(lemma)
        strict = [t for l, t in hits if l == lk]
        if strict:
            lem_strict += 1
            full_strict += any(tag_ok(t, tag) for t in strict)
        ok = eq.get(lk, {lk})
        same = [t for l, t in hits if l in ok]
        if not same:
            wrong_lemma[(form, lemma, "/".join(sorted({l for l, _ in hits})))] += 1
        if same:
            lem += 1
            if any(tag_ok(t, tag) for t in same):
                full += 1
            else:
                wrong[(form, lemma, tag, same[0])] += 1
    pct = lambda x: f"{100 * x / n:5.1f}%"
    print(f"treebank {split}: {n} tokens, {len(words)} types")
    print(f"  recognised  {pct(rec)}")
    print(f"  lemma       {pct(lem)}   (strict {pct(lem_strict)})")
    print(f"  lemma+tag   {pct(full)}   (strict {pct(full_strict)})")
    if misses:
        print(f"\ntop unrecognised (form, gold lemma):")
        for (f_, l), c in miss.most_common(misses):
            print(f"  {c:5d}  {f_}\t{l}")
        print(f"\ntop lemma disagreements (form, gold lemma, our lemmas folded):")
        for (f_, l, o), c in wrong_lemma.most_common(misses):
            print(f"  {c:5d}  {f_}\t{l}\t{o}")
        print(f"\ntop tag disagreements (form, lemma, gold, ours):")
        for (f_, l, g, o), c in wrong.most_common(misses):
            print(f"  {c:5d}  {f_}\t{l}\t{g}\t{o}")


def oracle(misses):
    dump = subprocess.run([BIN, "dump"], capture_output=True, text=True, check=True).stdout
    ours = collections.defaultdict(dict)
    for line in dump.splitlines():
        lemma, surface, tag, src = line.split("\t")
        ours[lemma].setdefault(strip_marks(surface), set()).add(surface)
    path = os.path.join(ROOT, "data", "build", "oracle", "forms.tsv")
    cells = found = exact = 0
    bad = collections.Counter()
    gaps = collections.Counter()
    with open(path, encoding="utf-8") as f:
        for line in f:
            lemma, pos, header, form, tags = line.rstrip("\n").split("\t")
            lemma = unicodedata.normalize("NFC", lemma)
            if lemma not in ours:
                continue
            form = form.split()[-1]  # drop the article
            if not form or form == "-" or "(" in form:
                continue
            cells += 1
            want = norm(form)
            got = ours[lemma].get(strip_marks(want))
            if not got:
                gaps[(lemma, header)] += 1
                continue
            found += 1
            if want in got:
                exact += 1
            else:
                bad[(lemma, want, "/".join(sorted(got)))] += 1
    print(f"oracle: {cells} cells of generated lemmas")
    print(f"  found         {100 * found / cells:5.1f}%")
    print(f"  accent exact  {100 * exact / max(found, 1):5.1f}% of found")
    if misses:
        print("\naccent disagreements (lemma, oracle, ours):")
        for (l, w, g), c in bad.most_common(misses):
            print(f"  {l}\t{w}\t{g}")
        print("\nmost missing cells (lemma, table):")
        for (l, h), c in gaps.most_common(misses):
            print(f"  {c:4d}  {l}\t{h}")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--split", default="dev")
    ap.add_argument("--oracle", action="store_true")
    ap.add_argument("--misses", type=int, default=0)
    a = ap.parse_args()
    build()
    treebank(a.split, a.misses)
    if a.oracle:
        print()
        oracle(a.misses)


if __name__ == "__main__":
    sys.exit(main())
