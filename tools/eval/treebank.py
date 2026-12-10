"""Extract Attic-prose tokens from the AGLDT and Gorman treebanks.

Writes data/build/treebank/attic.{dev,test}.tsv with columns
    doc  sentence  form  lemma  postag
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
GORMAN_ATTIC = re.compile(
    r"^(xen|xenophon|dem|demosthenes|lysias|aeschines|antiphon|andocides|isaeus|isocrates|plato)[ _.\d]",
    re.IGNORECASE,
)


def nfc(s):
    return unicodedata.normalize("NFC", s)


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
            yield s.get("id"), words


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
    dupes = 0
    for doc, path in docs:
        for sid, words in sentences(path):
            text = " ".join(f for f, _, _ in words)
            key = hashlib.sha1(text.encode()).hexdigest()
            if key in seen:
                dupes += 1
                continue
            seen.add(key)
            split = "test" if int(key[:8], 16) % 5 == 0 else "dev"
            for form, lemma, postag in words:
                out[split].append(f"{doc}\t{sid}\t{form}\t{lemma}\t{postag}")

    Path(out_dir).mkdir(parents=True, exist_ok=True)
    for split, rows in out.items():
        (Path(out_dir) / f"attic.{split}.tsv").write_text("\n".join(rows) + "\n")
        print(f"{split}: {len(rows)} tokens")
    print(f"documents: {len(docs)}, duplicate sentences skipped: {dupes}")


if __name__ == "__main__":
    main(*sys.argv[1:4])
