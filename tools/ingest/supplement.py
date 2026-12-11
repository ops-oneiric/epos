#!/usr/bin/env python3
"""Fill lexicon gaps from LSJ for lemmas the Wiktionary lexicon lacks
(ADR-002, "lexicon gaps"; ADR-008).

    python3 tools/ingest/supplement.py .

Which lemmas: those the training treebanks use (data/build/treebank:
attic.dev.tsv and the non-Attic other.conll, never the test split), plus
the LSJ headwords listed in grammar/lexicon/supplement/attested.txt (chosen
by corpus attestation, tools/ingest/attest.py). With a second argument,
an all-of-LSJ file, every derivable headword is a candidate (attest.py's
first step).

Writes grammar/lexicon/supplement/{verbs,nouns,adjectives,other}.jsonl in
the format of grammar/lexicon/wikt:
  - compound verbs as preverbs + a Wiktionary simplex (ἐξελέγχω = ἐκ +
    ἐλέγχω), expanded by the lexicon loader; a compound Wiktionary has
    gets the tense classes its entry lacks;
  - regular derived verbs in -έω -άω -όω -εύω -ίζω -άζω (denominal.py);
  - unaugmented aorist stems Wiktionary lost (ἀπολογήσασθαι);
  - nouns with LSJ's genitive and article, or the treebank's own gold
    genitive and gender, or the regular ending (-ία, -ία̅ς);
  - adjectives with LSJ's endings (-α, -ον);
  - uninflected words whose treebank form equals the lemma.
"""
import collections
import json
import os
import sys
import unicodedata

import compounds
import denominal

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


def treebank_lemmas(root):
    for lemma, pos, form, _ in treebank_tokens(root):
        yield lemma, pos, form


def treebank_tokens(root):
    """(lemma, gold part of speech, form) of the training treebanks: the
    Attic dev split and the non-Attic set. Never the test split."""
    if not os.environ.get("EPOS_SUPPLEMENT_NO_DEV"):  # generalisation check
        with open(os.path.join(root, "data/build/treebank/attic.dev.tsv"), encoding="utf-8") as f:
            for line in f:
                _, _, form, lemma, tag = line.rstrip("\n").split("\t")
                yield plain(lemma.rstrip("0123456789")), tag[:1], form, tag
    other = os.path.join(root, "data/build/treebank/other.conll")
    if os.path.exists(other):
        with open(other, encoding="utf-8") as f:
            for line in f:
                c = line.rstrip("\n").split("\t")
                if len(c) > 4 and not line.startswith("#"):
                    yield plain(c[2].rstrip("0123456789")), c[3][:1], c[1], c[3]


def compound_verbs(root, verbs, lsj, out, extra=()):
    """Compound verbs the treebanks use, built on a simplex we have. A
    compound Wiktionary already lists gets the tenses its entry lacks
    (παραδίδωμι has no imperfect and no -κα aorist there)."""
    by_lemma = {plain(v["lemma"]): v for v in verbs}
    simplex = collections.defaultdict(list)
    for v in verbs:
        if v["conj"]:
            simplex[compounds.fold(v["lemma"])].append(plain(v["lemma"]))
    wanted = {l for l, pos, _ in treebank_lemmas(root) if pos == "v"}
    wanted |= {l for l in extra if l.endswith(("ω", "μαι", "μι")) and not lsj[l]["gen"]}
    n = 0
    for lemma in sorted(wanted):
        if not lemma.endswith(("ω", "μαι", "μι")):
            continue
        d = compounds.decompose(lemma, simplex)
        if not d or lemma in d[1]:
            conj = None if lemma in by_lemma else denominal.derive(lemma)
            if conj and lemma in lsj:
                entry = lsj[lemma]
                gloss = next((s["tr"][0] for s in entry["senses"] if s["tr"]), "")
                out.write(json.dumps({"lemma": lemma, "head": lemma, "conj": conj, "tables": [],
                                      "gloss": gloss, "src": "lsj-derived"}, ensure_ascii=False) + "\n")
                n += 1
            continue
        pres, simps = d[0], sorted(set(d[1]))
        have = by_lemma.get(lemma)
        rec = {"lemma": lemma, "head": lemma, "of": [by_lemma[x]["lemma"] for x in simps],
               "preverbs": pres}
        if have and not have["tables"]:
            # Only the tense classes the Wiktionary entry lacks. (An entry
            # with tables is generated from its tables alone, so it gets
            # everything.)
            classes = {c["class"] for c in have["conj"]}
            missing = sorted({c["class"] for x in simps for c in by_lemma[x]["conj"]} - classes)
            if not missing:
                continue
            rec["only"] = missing
        elif not have and lemma not in lsj:
            continue
        entry = lsj.get(lemma)
        rec["gloss"] = next((s["tr"][0] for s in entry["senses"] if s["tr"]), "") if entry else ""
        rec["src"] = "lsj+" + "+".join(simps)
        out.write(json.dumps(rec, ensure_ascii=False) + "\n")
        n += 1
    return n


