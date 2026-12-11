//! Analysis by lookup: every generated form is indexed under its folded key
//! (no diacritics) in a minimal finite-state map, so analysis is a single
//! FST lookup. Matches whose diacritics also agree exactly rank first.
//! Elided forms (δ’, ἀπ’) are restored by trying each short vowel.

use std::path::Path;

use fst::Map;

use crate::generate::{LexemeForms, Src};
use crate::greek::{fold, normalize_input};
use crate::store::{Bytes, Slice, Store};
use crate::tag::Tag;

/// A lexeme of the store: a cheap handle that reads its strings in place.
#[derive(Clone, Copy)]
pub struct Lexeme<'a> {
    s: &'a Store,
    pub id: u32,
}

impl<'a> Lexeme<'a> {
    pub fn lemma(&self) -> &'a str {
        self.s.lemma(self.id)
    }
    pub fn gloss(&self) -> &'a str {
        self.s.gloss(self.id)
    }
}

/// One generated form with its analysis.
#[derive(Clone, Copy)]
pub struct Entry<'a> {
    s: &'a Store,
    pub id: u32,
}

impl<'a> Entry<'a> {
    pub fn surface(&self) -> &'a str {
        self.s.surface(self.id)
    }
    pub fn tag(&self) -> Tag {
        self.s.tag(self.id)
    }
    pub fn morphemes(&self) -> &'a str {
        self.s.morphemes(self.id)
    }
    pub fn src(&self) -> Src {
        self.s.src(self.id)
    }
    pub fn lexeme(&self) -> Lexeme<'a> {
        Lexeme {
            s: self.s,
            id: self.s.entry_lexeme(self.id),
        }
    }
}

/// Cheap to clone: clones share the same (memory-mapped) bytes.
#[derive(Clone)]
pub struct Analyzer {
    store: Store,
    map: Map<Slice>,
}

#[derive(Clone, Copy)]
pub struct Hit<'a> {
    pub entry: Entry<'a>,
    pub lexeme: Lexeme<'a>,
    /// True when the input's accents, breathings and iota subscripts match.
    pub exact: bool,
    /// True when the input was elided and a vowel was restored.
    pub elided: bool,
}

impl std::fmt::Debug for Entry<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {}", self.surface(), self.tag())
    }
}
impl std::fmt::Debug for Lexeme<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.lemma())
    }
}
impl std::fmt::Debug for Hit<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{:?} ({:?}){}",
            self.entry,
            self.lexeme,
            if self.exact { "" } else { " ~" }
        )
    }
}

/// Some editions write elision as a breathing-like mark on the last letter
/// (δ̓, δἰ, παῤ): turn a word-final U+0313 into an apostrophe.
fn mark_elision(w: &str) -> String {
    use unicode_normalization::UnicodeNormalization;
    let d: Vec<char> = w.nfd().collect();
    let letters: Vec<char> = d.iter().copied().filter(|c| c.is_alphabetic()).collect();
    // A breathing on a word-initial vowel group (οὐ, ἐ) is a breathing.
    let initial_vowels = letters.iter().all(|c| "αεηιουωΑΕΗΙΟΥΩ".contains(*c));
    if !letters.is_empty() && !initial_vowels && d.last() == Some(&'\u{0313}') {
        let mut s: String = d[..d.len() - 1].iter().collect();
        s.push('’');
        s.nfc().collect()
    } else {
        w.to_string()
    }
}

fn deaspirate(c: char) -> Option<char> {
    match c {
        'φ' => Some('π'),
        'θ' => Some('τ'),
        'χ' => Some('κ'),
        _ => None,
    }
}

