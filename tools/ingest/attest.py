#!/usr/bin/env python3
"""Choose which LSJ headwords the lexicon supplement carries, by corpus
attestation (ADR-002, "lexicon gaps").

    python3 tools/ingest/lsj.py <lsj dir> . data/build/lsj-all.jsonl
    python3 tools/ingest/supplement.py . data/build/lsj-all.jsonl
    epos-morph compile data/build/wide.bin       # every derivable headword
    python3 tools/ingest/supplement.py .          # (without attested.txt)
    epos-morph compile data/build/base.bin       # treebank lemmas only
    python3 tools/ingest/attest.py . data/build/corpus-types.tsv \\
        data/build/base.bin data/build/wide.bin [min tokens, default 10]

Every headword the supplement can derive (compound and denominative
verbs, nouns, adjectives) is generated into wide.bin. The corpus
(data/build/corpus-types.tsv: word types of PerseusDL canonical-greekLit,
CC BY-SA 4.0, with every work of the held-out treebank test split left
out) is analysed with both stores; a headword is kept when it accounts for
at least `min tokens` running words that the base store cannot read, and
its forms look like a paradigm (see `plausible`).
Writes grammar/lexicon/supplement/attested.txt, which lsj.py and
supplement.py then read.
"""
import collections
import os
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from compounds import fold  # noqa: E402
from supplement import plain  # noqa: E402

# Endings only a verb has. A derived verb whose corpus forms are all nominal
# (υἱόω "read" from υἱούς, υἱοῖς) is a false friend of a noun, not a verb.
VERBAL = ("ειν", "σαι", "σθαι", "ται", "ντο", "ετο", "ατο", "ομεν", "ετε", "ουσι", "ουσιν",
          "ησε", "ησεν", "ωσε", "ωσεν", "ασε", "ασεν", "ευσε", "ευσεν", "ηκε", "ηκεν", "ισε",
          "ισεν", "ουμαι", "ομαι", "ηθη", "θησαν", "ουν", "ειτο", "ουντο", "ωντο", "ατε", "ητε",
          "σας", "σαντος", "σαντες", "θεις", "θεντες")


def plausible(lemma, attesting):
    """attesting: [(tokens, word type)]. At least three word types, none
    with more than 60% of the tokens (one odd form is no paradigm), and a
    verbal ending among a verb's."""
    if not fold(lemma).isalpha() or len(attesting) < 3:
        return False
    total = sum(n for n, _ in attesting)
    if max(n for n, _ in attesting) > 0.6 * total:
        return False
    if lemma.endswith(("ω", "μαι", "μι")):
        return any(fold(w).endswith(VERBAL) for _, w in attesting)
    return True


def analyses(binary, store, words):
    env = dict(os.environ, EPOS_MORPH=store)
    out = subprocess.run([binary, "batch"], input="\n".join(words), capture_output=True,
                         text=True, check=True, env=env).stdout
    an = collections.defaultdict(set)
    for line in out.splitlines():
        w, lemma, *_ = line.split("\t")
        if lemma != "-":
            an[w].add(plain(lemma))
    return an


def main(root, corpus, base, wide, min_tokens=3):
    binary = os.path.join(root, "core/target/release/epos-morph")
    counts = {}
    with open(corpus, encoding="utf-8") as f:
        for line in f:
            w, n = line.rstrip("\n").split("\t")
            counts[w] = int(n)
    words = sorted(counts)
    old = analyses(binary, base, words)
    new = analyses(binary, wide, [w for w in words if w not in old])
    attesting = collections.defaultdict(list)
    for w, lemmas in new.items():
        for lemma in lemmas:
            attesting[lemma].append((counts[w] / len(lemmas), w))
    gain = {l: sum(n for n, _ in a) for l, a in attesting.items()}
    keep = sorted(l for l, n in gain.items() if n >= min_tokens and plausible(l, attesting[l]))
    kept = set(keep)
    total = sum(counts.values())
    covered = sum(n for w, n in counts.items() if w in old)
    added = sum(counts[w] for w, ls in new.items() if ls & kept)
    path = os.path.join(root, "grammar/lexicon/supplement/attested.txt")
    with open(path, "w", encoding="utf-8") as f:
        f.write(f"# LSJ headwords attested >= {min_tokens} times in the corpus where the base "
                "lexicon has no reading; built by tools/ingest/attest.py\n")
        f.write("\n".join(keep) + "\n")
    print(f"corpus {total} tokens: base reads {100 * covered / total:.2f}%, "
          f"+{100 * added / total:.2f}% from {len(keep)} headwords → {path}")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4],
         int(sys.argv[5]) if len(sys.argv) > 5 else 10)
