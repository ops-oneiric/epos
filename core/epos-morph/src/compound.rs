//! Compound verbs built from a preverb and a simplex in the lexicon
//! (ADR-002, "lexicon gaps"; the Python twin is `tools/ingest/compounds.py`,
//! which decides which compounds the supplement lists).
//!
//! A supplement entry names its simplex and preverbs instead of carrying
//! the forms: `{"lemma": "ἐξελέγχω", "of": ["ἐλέγχω"], "preverbs": ["ἐκ"]}`.
//! [`expand`] prefixes the simplex's stems, override forms and table
//! cells: the elided preverb before a vowel (ἠλεγχ → ἐξηλεγχ, ἐγραψ →
//! ἀπεγραψ), aspirated before a rough breathing (αἱρ → ἀφαιρ), the whole
//! preverb, assimilated, before a consonant (βαλλ → συμβαλλ), and ρ
//! doubled after a vowel (ῥιπτ → ἀπορριπτ).

use unicode_normalization::UnicodeNormalization;

use crate::lexicon::{Conj, TableCell, VerbLex};

const SMOOTH: char = '\u{313}';
const ROUGH: char = '\u{314}';

/// (preverb, whole, elided, aspirated)
const PREVERBS: &[(&str, &str, &str, &str)] = &[
    ("ἀμφι", "ἀμφι", "ἀμφ", "ἀμφ"),
    ("ἀνα", "ἀνα", "ἀν", "ἀν"),
    ("ἀντι", "ἀντι", "ἀντ", "ἀνθ"),
    ("ἀπο", "ἀπο", "ἀπ", "ἀφ"),
    ("δια", "δια", "δι", "δι"),
    ("εἰσ", "εἰσ", "εἰσ", "εἰσ"),
    ("ἐκ", "ἐκ", "ἐξ", "ἐξ"),
    ("ἐν", "ἐν", "ἐν", "ἐν"),
    ("ἐπι", "ἐπι", "ἐπ", "ἐφ"),
    ("κατα", "κατα", "κατ", "καθ"),
    ("μετα", "μετα", "μετ", "μεθ"),
    ("παρα", "παρα", "παρ", "παρ"),
    ("περι", "περι", "περι", "περι"),
    ("προ", "προ", "προ", "προ"),
    ("προσ", "προσ", "προσ", "προσ"),
    ("συν", "συν", "συν", "συν"),
    ("ὑπερ", "ὑπερ", "ὑπερ", "ὑπερ"),
    ("ὑπο", "ὑπο", "ὑπ", "ὑφ"),
];

fn is_vowel(c: char) -> bool {
    matches!(c, 'α' | 'ε' | 'η' | 'ι' | 'ο' | 'υ' | 'ω')
}

/// The base letter of a character, lowercase.
fn base(c: char) -> char {
    c.nfd()
        .next()
        .unwrap_or(c)
        .to_lowercase()
        .next()
        .unwrap_or(c)
}

/// The stem without its initial breathing, and whether that was rough.
fn strip_breathing(stem: &str) -> (String, bool) {
    let mut out = String::new();
    let (mut rough, mut seen) = (false, 0);
    for c in stem.nfd() {
        let combining = unicode_normalization::char::is_combining_mark(c);
        if !combining {
            seen += 1;
        }
        if (c == SMOOTH || c == ROUGH) && seen <= 2 {
            rough |= c == ROUGH;
            continue;
        }
        out.push(c);
    }
    (out.nfc().collect(), rough)
}

/// ἐν and σύν before a consonant: ἐμ-, συγ-, συλ-, συρ-, συ-.
fn nasal(pre: &str, next: char, after: char) -> String {
    let stem: String = {
        let mut c: Vec<char> = pre.chars().collect();
        c.pop();
        c.into_iter().collect()
    };
    match next {
        'β' | 'π' | 'φ' | 'ψ' | 'μ' => format!("{stem}μ"),
        'γ' | 'κ' | 'χ' | 'ξ' => format!("{stem}γ"),
        'λ' => format!("{stem}λ"),
        'ρ' if pre == "συν" => "συρ".into(),
        'ζ' if pre == "συν" => "συ".into(),
        'σ' if pre == "συν" && !is_vowel(after) => "συ".into(),
        _ => pre.into(),
    }
}

