//! Typing Greek without a Greek keyboard (PLAN §5.3): Beta Code
//! (`mh=nin a)/eide qea/`) and Latin transliteration (`mēnin aeide thea`)
//! converted to Unicode Greek, live as the learner types.
//!
//! Beta Code follows the TLG convention: letters in either case, `*` before
//! a capital, and diacritics after the letter (or between `*` and a
//! capital): `)` smooth, `(` rough, `/` acute, `\` grave, `=` circumflex,
//! `|` iota subscript, `+` diaeresis. `:` is the raised dot, `;` the
//! question mark, `'` elision. Final sigma is chosen automatically.
//!
//! Transliteration has no accents; the analyzer restores them. Initial `h`
//! gives a rough breathing, other initial vowels a smooth one.

use unicode_normalization::UnicodeNormalization;

const SMOOTH: char = '\u{0313}';
const ROUGH: char = '\u{0314}';
const ACUTE: char = '\u{0301}';
const GRAVE: char = '\u{0300}';
const CIRC: char = '\u{0342}';
const IOTA_SUB: char = '\u{0345}';
const DIAERESIS: char = '\u{0308}';

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scheme {
    BetaCode,
    Translit,
}

fn beta_letter(c: char) -> Option<char> {
    Some(match c.to_ascii_lowercase() {
        'a' => 'α',
        'b' => 'β',
        'g' => 'γ',
        'd' => 'δ',
        'e' => 'ε',
        'z' => 'ζ',
        'h' => 'η',
        'q' => 'θ',
        'i' => 'ι',
        'k' => 'κ',
        'l' => 'λ',
        'm' => 'μ',
        'n' => 'ν',
        'c' => 'ξ',
        'o' => 'ο',
        'p' => 'π',
        'r' => 'ρ',
        's' => 'σ',
        't' => 'τ',
        'u' => 'υ',
        'f' => 'φ',
        'x' => 'χ',
        'y' => 'ψ',
        'w' => 'ω',
        'v' => 'ϝ',
        _ => return None,
    })
}

fn beta_mark(c: char) -> Option<char> {
    Some(match c {
        ')' => SMOOTH,
        '(' => ROUGH,
        '/' => ACUTE,
        '\\' => GRAVE,
        '=' => CIRC,
        '|' => IOTA_SUB,
        '+' => DIAERESIS,
        _ => return None,
    })
}

/// Canonical order for composing: diaeresis, breathing, accent, iota subscript.
fn mark_rank(m: char) -> u8 {
    match m {
        DIAERESIS => 0,
        SMOOTH | ROUGH => 1,
        ACUTE | GRAVE | CIRC => 2,
        _ => 3,
    }
}

fn push_letter(out: &mut String, letter: char, upper: bool, marks: &mut Vec<char>) {
    if upper {
        out.extend(letter.to_uppercase());
    } else {
        out.push(letter);
    }
    marks.sort_by_key(|m| mark_rank(*m));
    marks.dedup();
    out.extend(marks.drain(..));
}

/// Final sigma at the end of each word.
fn final_sigma(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    for (i, &c) in chars.iter().enumerate() {
        let next_letter = chars[i + 1..]
            .iter()
            .find(|c| !('\u{0300}'..='\u{036f}').contains(*c))
            .is_some_and(|c| c.is_alphabetic());
        out.push(if c == 'σ' && !next_letter { 'ς' } else { c });
    }
    out
}

