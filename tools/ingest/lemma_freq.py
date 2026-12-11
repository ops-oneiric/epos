"""Lemma frequencies for English → Greek lexeme choice (E3): counts of each
lemma in the training trees (Attic dev split + non-Attic prose; never the
test split). Writes grammar/e2g/lemma-freq.tsv (lemma, count), lemmas seen
at least twice.

Usage: python3 -I tools/ingest/lemma_freq.py data/build/treebank grammar/e2g
"""

import collections
import sys
import unicodedata
from pathlib import Path


def main(tree_dir, out_dir):
    counts = collections.Counter()
    for name in ("attic.dev.conll", "other.conll"):
        for line in (Path(tree_dir) / name).read_text(encoding="utf-8").splitlines():
            cols = line.split("\t")
            if len(cols) >= 4 and not line.startswith("#") and cols[3][:1] not in "u-":
                counts[unicodedata.normalize("NFC", cols[2])] += 1
    rows = [f"{lemma}\t{n}" for lemma, n in counts.most_common() if n >= 2 and lemma]
    header = "# Lemma counts in the training treebanks (AGLDT CC BY-SA 3.0, Gorman CC BY-SA 4.0); built by tools/ingest/lemma_freq.py\n"
    (Path(out_dir) / "lemma-freq.tsv").write_text(header + "\n".join(rows) + "\n", encoding="utf-8")
    print(f"{len(rows)} lemmas")


if __name__ == "__main__":
    main(*sys.argv[1:3])
