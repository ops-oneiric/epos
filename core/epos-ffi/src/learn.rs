//! Learn (PLAN §5.5, M10): the lessons and the drills the engine makes.
//!
//! The lessons are `grammar/learn/lessons.toml`, turned into
//! `build/lessons.json` (with example sentences from the library) by
//! `examples/lessons.rs`. A drill takes the forms the paradigms generate
//! for a lesson's lemmas whose tags match its patterns, so every answer it
//! expects is one the engine itself produces and accepts.

use crate::{analyzer, describe};
use epos_morph::tag::Tag;
use epos_morph::Src;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

/// A tag pattern: nine positions, each a letter, `.` (anything) or a class
/// such as `[sp]`.
#[derive(Clone, Debug)]
pub struct Pattern(Vec<Option<Vec<u8>>>);

impl Pattern {
    pub fn parse(p: &str) -> Result<Pattern, String> {
        let mut out = Vec::new();
        let mut chars = p.chars();
        while let Some(c) = chars.next() {
            match c {
                '.' => out.push(None),
                '[' => {
                    let mut class = Vec::new();
                    loop {
                        match chars.next() {
                            Some(']') => break,
                            Some(c) if c.is_ascii() => class.push(c as u8),
                            _ => return Err(format!("bad tag pattern \"{p}\"")),
                        }
                    }
                    if class.is_empty() {
                        return Err(format!("empty class in \"{p}\""));
                    }
                    out.push(Some(class));
                }
                c if c.is_ascii() => out.push(Some(vec![c as u8])),
                _ => return Err(format!("bad tag pattern \"{p}\"")),
            }
        }
        if out.len() != 9 {
            return Err(format!(
                "tag pattern \"{p}\" has {} positions, not 9",
                out.len()
            ));
        }
        Ok(Pattern(out))
    }

    pub fn matches(&self, tag: &str) -> bool {
        let t = tag.as_bytes();
        t.len() == 9
            && self
                .0
                .iter()
                .zip(t)
                .all(|(p, b)| p.as_ref().is_none_or(|class| class.contains(b)))
    }
}

pub fn patterns(list: &[String]) -> Result<Vec<Pattern>, String> {
    list.iter().map(|p| Pattern::parse(p)).collect()
}

static LESSONS: OnceLock<Result<Value, String>> = OnceLock::new();

fn lessons_file() -> Result<&'static Value, String> {
    LESSONS
        .get_or_init(|| {
            let path = epos_morph::grammar_root().join("build/lessons.json");
            let text = std::fs::read_to_string(&path)
                .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
            serde_json::from_str(&text).map_err(|e| format!("lessons: {e}"))
        })
        .as_ref()
        .map_err(Clone::clone)
}

/// `lessons`: the lessons in order, with topics, drill and examples.
pub fn lessons() -> Result<Value, String> {
    Ok(lessons_file()?.clone())
}

/// splitmix64: drills are reproducible for a seed (tests, screenshots).
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn shuffle<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            v.swap(i, self.below(i + 1));
        }
    }
}

/// One lemma's paradigm: tag → surfaces, without variant spellings.
type Cells = BTreeMap<String, BTreeSet<String>>;

fn paradigm_cells(lemma: &str) -> Result<(String, Cells), String> {
    let an = analyzer()?;
    let want = epos_morph::greek::normalize_input(lemma);
    let mut lexemes: Vec<u32> = (0..an.lexeme_count() as u32)
        .filter(|&i| epos_morph::greek::normalize_input(an.lexeme(i).lemma()) == want)
        .collect();
    if lexemes.iter().any(|&i| an.lexeme(i).lemma() == lemma) {
        lexemes.retain(|&i| an.lexeme(i).lemma() == lemma);
    }
    let Some(&first) = lexemes.first() else {
        return Err(format!("{lemma} is not in the lexicon"));
    };
    let mut cells = Cells::new();
    for lex in lexemes {
        for e in an.lexeme_entries(lex) {
            if e.src() == Src::Variant {
                continue;
            }
            cells
                .entry(e.tag().as_str().to_string())
                .or_default()
                .insert(e.surface().to_string());
        }
    }
    Ok((an.lexeme(first).lemma().to_string(), cells))
}

fn parse_of(tag: &str) -> Value {
    match Tag::parse(tag) {
        Some(t) => json!({"tag": tag, "parse": describe(&t), "short": t.readable()}),
        None => json!({"tag": tag, "parse": tag, "short": tag}),
    }
}

