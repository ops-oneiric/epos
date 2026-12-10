"""Write the M2 meaning review batch (eval/review/m2-batch-01.md).

Sections:
  1. 100 curated headline glosses (every tenth rank of grammar/meaning/glosses.tsv).
  2. 50 held-out compounds and derivatives: dev-treebank lemmas outside the
     curated 1,000, glossed by composition from their parts alone, beside
     LSJ's and Wiktionary's own glosses.
  3. 40 dev-treebank tokens rendered in English from their gold analysis.

Also prints an automatic agreement score for composition: the share of
composed glosses that share a content word with the reference glosses.
The reviewer's ✓/✗ is the real measure (PLAN §13, M2 exit criterion).

Usage: python3 -I tools/eval/meaning_batch.py REPO_ROOT
Needs core/target/release/epos-gloss (cargo build --release in core/).
"""

import collections
import os
import random
import re
import subprocess
import sys
import unicodedata

PREVERB_OPS = {"AROUND", "UP/AGAIN", "AGAINST/IN RETURN", "AWAY/BACK", "THROUGH/APART", "INTO", "OUT",
               "IN", "UPON/AGAINST", "DOWN/AGAINST", "AFTER/CHANGE", "BESIDE/PAST", "TOWARDS/BESIDES",
               "FORWARD/BEFORE", "WITH", "OVER/BEYOND", "UNDER/SECRETLY"}

BUCKETS = [
    ("preverb", 14, lambda d: d.split(" + ")[0] in PREVERB_OPS),
    ("privative", 5, lambda d: d.startswith(("NOT +", "WITHOUT +"))),
    ("εὐ-/δυσ-", 4, lambda d: d.startswith(("WELL +", "ILL +"))),
    ("agent", 4, lambda d: d.startswith("AGENT +")),
    ("action", 4, lambda d: d.startswith("ACTION +")),
    ("result", 3, lambda d: d.startswith("RESULT +")),
    ("quality", 4, lambda d: d.startswith("QUALITY +")),
    ("pertaining", 2, lambda d: d.startswith("PERTAINING +")),
    ("make", 2, lambda d: d.startswith("MAKE +")),
    ("be/act as", 2, lambda d: d.startswith("BE/ACT AS +")),
    ("diminutive", 1, lambda d: d.startswith("DIMINUTIVE +")),
    ("verbal adjective / place", 1, lambda d: d.startswith(("OBLIGATION +", "PLACE +", "PASSIVE +"))),
    ("compound", 4, lambda d: d.startswith("COMPOUND ")),
]

STOP = set("a an the of to for one who act thing be make not without office state little result in "
           "kind or and with by on at from is it as".split())


def load_equivalences(root):
    eq = {}
    path = os.path.join(root, "grammar/lexicon/lemma-equivalences.tsv")
    for line in open(path, encoding="utf-8"):
        if line.startswith("#") or "\t" not in line:
            continue
        a, b = line.rstrip("\n").split("\t")[:2]
        eq[fold(a)] = fold(b)
    return eq


def fold(s):
    s = "".join(c for c in unicodedata.normalize("NFD", s) if not unicodedata.combining(c))
    return s.lower().replace("ς", "σ")


def key(lemma, equiv):
    k = fold(plain(lemma))
    return equiv.get(k, k)


def plain(s):
    return unicodedata.normalize("NFC", s).rstrip("0123456789")


def words(s):
    return {w[:5] for w in re.findall(r"[a-z]+", s.lower()) if w not in STOP and len(w) > 2}


def agrees(composed, refs):
    return bool(words(composed) & words(refs))


def run(binary, args, lines):
    p = subprocess.run([binary, *args], input="\n".join(lines) + "\n", capture_output=True,
                       text=True, check=True)
    return [l.split("\t") for l in p.stdout.splitlines()]


def table(head, rows):
    out = ["| " + " | ".join(head) + " |", "|" + "|".join(" --- " for _ in head) + "|"]
    for r in rows:
        out.append("| " + " | ".join(c.replace("|", "\\|") for c in r) + " |")
    return "\n".join(out)