GENDER = {"m": "masculine", "f": "feminine", "n": "neuter"}


def guess_genitive(lemma):
    """Genitive singular and gender from the nominative's ending, for the
    regular types (Smyth §§214–227, 252–258)."""
    f = compounds.fold(lemma)
    if f.endswith("μα"):
        return lemma + "τος", "neuter"
    if f.endswith(("ια", "ρα", "εα")):
        return lemma + "ς", "feminine"
    if f.endswith("α"):
        return lemma[:-1] + "ης", "feminine"
    if f.endswith("η"):
        return lemma + "ς", "feminine"
    if f.endswith("της") or (f.endswith("ας") and lemma[:1].isupper()):
        return lemma[:-2] + "ου", "masculine"
    if f.endswith("ος"):
        return lemma[:-2] + "ου", "masculine"
    if f.endswith("ον"):
        return lemma[:-2] + "ου", "neuter"
    if f.endswith("σις"):
        return lemma[:-2] + "εως", "feminine"
    if f.endswith("ευσ"):
        return lemma[:-3] + "έως", "masculine"
    return None, None


def treebank_nouns(root, known, lsj, out):
    """Common nouns and names the training treebanks use and the lexicon
    lacks. The genitive and gender come from the treebank's own gold
    genitive singular when it has one, else from the nominative's ending."""
    gens = collections.defaultdict(collections.Counter)
    genders = collections.defaultdict(collections.Counter)
    seen = collections.Counter()
    for lemma, pos, form, tag in treebank_tokens(root):
        if pos != "n" or lemma in known:
            continue
        seen[lemma] += 1
        if len(tag) > 7 and tag[2] == "s" and tag[7] == "g":
            gens[lemma][form] += 1
        if len(tag) > 6 and tag[6] in GENDER:
            genders[lemma][tag[6]] += 1
    n = 0
    for lemma in sorted(seen):
        f = compounds.fold(lemma)
        if not f.isalpha() or len(f) < 3 or not (lemma in lsj or lemma[:1].isupper()):
            continue
        nom = lemma
        if f.endswith("οι"):  # plural names: Κελτοί, Λοκροί
            nom = lemma[:-2] + "ος"
        guess, gender = guess_genitive(nom)
        gen = gens[lemma].most_common(1)[0][0] if gens[lemma] else guess
        if genders[lemma]:
            gender = GENDER[genders[lemma].most_common(1)[0][0]]
        if not gen or not gender or compounds.fold(gen)[:2] != f[:2]:
            continue
        entry = lsj.get(lemma)
        gloss = next((s["tr"][0] for s in entry["senses"] if s["tr"]), "") if entry else ""
        out.write(json.dumps({"lemma": lemma, "head": lemma, "proper": lemma[:1].isupper(),
                              "decl": [{"1": nom, "2": gen}], "gen": None, "genders": [gender],
                              "tables": [], "gloss": gloss, "src": "treebank"}, ensure_ascii=False) + "\n")
        n += 1
    return n


