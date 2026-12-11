"""Regular derived verbs from their lemma alone (ADR-002, "lexicon gaps"):
-έω, -άω, -όω, -εύω, -ίζω, -άζω and their -ομαι deponents, the classes
most of LSJ's verbs fall in (δημηγορέω, ἐγγυάω, τριηραρχέω, δανείζω).

    δημηγορέω → pres-con-e δημηγορ, imperf ἐδημηγορ, fut δημηγορησ,
                aor ἐδημηγορησ, perf δεδημηγορηκ …

Augment and reduplication follow Smyth §§429–445, 439–447: lengthening
for a vowel, ἐ- for a consonant, ἐρρ- for ρ, Cε- for one consonant or a
stop with a liquid, ἐ- before ζ ξ ψ and other clusters.
"""
import unicodedata

from compounds import PREVERBS, ROUGH, SMOOTH, VARIANTS, VOWELS, fold, join, nfc, strip_breathing

ACCENTS = {"́", "̀", "͂"}
LONG = {"α": "η", "ε": "η", "ο": "ω", "ι": "ι", "υ": "υ", "η": "η", "ω": "ω"}
DIPH = {"αι": "ῃ", "ει": "ῃ", "οι": "ῳ", "αυ": "ηυ", "ευ": "ηυ", "ου": "ου"}
DEASP = {"φ": "π", "θ": "τ", "χ": "κ"}
STOPS, LIQUIDS = set("πβφτδθκγχ"), set("λρμν")


def unaccent(s):
    return nfc("".join(c for c in unicodedata.normalize("NFD", s) if c not in ACCENTS))


def with_breathing(s, rough, at):
    """Put the breathing on base letter `at` (0-based) of s."""
    out, i = [], -1
    for c in unicodedata.normalize("NFD", s):
        if not unicodedata.combining(c):
            i += 1
        out.append(c)
        if i == at and not unicodedata.combining(c):
            out.append(ROUGH if rough else SMOOTH)
    return nfc("".join(out))


def augment(stem):
    s, rough = strip_breathing(stem)
    f = fold(s)
    if not f:
        return stem
    if f[0] not in "αεηιουω":
        if f[0] == "ρ":
            return nfc("ἐρρ" + s[1:])
        return nfc("ἐ" + s)
    two = f[:2]
    if two in DIPH:
        new = DIPH[two]
        return with_breathing(new + s[2:], rough, len(fold(new)) - 1)
    return with_breathing(LONG[f[0]] + s[1:], rough, 0)


def reduplicate(stem):
    s, _ = strip_breathing(stem)
    f = fold(s)
    if not f:
        return stem
    c, d = f[0], f[1:2]
    if c in "αεηιουω":
        return augment(stem)
    if c == "ρ" or c in "ζξψ" or (d and d not in "αεηιουω" and not (c in STOPS and d in LIQUIDS)):
        return augment(stem)
    return nfc(DEASP.get(c, c) + "ε" + s)


ENDINGS = [
    # ending, present class, tense vowel (fut/aor/perf), perfect active consonant
    ("έω", "con-e", "η"), ("άω", "con-a", None), ("όω", "con-o", "ω"),
    ("εύω", "", "ευ"), ("ίζω", "", "ι"), ("άζω", "", "α"),
]


