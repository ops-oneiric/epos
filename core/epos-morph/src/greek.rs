//! Internal phonological representation of Greek words.
//!
//! A word is a sequence of segments: consonants and vowel nuclei. A nucleus
//! is a simple vowel or a diphthong, with vowel length, iota subscript,
//! accent, breathing and a "spurious diphthong" flag (ει/ου that come from
//! contraction or compensatory lengthening, which contract differently from
//! genuine ει/ου).

use unicode_normalization::UnicodeNormalization;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum V {
    A,
    E,
    H,
    I,
    O,
    U,
    W,
    AI,
    EI,
    OI,
    UI,
    AU,
    EU,
    HU,
    OU,
}

impl V {
    pub fn is_diphthong(self) -> bool {
        matches!(
            self,
            V::AI | V::EI | V::OI | V::UI | V::AU | V::EU | V::HU | V::OU
        )
    }

    fn simple(c: char) -> Option<V> {
        Some(match c {
            'α' => V::A,
            'ε' => V::E,
            'η' => V::H,
            'ι' => V::I,
            'ο' => V::O,
            'υ' => V::U,
            'ω' => V::W,
            _ => return None,
        })
    }

    fn diphthong(first: V, second: V) -> Option<V> {
        Some(match (first, second) {
            (V::A, V::I) => V::AI,
            (V::E, V::I) => V::EI,
            (V::O, V::I) => V::OI,
            (V::U, V::I) => V::UI,
            (V::A, V::U) => V::AU,
            (V::E, V::U) => V::EU,
            (V::H, V::U) => V::HU,
            (V::O, V::U) => V::OU,
            _ => return None,
        })
    }

    fn split(self) -> Option<(V, V)> {
        Some(match self {
            V::AI => (V::A, V::I),
            V::EI => (V::E, V::I),
            V::OI => (V::O, V::I),
            V::UI => (V::U, V::I),
            V::AU => (V::A, V::U),
            V::EU => (V::E, V::U),
            V::HU => (V::H, V::U),
            V::OU => (V::O, V::U),
            _ => return None,
        })
    }