def unaugmented_aorists(verbs, out):
    """Wiktionary sometimes gives a compound's augmented aorist stem twice,
    in place of the unaugmented one (ἀπολογέομαι: ἀπελογησ, ἀπελογησ),
    so the infinitive and participle are missing. Take the unaugmented
    stem from the future, which has the same tense suffix: ἀπολογησ."""
    n = 0
    for v in verbs:
        futs = [s for c in v["conj"] if c["class"].startswith("fut") for s in c["stems"]]
        conj = []
        for c in v["conj"]:
            st = c["stems"]
            if not c["class"].startswith("aor") or len(st) < 2 or st[0] != st[1]:
                continue
            fixed = list(st)
            for i in range(0, len(st) - 1, 2):
                a = compounds.fold(st[i])
                for f in futs:
                    ff = compounds.fold(f)
                    if ff != a and ff[-3:] == a[-3:] and abs(len(ff) - len(a)) <= 1 and ff[:2] == a[:2]:
                        fixed[i + 1] = f
                        break
            if fixed != st:
                conj.append({"class": c["class"], "stems": fixed, "overrides": c["overrides"]})
        if conj:
            out.write(json.dumps({"lemma": v["lemma"], "head": v["head"], "conj": conj, "tables": [],
                                  "gloss": v["gloss"], "src": "wiktionary-fixed"}, ensure_ascii=False) + "\n")
            n += 1
    return n


ADJ_ITYPES = ("ον", "ές", "όν", "ή, όν", "ά, όν", "α, ον", "η, ον", "ά, όν")


def lsj_pos(entry):
    """n / a for an LSJ headword outside the treebanks, from its article
    and inflection hint; None when unclear."""
    lemma, itype = entry["lemma"], entry["itype"].strip(" ,")
    if entry["gen"] in ARTICLE and lemma[:1].islower():
        return "n"
    if not entry["gen"] and itype and fold(lemma).endswith(("ος", "ης", "ων", "υς")):
        if itype.split(",")[0].strip() in ("ον", "ές", "ά", "ή", "α", "η", "ον"):
            return "a"
    return None


def main(root, wide=None):
    known = set()
    verbs = []
    for name in ("verbs", "nouns", "adjectives", "other", "listed"):
        with open(os.path.join(root, "grammar/lexicon/wikt", f"{name}.jsonl"), encoding="utf-8") as f:
            for line in f:
                r = json.loads(line)
                known.add(plain(r["lemma"]))
                if name == "verbs":
                    verbs.append(r)
    lsj = {}
    for path in [os.path.join(root, "grammar/lexicon/lsj/senses.jsonl")] + ([wide] if wide else []):
        with open(path, encoding="utf-8") as f:
            for line in f:
                r = json.loads(line)
                lsj.setdefault(r["lemma"], r)
    # Lemmas beyond the treebanks: every LSJ headword (the candidates of
    # the attestation pass, tools/ingest/attest.py) or the ones it chose.
    extra = set()
    if wide:
        extra = set(lsj)
    else:
        attested = os.path.join(root, "grammar/lexicon/supplement/attested.txt")
        if os.path.exists(attested):
            with open(attested, encoding="utf-8") as f:
                extra = {l.strip() for l in f if l.strip() and not l.startswith("#")} & set(lsj)
    pos_of = collections.defaultdict(collections.Counter)
    same_form = collections.Counter()
    with open(os.path.join(root, "data/build/treebank/attic.dev.tsv"), encoding="utf-8") as f:
        for line in f:
            _, _, form, lemma, tag = line.rstrip("\n").split("\t")
            lemma = plain(lemma.rstrip("0123456789"))
            pos_of[lemma][tag[0]] += 1
            if fold(form) == fold(lemma):
                same_form[lemma] += 1
    for lemma in extra:
        if lemma not in pos_of and lemma not in known:
            pos = lsj_pos(lsj[lemma])
            if pos:
                pos_of[lemma][pos] += 1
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
        elif pos == "n" and entry["gen"] in ARTICLE and (itype or guess_genitive(lemma)[0]):
            gen_end = full_genitive(lemma, itype.split(",")[0].strip()) if itype else guess_genitive(lemma)[0]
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
    with open(os.path.join(root, "grammar/lexicon/supplement/verbs.jsonl"), "w", encoding="utf-8") as f:
        counts["verbs"] = compound_verbs(root, verbs, lsj, f, extra)
        counts["aorists"] = unaugmented_aorists(verbs, f)
    for f in out.values():
        f.close()
    for name in ("nouns", "adjectives", "other"):
        with open(os.path.join(root, f"grammar/lexicon/supplement/{name}.jsonl"), encoding="utf-8") as f:
            for line in f:
                known.add(plain(json.loads(line)["lemma"]))
    with open(os.path.join(root, "grammar/lexicon/supplement/nouns.jsonl"), "a", encoding="utf-8") as f:
        counts["treebank nouns"] = treebank_nouns(root, known, lsj, f)
    print(dict(counts))


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2] if len(sys.argv) > 2 else None)