/// Beta Code to Greek. Characters that are not Beta Code pass through.
pub fn from_beta_code(s: &str) -> String {
    let mut out = String::new();
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '*' {
            // *)/A: diacritics come before the capital.
            let mut marks = Vec::new();
            let mut j = i + 1;
            while let Some(m) = chars.get(j).and_then(|&c| beta_mark(c)) {
                marks.push(m);
                j += 1;
            }
            if let Some(l) = chars.get(j).and_then(|&c| beta_letter(c)) {
                j += 1;
                while let Some(m) = chars.get(j).and_then(|&c| beta_mark(c)) {
                    marks.push(m);
                    j += 1;
                }
                push_letter(&mut out, l, true, &mut marks);
                i = j;
                continue;
            }
            i += 1;
            continue;
        }
        if let Some(l) = beta_letter(c) {
            let mut marks = Vec::new();
            let mut j = i + 1;
            while let Some(m) = chars.get(j).and_then(|&c| beta_mark(c)) {
                marks.push(m);
                j += 1;
            }
            push_letter(&mut out, l, false, &mut marks);
            i = j;
            continue;
        }
        out.push(match c {
            ':' => '·',
            '\'' => '’',
            other => other,
        });
        i += 1;
    }
    final_sigma(&out).nfc().collect()
}

fn is_latin_vowel(c: char) -> bool {
    "aeiouyāēīōūêôë".contains(c)
}

/// Latin transliteration to (unaccented) Greek.
pub fn from_translit(s: &str) -> String {
    let lower: Vec<char> = s.nfc().collect::<String>().chars().collect();
    let mut out = String::new();
    let mut i = 0;
    let mut word_start = true;
    let mut rough = false;
    while i < lower.len() {
        let c0 = lower[i];
        let upper = c0.is_uppercase();
        let c = c0.to_lowercase().next().unwrap_or(c0);
        let next = lower
            .get(i + 1)
            .map(|n| n.to_lowercase().next().unwrap_or(*n));
        if !c.is_alphabetic() {
            out.push(if c == '\'' { '’' } else { c0 });
            word_start = true;
            i += 1;
            continue;
        }
        if word_start && c == 'h' && next.is_some_and(is_latin_vowel) {
            rough = true;
            i += 1;
            continue;
        }
        let (g, used): (char, usize) = match (c, next) {
            ('t', Some('h')) => ('θ', 2),
            ('p', Some('h')) => ('φ', 2),
            ('c', Some('h')) | ('k', Some('h')) => ('χ', 2),
            ('p', Some('s')) => ('ψ', 2),
            ('k', Some('s')) => ('ξ', 2),
            ('r', Some('h')) => ('ρ', 2),
            ('x', _) => ('ξ', 1),
            ('a' | 'ā', _) => ('α', 1),
            ('b', _) => ('β', 1),
            ('g', _) => ('γ', 1),
            ('d', _) => ('δ', 1),
            ('e', _) => ('ε', 1),
            ('ē' | 'ê', _) => ('η', 1),
            ('z', _) => ('ζ', 1),
            ('i' | 'ī', _) => ('ι', 1),
            ('k' | 'c' | 'q', _) => ('κ', 1),
            ('l', _) => ('λ', 1),
            ('m', _) => ('μ', 1),
            ('n', _) => ('ν', 1),
            ('o', _) => ('ο', 1),
            ('ō' | 'ô', _) => ('ω', 1),
            ('p', _) => ('π', 1),
            ('r', _) => ('ρ', 1),
            ('s', _) => ('σ', 1),
            ('t', _) => ('τ', 1),
            ('u' | 'y' | 'ū', _) => ('υ', 1),
            ('w', _) => ('ω', 1),
            ('f', _) => ('φ', 1),
            ('v', _) => ('β', 1),
            ('j', _) => ('ι', 1),
            _ => (c, 1),
        };
        let mut letter: String = if upper {
            g.to_uppercase().collect()
        } else {
            g.to_string()
        };
        if word_start {
            if g == 'ρ' {
                letter.push(ROUGH);
            } else if "αεηιουω".contains(g) {
                // The breathing sits on the second vowel of a diphthong.
                let second = lower
                    .get(i + used)
                    .map(|n| n.to_lowercase().next().unwrap_or(*n));
                let diphthong = matches!(
                    (g, second),
                    ('α' | 'ε' | 'ο' | 'υ', Some('i')) | ('α' | 'ε' | 'η' | 'ο', Some('u'))
                );
                if !diphthong {
                    letter.push(if rough { ROUGH } else { SMOOTH });
                    rough = false;
                } else {
                    out.push_str(&letter);
                    let v = if second == Some('i') { 'ι' } else { 'υ' };
                    out.push(v);
                    out.push(if rough { ROUGH } else { SMOOTH });
                    rough = false;
                    i += used + 1;
                    word_start = false;
                    continue;
                }
            }
        }
        out.push_str(&letter);
        i += used;
        word_start = false;
    }
    final_sigma(&out).nfc().collect()
}

