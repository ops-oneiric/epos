//! E5: inflection. Generation runs the morphology engine forwards: every
//! form it generates is indexed by lemma, and a request (lemma + features)
//! picks the first matching form. Forms with movable ν come in pairs
//! (λύουσι / λύουσιν); E6 chooses between them by context.

use std::collections::HashMap;

use epos_morph::{Analyzer, Src, Tag};

/// A generated word, with its movable-ν variant if it has one.
#[derive(Clone, Debug, PartialEq)]
pub struct Form {
    pub surface: String,
    pub with_nu: Option<String>,
    pub tag: Tag,
}

pub struct Generator {
    pub analyzer: Analyzer,
    by_lemma: HashMap<String, Vec<u32>>,
}

/// `*` in a wanted tag matches anything.
fn matches(want: &Tag, have: &Tag) -> bool {
    want.0
        .iter()
        .zip(have.0.iter())
        .all(|(w, h)| *w == b'*' || w == h)
}

impl Generator {
    pub fn new(analyzer: Analyzer) -> Generator {
        let mut by_lemma: HashMap<String, Vec<u32>> = HashMap::new();
        for (i, e) in analyzer.entries().iter().enumerate() {
            if e.gen.src == Src::Variant {
                continue;
            }
            let lemma = &analyzer.lexeme(e.lexeme).lemma;
            by_lemma.entry(lemma.clone()).or_default().push(i as u32);
        }
        Generator { analyzer, by_lemma }
    }

    pub fn knows(&self, lemma: &str) -> bool {
        self.by_lemma.contains_key(lemma)
    }

    /// All tags a lemma has (for gender and part of speech).
    pub fn tags(&self, lemma: &str) -> impl Iterator<Item = Tag> + '_ {
        self.by_lemma
            .get(lemma)
            .into_iter()
            .flatten()
            .map(|&i| self.analyzer.entries()[i as usize].gen.tag)
    }

    /// The first form of `lemma` whose tag fits `want`, with its movable-ν
    /// partner (marked "(ν)" by the generator, or listed as the same form + ν).
    pub fn form(&self, lemma: &str, want: &Tag) -> Option<Form> {
        let entries = self.analyzer.entries();
        let found: Vec<(&str, &str, Tag)> = self
            .by_lemma
            .get(lemma)?
            .iter()
            .map(|&i| &entries[i as usize].gen)
            .filter(|g| matches(want, &g.tag))
            .map(|g| (g.surface.as_str(), g.morphemes.as_str(), g.tag))
            .collect();
        let is_nu = |s: &str, m: &str| {
            m.contains("(ν)")
                || s.strip_suffix('ν')
                    .is_some_and(|b| found.iter().any(|(o, _, _)| *o == b))
        };
        // Attic temporal augment εἰ- where Wiktionary also lists ἠ-
        // (εἰργαζόμην beside later ἠργαζόμην).
        let ei_twin = |s: &str| {
            s.strip_prefix('ἠ').is_some_and(|rest| {
                let ei = format!("εἰ{rest}");
                found.iter().any(|(o, _, _)| *o == ei)
            })
        };
        let (surface, _, tag) = found
            .iter()
            .find(|(s, m, _)| !is_nu(s, m) && !ei_twin(s))
            .or_else(|| found.iter().find(|(s, m, _)| !is_nu(s, m)))
            .or(found.first())?;
        let nu = format!("{surface}ν");
        let with_nu = found.iter().any(|(s, _, _)| *s == nu).then_some(nu);
        Some(Form {
            surface: surface.to_string(),
            with_nu,
            tag: *tag,
        })
    }

    /// The gender of a noun: the gender of its nominative singular (or of
    /// any form). `None` for words the generator does not know.
    pub fn gender(&self, lemma: &str) -> Option<u8> {
        let mut any = None;
        for t in self.tags(lemma) {
            let g = t.get(epos_morph::tag::GENDER);
            if g == b'-' {
                continue;
            }
            if t.get(epos_morph::tag::CASE) == b'n' && t.get(epos_morph::tag::NUMBER) == b's' {
                return Some(g);
            }
            any.get_or_insert(g);
        }
        any
    }

    /// Has the verb any active forms? Deponents (ἐργάζομαι) do not.
    pub fn has_active(&self, lemma: &str) -> bool {
        self.tags(lemma)
            .any(|t| t.get(epos_morph::tag::VOICE) == b'a')
    }
}

/// Build a wanted tag from a readable pattern: 9 characters, `*` = any.
pub fn want(pattern: &str) -> Tag {
    Tag::parse(pattern).unwrap_or_else(|| panic!("bad tag pattern {pattern}"))
}
