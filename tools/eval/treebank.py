"""Extract Attic-prose tokens from the AGLDT and Gorman treebanks.

Writes data/build/treebank/attic.{dev,test}.tsv with columns
    doc  sentence  form  lemma  postag
and attic.{dev,test}.conll with whole dependency trees (punctuation kept,
ellipsis nodes removed), one token per line:
    id  form  lemma  postag  head  relation
Sentences are deduplicated across the two treebanks (Gorman annotated some
of the same Thucydides as AGLDT). About 20% of sentences, chosen by a hash
of their text, form the held-out test split: rules are tuned on dev only.

Usage: python3 -I tools/eval/treebank.py AGLDT_TEXTS_DIR GORMAN_XML_DIR OUT_DIR
"""

import hashlib
import re
import sys
import unicodedata
import xml.etree.ElementTree as ET
from pathlib import Path

AGLDT_ATTIC = {
    "tlg0003": "Thucydides",
    "tlg0059": "Plato",
    "tlg0540": "Lysias",
}
# Non-Attic prose: extra training data for the tagger and parser (never
# in the test split, which is Attic only).
AGLDT_OTHER_PROSE = {
    "tlg0007": "Plutarch",
    "tlg0008": "Athenaeus",
    "tlg0016": "Herodotus",
    "tlg0060": "Diodorus",
    "tlg0096": "Aesop",
    "tlg0543": "Polybius",
    "tlg0548": "Apollodorus",
}
GORMAN_ATTIC = re.compile(
    r"^(xen|xenophon|dem|demosthenes|lysias|aeschines|antiphon|andocides|isaeus|isocrates|plato)[ _.\d]",
    re.IGNORECASE,
)


def nfc(s):
    return unicodedata.normalize("NFC", s)


def tree(s):
    """All nodes of a sentence, punctuation included, with ellipsis
    (artificial) nodes removed and their dependents attached to the
    artificial node's own head. Returns rows (form, lemma, postag, head, rel)
    with heads renumbered (0 = root)."""
    nodes = {}
    order = []
    for w in s.iter("word"):
        i = w.get("id")
        nodes[i] = w
        order.append(i)

    def real_head(h):
        seen = set()
        while h in nodes and nodes[h].get("artificial") and h not in seen:
            seen.add(h)
            h = nodes[h].get("head") or "0"
        return h if h in nodes else "0"

    kept = [i for i in order if not nodes[i].get("artificial") and nodes[i].get("form")]
    new_id = {i: str(n + 1) for n, i in enumerate(kept)}
    rows = []
    for i in kept:
        w = nodes[i]
        head = real_head(w.get("head") or "0")
        postag = (w.get("postag") or "").ljust(9, "-")[:9]
        lemma = re.sub(r"\d+$", "", w.get("lemma") or "")
        rows.append((nfc(w.get("form")), nfc(lemma), postag, new_id.get(head, "0"),
                     w.get("relation") or "_"))
    return rows


def sentences(path):
    root = ET.parse(path).getroot()
    for s in root.iter("sentence"):
        words = []
        for w in s.iter("word"):
            form = w.get("form") or ""
            postag = (w.get("postag") or "").ljust(9, "-")[:9]
            if not form or postag[0] in "u-" or w.get("artificial"):
                continue  # punctuation, gaps and ellipsis nodes
            lemma = re.sub(r"\d+$", "", w.get("lemma") or "")
            words.append((nfc(form), nfc(lemma), postag))
        if words:
            yield s.get("id"), words, tree(s)


def main(agldt_dir, gorman_dir, out_dir):
    docs = []
    for p in sorted(Path(agldt_dir).glob("*.xml")):
        if p.name.split(".")[0] in AGLDT_ATTIC:
            docs.append(("agldt:" + p.name, p))
    for p in sorted(Path(gorman_dir).glob("*.xml")):
        if GORMAN_ATTIC.match(p.name):
            docs.append(("gorman:" + p.name, p))

    seen = set()
    out = {"dev": [], "test": []}
    trees = {"dev": [], "test": []}
    dupes = 0
    for doc, path in docs:
        for sid, words, rows in sentences(path):
            text = " ".join(f for f, _, _ in words)
            key = hashlib.sha1(text.encode()).hexdigest()
            if key in seen:
                dupes += 1
                continue
            seen.add(key)
            split = "test" if int(key[:8], 16) % 5 == 0 else "dev"
            for form, lemma, postag in words:
                out[split].append(f"{doc}\t{sid}\t{form}\t{lemma}\t{postag}")
            block = [f"# {doc} {sid}"]
            for n, (form, lemma, postag, head, rel) in enumerate(rows, 1):
                block.append(f"{n}\t{form}\t{lemma}\t{postag}\t{head}\t{rel}")
            trees[split].append("\n".join(block))

    # Guard against the same passage under another tokenisation (Gorman's
    # Thucydides overlaps AGLDT's): drop sentences sharing 6 words in a row
    # with a test sentence.
    def runs(forms):
        forms = [unicodedata.normalize("NFD", f.lower()) for f in forms]
        forms = ["".join(c for c in f if not unicodedata.combining(c)) for f in forms]
        return {tuple(forms[i:i + 6]) for i in range(len(forms) - 5)}

    test_runs = set()
    for t in trees["test"]:
        test_runs |= runs([ln.split("\t")[1] for ln in t.split("\n")[1:]
                           if ln.split("\t")[3][0] not in "u-"])
    other, leaks = [], 0
    paths = [("agldt:" + p.name, p) for p in sorted(Path(agldt_dir).glob("*.xml"))
             if p.name.split(".")[0] in AGLDT_OTHER_PROSE]
    paths += [("gorman:" + p.name, p) for p in sorted(Path(gorman_dir).glob("*.xml"))
              if not GORMAN_ATTIC.match(p.name)]
    for doc, path in paths:
        for sid, words, rows in sentences(path):
            text = " ".join(f for f, _, _ in words)
            key = hashlib.sha1(text.encode()).hexdigest()
            if key in seen:
                continue
            seen.add(key)
            if runs([f for f, _, _ in words]) & test_runs:
                leaks += 1
                continue
            block = [f"# {doc} {sid}"]
            for n, (form, lemma, postag, head, rel) in enumerate(rows, 1):
                block.append(f"{n}\t{form}\t{lemma}\t{postag}\t{head}\t{rel}")
            other.append("\n".join(block))

    Path(out_dir).mkdir(parents=True, exist_ok=True)
    (Path(out_dir) / "other.conll").write_text("\n\n".join(other) + "\n")
    print(f"other (non-Attic prose, training only): {len(other)} sentences, "
          f"{leaks} dropped for overlap with test")
    for split, rows in out.items():
        (Path(out_dir) / f"attic.{split}.tsv").write_text("\n".join(rows) + "\n")
        print(f"{split}: {len(rows)} tokens")
        (Path(out_dir) / f"attic.{split}.conll").write_text("\n\n".join(trees[split]) + "\n")
    print(f"documents: {len(docs)}, duplicate sentences skipped: {dupes}")


if __name__ == "__main__":
    main(*sys.argv[1:4])
