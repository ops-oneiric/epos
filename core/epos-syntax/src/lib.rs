//! Epos syntax (PLAN §9.1, L0–L3): normalisation and tokenisation,
//! morphological disambiguation over the analyzer's candidates, and
//! dependency parsing. See `docs/adr/0004-greek-to-english-engine.md`.

pub mod conll;
pub mod lemma;
pub mod parser;
pub mod perceptron;
pub mod tagger;
pub mod token;

use epos_morph::{Analyzer, Tag};
use perceptron::Model;
use std::path::PathBuf;

/// `grammar/models`, or `$EPOS_MODELS` (for experiments).
pub fn models_dir() -> PathBuf {
    match std::env::var_os("EPOS_MODELS") {
        Some(d) => PathBuf::from(d),
        None => epos_morph::grammar_root().join("models"),
    }
}

/// One analysed and parsed token.
#[derive(Clone, Debug)]
pub struct Word {
    pub form: String,
    pub lemma: String,
    pub tag: Tag,
    /// 0 = root; otherwise the 1-based index of the head word.
    pub head: usize,
    pub rel: String,
    /// How the analysis was found (analyzer, memory, guess…).
    pub source: tagger::Source,
    /// Other candidate analyses the tagger rejected.
    pub alternatives: Vec<(String, Tag)>,
}

pub struct Pipeline {
    pub analyzer: Analyzer,
    pub tagger: tagger::Tagger<Model>,
    pub parser: parser::Parser<Model>,
}

impl Pipeline {
    pub fn load() -> std::io::Result<Pipeline> {
        let dir = models_dir();
        Ok(Pipeline {
            analyzer: epos_morph::load_analyzer()?,
            tagger: tagger::Tagger::load(&dir.join("tagger.bin"))?,
            parser: parser::Parser::load(&dir.join("parser.bin"))?,
        })
    }

    /// Split text into sentences at full stops, question marks and colons
    /// (ano teleia), keeping the punctuation.
    pub fn sentences(text: &str) -> Vec<Vec<String>> {
        let norm = token::normalise(text);
        let mut out = vec![Vec::new()];
        for t in token::tokenize(&norm) {
            let end = matches!(t.text.as_str(), "." | ";" | "·" | "!");
            out.last_mut().unwrap().push(t.text);
            if end {
                out.push(Vec::new());
            }
        }
        out.retain(|s| !s.is_empty());
        out
    }

    /// Lemma and tag of each form in context, without parsing: what the
    /// reader's library stores for every word (PLAN §5.5).
    pub fn tag(&self, forms: &[String]) -> Vec<(String, Tag)> {
        let cands: Vec<Vec<tagger::Cand>> = forms
            .iter()
            .map(|f| tagger::candidates(&self.analyzer, &self.tagger.memory, f, None))
            .collect();
        let cx = tagger::Context::new(forms, &cands);
        let chosen = self.tagger.tag(&cx);
        (0..forms.len())
            .map(|i| {
                let c = &cands[i][chosen[i]];
                (c.lemma.clone(), c.tag)
            })
            .collect()
    }

    pub fn analyse(&self, forms: &[String]) -> Vec<Word> {
        let cands: Vec<Vec<tagger::Cand>> = forms
            .iter()
            .map(|f| tagger::candidates(&self.analyzer, &self.tagger.memory, f, None))
            .collect();
        let cx = tagger::Context::new(forms, &cands);
        let chosen = self.tagger.tag(&cx);
        let mut nodes = vec![parser::Node::root()];
        for (i, f) in forms.iter().enumerate() {
            let c = &cands[i][chosen[i]];
            nodes.push(parser::Node {
                form: tagger::lower(f),
                lemma: c.lemma.clone(),
                tag: c.tag,
            });
        }
        let (heads, rels) = self.parser.parse(&nodes);
        forms
            .iter()
            .enumerate()
            .map(|(i, f)| {
                let c = &cands[i][chosen[i]];
                Word {
                    form: f.clone(),
                    lemma: c.lemma.clone(),
                    tag: c.tag,
                    head: heads[i + 1],
                    rel: rels[i + 1].clone(),
                    source: c.src,
                    alternatives: cands[i]
                        .iter()
                        .enumerate()
                        .filter(|(k, _)| *k != chosen[i])
                        .map(|(_, c)| (c.lemma.clone(), c.tag))
                        .collect(),
                }
            })
            .collect()
    }
}