/// `pre` joined to a stem or form.
pub fn join(pre: &str, stem: &str) -> String {
    let Some(&(_, whole, elided, aspirated)) = PREVERBS.iter().find(|p| p.0 == pre) else {
        return format!("{pre}{stem}");
    };
    let (s, rough) = strip_breathing(stem);
    let mut letters = s.chars().map(base);
    let first = letters.next().unwrap_or(' ');
    let joined = if is_vowel(first) {
        format!("{}{s}", if rough { aspirated } else { elided })
    } else if first == 'ρ' {
        let double = whole.chars().last().is_some_and(is_vowel);
        format!("{whole}{}{s}", if double { "ρ" } else { "" })
    } else if pre == "ἐν" || pre == "συν" {
        format!("{}{s}", nasal(whole, first, letters.next().unwrap_or(' ')))
    } else {
        format!("{whole}{s}")
    };
    joined.nfc().collect()
}

/// Every alternative of an override value ("ἐδίδοσαν, ἐδίδουν", "x/y").
fn join_forms(pre: &str, value: &str) -> String {
    value
        .split(", ")
        .map(|part| {
            part.split('/')
                .map(|f| join(pre, f))
                .collect::<Vec<_>>()
                .join("/")
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// Override keys that hold forms: table slots ("6") and cell codes ("AI3P").
fn is_form_key(k: &str) -> bool {
    let b = k.as_bytes();
    k.bytes().all(|c| c.is_ascii_digit())
        || (b.len() >= 2
            && matches!(b[0], b'A' | b'M' | b'P')
            && matches!(b[1], b'I' | b'C' | b'S' | b'O' | b'P' | b'N')
            && k.bytes()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit()))
}

fn prefix_conj(preverbs: &[String], conj: &[Conj]) -> Vec<Conj> {
    conj.iter()
        .map(|c| {
            let mut c = c.clone();
            for pre in preverbs.iter().rev() {
                c.stems = c.stems.iter().map(|s| join(pre, s)).collect();
                for (k, v) in c.overrides.iter_mut() {
                    if is_form_key(k) {
                        *v = join_forms(pre, v);
                    }
                }
            }
            c
        })
        .collect()
}

fn prefix_tables(preverbs: &[String], tables: &[TableCell]) -> Vec<TableCell> {
    tables
        .iter()
        .map(|(title, form, tags)| {
            let mut form = form.clone();
            for pre in preverbs.iter().rev() {
                form = join_forms(pre, &form);
            }
            (title.clone(), form, tags.clone())
        })
        .collect()
}

/// Fill in supplement entries that name a simplex (`of`) from the verbs
/// already loaded. An entry with `only` takes just those tense classes
/// (the ones a Wiktionary compound lacks) and no table cells, since an
/// entry with cells is generated from its cells alone.
pub fn expand(base_verbs: &[VerbLex], entries: &mut [VerbLex]) {
    for e in entries.iter_mut().filter(|e| !e.of.is_empty()) {
        let mut conj = Vec::new();
        let mut tables = Vec::new();
        for s in base_verbs.iter().filter(|v| e.of.contains(&v.lemma)) {
            conj.extend(prefix_conj(&e.preverbs, &s.conj));
            if e.only.is_none() {
                tables.extend(prefix_tables(&e.preverbs, &s.tables));
            }
        }
        if let Some(only) = &e.only {
            conj.retain(|c| only.contains(&c.class));
        }
        e.conj = conj;
        e.tables = tables;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joins_like_attic() {
        for (pre, stem, want) in [
            ("ἀπο", "ἐγρᾰψ", "ἀπεγρᾰψ"),
            ("ἀπο", "αἱρ", "ἀφαιρ"),
            ("συν", "βαλλ", "συμβαλλ"),
            ("ἐκ", "ἠλεγχ", "ἐξηλεγχ"),
            ("ἐκ", "ἐλεγξ", "ἐξελεγξ"),
            ("συν", "στελλ", "συστελλ"),
            ("ἀπο", "ῥιπτ", "ἀπορριπτ"),
            ("ἐν", "πῑπτ", "ἐμπῑπτ"),
            ("κατα", "ἑστη", "καθεστη"),
            ("κατα", "γνῶναι", "καταγνῶναι"),
            ("κατα", "ἔγνω", "κατέγνω"),
        ] {
            assert_eq!(join(pre, stem), want, "{pre} + {stem}");
        }
    }
}
