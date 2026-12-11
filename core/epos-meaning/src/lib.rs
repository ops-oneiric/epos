//! Epos meaning layer (PLAN §8.2–8.5): the sense inventory, compositional
//! meaning for unglossed derivatives and compounds, and the realisation of
//! Greek morphological features in English.
//! See `docs/adr/0003-meaning-model.md`.

pub mod derive;
pub mod english;
pub mod glossary;
pub mod realize;

pub use glossary::{Glossary, Sense, Source};
pub use realize::{realize, realize_with, Options, Reading};

use epos_morph::{Analyzer, Hit};

/// One analysis of a Greek word with its English renderings.
pub struct Gloss<'a> {
    pub hit: Hit<'a>,
    pub sense: Option<Sense>,
    pub readings: Vec<Reading>,
}

/// Analyse a word and render every analysis in English.
pub fn gloss_word<'a>(an: &'a Analyzer, gl: &Glossary, word: &str) -> Vec<Gloss<'a>> {
    an.analyze(word)
        .into_iter()
        .map(|hit| {
            let sense = gl
                .sense(hit.lexeme.lemma(), hit.lexeme.gloss())
                .or_else(|| derive::compose(gl, hit.lexeme.lemma()));
            let readings = sense
                .as_ref()
                .map(|s| realize(&hit.entry.tag(), s))
                .unwrap_or_default();
            Gloss {
                hit,
                sense,
                readings,
            }
        })
        .collect()
}