/// Forms to try, in order: the input; lowercase (sentence-initial
/// capitals); Attic/Ionic spelling variants (ττ/σσ, ρρ/ρσ, ξυν-/συν-);
/// the later γιν- for γιγν- (γίνομαι, γινώσκω); movable ν after -σι
/// (παντάπασιν); the deictic -ί stripped (οὑτοσί, νυνί, οὐχί). Crasis
/// comes last, in [`Analyzer::analyze`].
fn variants(input: &str) -> Vec<String> {
    let mut out = vec![input.to_string()];
    let lower = input.to_lowercase();
    if lower != input {
        out.push(lower.clone());
    }
    let folded = fold(&lower);
    let mut alt = lower.replace("ττ", "σσ").replace("ρρ", "ρσ");
    if folded.starts_with("ξυ") {
        alt = alt.replacen('ξ', "σ", 1);
    }
    if alt != lower {
        out.push(alt);
    }
    let alt = lower.replace("σσ", "ττ");
    if alt != lower {
        out.push(alt);
    }
    if folded.contains("γιν") && !folded.contains("γιγν") {
        out.push(gign(&lower));
    }
    if let Some(stem) = lower.strip_suffix('ν') {
        if fold(stem).ends_with("σι") {
            out.push(stem.to_string());
        }
    }
    for suffix in ["ί", "ὶ"] {
        if let Some(stem) = lower.strip_suffix(suffix) {
            if stem.chars().count() >= 2 && !stem.ends_with(APOSTROPHES) {
                out.push(stem.to_string());
                // οὐχί → οὐχ → οὐκ/οὐ is covered by the lexicon's οὐχ
            }
        }
    }
    out
}

/// γιν → γιγν, keeping the accent on the ι (γίνεται → γίγνεται).
fn gign(w: &str) -> String {
    use unicode_normalization::UnicodeNormalization;
    let d: Vec<char> = w.nfd().collect();
    let mut out = Vec::with_capacity(d.len() + 1);
    let mut i = 0;
    while i < d.len() {
        out.push(d[i]);
        if d[i] == 'γ' && d.get(i + 1) == Some(&'ι') {
            let mut j = i + 2;
            while j < d.len() && unicode_normalization::char::is_combining_mark(d[j]) {
                j += 1;
            }
            if d.get(j) == Some(&'ν') {
                out.extend_from_slice(&d[i + 1..j]);
                out.push('γ');
                i = j;
                continue;
            }
        }
        i += 1;
    }
    out.into_iter().nfc().collect()
}

/// Crasis, marked by a coronis on the first vowel after an initial κ, τ,
/// θ or χ (Smyth §§62–69): the word after καί, τό/τά/τοῦ or ὁ, with the
/// vowels the contraction may have hidden. Returned folded (no accents):
/// the lookup folds anyway, and such a reading is never exact.
fn crasis(lower: &str) -> Vec<String> {
    use unicode_normalization::UnicodeNormalization;
    let d: Vec<char> = lower.nfd().collect();
    let Some(&first) = d.first() else {
        return Vec::new();
    };
    if !matches!(first, 'κ' | 'τ' | 'θ' | 'χ') {
        return Vec::new();
    }
    // The coronis sits on the first or second vowel letter (κἀ, τοὐ).
    let letters: Vec<usize> = (1..d.len())
        .filter(|&i| d[i].is_alphabetic())
        .take(2)
        .collect();
    let marked = letters.iter().any(|&i| {
        "αεηιουω".contains(d[i])
            && d[i + 1..]
                .iter()
                .take_while(|c| unicode_normalization::char::is_combining_mark(**c))
                .any(|&c| c == '\u{0313}')
    });
    if !marked {
        return Vec::new();
    }
    let rest = fold(&d[1..].iter().collect::<String>());
    let swaps: &[(&str, &[&str])] = &[
        ("ου", &["ο", "ε", "ου"]),
        ("αυ", &["αυ"]),
        ("οι", &["ι", "οι"]),
        ("ει", &["ει"]),
        ("α", &["α", "ε"]),
        ("η", &["η", "ε"]),
        ("ω", &["ο", "ω"]),
    ];
    let mut out = Vec::new();
    for (head, with) in swaps {
        if let Some(tail) = rest.strip_prefix(head) {
            for w in *with {
                let cand = format!("{w}{tail}");
                if !out.contains(&cand) {
                    out.push(cand);
                }
            }
            break;
        }
    }
    out
}

const APOSTROPHES: &[char] = &['\'', '’', '᾽', '\u{02BC}', '᾿'];

impl Analyzer {
    /// Build from generated forms (compiles them into an in-memory store).
    pub fn build(all: Vec<LexemeForms>) -> Self {
        let bytes = Store::build(all).expect("forms fit the store format");
        Analyzer::from_store(Store::from_bytes(Bytes::Owned(bytes)).expect("just built"))
    }

    /// From compiled store bytes (as written by [`Store::build`]).
    pub fn from_bytes(bytes: Vec<u8>) -> Self {
        Analyzer::from_store(Store::from_bytes(Bytes::Owned(bytes)).expect("valid store"))
    }

    /// Open a compiled morphology file (memory-mapped).
    pub fn open(path: &Path) -> std::io::Result<Self> {
        Ok(Analyzer::from_store(Store::open(path)?))
    }

