//! The sense inventory: headline glosses with alternatives and construction
//! frames (PLAN §8.2). Curated glosses (`grammar/meaning/glosses.tsv`) come
//! first; LSJ's first translation equivalent and Wiktionary's first gloss
//! are fallbacks for lemmas not yet curated.

use epos_morph::greek::fold;
use serde::Deserialize;
use std::collections::HashMap;
use std::io::{self, BufRead};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// Written or checked by a person (status in the file says which).
    Curated,
    /// The first translation equivalent of LSJ's first sense.
    Lsj,
    /// The first gloss of the Wiktionary entry.
    Wiktionary,
    /// Built from a stem's sense and derivational operators.
    Composed,
}

#[derive(Clone, Debug)]
pub struct Sense {
    pub lemma: String,
    /// Part of speech in treebank letters (n, v, a, …), if the source says.
    pub pos: Option<u8>,
    pub gloss: String,
    pub alternatives: Vec<String>,
    pub frames: Vec<String>,
    pub source: Source,
    pub reviewed: bool,
}

impl Sense {
    /// The gloss for a voice-specific use, from notes such as
    /// "mid: begin (+gen)" or "mid/pass: obey (+dat), believe".
    pub fn voice_gloss(&self, voice: Voice) -> Option<String> {
        let wanted: &[&str] = match voice {
            Voice::Middle => &["mid", "mid/pass", "mid/intr"],
            Voice::Passive => &["pass", "mid/pass"],
        };
        self.frames
            .iter()
            .chain(&self.alternatives)
            .find_map(|note| {
                let (label, text) = note.split_once(':')?;
                let label = label.trim();
                let base = label.split('+').next().unwrap_or(label).trim();
                wanted.contains(&base).then(|| first_gloss(text))
            })
            .filter(|g| !g.is_empty())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Voice {
    Middle,
    Passive,
}

/// The first comma- or semicolon-separated item, without parentheses or a
/// leading "to " (Wiktionary glosses verbs as infinitives).
pub fn first_gloss(text: &str) -> String {
    let t = text.split([';', ',']).next().unwrap_or("");
    let mut out = String::new();
    let mut depth = 0;
    for c in t.chars() {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth -= 1,
            _ if depth == 0 => out.push(c),
            _ => {}
        }
    }
    let out = out.split_whitespace().collect::<Vec<_>>().join(" ");
    let out = ["To ", "A ", "An ", "The "]
        .iter()
        .find_map(|a| {
            out.strip_prefix(a)
                .map(|r| format!("{} {r}", a.trim().to_lowercase()))
        })
        .unwrap_or(out);
    let out = out.strip_prefix("to ").unwrap_or(&out);
    let out = ["a ", "an ", "the "]
        .iter()
        .find_map(|a| out.strip_prefix(a))
        .unwrap_or(out);
    out.to_string()
}

/// Clean a Wiktionary gloss: "that which is said: word, sentence" → "word";
/// "to loose; to loosen" → "loose".
pub fn wiktionary_headline(g: &str) -> String {
    // Cross-references carry no meaning of their own.
    const REFS: &[&str] = &[
        "synonym of",
        "adverb of",
        "alternative form",
        "alternative spelling",
        "form of",
        "see ",
    ];
    if REFS.iter().any(|r| g.to_lowercase().starts_with(r)) {
        return String::new();
    }
    let g = g.split_once(": ").map_or(g, |(_, rest)| rest);
    first_gloss(g)
}

#[derive(Deserialize)]
struct LsjEntry {
    lemma: String,
    senses: Vec<LsjSense>,
}

#[derive(Deserialize)]
struct LsjSense {
    tr: Vec<String>,
}

#[derive(Default)]
pub struct Glossary {
    curated: HashMap<String, Sense>,
    /// Curated lemmas in file order (most frequent first).
    order: Vec<String>,
    lsj: HashMap<String, String>,
    wikt: HashMap<String, String>,
    /// Folded lemma → lemmas with a gloss, best source first.
    index: HashMap<String, Vec<String>>,
}

pub fn default_dir() -> PathBuf {
    epos_morph::grammar_root()
}

fn split_list(s: &str) -> Vec<String> {
    s.split(';')
        .map(str::trim)
        .filter(|x| !x.is_empty())
        .map(String::from)
        .collect()
}

impl Glossary {
    /// Load curated glosses and LSJ fallbacks from a grammar directory.
    pub fn load(grammar: &Path) -> io::Result<Glossary> {
        let mut g = Glossary::default();
        let text = std::fs::read_to_string(grammar.join("meaning/glosses.tsv"))?;
        for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
            let c: Vec<&str> = line.split('\t').collect();
            if c.len() < 6 || c[2].is_empty() {
                continue;
            }
            g.order.push(c[0].to_string());
            g.curated.insert(
                c[0].to_string(),
                Sense {
                    lemma: c[0].into(),
                    pos: c[1].bytes().next(),
                    gloss: c[2].into(),
                    alternatives: split_list(c[3]),
                    frames: split_list(c[4]),
                    source: Source::Curated,
                    reviewed: c[5] == "ok",
                },
            );
        }
        let lsj = grammar.join("lexicon/lsj/senses.jsonl");
        if lsj.exists() {
            for line in io::BufReader::new(std::fs::File::open(lsj)?).lines() {
                let Ok(e) = serde_json::from_str::<LsjEntry>(&line?) else {
                    continue;
                };
                if let Some(tr) = e.senses.iter().flat_map(|s| s.tr.first()).next() {
                    let h = first_gloss(tr);
                    if !h.is_empty() {
                        g.lsj.entry(e.lemma).or_insert(h);
                    }
                }
            }
        }
        g.reindex();
        Ok(g)
    }

