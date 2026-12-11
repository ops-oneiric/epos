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

/// One line of `grammar/lexicon/corrections.jsonl`.
#[derive(Deserialize, Debug)]
pub struct Correction {
    pub lemma: String,
    #[serde(default)]
    pub drop: Vec<Drop>,
    #[serde(default)]
    pub add: Vec<Add>,
}

/// Cells to remove: this form (or any form, if empty), in this table
/// (or any), carrying at least these tags.
#[derive(Deserialize, Debug)]
pub struct Drop {
    #[serde(default)]
    pub form: String,
    #[serde(default)]
    pub header: String,
    #[serde(default)]
    pub tags: Vec<String>,
}

impl Drop {
    fn matches(&self, form: &str, header: &str, tags: &[String]) -> bool {
        (self.form.is_empty() || plain(&self.form) == plain(form))
            && (self.header.is_empty() || self.header == header)
            && self.tags.iter().all(|t| tags.contains(t))
    }
}

/// A cell to add, put before the table's own cells.
#[derive(Deserialize, Debug)]
pub struct Add {
    pub header: String,
    pub form: String,
    pub tags: Vec<String>,
}

/// NFC without the length marks (breve, macron) Wiktionary adds.
fn plain(s: &str) -> String {
    use unicode_normalization::UnicodeNormalization;
    s.nfd()
        .filter(|&c| c != '\u{306}' && c != '\u{304}')
        .nfc()
        .collect()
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
        lex.mark_comparatives();
        if let Some(path) = dir.parent().map(|p| p.join("corrections.jsonl")) {
            if path.exists() {
                lex.correct(&read_jsonl(&path)?);
            }
        }
        Ok(lex)
    }

    /// An adjective that another adjective names as its comparative
    /// (ἀγαθός → ἀμείνων) is declined as a comparative, with the Attic
    /// short forms ἀμείνω, ἀμείνους (Smyth 293). The LSJ supplement does
    /// not mark them.
    fn mark_comparatives(&mut self) {
        let comps: std::collections::HashSet<String> = self
            .adjectives
            .iter()
            .flat_map(|a| a.decl.iter())
            .filter_map(|d| d.get("comp"))
            .flat_map(|l| l.split(['/', ',']).map(|x| plain(x.trim())))
            .collect();
        for a in &mut self.adjectives {
            if !comps.contains(&plain(&a.lemma)) {
                continue;
            }
            for d in &mut a.decl {
                if !d.contains_key("deg") && d.get("2").is_some_and(|f| plain(f) == "ον") {
                    d.insert("deg".into(), "comp".into());
                }
            }
        }
    }

    /// Apply `grammar/lexicon/corrections.jsonl`: forms in Wiktionary's
    /// tables that are wrong for Attic, each checked against Smyth.
    fn correct(&mut self, fixes: &[Correction]) {
        for fx in fixes {
            let drop = |form: &str, header: &str, tags: &[String]| {
                fx.drop.iter().any(|d| d.matches(form, header, tags))
            };
            let lemma = plain(&fx.lemma);
            let mut done = false;
            let mut fix_cells = |cells: &mut Vec<TableCell>| {
                cells.retain(|(h, f, t)| !drop(f, h, t));
                let add = fx
                    .add
                    .iter()
                    .map(|a| (a.header.clone(), a.form.clone(), a.tags.clone()));
                cells.splice(0..0, add);
                done = true;
            };
            for v in self
                .verbs
                .iter_mut()
                .filter(|v| plain(&v.lemma) == lemma && !v.tables.is_empty())
            {
                fix_cells(&mut v.tables);
            }
            for n in self
                .nouns
                .iter_mut()
                .filter(|n| plain(&n.lemma) == lemma && !n.tables.is_empty())
            {
                fix_cells(&mut n.tables);
            }
            for a in self
                .adjectives
                .iter_mut()
                .filter(|a| plain(&a.lemma) == lemma && !a.tables.is_empty())
            {
                fix_cells(&mut a.tables);
            }
            let before = self.listed.len();
            self.listed
                .retain(|r| plain(&r.lemma) != lemma || !drop(&r.form, "", &r.tags));
            if !done && before == self.listed.len() && fx.add.is_empty() {
                eprintln!("corrections.jsonl: {}: nothing to correct", fx.lemma);
            }
        }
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