    fn letter(self) -> char {
        match self {
            V::A => 'α',
            V::E => 'ε',
            V::H => 'η',
            V::I => 'ι',
            V::O => 'ο',
            V::U => 'υ',
            V::W => 'ω',
            _ => unreachable!("diphthongs have two letters"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Acc {
    #[default]
    None,
    Acute,
    Circ,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Br {
    #[default]
    None,
    Smooth,
    Rough,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Nuc {
    pub v: V,
    pub long: bool,
    pub isub: bool,
    pub spurious: bool,
    pub acc: Acc,
    pub br: Br,
    pub diaer: bool,
}

impl Nuc {
    pub fn new(v: V) -> Self {
        Nuc {
            v,
            long: matches!(v, V::H | V::W) || v.is_diphthong(),
            isub: false,
            spurious: false,
            acc: Acc::None,
            br: Br::None,
            diaer: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seg {
    C(char),
    N(Nuc),
}

pub type Word = Vec<Seg>;

const CONSONANTS: &str = "βγδζθκλμνξπρστφχψ";

/// Parse an underlying or surface form into segments.
///
/// Understands polytonic diacritics, the macron (U+0304) as a length mark
/// and `*` after ει/ου as the spurious-diphthong mark.
pub fn parse(s: &str) -> Word {
    let mut out: Word = Vec::new();
    for ch in s.nfd() {
        let last = match out.last_mut() {
            Some(Seg::N(n)) => Some(n),
            _ => None,
        };
        match ch {
            '\u{0304}' => {
                if let Some(n) = last {
                    n.long = true
                }
            }
            '\u{0306}' => {
                // Breve: short. On ω (ω̆) it marks a long vowel that counts
                // short for accent (πόλεως).
                if let Some(n) = last {
                    n.long = false
                }
            }
            '\u{0313}' => {
                if let Some(n) = last {
                    n.br = Br::Smooth
                }
            }
            '\u{0314}' => {
                if let Some(n) = last {
                    n.br = Br::Rough
                } else if out.last() == Some(&Seg::C('ρ')) {
                    // ῥ: rough breathing on initial rho is kept as a letter.
                    *out.last_mut().unwrap() = Seg::C('ῥ');
                }
            }
            '\u{0301}' | '\u{0341}' | '\u{0300}' | '\u{0340}' => {
                if let Some(n) = last {
                    n.acc = Acc::Acute
                }
            }
            '\u{0342}' => {
                if let Some(n) = last {
                    // Only a long vowel can carry the circumflex.
                    n.acc = Acc::Circ;
                    n.long = true;
                }
            }
            '\u{0345}' => {
                if let Some(n) = last {
                    n.isub = true;
                    n.long = true;
                }
            }
            '\u{0308}' => {
                // Diaeresis: the vowel does not form a diphthong with the
                // preceding one, so undo the merge.
                if let Some(n) = last {
                    if let Some((a, b)) = n.v.split() {
                        let first = Nuc::new(a);
                        let mut second = Nuc::new(b);
                        second.diaer = true;
                        out.pop();
                        out.push(Seg::N(first));
                        out.push(Seg::N(second));
                    } else {
                        n.diaer = true;
                    }
                }
            }
            '*' => {
                if let Some(n) = last {
                    n.spurious = true
                }
            }
            c => {
                let c = c.to_lowercase().next().unwrap_or(c);
                if let Some(v) = V::simple(c) {
                    if let Some(prev) = last {
                        let bare = !prev.v.is_diphthong()
                            && !prev.isub
                            && prev.acc == Acc::None
                            && prev.br == Br::None;
                        if bare {
                            if let Some(d) = V::diphthong(prev.v, v) {
                                *prev = Nuc::new(d);
                                continue;
                            }
                        }
                    }
                    out.push(Seg::N(Nuc::new(v)));
                } else if c == 'ς' {
                    out.push(Seg::C('σ'));
                } else if CONSONANTS.contains(c) {
                    out.push(Seg::C(c));
                }
            }
        }
    }
    out
}

/// Render segments as NFC polytonic Greek.
pub fn render(w: &Word) -> String {
    let mut s = String::new();
    for (i, seg) in w.iter().enumerate() {
        match seg {
            Seg::C(c) => s.push(if *c == 'σ' && i + 1 == w.len() {
                'ς'
            } else {
                *c
            }),
            Seg::N(n) => {
                match n.v.split() {
                    Some((a, b)) => {
                        s.push(a.letter());
                        s.push(b.letter());
                    }
                    None => s.push(n.v.letter()),
                }
                if n.diaer {
                    s.push('\u{0308}');
                }
                match n.br {
                    Br::Smooth => s.push('\u{0313}'),
                    Br::Rough => s.push('\u{0314}'),
                    Br::None => {}
                }
                match n.acc {
                    Acc::Acute => s.push('\u{0301}'),
                    Acc::Circ => s.push('\u{0342}'),
                    Acc::None => {}
                }
                if n.isub {
                    s.push('\u{0345}');
                }
            }
        }
    }
    s.nfc().collect()
}

/// Lookup key: lowercase, no diacritics, medial sigma everywhere.
/// Lets learners type without accents, breathings or iota subscripts.
pub fn fold(s: &str) -> String {
    s.nfd()
        .filter(|c| !('\u{0300}'..='\u{036F}').contains(c))
        .flat_map(char::to_lowercase)
        .map(|c| if c == 'ς' { 'σ' } else { c })
        .collect()
}

/// Canonical form of user input for exact comparison: NFC, lowercase,
/// grave written as acute (a word in isolation takes its acute).
pub fn normalize_input(s: &str) -> String {
    let lowered: String = s.trim().chars().flat_map(char::to_lowercase).collect();
    lowered
        .nfd()
        .map(|c| match c {
            '\u{0300}' | '\u{0340}' | '\u{0341}' => '\u{0301}',
            c => c,
        })
        .collect::<String>()
        .nfc()
        .collect()
}

pub fn nuclei(w: &Word) -> Vec<usize> {
    w.iter()
        .enumerate()
        .filter_map(|(i, s)| matches!(s, Seg::N(_)).then_some(i))
        .collect()
}

pub fn nuc(w: &Word, i: usize) -> &Nuc {
    match &w[i] {
        Seg::N(n) => n,
        Seg::C(_) => panic!("segment {i} is not a nucleus"),
    }
}

pub fn nuc_mut(w: &mut Word, i: usize) -> &mut Nuc {
    match &mut w[i] {
        Seg::N(n) => n,
        Seg::C(_) => panic!("segment {i} is not a nucleus"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        for w in [
            "ἄνθρωπος",
            "λόγου",
            "τιμᾷ",
            "ποταμοῦ",
            "αἰεί",
            "ἐλύου",
            "δῶρα",
        ] {
            assert_eq!(render(&parse(w)), w.nfc().collect::<String>());
        }
    }

    #[test]
    fn diphthongs_and_diaeresis() {
        assert_eq!(nuclei(&parse("αἰεί")).len(), 2);
        assert_eq!(nuclei(&parse("ἀΐω")).len(), 3);
    }

    #[test]
    fn fold_strips_everything() {
        assert_eq!(fold("Τιμᾷς"), "τιμασ");
        assert_eq!(fold("ἀνθρώπῳ"), "ανθρωπω");
    }

    #[test]
    fn grave_becomes_acute() {
        assert_eq!(normalize_input("ποταμὸν"), normalize_input("ποταμόν"));
    }
}
