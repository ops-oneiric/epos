//! E6: accent and sandhi in running text. Words are generated in their
//! citation accent; this pass applies the rules of connected speech:
//!
//! - an acute on the last syllable becomes grave before another word;
//! - enclitics (ἐστι(ν), μου, σοι, τις …) lean on the word before, which may
//!   gain a second accent (ἄνθρωπός ἐστιν), and lose or keep their own;
//! - movable ν before a vowel and at the end of a clause;
//! - οὐ / οὐκ / οὐχ and ἐκ / ἐξ before vowels;
//! - elision of ἀλλά and of prepositions before a vowel (ἀπ’, ἐφ’, μεθ’).

use epos_morph::greek::{parse, render, Acc, Seg};
use unicode_normalization::UnicodeNormalization;

/// One word (or punctuation mark) of the output.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Out {
    pub text: String,
    pub with_nu: Option<String>,
    pub enclitic: bool,
    pub punct: bool,
    /// Never takes a grave (interrogative τίς, τί).
    pub keep_acute: bool,
}

impl Out {
    pub fn word(text: impl Into<String>) -> Out {
        Out {
            text: text.into(),
            ..Default::default()
        }
    }
    pub fn punct(text: impl Into<String>) -> Out {
        Out {
            text: text.into(),
            punct: true,
            ..Default::default()
        }
    }
}

const ACUTE: char = '\u{0301}';
const GRAVE: char = '\u{0300}';
const CIRC: char = '\u{0342}';
const ROUGH: char = '\u{0314}';

fn is_vowel(c: char) -> bool {
    "αεηιουωΑΕΗΙΟΥΩ".contains(c)
}

/// Does the word begin with a vowel, and with a rough breathing?
pub fn initial_vowel(s: &str) -> Option<bool> {
    let d: Vec<char> = s.nfd().collect();
    let first = *d.first()?;
    if first == 'ῥ' || first == 'ρ' || !is_vowel(first) {
        return None;
    }
    let rough = d
        .iter()
        .take_while(|c| is_vowel(**c) || ('\u{0300}'..='\u{036f}').contains(*c))
        .any(|c| *c == ROUGH);
    Some(rough)
}

/// Accent of the word: (syllables from the end, 0 = last; kind).
fn accent(s: &str) -> Option<(usize, Acc)> {
    let w = parse(&s.to_lowercase());
    let nuclei: Vec<&epos_morph::greek::Nuc> = w
        .iter()
        .filter_map(|seg| match seg {
            Seg::N(n) => Some(n),
            Seg::C(_) => None,
        })
        .collect();
    let n = nuclei.len();
    nuclei
        .iter()
        .enumerate()
        .rev()
        .find(|(_, x)| x.acc != Acc::None)
        .map(|(i, x)| (n - 1 - i, x.acc))
}

fn syllables(s: &str) -> usize {
    parse(&s.to_lowercase())
        .iter()
        .filter(|seg| matches!(seg, Seg::N(_)))
        .count()
}

fn recapitalise(model: &str, s: String) -> String {
    if model.starts_with(char::is_uppercase) {
        let mut c = s.chars();
        c.next()
            .map(|f| f.to_uppercase().chain(c).collect())
            .unwrap_or(s)
    } else {
        s
    }
}

/// Add an acute on the last syllable (ἄνθρωπος → ἄνθρωπός before an enclitic).
fn acute_on_ultima(s: &str) -> String {
    let mut w = parse(&s.to_lowercase());
    if let Some(Seg::N(n)) = w.iter_mut().rev().find(|seg| matches!(seg, Seg::N(_))) {
        if n.acc == Acc::None {
            n.acc = Acc::Acute;
        }
    }
    recapitalise(s, render(&w))
}

pub fn strip_accents(s: &str) -> String {
    s.nfd()
        .filter(|c| ![ACUTE, GRAVE, CIRC].contains(c))
        .collect::<String>()
        .nfc()
        .collect()
}

