//! Loads the lexicon produced by `tools/ingest/kaikki.py`
//! (`grammar/lexicon/wikt/*.jsonl`).

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;
use serde::Deserialize;

#[derive(Deserialize, Debug, Clone)]
pub struct Conj {
    pub class: String,
    pub stems: Vec<String>,
    #[serde(default)]
    pub overrides: BTreeMap<String, String>,
}

/// A table cell: (header, form, Wiktionary tags).
pub type TableCell = (String, String, Vec<String>);

#[derive(Deserialize, Debug, Clone)]
pub struct VerbLex {
    pub lemma: String,
    pub head: String,
    #[serde(default)]
    pub conj: Vec<Conj>,
    #[serde(default)]
    pub tables: Vec<TableCell>,
    #[serde(default)]
    pub gloss: String,
    /// A compound in the supplement: its simplex lemmas and preverbs, and
    /// optionally just the tense classes to take (see `compound::expand`).
    #[serde(default)]
    pub of: Vec<String>,
    #[serde(default)]
    pub preverbs: Vec<String>,
    #[serde(default)]
    pub only: Option<Vec<String>>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct NounLex {
    pub lemma: String,
    pub head: String,
    #[serde(default)]
    pub proper: bool,
    #[serde(default)]
    pub decl: Vec<BTreeMap<String, String>>,
    pub gen: Option<String>,
    #[serde(default)]
    pub genders: Vec<String>,
    #[serde(default)]
    pub tables: Vec<TableCell>,
    #[serde(default)]
    pub gloss: String,
}

#[derive(Deserialize, Debug, Clone)]
pub struct HeadTpl {
    pub name: String,
    #[serde(default)]
    pub args: BTreeMap<String, String>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct AdjLex {
    pub lemma: String,
    pub head: String,
    #[serde(default)]
    pub decl: Vec<BTreeMap<String, String>>,
    #[serde(default)]
    pub heads: Vec<HeadTpl>,
    #[serde(default)]
    pub tables: Vec<TableCell>,
    #[serde(default)]
    pub gloss: String,
}

#[derive(Deserialize, Debug, Clone)]
pub struct OtherLex {
    pub lemma: String,
    pub head: String,
    pub pos: String,
    #[serde(default)]
    pub gloss: String,
}

#[derive(Deserialize, Debug, Clone)]
pub struct ListedRow {
    pub lemma: String,
    pub pos: String,
    pub form: String,
    pub tags: Vec<String>,
    #[serde(default)]
    pub gloss: String,
}

#[derive(Default)]
pub struct Lexicon {
    pub verbs: Vec<VerbLex>,
    pub nouns: Vec<NounLex>,
    pub adjectives: Vec<AdjLex>,
    pub other: Vec<OtherLex>,
    pub listed: Vec<ListedRow>,
}

fn read_jsonl<T: DeserializeOwned>(path: &Path) -> std::io::Result<Vec<T>> {
    let mut out = Vec::new();
    for (i, line) in BufReader::new(File::open(path)?).lines().enumerate() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        match serde_json::from_str(&line) {
            Ok(v) => out.push(v),
            Err(e) => eprintln!("{}:{}: skipped: {e}", path.display(), i + 1),
        }
    }
    Ok(out)
}

/// `grammar/lexicon/wikt` in this repository.
pub fn default_dir() -> PathBuf {
    crate::grammar_root().join("lexicon/wikt")
}

impl Lexicon {
    /// Load `dir` (grammar/lexicon/wikt) and, if present, its sibling
    /// `supplement/` (LSJ gap fill, same format).
    pub fn load(dir: &Path) -> std::io::Result<Lexicon> {
        let mut lex = Lexicon {
            verbs: read_jsonl(&dir.join("verbs.jsonl"))?,
            nouns: read_jsonl(&dir.join("nouns.jsonl"))?,
            adjectives: read_jsonl(&dir.join("adjectives.jsonl"))?,
            other: read_jsonl(&dir.join("other.jsonl"))?,
            listed: read_jsonl(&dir.join("listed.jsonl"))?,
        };
        if let Some(sup) = dir.parent().map(|p| p.join("supplement")) {
            // Generated files (tools/ingest/supplement.py) and hand-written
            // ones beside them (`nouns-manual.jsonl`: forms checked in Smyth).
            for name in ["verbs", "nouns", "adjectives", "other", "listed"] {
                for file in [format!("{name}.jsonl"), format!("{name}-manual.jsonl")] {
                    let path = sup.join(&file);
                    if !path.exists() {
                        continue;
                    }
                    match name {
                        "verbs" => {
                            let mut more: Vec<VerbLex> = read_jsonl(&path)?;
                            crate::compound::expand(&lex.verbs, &mut more);
                            lex.verbs.extend(more);
                        }
                        "nouns" => lex.nouns.extend(read_jsonl(&path)?),
                        "adjectives" => lex.adjectives.extend(read_jsonl(&path)?),
                        "other" => lex.other.extend(read_jsonl(&path)?),
                        _ => lex.listed.extend(read_jsonl(&path)?),
                    }
                }
            }
        }
        Ok(lex)
    }

    /// Keep only entries whose lemma is in `lemmas` (for fast tests).
    pub fn filtered(mut self, lemmas: &[&str]) -> Lexicon {
        use unicode_normalization::UnicodeNormalization;
        let keep: Vec<String> = lemmas.iter().map(|l| l.nfc().collect()).collect();
        let k = |l: &String| keep.contains(l);
        self.verbs.retain(|e| k(&e.lemma));
        self.nouns.retain(|e| k(&e.lemma));
        self.adjectives.retain(|e| k(&e.lemma));
        self.other.retain(|e| k(&e.lemma));
        self.listed.retain(|e| k(&e.lemma));
        self
    }
}