def main(root):
    binary = os.path.join(root, "core/target/release/epos-gloss")
    gloss_rows = [l.rstrip("\n").split("\t") for l in open(os.path.join(root, "grammar/meaning/glosses.tsv"), encoding="utf-8")
                  if not l.startswith("#")][1:]
    curated = {r[0] for r in gloss_rows}

    freq = collections.Counter()
    pos = {}
    tokens = []
    with open(os.path.join(root, "data/build/treebank/attic.dev.tsv"), encoding="utf-8") as f:
        for line in f:
            _, _, form, lemma, tag = line.rstrip("\n").split("\t")
            lemma = plain(lemma)
            freq[lemma] += 1
            pos.setdefault(lemma, tag[0])
            tokens.append((form, lemma, tag))

    # 2. composition on held-out lemmas.
    cands = [l for l, _ in freq.most_common()
             if l and l not in curated and pos[l] in "nva" and not l[0].isupper()]
    composed = [r for r in run(binary, ["--compose"], cands) if len(r) >= 5 and r[1]]
    with_ref = [r for r in composed if r[3] or r[4]]
    agree_all = sum(agrees(r[1], r[3] + " " + r[4]) for r in with_ref)
    chosen = []
    taken = set()
    for name, quota, test in BUCKETS:
        n = 0
        for r in with_ref:
            if n == quota:
                break
            if r[0] in taken or not test(r[2]):
                continue
            chosen.append((name, r))
            taken.add(r[0])
            n += 1
    agree_50 = sum(agrees(r[1], r[3] + " " + r[4]) for _, r in chosen)

    # 3. realisation of treebank tokens by gold analysis.
    rng = random.Random(7)
    sample = []
    seen_tags = set()
    for form, lemma, tag in rng.sample(tokens, 6000):
        if lemma not in curated or tag[0] not in "vnap" or (tag[0], tag[3:6]) in seen_tags:
            continue
        seen_tags.add((tag[0], tag[3:6]))
        sample.append((form, lemma, tag))
        if len(sample) == 40:
            break
    analyses = collections.defaultdict(list)
    for r in run(binary, [], [s[0] for s in sample]):
        if len(r) >= 5:
            analyses[r[0]].append(r)
    equiv = load_equivalences(root)

    def same_lemma(a, b):
        return key(a, equiv) == key(b, equiv)

    def agrees_tag(a, g):
        for i, (x, y) in enumerate(zip(a, g)):
            if y in "-_" or x == y:
                continue
            if i == 0 and {x, y} <= set("anp"):
                continue
            if i in (1, 6) and x == "-" and a[0] == "p":
                continue
            if i == 5 and {x, y} in ({"e", "m"}, {"e", "p"}):
                continue
            return False
        return True

    real_rows = []
    for form, lemma, tag in sample:
        same = [r for r in analyses.get(form, []) if same_lemma(r[1].split(" ")[0], lemma)]
        match = [r for r in same if agrees_tag(r[4], tag)]
        if match:
            real_rows.append(["", form, match[0][1], match[0][2]])
        elif same:
            real_rows.append(["", form, same[0][1] + f" (treebank: {tag})", same[0][2]])
        else:
            real_rows.append(["", form, f"{lemma} {tag}", "(not analysed)"])

    out = [
        "# Review batch M2-01: meanings",
        "",
        "Generated by `tools/eval/meaning_batch.py`. Mark each row ✓ (acceptable),",
        "✗ (wrong: write a better gloss) or ? (unsure), as in M1-01.",
        "",
        "## 1. Headline glosses: every tenth of the 1,000 most frequent lemmas",
        "",
        "The headline is what a learner sees first; alternatives and frames follow.",
        "Glosses are English base forms (verbs: bare infinitive).",
        "",
        table(["", "rank", "lemma", "headline", "alternatives", "frames"],
              [["", r[6], r[0], r[2], r[3], r[4]] for r in gloss_rows if int(r[6]) % 10 == 5]),
        "",
        "## 2. Composition on 50 held-out compounds and derivatives",
        "",
        "Each lemma is outside the curated 1,000 and is glossed only from its parts",
        "(its own dictionary entry is withheld). LSJ and Wiktionary are shown for",
        "comparison. ✓ means a learner would be helped, not misled, by the composed gloss.",
        "",
        f"Automatic check (shares a content word with LSJ or Wiktionary): {agree_50}/{len(chosen)} here; "
        f"{agree_all}/{len(with_ref)} ({100 * agree_all / max(1, len(with_ref)):.0f}%) over all "
        f"{len(with_ref)} composable held-out dev lemmas ({len(composed)} composed of {len(cands)}).",
        "",
        table(["", "type", "lemma", "composed", "derivation", "LSJ", "Wiktionary"],
              [["", name, r[0], r[1], r[2], r[4], r[3]] for name, r in chosen]),
        "",
        "## 3. English realisation of treebank tokens",
        "",
        "The analysis matching the treebank's gold tag, rendered by the feature →",
        "English tables (PLAN §8.5). Alternatives are separated by `|`.",
        "",
        table(["", "form", "analysis", "English"], real_rows),
        "",
    ]
    path = os.path.join(root, "eval/review/m2-batch-01.md")
    with open(path, "w", encoding="utf-8") as f:
        f.write("\n".join(out))
    print(f"wrote {path}")
    print(f"composition agreement: {agree_50}/{len(chosen)} chosen, {agree_all}/{len(with_ref)} all")


if __name__ == "__main__":
    main(sys.argv[1])