/// An acute on the last syllable written as grave.
fn grave(s: &str) -> String {
    // An elided word has lost the syllable that carried the accent.
    if s.ends_with('’') {
        return s.to_string();
    }
    if accent(s).is_some_and(|(pos, acc)| pos == 0 && acc == Acc::Acute) {
        let mut d: Vec<char> = s.nfd().collect();
        if let Some(i) = d.iter().rposition(|c| *c == ACUTE) {
            d[i] = GRAVE;
        }
        d.into_iter().collect::<String>().nfc().collect()
    } else {
        s.to_string()
    }
}

pub const ELIDE: &[(&str, &str, &str)] = &[
    ("ἀλλά", "ἀλλ’", "ἀλλ’"),
    ("ἀπό", "ἀπ’", "ἀφ’"),
    ("ἐπί", "ἐπ’", "ἐφ’"),
    ("μετά", "μετ’", "μεθ’"),
    ("κατά", "κατ’", "καθ’"),
    ("ὑπό", "ὑπ’", "ὑφ’"),
    ("διά", "δι’", "δι’"),
    ("παρά", "παρ’", "παρ’"),
];

/// Words that are never accented in running text (proclitics).
const PROCLITICS: &[&str] = &[
    "ὁ", "ἡ", "οἱ", "αἱ", "ἐν", "εἰς", "ἐκ", "ἐξ", "εἰ", "ὡς", "οὐ", "οὐκ", "οὐχ",
];

/// Apply E6 and join the words into a sentence.
pub fn finish(words: &[Out]) -> String {
    join(&apply(words))
}

/// Join words, with no space before punctuation.
pub fn join(words: &[Out]) -> String {
    let mut s = String::new();
    for x in words {
        if !x.punct && !s.is_empty() {
            s.push(' ');
        }
        s.push_str(&x.text);
    }
    s
}

