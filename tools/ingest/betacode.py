"""Perseus Beta Code → Unicode polytonic Greek (NFC)."""
import re
import unicodedata

LETTERS = {
    "a": "α", "b": "β", "g": "γ", "d": "δ", "e": "ε", "z": "ζ", "h": "η", "q": "θ",
    "i": "ι", "k": "κ", "l": "λ", "m": "μ", "n": "ν", "c": "ξ", "o": "ο", "p": "π",
    "r": "ρ", "s": "σ", "t": "τ", "u": "υ", "f": "φ", "x": "χ", "y": "ψ", "w": "ω",
    "v": "ϝ",
}
MARKS = {
    ")": "̓", "(": "̔", "/": "́", "\\": "̀", "=": "͂",
    "+": "̈", "|": "ͅ", "_": "̄", "^": "̆",
}
# Order of combining marks after a vowel, for NFC to compose cleanly.
ORDER = ["̄", "̆", "̈", "̓", "̔", "́", "̀", "͂", "ͅ"]


def to_unicode(beta: str) -> str:
    out = []
    i = 0
    s = beta.strip()
    while i < len(s):
        ch = s[i]
        if ch == "*":
            # Capital: marks may come before the letter (*)/a = Ἄ)
            j = i + 1
            marks = []
            while j < len(s) and s[j] in MARKS:
                marks.append(MARKS[s[j]])
                j += 1
            if j < len(s) and s[j].lower() in LETTERS:
                out.append(LETTERS[s[j].lower()].upper())
                out.extend(sorted(marks, key=ORDER.index))
                i = j + 1
                continue
            i += 1
            continue
        low = ch.lower()
        if low in LETTERS:
            out.append(LETTERS[low])
            j = i + 1
            marks = []
            while j < len(s) and s[j] in MARKS:
                marks.append(MARKS[s[j]])
                j += 1
            out.extend(sorted(marks, key=ORDER.index))
            i = j
            continue
        if ch in MARKS:
            out.append(MARKS[ch])
        elif ch == "'":
            out.append("’")
        elif not ch.isdigit():
            out.append(ch)
        i += 1
    word = "".join(out)
    # final sigma
    word = re.sub(r"σ(?=$|[^\ẁ-ͯ])", "ς", word)
    return unicodedata.normalize("NFC", word)


if __name__ == "__main__":
    for b in ["lu/w", "a)/nqrwpos", "*)aqhnai=os", "e)pei/", "qa/lassa", "po/lis", "a)rxh/", "ei)mi/1", "*(hrakle/hs", "lu^w"]:
        print(b, to_unicode(b))
