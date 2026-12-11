"""Ingest Ancient Greek Wiktionary data (kaikki.org Wiktextract JSONL).

Produces, for the Attic dialect:

  grammar/lexicon/wikt/verbs.jsonl      lemma + conjugation classes and stems
  grammar/lexicon/wikt/nouns.jsonl      lemma + nominative/genitive/gender
  grammar/lexicon/wikt/adjectives.jsonl lemma + declension template arguments
  grammar/lexicon/wikt/other.jsonl      adverbs, prepositions, particles, ...
  grammar/lexicon/wikt/listed.jsonl     closed-class paradigms (pronouns,
                                        article, numerals) as listed forms
  data/build/oracle/forms.tsv           every Attic table form, for checking
                                        the rule-based generator (not shipped)

The lexicon files are derived from Wiktionary (CC BY-SA 4.0) and keep a
`src` field for provenance. Vowel-length marks (macron/breve) are kept in
stems and head forms because the accent rules need vowel quantity; `lemma`
is the plain NFC headword without them.

Usage: python3 -I tools/ingest/kaikki.py RAW_JSONL REPO_ROOT
"""

import json
import tomllib
import sys
import unicodedata
from collections import Counter
from pathlib import Path

DIALECT_PREFIXES = (
    "Epic", "Ionic", "Koine", "Doric", "Aeolic", "Laconian", "Boeotian",
    "Arcadocypriot", "Homeric", "Locrian", "Lyric", "poetic", "Lesbian", "Cretan", "Elean", "Thessalian",
)
# Errors in Wiktionary's conjugation tables: (lemma, cell) -> correct form.
# ἔφην is only first person; the third person is ἔφη, with no movable ν.
CORRECTIONS = {
    ("φημί", "AI3S"): "ἔφη",
}
# Table cells to drop: (lemma, form, a tag the wrong cell carries).
DROP_CELLS = {
    ("φημί", "ἔφην", "third-person"),
}

OTHER_POS = {"adv", "prep", "conj", "particle", "intj", "postp"}
LISTED_POS = {"pron", "det", "article", "num"}


def nfc(s):
    return unicodedata.normalize("NFC", s)


def plain(s):
    """Strip vowel-length marks (macron U+0304, breve U+0306)."""
    d = unicodedata.normalize("NFD", s)
    return nfc("".join(c for c in d if c not in "̄̆"))


def is_attic(args):
    return args.get("dial") in (None, "att")


def gloss(e):
    for s in e.get("senses", []):
        for g in s.get("glosses", []):
            if "form of" in g or "inflection of" in g:
                continue
            return g[:120]
    return ""


def canonical(e):
    for f in e.get("forms", []):
        if "canonical" in f.get("tags", []):
            return nfc(f["form"])
    return nfc(e["word"])


def table_forms(e):
    """Yield (header, form, tags) for Attic inflection-table cells."""
    header = ""
    headers = set()
    rows = []
    for f in e.get("forms", []):
        tags = f.get("tags", [])
        if f.get("source") not in ("declension", "conjugation", "inflection"):
            continue
        if "table-tags" in tags:
            header = f["form"]
            headers.add(header)
            continue
        if "inflection-template" in tags or "class" in tags:
            continue
        if header.startswith(DIALECT_PREFIXES):
            continue
        form = nfc(f["form"])
        if form in ("-", "—") or not form.strip():
            continue
        rows.append((header, form, tags))
    # Contract verbs show the uncontracted (non-Attic) table as plain
    # "present"; keep only the contracted one when both exist.
    contracted = {h.removeprefix("contracted ") for h in headers if h.startswith("contracted ")}
    for header, form, tags in rows:
        if header in contracted:
            continue
        yield header, form, tags


def fold(s):
    d = unicodedata.normalize("NFD", s)
    return "".join(c for c in d if not unicodedata.combining(c)).lower().replace("ς", "σ")


def supported_verb_classes(root):
    with open(root / "grammar/paradigms/verbs.toml", "rb") as f:
        return set(tomllib.load(f)["class"])


# (nominative ending, genitive ending) pairs the noun rules decline; mirrors
# plan_noun in core/epos-morph/src/generate.rs. Other nouns keep their
# Wiktionary table as a listed paradigm.
NOUN_PAIRS = [
    ("ευσ", "εωσ"), ("ισ", "εωσ"), ("υσ", "εωσ"), ("οσ", "ουσ"), ("ησ", "ουσ"),
    ("οσ", "ου"), ("ον", "ου"), ("ησ", "ου"), ("ασ", "ου"),
    ("η", "ησ"), ("α", "ησ"), ("α", "ασ"), ("αι", "ων"), ("οι", "ων"),
]


def noun_supported(decl, gen):
    for d in decl or [{}]:
        if d.get("1") == "irreg":
            continue
        nom, g = fold(d.get("1", "")), fold(d.get("2", "") or gen or "")
        if not nom or not g:
            continue
        # ναῦς, γραῦς, βοῦς: the -υς is part of a diphthong stem
        if nom.endswith("υσ") and nom[-3:-2] in ("α", "ο", "ε"):
            continue
        if any(nom.endswith(a) and g.endswith(b) for a, b in NOUN_PAIRS):
            return True
        # consonant stem: full genitive in -ος sharing the first letters
        if g.endswith("οσ") and len(g) + 1 >= len(nom) and nom[:2] == g[:2]:
            return True
    return False


