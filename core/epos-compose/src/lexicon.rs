//! E3: lexeme choice. An English word or phrase is looked up in a reverse
//! index of the glossary:
//!
//! 1. the curated English → Greek table (`grammar/e2g/english.tsv`), which
//!    states the preferred Attic word for common textbook English and the
//!    case a verb's object takes;
//! 2. curated glosses (`grammar/meaning/glosses.tsv`): a headline gloss
//!    beats an alternative;
//! 3. Wiktionary headlines of every lexeme the morphology knows.
//!
//! Ties are broken by how often the lemma occurs in the training treebanks
//! (`grammar/e2g/lemma-freq.tsv`).

use std::collections::HashMap;
use std::path::Path;

use epos_meaning::glossary::{first_gloss, wiktionary_headline, Glossary};

use crate::inflect::Generator;

#[derive(Clone, Debug, PartialEq)]
pub struct Choice {
    pub lemma: String,
    /// Treebank part-of-speech letter: n, v, a, d, r, p, …
    pub pos: u8,
    /// The case a verb's object takes (b'a', b'g', b'd'), if not accusative.
    pub case: Option<u8>,
    /// The noun is used in the plural (οἱ πολέμιοι "the enemy").
    pub plural: bool,
    /// The verb is used in the middle voice (πείθομαι "obey").
    pub middle: bool,
    /// The verb's aorist is passive in form (χαίρω → ἐχάρην).
    pub aor_passive: bool,
    /// Where the choice came from, for the trace.
    pub source: &'static str,
}

struct Cand {
    choice: Choice,
    score: u32,
    freq: u32,
}

#[derive(Default)]
pub struct Lexicon {
    index: HashMap<(String, u8), Vec<Cand>>,
    /// English name (lowercase) → (Greek lemma, frequency).
    names: HashMap<String, (String, u32)>,
}

/// Parts of speech an English word can be looked up as.
pub const NOUN: u8 = b'n';
pub const VERB: u8 = b'v';
pub const ADJ: u8 = b'a';
pub const ADV: u8 = b'd';

fn case_note(s: &str) -> Option<u8> {
    if s.contains("+gen") {
        Some(b'g')
    } else if s.contains("+dat") {
        Some(b'd')
    } else {
        None
    }
}

