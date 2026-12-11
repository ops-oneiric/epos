"""Compound verbs from a preverb and a simplex the lexicon already has
(ADR-002, "lexicon gaps"). Used by supplement.py.

    ἐξελέγχω = ἐκ + ἐλέγχω:  ἠλεγχ → ἐξηλεγχ,  ἐλεγξ → ἐξελεγξ
    ἀφαιρέω  = ἀπό + αἱρέω:  αἱρ → ἀφαιρ (rough breathing aspirates)
    συμβάλλω = σύν + βάλλω:  βαλλ → συμβαλλ (assimilation)

The supplement lists a compound as its preverbs and simplex; the lexicon
loader prefixes the simplex's stems and forms (core/epos-morph/src/
compound.rs, the same joining rules as `join` here): the preverb's elided
form before a vowel and its full (assimilated) form before a consonant,
so augmented stems come out right: ἐγραψ → ἀπεγραψ.
"""
import unicodedata

SMOOTH, ROUGH = "̓", "̔"
VOWELS = set("αεηιουω")

# full, elided (before a smooth vowel), aspirated (before a rough vowel)
PREVERBS = {
    "ἀμφι": ("ἀμφι", "ἀμφ", "ἀμφ"),
    "ἀνα": ("ἀνα", "ἀν", "ἀν"),
    "ἀντι": ("ἀντι", "ἀντ", "ἀνθ"),
    "ἀπο": ("ἀπο", "ἀπ", "ἀφ"),
    "δια": ("δια", "δι", "δι"),
    "εἰσ": ("εἰσ", "εἰσ", "εἰσ"),
    "ἐκ": ("ἐκ", "ἐξ", "ἐξ"),
    "ἐν": ("ἐν", "ἐν", "ἐν"),
    "ἐπι": ("ἐπι", "ἐπ", "ἐφ"),
    "κατα": ("κατα", "κατ", "καθ"),
    "μετα": ("μετα", "μετ", "μεθ"),
    "παρα": ("παρα", "παρ", "παρ"),
    "περι": ("περι", "περι", "περι"),
    "προ": ("προ", "προ", "προ"),
    "προσ": ("προσ", "προσ", "προσ"),
    "συν": ("συν", "συν", "συν"),
    "ὑπερ": ("ὑπερ", "ὑπερ", "ὑπερ"),
    "ὑπο": ("ὑπο", "ὑπ", "ὑφ"),
}
LABIAL, VELAR = set("βπφψμ"), set("γκχξ")


def nfc(s):
    return unicodedata.normalize("NFC", s)


def base(c):
    return unicodedata.normalize("NFD", c)[0].lower()


def fold(s):
    d = unicodedata.normalize("NFD", s)
    return "".join(c for c in d if not unicodedata.combining(c)).lower().replace("ς", "σ")


def strip_breathing(stem):
    """Remove the initial breathing; say whether it was rough."""
    d = unicodedata.normalize("NFD", stem)
    out, rough, seen = [], False, 0
    for c in d:
        if not unicodedata.combining(c):
            seen += 1
        if c in (SMOOTH, ROUGH) and seen <= 2:
            rough = rough or c == ROUGH
            continue
        out.append(c)
    return nfc("".join(out)), rough


def nasal(pre, nxt, nxt2):
    """ἐν/σύν before a consonant."""
    stem = pre[:-1]
    if nxt in LABIAL:
        return stem + "μ"
    if nxt in VELAR:
        return stem + "γ"
    if nxt in "λ":
        return stem + "λ"
    if nxt == "ρ" and pre == "συν":
        return "συρ"
    if pre == "συν" and (nxt == "ζ" or (nxt == "σ" and nxt2 not in VOWELS)):
        return "συ"
    return pre


def join(pre, stem):
    full, elided, asp = PREVERBS[pre]
    s, rough = strip_breathing(stem)
    first = base(s[:1]) if s else ""
    if first in VOWELS:
        return nfc((asp if rough else elided) + s)
    if first == "ρ":
        # ἀπο + ῥίπτω → ἀπορρίπτω
        return nfc(full + ("ρ" if full[-1] in VOWELS else "") + s)
    if pre in ("ἐν", "συν"):
        nxt2 = base(s[1:2]) if len(s) > 1 else ""
        return nfc(nasal(full, first, nxt2) + s)
    return nfc(full + s)


def variants():
    """Folded spellings of each preverb at the start of a lemma."""
    out = []
    for p, forms in PREVERBS.items():
        vs = {fold(f) for f in forms}
        if p in ("ἐν", "συν"):
            vs |= {fold(p[:-1]) + c for c in "μγλ"} | ({"συρ", "συ"} if p == "συν" else set())
        out += [(v, p) for v in vs]
    return sorted(out, key=lambda x: -len(x[0]))


VARIANTS = variants()


def decompose(lemma, simplex, depth=0):
    """[preverbs…], simplex lemma, or None. `simplex` maps folded lemma →
    lemma for verbs with a usable conjugation."""
    f = fold(lemma)
    for v, p in VARIANTS:
        if not f.startswith(v) or len(f) - len(v) < 3:
            continue
        rest = f[len(v):]
        if rest.startswith("ρρ") and v[-1] in VOWELS:
            rest = rest[1:]
        if v == "συ" and not (rest[:1] == "ζ" or (rest[:1] == "σ" and rest[1:2] not in VOWELS)):
            continue
        if rest in simplex:
            return [p], simplex[rest]
        if depth < 1:
            sub = decompose(rest, simplex, depth + 1)
            if sub:
                return [p] + sub[0], sub[1]
    return None