    fn from_store(store: Store) -> Self {
        let map = Map::new(store.fst_slice()).expect("valid fst section");
        Analyzer { store, map }
    }

    /// `elided`: the input stem before the restored vowel; a reading is exact
    /// when its surface is that stem plus one vowel.
    fn lookup<'a>(&'a self, input: &str, elided: Option<&str>, out: &mut Vec<Hit<'a>>) -> bool {
        let Some(b) = self.map.get(fold(input)) else {
            return false;
        };
        let start = out.len();
        for i in self.store.key_entries(b as u32) {
            let entry = Entry {
                s: &self.store,
                id: i,
            };
            let surface = normalize_input(entry.surface());
            let exact = match elided {
                None => surface == input,
                Some(stem) => {
                    surface.starts_with(stem) && surface[stem.len()..].chars().count() == 1
                }
            };
            out.push(Hit {
                entry,
                lexeme: entry.lexeme(),
                exact,
                elided: elided.is_some(),
            });
        }
        out.len() > start
    }

    pub fn analyze(&self, word: &str) -> Vec<Hit<'_>> {
        let input = normalize_input(&mark_elision(word.trim()));
        let mut hits = Vec::new();
        for cand in variants(&input) {
            if let Some(stem) = cand.strip_suffix(APOSTROPHES) {
                // Elision; before a rough breathing the consonant is
                // aspirated (ἐφ’ ἡμῖν = ἐπί, ταῦθ’ = ταῦτα).
                let mut stems = vec![stem.to_string()];
                if let Some(c) = stem.chars().last() {
                    if let Some(plain) = deaspirate(c) {
                        let mut s = stem.to_string();
                        s.pop();
                        s.push(plain);
                        stems.push(s);
                    }
                }
                for s in &stems {
                    for v in ["ε", "α", "ο", "ι"] {
                        self.lookup(&format!("{s}{v}"), Some(s), &mut hits);
                    }
                }
            } else {
                self.lookup(&cand, None, &mut hits);
            }
            if !hits.is_empty() {
                break;
            }
        }
        if hits.is_empty() {
            // Every restoration at once: κἀ- is καί + ἀ- or ἐ- alike
            // (κἀγαθός, κἀγώ), and the tagger chooses.
            // (From the word as given: a coronis on a final vowel, χὠ,
            // is not the elision mark `mark_elision` takes it for.)
            for cand in crasis(&normalize_input(word.trim()).to_lowercase()) {
                self.lookup(&cand, None, &mut hits);
            }
        }
        hits.sort_by_key(|h| !h.exact);
        hits
    }

    pub fn entry(&self, id: u32) -> Entry<'_> {
        Entry { s: &self.store, id }
    }

    pub fn entry_count(&self) -> usize {
        self.store.n_entries as usize
    }

    /// Every entry, in key order.
    pub fn entries(&self) -> impl Iterator<Item = Entry<'_>> + '_ {
        (0..self.store.n_entries).map(|id| self.entry(id))
    }

    pub fn lexeme(&self, id: u32) -> Lexeme<'_> {
        Lexeme { s: &self.store, id }
    }

    /// The forms of a lexeme, in generation order.
    pub fn lexeme_entries(&self, id: u32) -> impl Iterator<Item = Entry<'_>> + '_ {
        self.store.lexeme_entries(id).map(|e| self.entry(e))
    }

    pub fn lexeme_count(&self) -> usize {
        self.store.n_lexemes as usize
    }

    pub fn key_count(&self) -> usize {
        self.map.len()
    }

    pub fn fst_bytes(&self) -> usize {
        self.map.as_fst().as_bytes().len()
    }

    /// Size of the compiled store in bytes.
    pub fn byte_len(&self) -> usize {
        self.store.byte_len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn later_spelling_gin() {
        assert_eq!(gign("γίνεται"), "γίγνεται");
        assert_eq!(gign("γινώσκειν"), "γιγνώσκειν");
    }

    #[test]
    fn crasis_needs_a_coronis() {
        assert!(crasis("καλός").is_empty());
        assert!(crasis("κἀγώ").contains(&"εγω".to_string()));
        assert!(crasis("τοὐναντίον").contains(&"εναντιον".to_string()));
        assert!(crasis("τοὔνομα").contains(&"ονομα".to_string()));
        assert!(crasis("θἀτέρου").contains(&"ετερου".to_string()));
    }
}