fn normalise_key(s: &str) -> String {
    s.trim()
        .trim_end_matches('?')
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

impl Lexicon {
    pub fn load(grammar: &Path, glossary: &Glossary, gen: &Generator) -> std::io::Result<Lexicon> {
        let mut lex = Lexicon::default();
        let freq: HashMap<String, u32> =
            std::fs::read_to_string(grammar.join("e2g/lemma-freq.tsv"))
                .unwrap_or_default()
                .lines()
                .filter(|l| !l.starts_with('#'))
                .filter_map(|l| {
                    let (a, b) = l.split_once('\t')?;
                    Some((a.to_string(), b.trim().parse().ok()?))
                })
                .collect();
        let f = |lemma: &str| -> u32 {
            freq.get(lemma)
                .or_else(|| freq.get(&lemma.replace("ττ", "σσ")))
                .copied()
                .unwrap_or(0)
        };

        // 1. Curated E→G table.
        let table = std::fs::read_to_string(grammar.join("e2g/english.tsv")).unwrap_or_default();
        for line in table
            .lines()
            .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        {
            let c: Vec<&str> = line.split('\t').collect();
            if c.len() < 3 {
                continue;
            }
            let notes = c.get(3).copied().unwrap_or("");
            let pos = c[1].bytes().next().unwrap_or(b'n');
            lex.add(
                &c[0].to_lowercase(),
                Choice {
                    lemma: c[2].to_string(),
                    pos,
                    case: case_note(notes),
                    plural: notes.split(',').any(|n| n.trim() == "pl"),
                    middle: notes.split(',').any(|n| n.trim() == "mid"),
                    aor_passive: notes.split(',').any(|n| n.trim() == "aor-pass"),
                    source: "e2g table",
                },
                100,
                f(c[2]),
            );
        }

        // 2. Curated glosses.
        for s in glossary.curated_iter() {
            let Some(pos) = s.pos else { continue };
            let frame_case = |english: &str| -> Option<u8> {
                s.frames.iter().find_map(|fr| {
                    let (label, text) = fr.split_once(':')?;
                    (first_gloss(text) == english)
                        .then(|| case_note(label))
                        .flatten()
                })
            };
            let head = first_gloss(&s.gloss);
            if !head.is_empty() {
                let case = case_note(&s.gloss)
                    .or_else(|| frame_case(&head))
                    .or_else(|| {
                        // A bare frame ("+dat") applies to the headline.
                        s.frames
                            .iter()
                            .find(|fr| !fr.contains(':'))
                            .and_then(|fr| case_note(fr))
                    });
                lex.add(
                    &head,
                    Choice {
                        lemma: s.lemma.clone(),
                        pos,
                        case,
                        plural: false,
                        middle: false,
                        aor_passive: false,
                        source: "glossary",
                    },
                    50,
                    f(&s.lemma),
                );
            }
            for alt in &s.alternatives {
                for piece in alt.split(',') {
                    let g = first_gloss(piece);
                    if g.is_empty() || g.contains(':') {
                        continue;
                    }
                    // "dear (adj.)" is the adjective use of a noun lemma.
                    let pos = if piece.contains("(adj.)") { ADJ } else { pos };
                    let case = case_note(piece).or_else(|| frame_case(&g));
                    lex.add(
                        &g,
                        Choice {
                            lemma: s.lemma.clone(),
                            pos,
                            case,
                            plural: false,
                            middle: false,
                            aor_passive: false,
                            source: "glossary (alternative)",
                        },
                        30,
                        f(&s.lemma),
                    );
                }
            }
            // Frames name further senses: "+gen: listen to (a person)".
            for fr in &s.frames {
                if let Some((label, text)) = fr.split_once(':') {
                    let label = label.trim();
                    if label.starts_with('+') {
                        let g = first_gloss(text);
                        if !g.is_empty() {
                            lex.add(
                                &g,
                                Choice {
                                    lemma: s.lemma.clone(),
                                    pos,
                                    case: case_note(label),
                                    plural: false,
                                    middle: false,
                                    aor_passive: false,
                                    source: "glossary (frame)",
                                },
                                40,
                                f(&s.lemma),
                            );
                        }
                    }
                }
            }
        }

        // 3. Wiktionary headlines of every lexeme.
        let an = &gen.analyzer;
        for i in 0..an.lexeme_count() as u32 {
            let l = an.lexeme(i);
            // Names: "a male given name, equivalent to English Socrates".
            if l.lemma().starts_with(char::is_uppercase) {
                let mut names = Vec::new();
                if let Some(pos) = l.gloss().find("English ") {
                    let rest = &l.gloss()[pos + 8..];
                    let name: String = rest.chars().take_while(|c| c.is_alphabetic()).collect();
                    if name.starts_with(char::is_uppercase) {
                        names.push(name);
                    }
                }
                let head = wiktionary_headline(l.gloss());
                if head.starts_with(char::is_uppercase) && !head.contains(' ') {
                    names.push(head);
                }
                let fr = f(l.lemma());
                for n in names {
                    let e = lex
                        .names
                        .entry(n.to_lowercase())
                        .or_insert((l.lemma().to_string(), fr));
                    if fr > e.1 {
                        *e = (l.lemma().to_string(), fr);
                    }
                }
            }
            let head = wiktionary_headline(l.gloss());
            if head.is_empty() || head.len() > 30 {
                continue;
            }
            let Some(pos) = gen.tags(l.lemma()).map(|t| t.get(0)).next() else {
                continue;
            };
            lex.add(
                &head,
                Choice {
                    lemma: l.lemma().to_string(),
                    pos,
                    case: None,
                    plural: false,
                    middle: false,
                    aor_passive: false,
                    source: "Wiktionary",
                },
                10,
                f(l.lemma()),
            );
        }
        // A lemma the morphology cannot inflect is no use here (a curated
        // gloss may carry a spelling the generator lacks).
        for cands in lex.index.values_mut() {
            cands.retain(|c| gen.knows(&c.choice.lemma));
        }
        lex.index.retain(|_, c| !c.is_empty());
        Ok(lex)
    }

    fn add(&mut self, english: &str, choice: Choice, score: u32, freq: u32) {
        let key = normalise_key(english);
        if key.is_empty() {
            return;
        }
        // Treebank letters → the classes English lookups use.
        let class = match choice.pos {
            b'n' => NOUN,
            b'v' => VERB,
            b'a' => ADJ,
            b'd' => ADV,
            other => other,
        };
        let v = self.index.entry((key, class)).or_default();
        if !v
            .iter()
            .any(|c| c.choice.lemma == choice.lemma && c.score >= score)
        {
            v.push(Cand {
                choice,
                score,
                freq,
            });
        }
    }

    /// The best Greek lemma for an English word or phrase used as `pos`.
    pub fn lookup(&self, english: &str, pos: u8) -> Option<Choice> {
        let v = self.index.get(&(normalise_key(english), pos))?;
        v.iter()
            .max_by_key(|c| (c.score, c.freq))
            .map(|c| c.choice.clone())
    }

    /// The Greek form of an English name ("Socrates" → Σωκράτης).
    pub fn name(&self, english: &str) -> Option<&str> {
        self.names
            .get(&english.to_lowercase())
            .map(|(l, _)| l.as_str())
    }

    /// Is the English word known as this part of speech?
    pub fn has(&self, english: &str, pos: u8) -> bool {
        self.index.contains_key(&(normalise_key(english), pos))
    }

    /// All English keys of a part of speech (for the English parser).
    pub fn keys(&self, pos: u8) -> impl Iterator<Item = &str> {
        self.index
            .keys()
            .filter(move |(_, p)| *p == pos)
            .map(|(k, _)| k.as_str())
    }
}
