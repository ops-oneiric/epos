//! Golden Attic paradigms (tests/fixtures/attic-paradigms.txt) against the
//! full engine: Wiktionary lexicon + paradigm rules + listed tables.

use std::collections::BTreeSet;

use epos_morph::{generate_all, Grammar, Lexicon, Src};
use unicode_normalization::UnicodeNormalization;

const FIXTURE: &str = include_str!("fixtures/attic-paradigms.txt");
const POS_PREFIXES: &[&str] = &["noun", "adj", "pron", "article", "num"];

struct Block {
    lemma: String,
    prefix: String,
    cells: Vec<(String, BTreeSet<String>)>,
}

fn nfc(s: &str) -> String {
    s.nfc().collect()
}

fn expand(forms: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for f in forms.split('/') {
        match f.split_once("(ν)") {
            Some((a, b)) => {
                out.insert(nfc(&format!("{a}{b}")));
                out.insert(nfc(&format!("{a}ν{b}")));
            }
            None => {
                out.insert(nfc(f));
            }
        }
    }
    out
}

fn blocks() -> Vec<Block> {
    let mut out: Vec<Block> = Vec::new();
    for line in FIXTURE.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut parts = line.split_whitespace();
        let first = parts.next().unwrap();
        if first == "@" {
            out.push(Block {
                lemma: nfc(parts.next().unwrap()),
                prefix: parts.next().unwrap().to_string(),
                cells: Vec::new(),
            });
        } else {
            let forms = parts.next().expect("cell needs a form");
            out.last_mut()
                .expect("cell before block")
                .cells
                .push((first.to_string(), expand(forms)));
        }
    }
    out
}

fn tag_name(prefix: &str, key: &str) -> String {
    if prefix == "-" {
        key.to_string()
    } else if POS_PREFIXES.contains(&prefix) {
        format!("{prefix} {key}")
    } else {
        format!("{prefix}.{key}")
    }
}

#[test]
fn golden_paradigms() {
    let bs = blocks();
    assert!(bs.len() >= 30, "at least 30 fixture paradigms");
    let lemmas: Vec<String> = bs.iter().map(|b| b.lemma.clone()).collect();
    let refs: Vec<&str> = lemmas.iter().map(String::as_str).collect();
    let lex = Lexicon::load(&epos_morph::lexicon::default_dir())
        .expect("lexicon")
        .filtered(&refs);
    let all = generate_all(&Grammar::load(), &lex);
    let mut failures = Vec::new();
    for b in &bs {
        for (key, want) in &b.cells {
            let tag = tag_name(&b.prefix, key);
            let got: BTreeSet<String> = all
                .iter()
                .filter(|l| l.lemma == b.lemma)
                .flat_map(|l| &l.forms)
                .filter(|f| f.tag.readable() == tag && f.src != Src::Variant)
                .map(|f| f.surface.clone())
                .collect();
            if &got != want {
                failures.push(format!("{} {tag}: want {want:?}, got {got:?}", b.lemma));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} cells wrong:\n{}",
        failures.len(),
        failures.join("\n")
    );
}