/// Guess the scheme of Latin-letter input: Beta Code if it uses Beta Code
/// diacritics or `*`, otherwise transliteration.
pub fn guess(s: &str) -> Scheme {
    if s.chars().any(|c| ")(/\\=|*+".contains(c)) {
        Scheme::BetaCode
    } else {
        Scheme::Translit
    }
}

/// Convert learner input to Greek, word by word: words already in Greek are
/// only normalised; words with Latin letters are read as `scheme`, or as the
/// scheme guessed from the whole text. Safe to call on text mixing the two,
/// as the app does while the learner types.
pub fn to_greek(s: &str, scheme: Option<Scheme>) -> String {
    if !s.chars().any(|c| c.is_ascii_alphabetic()) {
        return s.nfc().collect();
    }
    let scheme = scheme.unwrap_or_else(|| guess(s));
    let mut out = String::with_capacity(s.len() * 2);
    let mut word = String::new();
    let flush = |word: &mut String, out: &mut String| {
        if word.chars().any(|c| c.is_ascii_alphabetic()) {
            out.push_str(&match scheme {
                Scheme::BetaCode => from_beta_code(word),
                Scheme::Translit => from_translit(word),
            });
        } else {
            out.extend(word.nfc());
        }
        word.clear();
    };
    for c in s.chars() {
        if c.is_whitespace() {
            flush(&mut word, &mut out);
            out.push(c);
        } else {
            word.push(c);
        }
    }
    flush(&mut word, &mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn beta_code() {
        assert_eq!(from_beta_code("mh=nin a)/eide qea/"), "μῆνιν ἄειδε θεά");
        assert_eq!(from_beta_code("*)axilh=os"), "Ἀχιλῆος");
        assert_eq!(from_beta_code("tw=| lo/gw|"), "τῷ λόγῳ");
        assert_eq!(from_beta_code("o( a)nh\\r lu/ei:"), "ὁ ἀνὴρ λύει·");
        assert_eq!(from_beta_code("a)ll' ou)k"), "ἀλλ’ οὐκ");
        assert_eq!(from_beta_code("pai+di/"), "παϊδί");
        assert_eq!(from_beta_code("SOFOS"), "σοφος");
    }

    #[test]
    fn transliteration() {
        assert_eq!(from_translit("anthrōpos"), "ἀνθρωπος");
        assert_eq!(from_translit("ho anēr"), "ὁ ἀνηρ");
        assert_eq!(from_translit("psychē"), "ψυχη");
        assert_eq!(from_translit("rhētōr"), "ῥητωρ");
        assert_eq!(from_translit("eirēnē"), "εἰρηνη");
        assert_eq!(from_translit("hoi logoi"), "οἱ λογοι");
        assert_eq!(from_translit("Sōkratēs"), "Σωκρατης");
        assert_eq!(from_translit("xenos"), "ξενος");
    }

    #[test]
    fn auto() {
        assert_eq!(to_greek("lo/gos", None), "λόγος");
        assert_eq!(to_greek("logos", None), "λογος");
        assert_eq!(to_greek("λόγος", None), "λόγος");
        // Mixed text while typing: Greek words are left alone.
        assert_eq!(
            to_greek("ἀνὴρ ἀγαθός a)/ristos", None),
            "ἀνὴρ ἀγαθός ἄριστος"
        );
        assert_eq!(to_greek("ἀγαθός anēr", None), "ἀγαθός ἀνηρ");
    }
}