# (masculine, feminine/neuter argument) endings the adjective rules decline;
# mirrors plan_adjective in core/epos-morph/src/generate.rs.
ADJ_PAIRS = [("οσ", "η"), ("οσ", "α"), ("οσ", "ον"), ("ησ", "εσ"), ("ησ", ""),
             ("ων", "ον"), ("υσ", "εια")]


def adjective_supported(decl, heads, head):
    for d in decl:
        if "2" in d:
            m, f = fold(d.get("1", "")), fold(d["2"])
        else:
            m, f = fold(head), fold(d.get("1", ""))
        if m and any(m.endswith(a) and f.endswith(b) for a, b in ADJ_PAIRS):
            return True
    return not decl and bool(heads)


def main(raw, root):
    root = Path(root)
    verb_classes = supported_verb_classes(root)
    lexdir = root / "grammar/lexicon/wikt"
    oracle_dir = root / "data/build/oracle"
    lexdir.mkdir(parents=True, exist_ok=True)
    oracle_dir.mkdir(parents=True, exist_ok=True)
    out = {n: open(lexdir / f"{n}.jsonl", "w") for n in ("verbs", "nouns", "adjectives", "other", "listed")}
    oracle = open(oracle_dir / "forms.tsv", "w")
    counts = Counter()

    def emit(kind, obj):
        out[kind].write(json.dumps(obj, ensure_ascii=False) + "\n")
        counts[kind] += 1

    with open(raw) as f:
        for line in f:
            e = json.loads(line)
            pos = e.get("pos")
            word = nfc(e["word"])
            head = canonical(e)
            lemma = plain(head) if plain(head) == word else word
            tpls = [t for t in e.get("inflection_templates", []) if is_attic(t["args"])]
            src = "wiktionary"

            senses = e.get("senses", [])
            form_only = senses and all(sn.get("form_of") or "form-of" in sn.get("tags", [])
                                       for sn in senses)
            if form_only and pos != "verb":
                # "nominative plural of οὗτος": generated from the lemma.
                for header, form, tags in table_forms(e):
                    pass
                continue

            if pos == "verb":
                conj = [
                    {"class": t["args"].get("1", ""),
                     "stems": [nfc(t["args"][k]) for k in "2345" if t["args"].get(k)],
                     "overrides": {k: CORRECTIONS.get((lemma, k), nfc(v))
                                   for k, v in t["args"].items()
                                   if k not in ("1", "2", "3", "4", "5", "dial")}}
                    for t in tpls if t["name"] == "grc-conj"
                ]
                # Classes without rules yet (-μι, irregular): keep the
                # Attic table as a listed paradigm.
                ruled = conj and all(c["class"].removesuffix("-mono") in verb_classes for c in conj)
                tables = [] if ruled else [
                    list(c) for c in table_forms(e)
                    if "declension" not in c[0] and "poetic" not in c[0]
                    and c[0] != "no-table-tags"
                    and not any((lemma, c[1], t) in DROP_CELLS for t in c[2])]
                if conj or tables:
                    emit("verbs", {"lemma": lemma, "head": head, "conj": conj, "tables": tables,
                                   "gloss": gloss(e), "src": src})

            elif pos in ("noun", "name"):
                decl = [t["args"] for t in tpls if t["name"] == "grc-decl"]
                gen = next((nfc(x["form"]) for x in e.get("forms", [])
                            if x.get("tags") == ["genitive"] and not x.get("source")), None)
                genders = sorted({g for x in e.get("forms", []) if "canonical" in x.get("tags", [])
                                  for g in ("masculine", "feminine", "neuter") if g in x["tags"]})
                tables = [] if noun_supported(decl, gen) else [list(c) for c in table_forms(e)]
                if decl or gen or tables:
                    emit("nouns", {"lemma": lemma, "head": head, "proper": pos == "name",
                                   "decl": [{k: nfc(v) for k, v in d.items()} for d in decl],
                                   "gen": gen, "genders": genders, "tables": tables,
                                   "gloss": gloss(e), "src": src})

            elif pos == "adj":
                decl = [{k: nfc(v) for k, v in t["args"].items()} for t in tpls
                        if t["name"] in ("grc-adecl", "grc-decl")]
                heads = [{"name": h["name"], "args": {k: nfc(v) for k, v in h.get("args", {}).items()}}
                         for h in e.get("head_templates", []) if h["name"].startswith("grc-adj")]
                tables = [] if adjective_supported(decl, heads, head) else [
                    list(c) for c in table_forms(e)]
                if decl or heads:
                    emit("adjectives", {"lemma": lemma, "head": head, "decl": decl,
                                        "heads": heads, "tables": tables,
                                        "gloss": gloss(e), "src": src})

            elif pos in OTHER_POS:
                emit("other", {"lemma": lemma, "head": head, "pos": pos, "gloss": gloss(e), "src": src})

            if pos in LISTED_POS:
                cells = [(form, tags) for _, form, tags in table_forms(e)]
                if cells:
                    for form, tags in cells:
                        emit("listed", {"lemma": lemma, "pos": pos, "form": form,
                                        "tags": tags, "gloss": gloss(e), "src": src})
                else:
                    emit("other", {"lemma": lemma, "head": head, "pos": pos, "gloss": gloss(e), "src": src})

            for header, form, tags in table_forms(e):
                oracle.write(f"{lemma}\t{pos}\t{header}\t{form}\t{','.join(sorted(tags))}\n")
                counts["oracle"] += 1

    for fh in list(out.values()) + [oracle]:
        fh.close()
    for k, v in sorted(counts.items()):
        print(f"{k:12} {v}")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
