//! Dictionary search and entries for the Reference section (PLAN §5.5).
//!
//! Search takes what a learner types: Greek with or without accents, Beta
//! Code, transliteration, an inflected form, or an English meaning. Greek
//! matches lemmas by folded prefix (no accents, breathings or final sigma);
//! an inflected form also finds its lemmas; English matches words of the
//! headline gloss and its alternatives. Results are ordered by how well
//! they match, then by frequency.

use crate::{analyzer, frequency_rank, glossary, greek_text, lsj_senses};
use epos_meaning::glossary::Source;
use epos_morph::greek::fold;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::OnceLock;

const LIMIT: usize = 40;

struct Index {
    /// (folded lemma, lemma), sorted by the folded form.
    greek: Vec<(String, String)>,
    /// Lower-case English word → lemmas whose headline gloss has it (first)
    /// or whose alternatives have it.
    english: HashMap<String, (Vec<String>, Vec<String>)>,
}

static INDEX: OnceLock<Result<Index, String>> = OnceLock::new();

fn index() -> Result<&'static Index, String> {
    INDEX
        .get_or_init(|| {
            let gl = glossary()?;
            let mut greek = Vec::new();
            let mut english: HashMap<String, (Vec<String>, Vec<String>)> = HashMap::new();
            for (folded, lemmas) in gl.folded_index() {
                for l in lemmas {
                    greek.push((folded.to_string(), l.clone()));
                    let Some(s) = gl.lookup(l) else { continue };
                    for w in words(&s.gloss) {
                        push(&mut english.entry(w).or_default().0, l);
                    }
                    for alt in &s.alternatives {
                        // Notes such as "mid: begin" index their gloss part.
                        let text = alt.split_once(':').map_or(alt.as_str(), |(_, t)| t);
                        for w in words(text) {
                            push(&mut english.entry(w).or_default().1, l);
                        }
                    }
                }
            }
            greek.sort();
            greek.dedup();
            Ok(Index { greek, english })
        })
        .as_ref()
        .map_err(Clone::clone)
}

fn push(v: &mut Vec<String>, l: &str) {
    if !v.iter().any(|x| x == l) {
        v.push(l.to_string());
    }
}

/// Lower-case English words of a gloss, without "to" and articles.
fn words(text: &str) -> impl Iterator<Item = String> + '_ {
    text.split(|c: char| !c.is_alphabetic() && c != '\'')
        .map(str::to_lowercase)
        .filter(|w| w.len() > 1 && !matches!(w.as_str(), "to" | "the" | "an" | "of" | "one"))
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Match {
    /// The lemma itself, or a form of it.
    Exact,
    Form,
    /// English: the whole headline gloss, a word of it, a word of an
    /// alternative.
    Meaning,
    Prefix,
    Gloss,
    Alternative,
}

impl Match {
    fn name(self) -> &'static str {
        match self {
            Match::Exact => "lemma",
            Match::Form => "form",
            Match::Meaning => "meaning",
            Match::Prefix => "prefix",
            Match::Gloss => "gloss",
            Match::Alternative => "alternative",
        }
    }
}

/// Build the search index ahead of the first query.
pub fn warm() -> Result<(), String> {
    index().map(drop)
}

pub fn search(query: &str) -> Result<Value, String> {
    let q = query.trim();
    if q.is_empty() {
        return Ok(json!({"query": q, "words": []}));
    }
    let ix = index()?;
    let mut found: HashMap<String, (Match, Option<String>)> = HashMap::new();
    let mut add = |lemma: &str, m: Match, note: Option<String>| {
        let e = found.entry(lemma.to_string()).or_insert((m, note.clone()));
        if m < e.0 {
            *e = (m, note);
        }
    };

    let gl = glossary()?;
    let latin = q.chars().any(|c| c.is_ascii_alphabetic());
    let whole = q.to_lowercase();
    let whole = whole.strip_prefix("to ").unwrap_or(&whole);
    // English first: a Latin-letter query may also be transliterated Greek.
    if latin {
        for w in words(q) {
            if let Some((head, alt)) = ix.english.get(&w) {
                for l in head {
                    let exact = gl
                        .lookup(l)
                        .is_some_and(|s| s.gloss.to_lowercase() == whole);
                    add(l, if exact { Match::Meaning } else { Match::Gloss }, None);
                }
                alt.iter().for_each(|l| add(l, Match::Alternative, None));
            }
        }
    }
    let greek = greek_text(q);
    let folded = fold(&greek);
    if folded.chars().any(|c| ('α'..='ω').contains(&c)) {
        let start = ix
            .greek
            .partition_point(|(f, _)| f.as_str() < folded.as_str());
        for (f, l) in ix.greek[start..]
            .iter()
            .take_while(|(f, _)| f.starts_with(&folded))
        {
            add(
                l,
                if *f == folded {
                    Match::Exact
                } else {
                    Match::Prefix
                },
                None,
            );
        }
        if !folded.contains(' ') {
            for h in analyzer()?.analyze(&greek) {
                let l = h.lexeme.lemma();
                if fold(l) != folded {
                    add(l, Match::Form, Some(h.entry.surface().to_string()));
                }
            }
        }
    }

    let mut rows: Vec<(Match, u32, String, Option<String>)> = found
        .into_iter()
        .map(|(l, (m, note))| (m, frequency_rank(&l).unwrap_or(u32::MAX), l, note))
        .collect();
    rows.sort();
    let words: Vec<Value> = rows
        .into_iter()
        .take(LIMIT)
        .map(|(m, rank, lemma, form)| {
            let s = gl.lookup(&lemma);
            json!({
                "lemma": lemma,
                "gloss": s.as_ref().map(|s| s.gloss.clone()).unwrap_or_default(),
                "pos": s.as_ref().and_then(|s| s.pos).map(|p| (p as char).to_string()),
                "rank": (rank != u32::MAX).then_some(rank),
                "match": m.name(),
                "form": form,
            })
        })
        .collect();
    Ok(json!({"query": q, "words": words}))
}

pub fn entry(lemma: &str) -> Result<Value, String> {
    let gl = glossary()?;
    let s = gl
        .lookup(lemma)
        .ok_or_else(|| format!("no entry for \"{lemma}\""))?;
    let source = match s.source {
        Source::Curated if s.reviewed => "reviewed",
        Source::Curated => "draft",
        Source::Lsj => "lsj",
        Source::Wiktionary => "wiktionary",
        Source::Composed => "composed",
    };
    Ok(json!({
        "lemma": s.lemma,
        "gloss": s.gloss,
        "alternatives": s.alternatives,
        "frames": s.frames,
        "pos": s.pos.map(|p| (p as char).to_string()),
        "source": source,
        "rank": frequency_rank(lemma),
        "lsj": lsj_senses(lemma, 40),
    }))
}
