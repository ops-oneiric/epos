//! Loads the paradigm data in `grammar/paradigms/` (endings, nominal
//! patterns, verb tense systems and Wiktionary class mappings).

use std::collections::HashMap;

use serde::Deserialize;

use crate::accent::has_accent;
use crate::greek::{parse, Word};

pub const NOMINAL_TOML: &str = include_str!("../../../grammar/paradigms/nominal.toml");
pub const VERBS_TOML: &str = include_str!("../../../grammar/paradigms/verbs.toml");

/// One ending as written in the data: segments plus flags.
#[derive(Clone, Debug)]
pub struct Ending {
    pub segs: Word,
    /// Takes movable ν: generate with and without.
    pub nu: bool,
    /// `^`: a long accented ultima takes the circumflex.
    pub circ: bool,
    /// `!r`: recessive unless the lexical accent is on the ultima.
    pub recessive: bool,
    /// The ending carries its own accent, which wins over placement.
    pub fixed: bool,
}

impl Ending {
    pub fn parse(src: &str) -> Ending {
        let mut s = src.trim().to_string();
        let mut recessive = false;
        if let Some(t) = s.strip_suffix("!r") {
            s = t.to_string();
            recessive = true;
        }
        let mut circ = false;
        if let Some(t) = s.strip_suffix('^') {
            s = t.to_string();
            circ = true;
        }
        let mut nu = false;
        if let Some(t) = s.strip_suffix("(ν)") {
            s = t.to_string();
            nu = true;
        }
        let segs = parse(&s);
        let fixed = has_accent(&segs);
        Ending {
            segs,
            nu,
            circ,
            recessive,
            fixed,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Cell {
    pub key: String,
    pub alts: Vec<Ending>,
}

/// Parse `key ending/alt | key ending ...` (newlines also separate cells).
pub fn parse_cells(src: &str) -> Vec<Cell> {
    src.split(['|', '\n'])
        .filter_map(|c| {
            let c = c.trim();
            if c.is_empty() || c.starts_with('#') {
                return None;
            }
            let (key, ends) = c.split_once(char::is_whitespace)?;
            Some(Cell {
                key: key.to_string(),
                alts: ends.split('/').map(Ending::parse).collect(),
            })
        })
        .collect()
}

#[derive(Deserialize)]
struct NominalFile {
    pattern: HashMap<String, PatternDef>,
}

#[derive(Deserialize)]
struct PatternDef {
    cells: String,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum OneOrMany {
    One(String),
    Many(Vec<String>),
}

#[derive(Deserialize)]
struct VerbFile {
    set: Vec<SetDef>,
    class: HashMap<String, ClassDef>,
}

#[derive(Deserialize)]
struct SetDef {
    group: OneOrMany,
    id: String,
    tense: String,
    mood: String,
    voice: String,
    accent: String,
    #[serde(default)]
    opt_long: bool,
    #[serde(default)]
    sandhi: bool,
    cells: Option<String>,
    pattern: Option<String>,
    prefix: Option<String>,
}

#[derive(Deserialize, Clone, Debug)]
pub struct ClassDef {
    pub groups: Vec<String>,
    #[serde(default)]
    pub vowel: Option<String>,
    #[serde(default)]
    pub passive: Vec<String>,
    #[serde(default)]
    pub mp: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccentRule {
    Recessive,
    Penult,
    PersistentRecessive,
    PersistentPenult,
}

#[derive(Clone, Debug)]
pub struct VerbSet {
    pub id: String,
    pub tense: u8,
    pub mood: u8,
    pub voice: u8,
    pub accent: AccentRule,
    pub opt_long: bool,
    pub sandhi: bool,
    pub cells: Vec<Cell>,
    /// Participles: nominal pattern name and the ending part before it.
    pub pattern: Option<String>,
    pub prefix: Word,
}

pub struct Grammar {
    pub patterns: HashMap<String, Vec<Cell>>,
    pub sets: Vec<VerbSet>,
    pub groups: HashMap<String, Vec<usize>>,
    pub classes: HashMap<String, ClassDef>,
}

fn letter(s: &str) -> u8 {
    s.bytes().next().unwrap_or(b'-')
}

impl Grammar {
    pub fn load() -> Grammar {
        Grammar::from_sources(NOMINAL_TOML, VERBS_TOML).expect("paradigm data parses")
    }

    pub fn from_sources(nominal: &str, verbs: &str) -> Result<Grammar, toml::de::Error> {
        let nf: NominalFile = toml::from_str(nominal)?;
        let vf: VerbFile = toml::from_str(verbs)?;
        let patterns = nf
            .pattern
            .into_iter()
            .map(|(k, v)| (k, parse_cells(&v.cells)))
            .collect();
        let mut sets = Vec::new();
        let mut groups: HashMap<String, Vec<usize>> = HashMap::new();
        for d in vf.set {
            let accent = match d.accent.as_str() {
                "recessive" => AccentRule::Recessive,
                "penult" => AccentRule::Penult,
                "persistent-recessive" => AccentRule::PersistentRecessive,
                "persistent-penult" => AccentRule::PersistentPenult,
                other => panic!("unknown accent rule {other} in set {}", d.id),
            };
            let idx = sets.len();
            let names = match d.group {
                OneOrMany::One(s) => vec![s],
                OneOrMany::Many(v) => v,
            };
            for g in names {
                groups.entry(g).or_default().push(idx);
            }
            sets.push(VerbSet {
                id: d.id,
                tense: letter(&d.tense),
                mood: letter(&d.mood),
                voice: letter(&d.voice),
                accent,
                opt_long: d.opt_long,
                sandhi: d.sandhi,
                cells: d.cells.as_deref().map(parse_cells).unwrap_or_default(),
                pattern: d.pattern,
                prefix: d.prefix.as_deref().map(parse).unwrap_or_default(),
            });
        }
        Ok(Grammar {
            patterns,
            sets,
            groups,
            classes: vf.class,
        })
    }

    pub fn pattern(&self, name: &str) -> &[Cell] {
        self.patterns
            .get(name)
            .map(Vec::as_slice)
            .unwrap_or_else(|| panic!("unknown nominal pattern {name}"))
    }

    pub fn group(&self, name: &str) -> impl Iterator<Item = &VerbSet> {
        self.groups
            .get(name)
            .into_iter()
            .flatten()
            .map(|&i| &self.sets[i])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_loads_and_references_resolve() {
        let g = Grammar::load();
        for s in &g.sets {
            if let Some(p) = &s.pattern {
                assert!(
                    g.patterns.contains_key(p),
                    "set {} uses unknown pattern {p}",
                    s.id
                );
            }
        }
        for (code, c) in &g.classes {
            for spec in c.groups.iter().chain(&c.passive).chain(&c.mp) {
                let name = spec.split('@').next().unwrap();
                assert!(
                    g.groups.contains_key(name),
                    "class {code} uses unknown group {name}"
                );
            }
        }
    }

    #[test]
    fn ending_flags() {
        let e = Ending::parse("ου*σῐ(ν)^");
        assert!(e.nu && e.circ && !e.fixed);
        assert!(Ending::parse("εῖν").fixed);
    }
}
