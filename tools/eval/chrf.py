"""chrF (Popović 2015) for the Greek → English baseline (PLAN §12.1).

Character n-grams of order 1–6, whitespace removed, recall weighted
β = 2, statistics summed over the corpus (as in sacreBLEU's chrF).

Usage:
  python3 -I tools/eval/chrf.py REFERENCES.tsv HYPOTHESES.tsv
Both files: id <tab> text. REFERENCES may have Greek in column 2 and the
English reference in column 3 (data/build/parallel/attic.tsv).
"""

import collections
import sys

N = 6
BETA = 2.0


def ngrams(s, n):
    s = "".join(s.split())
    return collections.Counter(s[i:i + n] for i in range(len(s) - n + 1))


def stats(hyp, ref):
    out = []
    for n in range(1, N + 1):
        h, r = ngrams(hyp, n), ngrams(ref, n)
        out.append((sum((h & r).values()), sum(h.values()), sum(r.values())))
    return out


def chrf(pairs):
    tot = [[0, 0, 0] for _ in range(N)]
    for hyp, ref in pairs:
        for i, (m, h, r) in enumerate(stats(hyp, ref)):
            tot[i][0] += m
            tot[i][1] += h
            tot[i][2] += r
    precs = [m / h if h else 0.0 for m, h, _ in tot]
    recs = [m / r if r else 0.0 for m, _, r in tot]
    p, r = sum(precs) / N, sum(recs) / N
    if p + r == 0:
        return 0.0
    b2 = BETA * BETA
    return 100 * (1 + b2) * p * r / (b2 * p + r)


def read(path, col):
    out = {}
    for line in open(path, encoding="utf-8"):
        c = line.rstrip("\n").split("\t")
        if len(c) > col:
            out[c[0]] = c[col]
    return out


def main(refs_path, hyps_path):
    first = open(refs_path, encoding="utf-8").readline().split("\t")
    refs = read(refs_path, 2 if len(first) >= 3 else 1)
    hyps = read(hyps_path, 1)
    pairs = [(hyps.get(k, ""), refs[k]) for k in refs]
    missing = sum(1 for k in refs if k not in hyps)
    print(f"chrF {chrf(pairs):.2f} over {len(pairs)} segments ({missing} without output)")


if __name__ == "__main__":
    main(*sys.argv[1:3])
