//! Lemma comparison across conventions (as in `tools/eval/coverage.py`):
//! no diacritics or homograph numbers, Attic ττ/ρρ/ξυν- folded into
//! σσ/ρσ/συν-, and the equivalences of `grammar/lexicon/lemma-equivalences.tsv`.

use epos_morph::greek::fold;
use std::collections::HashMap;
use std::path::Path;

pub fn key(lemma: &str) -> String {
    let k = fold(lemma.trim_end_matches(|c: char| c.is_ascii_digit()))
        .replace("ττ", "σσ")
        .replace("ρρ", "ρσ");
    match k.strip_prefix("ξυ") {
        Some(rest) => format!("συ{rest}"),
        None => k,
    }
}

#[derive(Default)]
pub struct Equivalences(HashMap<String, String>);

impl Equivalences {
    pub fn load(grammar: &Path) -> Equivalences {
        let mut m = HashMap::new();
        let text = std::fs::read_to_string(grammar.join("lexicon/lemma-equivalences.tsv"))
            .unwrap_or_default();
        for line in text
            .lines()
            .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        {
            let names: Vec<String> = line.split('\t').map(key).collect();
            for n in &names {
                m.insert(n.clone(), names[0].clone());
            }
        }
        Equivalences(m)
    }

    pub fn key(&self, lemma: &str) -> String {
        let k = key(lemma);
        self.0.get(&k).cloned().unwrap_or(k)
    }

    pub fn same(&self, a: &str, b: &str) -> bool {
        self.key(a) == self.key(b)
    }
}
