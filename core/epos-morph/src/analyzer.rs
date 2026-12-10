//! Analysis by lookup: every generated form is indexed under its folded key
//! (no diacritics) in a minimal finite-state map, so analysis is a single
//! FST lookup. Matches whose diacritics also agree exactly rank first.
//! Elided forms (δ’, ἀπ’) are restored by trying each short vowel.

use std::collections::BTreeMap;

use fst::Map;

use crate::generate::{Gen, LexemeForms};
use crate::greek::{fold, normalize_input};

pub struct Lexeme {
    pub lemma: String,
    pub gloss: String,
}

pub struct Entry {
    pub lexeme: u32,
    pub gen: Gen,
}

pub struct Analyzer {
    lexemes: Vec<Lexeme>,
    entries: Vec<Entry>,
    buckets: Vec<Vec<u32>>,
    map: Map<Vec<u8>>,
}

#[derive(Debug, Clone, Copy)]
pub struct Hit<'a> {
    pub entry: &'a Entry,
    pub lexeme: &'a Lexeme,
    /// True when the input's accents, breathings and iota subscripts match.
    pub exact: bool,
    /// True when the input was elided and a vowel was restored.
    pub elided: bool,
}

impl std::fmt::Debug for Entry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {}", self.gen.surface, self.gen.tag)
    }
}
impl std::fmt::Debug for Lexeme {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.lemma)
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
/// the deictic -ί stripped (οὑτοσί, νυνί, οὐχί).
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

const APOSTROPHES: &[char] = &['\'', '’', '᾽', '\u{02BC}', '᾿'];

impl Analyzer {
    pub fn build(all: Vec<LexemeForms>) -> Self {
        let mut lexemes = Vec::with_capacity(all.len());
        let mut entries = Vec::new();
        for lf in all {
            let idx = lexemes.len() as u32;
            lexemes.push(Lexeme {
                lemma: lf.lemma,
                gloss: lf.gloss,
            });
            entries.extend(lf.forms.into_iter().map(|gen| Entry { lexeme: idx, gen }));
        }
        let mut keyed: BTreeMap<String, Vec<u32>> = BTreeMap::new();
        for (i, e) in entries.iter().enumerate() {
            keyed
                .entry(fold(&e.gen.surface))
                .or_default()
                .push(i as u32);
        }
        let mut buckets = Vec::with_capacity(keyed.len());
        let map = Map::from_iter(keyed.into_iter().map(|(k, v)| {
            buckets.push(v);
            (k, (buckets.len() - 1) as u64)
        }))
        .expect("keys are sorted and unique");
        Analyzer {
            lexemes,
            entries,
            buckets,
            map,
        }
    }

    /// `elided`: the input stem before the restored vowel; a reading is exact
    /// when its surface is that stem plus one vowel.
    fn lookup<'a>(&'a self, input: &str, elided: Option<&str>, out: &mut Vec<Hit<'a>>) -> bool {
        let Some(b) = self.map.get(fold(input)) else {
            return false;
        };
        let start = out.len();
        for &i in &self.buckets[b as usize] {
            let entry = &self.entries[i as usize];
            let surface = normalize_input(&entry.gen.surface);
            let exact = match elided {
                None => surface == input,
                Some(stem) => {
                    surface.starts_with(stem) && surface[stem.len()..].chars().count() == 1
                }
            };
            out.push(Hit {
                entry,
                lexeme: &self.lexemes[entry.lexeme as usize],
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
        hits.sort_by_key(|h| !h.exact);
        hits
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub fn lexeme(&self, i: u32) -> &Lexeme {
        &self.lexemes[i as usize]
    }

    pub fn lexeme_count(&self) -> usize {
        self.lexemes.len()
    }

    pub fn key_count(&self) -> usize {
        self.map.len()
    }

    pub fn fst_bytes(&self) -> usize {
        self.map.as_fst().as_bytes().len()
    }
}