    /// Add Wiktionary headlines (lemma, raw gloss), e.g. from the analyzer's
    /// lexemes, as a fallback between curated glosses and LSJ.
    pub fn add_wiktionary<'a>(&mut self, items: impl IntoIterator<Item = (&'a str, &'a str)>) {
        for (lemma, gloss) in items {
            let h = wiktionary_headline(gloss);
            if !h.is_empty() {
                self.wikt.entry(lemma.to_string()).or_insert(h);
            }
        }
        self.reindex();
    }

    fn reindex(&mut self) {
        let mut index: HashMap<String, Vec<String>> = HashMap::new();
        let mut wikt: Vec<&String> = self.wikt.keys().collect();
        let mut lsj: Vec<&String> = self.lsj.keys().collect();
        wikt.sort();
        lsj.sort();
        for l in self.order.iter().chain(wikt).chain(lsj) {
            let v = index.entry(fold(l)).or_default();
            if !v.contains(l) {
                v.push(l.clone());
            }
        }
        self.index = index;
    }

    /// Every glossed lemma under its folded form, for dictionary search.
    pub fn folded_index(&self) -> impl Iterator<Item = (&str, &[String])> {
        self.index.iter().map(|(k, v)| (k.as_str(), v.as_slice()))
    }

    /// Lemmas with a gloss whose folded form is `folded`, best source first.
    pub fn by_folded(&self, folded: &str) -> &[String] {
        self.index.get(folded).map_or(&[], Vec::as_slice)
    }

    /// The sense of a lemma from any source, without a gloss supplied by
    /// the caller: curated, else Wiktionary, else LSJ.
    pub fn lookup(&self, lemma: &str) -> Option<Sense> {
        self.sense(lemma, self.wikt.get(lemma).map_or("", String::as_str))
    }

    /// As `lookup`, but never from a curated entry: for evaluating
    /// composition against held-out lemmas.
    pub fn uncurated(&self, lemma: &str) -> Option<Sense> {
        let (gloss, source) = match (self.wikt.get(lemma), self.lsj.get(lemma)) {
            (Some(w), _) => (w.clone(), Source::Wiktionary),
            (None, Some(l)) => (l.clone(), Source::Lsj),
            _ => return None,
        };
        Some(Sense {
            lemma: lemma.into(),
            pos: None,
            gloss,
            alternatives: Vec::new(),
            frames: Vec::new(),
            source,
            reviewed: false,
        })
    }

    pub fn curated_count(&self) -> usize {
        self.curated.len()
    }

    pub fn curated(&self, lemma: &str) -> Option<&Sense> {
        self.curated.get(lemma)
    }

    pub fn curated_iter(&self) -> impl Iterator<Item = &Sense> {
        self.curated.values()
    }

    /// The best sense for a lemma: curated, else LSJ, else the
    /// Wiktionary gloss the analyzer carries.
    pub fn sense(&self, lemma: &str, wiktionary: &str) -> Option<Sense> {
        if let Some(s) = self.curated.get(lemma) {
            return Some(s.clone());
        }
        let wikt = wiktionary_headline(wiktionary);
        let (gloss, source) = if !wikt.is_empty() {
            (wikt, Source::Wiktionary)
        } else {
            (self.lsj.get(lemma)?.clone(), Source::Lsj)
        };
        Some(Sense {
            lemma: lemma.into(),
            pos: None,
            gloss,
            alternatives: Vec::new(),
            frames: Vec::new(),
            source,
            reviewed: false,
        })
    }

    /// LSJ's headline for a lemma, if it has one.
    pub fn lsj(&self, lemma: &str) -> Option<&str> {
        self.lsj.get(lemma).map(String::as_str)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleaning() {
        assert_eq!(
            wiktionary_headline("to loose; to loosen; to untie"),
            "loose"
        );
        assert_eq!(
            wiktionary_headline("that which is said: word, sentence, speech"),
            "word"
        );
        assert_eq!(first_gloss(" obey (+dat), believe"), "obey");
    }

    #[test]
    fn voice_notes() {
        let s = Sense {
            lemma: "ἄρχω".into(),
            pos: Some(b'v'),
            gloss: "rule".into(),
            alternatives: vec!["begin".into()],
            frames: vec!["+gen: rule".into(), "mid: begin (+gen)".into()],
            source: Source::Curated,
            reviewed: false,
        };
        assert_eq!(s.voice_gloss(Voice::Middle).as_deref(), Some("begin"));
        assert_eq!(s.voice_gloss(Voice::Passive), None);
    }
}