fn strings(v: Option<&Value>) -> Vec<String> {
    v.and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|s| s.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

/// `drill`: `count` items for a lesson (`lesson`) or for given `lemmas`,
/// `tags` and `kinds`. A parse item gives a form and four parses, one of
/// them right (`answer`), and every parse the form has (`also`); a produce
/// item gives a lemma and a parse, and every form that is right.
pub fn drill(req: &Value) -> Result<Value, String> {
    let (lemmas, tags, kinds) = match req.get("lesson").and_then(Value::as_str) {
        Some(id) => {
            let lesson = lessons_file()?["lessons"]
                .as_array()
                .and_then(|ls| ls.iter().find(|l| l["id"] == id))
                .ok_or_else(|| format!("no lesson \"{id}\""))?;
            let d = lesson
                .get("drill")
                .ok_or_else(|| format!("lesson \"{id}\" has no drill"))?;
            (
                strings(d.get("lemmas")),
                strings(d.get("tags")),
                strings(d.get("kinds")),
            )
        }
        None => (
            strings(req.get("lemmas")),
            strings(req.get("tags")),
            strings(req.get("kinds")),
        ),
    };
    if lemmas.is_empty() || tags.is_empty() {
        return Err("a drill needs lemmas and tags".into());
    }
    let kinds: Vec<String> = if kinds.is_empty() {
        vec!["parse".into()]
    } else {
        kinds
    };
    let pats = patterns(&tags)?;
    let count = req.get("count").and_then(Value::as_u64).unwrap_or(10) as usize;
    let mut rng = Rng(req.get("seed").and_then(Value::as_u64).unwrap_or_else(|| {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(1)
    }));

    // Every (lemma, tag) cell the patterns admit, shuffled; dealt in turn.
    let mut paradigms = Vec::new();
    let mut pool = Vec::new();
    for l in &lemmas {
        let (lemma, cells) = paradigm_cells(l)?;
        let k = paradigms.len();
        for tag in cells.keys() {
            if pats.iter().any(|p| p.matches(tag)) {
                pool.push((k, tag.clone()));
            }
        }
        paradigms.push((lemma, cells));
    }
    if pool.is_empty() {
        return Err("no forms match the drill".into());
    }
    rng.shuffle(&mut pool);

    let mut items = Vec::new();
    for i in 0..count {
        let (k, tag) = &pool[i % pool.len()];
        let (lemma, cells) = &paradigms[*k];
        let kind = kinds[rng.below(kinds.len())].as_str();
        let forms: Vec<&String> = cells[tag].iter().collect();
        match kind {
            "produce" => items.push(json!({
                "kind": "produce",
                "lemma": lemma,
                "parse": parse_of(tag),
                "answers": forms,
            })),
            _ => {
                let form = forms[rng.below(forms.len())];
                // Every parse of this form in the lemma's paradigm is right.
                let right: BTreeSet<&String> = cells
                    .iter()
                    .filter(|(_, fs)| fs.contains(form))
                    .map(|(t, _)| t)
                    .collect();
                // Wrong choices: other cells the drill covers, nearest first
                // (fewest positions that differ), so they are plausible.
                let mut wrong: Vec<(usize, u64, &String)> = cells
                    .keys()
                    .filter(|t| !right.contains(t) && pats.iter().any(|p| p.matches(t)))
                    .map(|t| {
                        let d = t.bytes().zip(tag.bytes()).filter(|(a, b)| a != b).count();
                        (d, rng.next(), t)
                    })
                    .collect();
                wrong.sort();
                let mut options: Vec<&String> = vec![tag];
                options.extend(wrong.iter().take(3).map(|w| w.2));
                rng.shuffle(&mut options);
                items.push(json!({
                    "kind": "parse",
                    "lemma": lemma,
                    "form": form,
                    "options": options.iter().map(|t| parse_of(t)).collect::<Vec<_>>(),
                    "answer": options.iter().position(|t| *t == tag),
                    "also": right.iter().map(|t| parse_of(t)).collect::<Vec<_>>(),
                }));
            }
        }
    }
    Ok(json!({ "items": items, "cells": pool.len() }))
}

#[cfg(test)]
mod tests {
    use super::Pattern;

    #[test]
    fn patterns_match_positions() {
        let p = Pattern::parse("v[123][sp]pia---").unwrap();
        assert!(p.matches("v3spia---"));
        assert!(!p.matches("v3dpia---"));
        assert!(!p.matches("v3spim---"));
        let any = Pattern::parse("n-.---.[ngda]-").unwrap();
        assert!(any.matches("n-p---fd-"));
        assert!(!any.matches("n-p---fv-"));
        assert!(Pattern::parse("v[12").is_err());
        assert!(Pattern::parse("v--").is_err());
    }
}