/// Apply E6 word by word (the same words, in running-text form).
pub fn apply(words: &[Out]) -> Vec<Out> {
    let mut w: Vec<Out> = words.to_vec();
    let n = w.len();
    // Movable ν, οὐκ/οὐχ, ἐξ and elision look at the next word.
    for i in 0..n {
        let next = w.get(i + 1).filter(|x| !x.punct).map(|x| x.text.clone());
        let next_vowel = next.as_deref().and_then(initial_vowel);
        if let Some(nu) = w[i].with_nu.clone() {
            if next.is_none() || next_vowel.is_some() {
                w[i].text = nu;
            }
        }
        let t = w[i].text.clone();
        match (t.as_str(), next_vowel) {
            ("οὐ", Some(false)) => w[i].text = "οὐκ".into(),
            ("οὐ", Some(true)) => w[i].text = "οὐχ".into(),
            ("ἐκ", Some(_)) => w[i].text = "ἐξ".into(),
            _ => {
                if let (Some(rough), Some((_, plain, aspirated))) =
                    (next_vowel, ELIDE.iter().find(|(f, _, _)| *f == t))
                {
                    w[i].text = if rough { aspirated } else { plain }.to_string();
                }
            }
        }
    }
    // Enclitics.
    for i in 0..n {
        if !w[i].enclitic {
            continue;
        }
        let bare = strip_accents(&w[i].text);
        let two = syllables(&bare) >= 2;
        let host = (i > 0 && !w[i - 1].punct).then(|| w[i - 1].text.clone());
        match host {
            None => {
                // At the start of a clause ἐστι is accented ἔστι.
                w[i].text = if bare.starts_with("ἐστι") {
                    bare.replacen("ἐστι", "ἔστι", 1)
                } else {
                    w[i].text.clone()
                };
            }
            Some(h) if PROCLITICS.contains(&h.as_str()) || h.ends_with('’') => {
                if bare.starts_with("ἐστι") {
                    w[i].text = bare.replacen("ἐστι", "ἔστι", 1);
                } else {
                    w[i - 1].text = acute_on_ultima(&h);
                    w[i].text = bare;
                }
            }
            Some(h) => match accent(&h) {
                Some((0, _)) => w[i].text = bare,
                Some((1, Acc::Acute)) => {
                    w[i].text = if two { acute_on_ultima(&bare) } else { bare };
                }
                Some((1, Acc::Circ)) | Some((2, _)) => {
                    w[i - 1].text = acute_on_ultima(&h);
                    w[i].text = bare;
                }
                _ => w[i].text = bare,
            },
        }
        // In a chain, an enclitic takes an acute from the one after it
        // (ὁ πατήρ μού ἐστιν).
        if w.get(i + 1).is_some_and(|x| x.enclitic && !x.punct) {
            w[i].text = acute_on_ultima(&strip_accents(&w[i].text));
        }
    }
    // Grave before another (non-enclitic) word.
    for i in 0..n {
        let followed = w.get(i + 1).is_some_and(|x| !x.punct && !x.enclitic);
        if followed && !w[i].punct && !w[i].keep_acute {
            w[i].text = grave(&w[i].text);
        }
    }
    w
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(ws: &[&str]) -> Vec<Out> {
        ws.iter()
            .map(|w| match *w {
                "." | "," | ";" => Out::punct(*w),
                _ => Out::word(*w),
            })
            .collect()
    }

    #[test]
    fn grave_before_words() {
        assert_eq!(
            finish(&words(&["τόν", "ἀγαθόν", "ἄνδρα", "."])),
            "τὸν ἀγαθὸν ἄνδρα."
        );
        assert_eq!(
            finish(&words(&["ποῦ", "ἐστιν", "ὁ", "γεωργός", ";"])),
            "ποῦ ἐστιν ὁ γεωργός;"
        );
    }

    #[test]
    fn negation_and_elision() {
        assert_eq!(finish(&words(&["οὐ", "ἔφυγον", "."])), "οὐκ ἔφυγον.");
        assert_eq!(finish(&words(&["οὐ", "ὁρῶ", "."])), "οὐχ ὁρῶ.");
        assert_eq!(finish(&words(&["ἐκ", "ἀγροῦ"])), "ἐξ ἀγροῦ");
        assert_eq!(
            finish(&words(&["ἀλλά", "οὐ", "ἐνίκησαν"])),
            "ἀλλ’ οὐκ ἐνίκησαν"
        );
        assert_eq!(finish(&words(&["ὑπό", "ἡμῶν"])), "ὑφ’ ἡμῶν");
    }

    #[test]
    fn enclitics() {
        let mut w = words(&["ἄνθρωπος", "ἐστί", "."]);
        w[1].enclitic = true;
        w[1].with_nu = Some("ἐστίν".into());
        assert_eq!(finish(&w), "ἄνθρωπός ἐστιν.");
        let mut w = words(&["λόγος", "ἐστί", "."]);
        w[1].enclitic = true;
        assert_eq!(finish(&w), "λόγος ἐστί.");
        let mut w = words(&["σοφός", "ἐστι", "."]);
        w[1].enclitic = true;
        assert_eq!(finish(&w), "σοφός ἐστι.");
        let mut w = words(&["ὁ", "πατήρ", "μου", "."]);
        w[2].enclitic = true;
        assert_eq!(finish(&w), "ὁ πατήρ μου.");
        let mut w = words(&["ὁ", "πατήρ", "μου", "ἐστί", "."]);
        w[2].enclitic = true;
        w[3].enclitic = true;
        w[3].with_nu = Some("ἐστίν".into());
        assert_eq!(finish(&w), "ὁ πατήρ μού ἐστιν.");
        let mut w = words(&["ἀνδρεῖοι", "εἰσί", "."]);
        w[1].enclitic = true;
        assert_eq!(finish(&w), "ἀνδρεῖοί εἰσι.");
    }

    #[test]
    fn movable_nu() {
        let mut w = words(&["λύουσι", "τόν", "ἵππον", "."]);
        w[0].with_nu = Some("λύουσιν".into());
        assert_eq!(finish(&w), "λύουσι τὸν ἵππον.");
        let mut w = words(&["ἵππον", "λύουσι", "."]);
        w[1].with_nu = Some("λύουσιν".into());
        assert_eq!(finish(&w), "ἵππον λύουσιν.");
    }
}
