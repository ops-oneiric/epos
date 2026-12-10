//! Epos morphology engine (M0 spike).
//!
//! Generation runs by rule: underlying morphemes → morphotactics → accent →
//! contraction → surface. Analysis inverts generation by indexing every
//! generated form in a finite-state map. See `docs/adr/0001-morphology-toolchain.md`.

pub mod accent;
pub mod analyzer;
pub mod greek;
pub mod paradigm;
pub mod phonology;

pub use analyzer::{Analyzer, Hit};
pub use paradigm::{all_forms, Form, Lexicon};

/// The spike lexicon, compiled into the binary.
pub const SPIKE_LEXICON: &str = include_str!("../../../grammar/lexicon/spike.toml");

pub fn spike_analyzer() -> Analyzer {
    let lex = Lexicon::from_toml(SPIKE_LEXICON).expect("spike lexicon parses");
    Analyzer::build(all_forms(&lex))
}