def split_preverb(lemma):
    """(preverb, rest) when the lemma starts with a preverb in its proper
    shape: elided before a vowel, whole before a consonant. Such verbs
    augment and reduplicate after it (ἀπολογέομαι, ἀπελογησάμην)."""
    f = fold(lemma)
    for v, p in VARIANTS:
        rest = f[len(v):]
        if not f.startswith(v) or len(rest) < 5:
            continue
        full, elided, asp = (fold(x) for x in PREVERBS[p])
        vowel = rest[0] in VOWELS
        if (v in (elided, asp) and v != full) and not vowel:
            continue
        if v == full and full[-1] in VOWELS and vowel:
            continue
        if v == full and p in ("ἐν", "συν") and rest[0] in "βπφψμγκχξλ":
            continue
        if v not in (full, elided, asp):
            # assimilated ἐν/σύν: ἐμ-, συγ-, συλ-, συρ-, συ-
            ok = {"μ": "βπφψμ", "γ": "γκχξ", "λ": "λ", "ρ": "ρ"}.get(v[-1])
            if ok is not None and rest[0] not in ok:
                continue
            if v == "συ" and not (rest[0] == "ζ" or (rest[0] == "σ" and rest[1] not in VOWELS)):
                continue
        # Split the original spelling after the same number of letters.
        n, cut = 0, 0
        d = unicodedata.normalize("NFD", lemma)
        for i, c in enumerate(d):
            if not unicodedata.combining(c):
                if n == len(v):
                    cut = i
                    break
                n += 1
        return p, nfc(d[cut:])
    return None


def derive(lemma):
    """conj list for a regular derived verb, or None."""
    lem = unaccent(lemma)
    mp = lem.endswith("ομαι")
    act = lem[:-4] + "ω" if mp else lem
    for end, con, vowel in ENDINGS:
        e = unaccent(end)
        if not act.endswith(e):
            continue
        x = act[: -len(e)]
        if len(fold(x)) < 2:
            return None
        if end == "άω":
            vowel = "α" if fold(x)[-1:] in ("ε", "ι", "ρ") else "η"
        if end in ("εύω", "ίζω", "άζω"):
            pres = x + {"εύω": "ευ", "ίζω": "ιζ", "άζω": "αζ"}[end]
            tense = x + vowel
            fut = [tense + "σ", tense + ("θ" if end == "εύω" else "σθ")]
            pclass, iclass = "pres", "imperf"
        else:
            pres = x
            tense = x + vowel
            fut = [tense + "σ", tense + "θ"]
            pclass, iclass = "pres-" + con, "imperf-" + con
        aug, red = augment, reduplicate
        sp = split_preverb(lem)
        if sp:
            pre, rest = sp
            k = len(fold(lem)) - len(fold(rest))
            aug = lambda st, pre=pre, k=k: join(pre, augment(nfc(unicodedata.normalize("NFD", st))[0:0] + strip_k(st, k)))
            red = lambda st, pre=pre, k=k: join(pre, reduplicate(strip_k(st, k)))
        aor = [aug(fut[0]), fut[0], aug(fut[1]), fut[1]]
        if end in ("ίζω", "άζω"):
            perf = [red(tense + "κ"), red(tense + "σ")]
        else:
            perf = [red(tense + "κ"), red(tense)]
        plup = [augment(p) if fold(p)[:1] not in VOWELS and not sp else p for p in perf]
        ov = {"form": "mp"} if mp else {}
        conj = [
            {"class": pclass, "stems": [pres], "overrides": dict(ov)},
            {"class": iclass, "stems": [aug(pres)], "overrides": dict(ov)},
            {"class": "fut", "stems": fut, "overrides": dict(ov)},
            {"class": "aor-1", "stems": aor, "overrides": dict(ov)},
            {"class": "perf", "stems": perf, "overrides": dict(ov)},
            {"class": "plup", "stems": plup, "overrides": dict(ov)},
        ]
        if end == "ίζω":
            # Attic future -ιῶ (νομιῶ), the liquid-future pattern.
            conj.insert(2, {"class": "fut-ln", "stems": [x + "ι", x + "ισθ"], "overrides": dict(ov)})
        return conj
    return None


def strip_k(stem, k):
    """Drop the first k base letters (and their marks) of stem."""
    d = unicodedata.normalize("NFD", stem)
    n = 0
    for i, c in enumerate(d):
        if not unicodedata.combining(c):
            if n == k:
                return nfc(d[i:])
            n += 1
    return ""
