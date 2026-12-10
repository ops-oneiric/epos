//! Epos morphology engine.
//!
//! Generation runs by rule: underlying morphemes → morphotactics → accent →
//! contraction → surface, driven by the paradigm data in `grammar/paradigms`
//! and the lexicon in `grammar/lexicon/wikt`. Analysis inverts generation by
//! indexing every generated form in a finite-state map. See
//! `docs/adr/0001-morphology-toolchain.md` and `docs/adr/0002-lexicon-and-listed-paradigms.md`.

pub mod accent;
pub mod analyzer;
pub mod generate;
pub mod greek;
pub mod lexicon;
pub mod paradigms;
pub mod phonology;
pub mod tag;

pub use analyzer::{Analyzer, Hit};
pub use generate::{generate_all, Gen, LexemeForms, Src};
pub use lexicon::Lexicon;
pub use paradigms::Grammar;
pub use tag::Tag;

/// Build an analyzer from the repository lexicon, optionally restricted to
/// some lemmas (for tests).
pub fn build_analyzer(only: Option<&[&str]>) -> std::io::Result<Analyzer> {
    let mut lex = Lexicon::load(&lexicon::default_dir())?;
    if let Some(l) = only {
        lex = lex.filtered(l);
    }
    let g = Grammar::load();
    Ok(Analyzer::build(generate_all(&g, &lex)))
}
