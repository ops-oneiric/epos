//! Compositional meaning (PLAN §8.3): a lemma with no gloss of its own is
//! glossed from a glossed base and derivational operators.
//!
//! - preverb + verb: ἀπ-άγω = "lead" + AWAY → "lead away"
//! - privative ἀ(ν)-: ἀ-δύνατος = NOT + "able"; ἄ-τιμος = WITHOUT + "honour"
//! - εὐ-, δυσ-: WELL / ILL + base
//! - suffixes on verb stems: -της AGENT, -σις ACTION, -μα RESULT,
//!   -τήριον PLACE, -τέος OBLIGATION, -τός PASSIVE/ABLE
//! - suffixes on nominal stems: -ία/-εια QUALITY, -ικός PERTAINING,
//!   -όω MAKE, -εύω BE/ACT AS, -ίον DIMINUTIVE
//! - compounds with a linking -ο-: ναυ-μαχία = "ship" + "battle"
//!
//! Lexicalised entries always win: composition runs only for lemmas with no
//! gloss. Each composed sense records its derivation in `alternatives`.

use crate::english as en;
use crate::glossary::{Glossary, Sense, Source};
use epos_morph::greek::fold;
use unicode_normalization::UnicodeNormalization;

/// Preverbs in folded form, with the forms they take before vowels and by
/// assimilation, their meaning and the English particle that renders them.
struct Preverb {
    forms: &'static [&'static str],
    particle: &'static str,
    meaning: &'static str,
    /// Used after a phrasal gloss ("run a risk" + προ- → "run a risk beforehand").
    adverb: &'static str,
}

const PREVERBS: &[Preverb] = &[
    Preverb {
        forms: &["αμφι", "αμφ"],
        particle: "around",
        meaning: "AROUND",
        adverb: "round about",
    },
    Preverb {
        forms: &["ανα", "αν"],
        particle: "up",
        meaning: "UP/AGAIN",
        adverb: "again",
    },
    Preverb {
        forms: &["αντι", "αντ", "ανθ"],
        particle: "against",
        meaning: "AGAINST/IN RETURN",
        adverb: "in return",
    },
    Preverb {
        forms: &["απο", "απ", "αφ"],
        particle: "away",
        meaning: "AWAY/BACK",
        adverb: "away",
    },
    Preverb {
        forms: &["δια", "δι"],
        particle: "through",
        meaning: "THROUGH/APART",
        adverb: "thoroughly",
    },
    Preverb {
        forms: &["εισ"],
        particle: "in",
        meaning: "INTO",
        adverb: "in",
    },
    Preverb {
        forms: &["εκ", "εξ"],
        particle: "out",
        meaning: "OUT",
        adverb: "out",
    },
    Preverb {
        forms: &["εν", "εμ", "εγ", "ελ"],
        particle: "in",
        meaning: "IN",
        adverb: "in",
    },
    Preverb {
        forms: &["επι", "επ", "εφ"],
        particle: "upon",
        meaning: "UPON/AGAINST",
        adverb: "besides",
    },
    Preverb {
        forms: &["κατα", "κατ", "καθ"],
        particle: "down",
        meaning: "DOWN/AGAINST",
        adverb: "completely",
    },
    Preverb {
        forms: &["μετα", "μετ", "μεθ"],
        particle: "after",
        meaning: "AFTER/CHANGE",
        adverb: "afterwards",
    },
    Preverb {
        forms: &["παρα", "παρ"],
        particle: "beside",
        meaning: "BESIDE/PAST",
        adverb: "alongside",
    },
    Preverb {
        forms: &["περι"],
        particle: "around",
        meaning: "AROUND",
        adverb: "round about",
    },
    Preverb {
        forms: &["προσ"],
        particle: "towards",
        meaning: "TOWARDS/BESIDES",
        adverb: "besides",
    },
    Preverb {
        forms: &["προ"],
        particle: "forward",
        meaning: "FORWARD/BEFORE",
        adverb: "beforehand",
    },
    Preverb {
        forms: &["συν", "συμ", "συλ", "συγ", "συσ", "συ"],
        particle: "together",
        meaning: "WITH",
        adverb: "together",
    },
    Preverb {
        forms: &["υπερ"],
        particle: "over",
        meaning: "OVER/BEYOND",
        adverb: "beyond measure",
    },
    Preverb {
        forms: &["υπο", "υπ", "υφ"],
        particle: "under",
        meaning: "UNDER/SECRETLY",
        adverb: "secretly",
    },
];

/// Glossed lemmas whose folded form is `f`, through `look`.
/// Proper names are never components ("Chalcis-house").
fn find(gl: &Glossary, f: &str, look: &dyn Fn(&str) -> Option<Sense>) -> Option<Sense> {
    gl.by_folded(f)
        .iter()
        .filter(|l| !l.starts_with(char::is_uppercase))
        .find_map(|l| look(l))
        .map(|mut s| {
            let mut c = s.gloss.chars();
            if let Some(first) = c.next() {
                s.gloss = first.to_lowercase().chain(c).collect();
            }
            if let Some(rest) = s.gloss.strip_prefix("to ") {
                s.gloss = rest.to_string();
            }
            s
        })
}

pub fn is_verb_lemma(f: &str) -> bool {
    f.ends_with('ω') || f.ends_with("μαι") || f.ends_with("μι")
}

/// A verb gloss with a particle after its head: "lead" + "away" → "lead away".
fn with_particle(gloss: &str, pv: &Preverb) -> String {
    let p = en::split_head(gloss);
    if p.rest.is_empty() {
        return format!("{} {}", p.head, pv.particle);
    }
    if p.rest.split_whitespace().next() == Some(pv.particle) || gloss.ends_with(pv.adverb) {
        return gloss.to_string();
    }
    format!("{gloss} {}", pv.adverb)
}

fn composed(lemma: &str, gloss: String, how: String, frames: Vec<String>) -> Sense {
    Sense {
        lemma: lemma.into(),
        pos: None,
        gloss,
        alternatives: vec![how],
        frames,
        source: Source::Composed,
        reviewed: false,
    }
}

/// Compose a sense for `lemma` from glossed parts. Components are glossed
/// with `Glossary::lookup`.
pub fn compose(gl: &Glossary, lemma: &str) -> Option<Sense> {
    compose_with(gl, lemma, &|l| gl.lookup(l), 0)
}

/// As `compose`, but component senses come from `look` (an evaluation can
/// exclude curated glosses or the target itself).
pub fn compose_with(
    gl: &Glossary,
    lemma: &str,
    look: &dyn Fn(&str) -> Option<Sense>,
    depth: u8,
) -> Option<Sense> {
    if depth > 2 {
        return None;
    }
    let f = fold(lemma);
    let find_or_compose = |key: &str| -> Option<Sense> {
        if key == f {
            return None;
        }
        find(gl, key, look).or_else(|| {
            gl.by_folded(key)
                .first()
                .and_then(|l| compose_with(gl, l, look, depth + 1))
        })
    };
    preverb(lemma, &f, &find_or_compose)
        .or_else(|| privative(lemma, &f, &find_or_compose))
        .or_else(|| eu_dus(lemma, &f, &find_or_compose))
        .or_else(|| linked_compound(lemma, &f, &find_or_compose))
        .or_else(|| suffix(lemma, &f, &find_or_compose))
}

fn preverb(lemma: &str, f: &str, find: &dyn Fn(&str) -> Option<Sense>) -> Option<Sense> {
    if !is_verb_lemma(f) {
        return None;
    }
    for pv in PREVERBS {
        for form in pv.forms {
            let Some(rest) = f.strip_prefix(form) else {
                continue;
            };
            if rest.chars().count() < 3 {
                continue;
            }
            // The simplex as written after the preverb, or with the elided
            // vowel or assimilated consonant restored: συλ-λέγω → λέγω,
            // ἐκ-βάλλω → βάλλω, ἀν-άγω → ἄγω, ἐμ-βάλλω → βάλλω.
            let mut keys = vec![rest.to_string()];
            if let Some(r) = rest.strip_prefix('σ').filter(|_| *form == "εξ") {
                keys.push(r.to_string());
            }
            for key in keys {
                if let Some(base) = find(&key) {
                    return Some(composed(
                        lemma,
                        with_particle(&base.gloss, pv),
                        format!("{} + {} ({})", pv.meaning, base.lemma, base.gloss),
                        base.frames.clone(),
                    ));
                }
            }
        }
    }
    None
}

/// Does the word begin with a rough breathing (ἁπλόος is not privative)?
fn rough(lemma: &str) -> bool {
    lemma
        .chars()
        .next()
        .is_some_and(|c| c.to_string().nfd().any(|m| m == '\u{0314}'))
}

/// Nominal endings tried when a stem is looked up as a noun or adjective.
const NOMINAL_ENDINGS: &[&str] = &[
    "οσ", "η", "α", "", "ον", "ησ", "ια", "ισ", "υσ", "ευσ", "μα",
];

fn find_nominal(stem: &str, find: &dyn Fn(&str) -> Option<Sense>) -> Option<Sense> {
    NOMINAL_ENDINGS
        .iter()
        .find_map(|e| find(&format!("{stem}{e}")))
}

fn privative(lemma: &str, f: &str, find: &dyn Fn(&str) -> Option<Sense>) -> Option<Sense> {
    if !["οσ", "ησ", "ων", "ισ", "υσ"]
        .iter()
        .any(|e| f.ends_with(e))
        || rough(lemma)
    {
        return None;
    }
    let rest = f
        .strip_prefix("αν")
        .filter(|r| r.starts_with(['α', 'ε', 'η', 'ι', 'ο', 'υ', 'ω']))
        .or_else(|| f.strip_prefix('α'))?;
    if rest.chars().count() < 4 {
        return None;
    }
    // ἀ + adjective: "not X" ("unable").
    if let Some(base) = find(rest).filter(|b| adjectival(&b.gloss)) {
        return Some(composed(
            lemma,
            format!("not {}", base.gloss),
            format!("NOT + {} ({})", base.lemma, base.gloss),
            vec![],
        ));
    }
    // ἀ + noun stem + adjective ending: "without X".
    let stem = ["οσ", "ησ", "ον", "εσ"]
        .iter()
        .find_map(|e| rest.strip_suffix(e))?;
    let base = find_nominal(stem, find).or_else(|| verb_from_stem(stem, find))?;
    Some(composed(
        lemma,
        format!("without {}", base.gloss),
        format!("WITHOUT + {} ({})", base.lemma, base.gloss),
        vec![],
    ))
}

fn eu_dus(lemma: &str, f: &str, find: &dyn Fn(&str) -> Option<Sense>) -> Option<Sense> {
    let (rest, good, op) = match f.strip_prefix("ευ") {
        Some(r) => (r, true, "WELL"),
        None => (f.strip_prefix("δυσ")?, false, "ILL"),
    };
    if rest.chars().count() < 4 {
        return None;
    }
    let base = find(rest).or_else(|| {
        let stem = ["οσ", "ησ", "ουσ", "ων", "εω", "ια"]
            .iter()
            .find_map(|e| rest.strip_suffix(e))
            .filter(|s| s.chars().count() >= 3)?;
        find_nominal(stem, find).or_else(|| verb_from_stem(stem, find))
    })?;
    let verb = f.ends_with("εω");
    let (adj, adv) = if good {
        ("good", "well")
    } else {
        ("bad", "badly")
    };
    let gloss = match (
        verb,
        adjectival(&base.gloss) || is_verb_lemma(&fold(&base.lemma)),
    ) {
        (true, false) => format!("have {adj} {}", base.gloss),
        (true, true) => format!("be {adv} {}", base.gloss),
        (false, false) => format!("with {adj} {}", base.gloss),
        (false, true) => format!("{adv} {}", base.gloss),
    };
    Some(composed(
        lemma,
        gloss,
        format!("{op} + {} ({})", base.lemma, base.gloss),
        vec![],
    ))
}

/// Candidate verb lemmas for a derivational stem, undoing the stem
/// alternations of Attic word formation (δικασ-τής ← δικάζω,
/// ποιη-τής ← ποιέω, πρᾶγ-μα ← πράσσω, δηλω-τέος ← δηλόω).
fn verb_candidates(stem: &str) -> Vec<String> {
    let mut v = vec![
        format!("{stem}ω"),
        format!("{stem}εω"),
        format!("{stem}αω"),
        format!("{stem}ομαι"),
        format!("{stem}ευω"),
        format!("{stem}ιζω"),
        format!("{stem}αζω"),
    ];
    let mut chars: Vec<char> = stem.chars().collect();
    let last = chars.pop();
    let s: String = chars.iter().collect();
    match last {
        Some('σ') => {
            for e in [
                "ζω",
                "ω",
                "ττω",
                "σσω",
                "θω",
                "δω",
                "τω",
                "εω",
                "ομαι",
                "ζομαι",
            ] {
                v.push(format!("{s}{e}"));
            }
        }
        Some('η') => {
            for e in ["εω", "αω", "εομαι", "αομαι", "ω"] {
                v.push(format!("{s}{e}"));
            }
        }
        Some('ω') => v.push(format!("{s}οω")),
        Some('ε') | Some('α') | Some('ο') => {
            v.push(format!("{s}{}ω", last.unwrap()));
            v.push(format!("{stem}ω"));
        }
        Some('γ') | Some('κ') | Some('χ') => {
            for e in ["σσω", "ττω", "γω", "κω", "χω", "γνυμι"] {
                v.push(format!("{s}{e}"));
            }
        }
        Some('μ') => {
            for e in ["πω", "βω", "φω", "πτω", "ω"] {
                v.push(format!("{s}{e}"));
            }
        }
        _ => {}
    }
    v
}

fn verb_from_stem(stem: &str, find: &dyn Fn(&str) -> Option<Sense>) -> Option<Sense> {
    verb_candidates(stem).iter().find_map(|c| find(c))
}

struct Suffix {
    ending: &'static str,
    base: Base,
    op: &'static str,
    english: fn(&str) -> String,
}

#[derive(PartialEq)]
enum Base {
    Verb,
    Nominal,
}

fn agent(g: &str) -> String {
    format!("one who {}", en::verb_with(g, en::third_singular))
}
fn action(g: &str) -> String {
    format!("act of {}", en::verb_with(g, en::present_participle))
}
fn result(g: &str) -> String {
    if g.contains(' ') {
        format!("result of {}", en::verb_with(g, en::present_participle))
    } else {
        format!("thing {}", en::past_participle(g))
    }
}
fn place(g: &str) -> String {
    format!("place for {}", en::verb_with(g, en::present_participle))
}
fn obligation(g: &str) -> String {
    format!("to be {}", en::verb_with(g, en::past_participle))
}
fn passive_adj(g: &str) -> String {
    en::verb_with(g, en::past_participle)
}
/// Does an English gloss read as an adjective? (A guess from its shape;
/// Greek nominals do not say whether they are nouns or adjectives.)
pub fn adjectival(g: &str) -> bool {
    const ENDINGS: &[&str] = &[
        "ous", "ful", "ic", "al", "ive", "able", "ible", "less", "y", "ed", "ing", "ish", "ary",
        "ory", "ile", "ine",
    ];
    const WORDS: &[&str] = &[
        "good",
        "bad",
        "just",
        "wise",
        "free",
        "true",
        "false",
        "fair",
        "clear",
        "safe",
        "strong",
        "weak",
        "rich",
        "poor",
        "old",
        "young",
        "new",
        "great",
        "small",
        "few",
        "many",
        "whole",
        "equal",
        "like",
        "holy",
        "base",
        "brave",
        "swift",
        "slow",
        "hard",
        "soft",
        "dear",
        "near",
        "far",
        "high",
        "low",
        "long",
        "short",
        "wide",
        "narrow",
        "deep",
        "thin",
        "thick",
        "pure",
        "common",
        "private",
        "public",
        "foreign",
        "own",
        "ready",
        "worthy",
        "able",
        "unable",
        "unjust",
        "mad",
        "wild",
        "tame",
        "dark",
        "bright",
        "white",
        "black",
        "red",
        "sweet",
        "bitter",
        "naked",
        "blind",
        "deaf",
        "sick",
        "well",
        "alone",
        "afraid",
        "shameful",
        "ill",
        "different",
        "ignorant",
        "present",
        "absent",
        "silent",
        "evident",
        "prudent",
        "full",
        "empty",
        "harsh",
        "fit",
        "apt",
        "ripe",
        "glad",
        "sad",
        "vain",
        "late",
        "sure",
        "firm",
    ];
    let w = g.split_whitespace().last().unwrap_or(g);
    !g.contains(' ')
        && (WORDS.contains(&w)
            || ENDINGS
                .iter()
                .any(|e| w.len() > e.len() + 2 && w.ends_with(e)))
        || g.starts_with("not ")
        || g.starts_with("without ")
}
fn quality(g: &str) -> String {
    if adjectival(g) {
        if let Some(stem) = g.strip_suffix('y') {
            return format!("{stem}iness");
        }
        format!("{g}ness")
    } else {
        format!("office or state of {}", en::indefinite(g))
    }
}
fn pertaining(g: &str) -> String {
    if adjectival(g) {
        format!("{g} (in kind)")
    } else {
        format!("of {}", en::plural(g))
    }
}
fn make(g: &str) -> String {
    format!("make {g}")
}
fn act_as(g: &str) -> String {
    if adjectival(g) {
        format!("be {g}")
    } else {
        format!("be {}", en::indefinite(g))
    }
}
fn diminutive(g: &str) -> String {
    format!("little {g}")
}

const SUFFIXES: &[Suffix] = &[
    Suffix {
        ending: "τηριον",
        base: Base::Verb,
        op: "PLACE",
        english: place,
    },
    Suffix {
        ending: "τεοσ",
        base: Base::Verb,
        op: "OBLIGATION",
        english: obligation,
    },
    Suffix {
        ending: "τησ",
        base: Base::Verb,
        op: "AGENT",
        english: agent,
    },
    Suffix {
        ending: "τηρ",
        base: Base::Verb,
        op: "AGENT",
        english: agent,
    },
    Suffix {
        ending: "τωρ",
        base: Base::Verb,
        op: "AGENT",
        english: agent,
    },
    Suffix {
        ending: "ευσ",
        base: Base::Verb,
        op: "AGENT",
        english: agent,
    },
    Suffix {
        ending: "σισ",
        base: Base::Verb,
        op: "ACTION",
        english: action,
    },
    Suffix {
        ending: "ξισ",
        base: Base::Verb,
        op: "ACTION",
        english: action,
    },
    Suffix {
        ending: "ψισ",
        base: Base::Verb,
        op: "ACTION",
        english: action,
    },
    Suffix {
        ending: "μα",
        base: Base::Verb,
        op: "RESULT",
        english: result,
    },
    Suffix {
        ending: "μοσ",
        base: Base::Verb,
        op: "ACTION",
        english: action,
    },
    Suffix {
        ending: "τοσ",
        base: Base::Verb,
        op: "PASSIVE",
        english: passive_adj,
    },
    Suffix {
        ending: "ικοσ",
        base: Base::Nominal,
        op: "PERTAINING",
        english: pertaining,
    },
    Suffix {
        ending: "οω",
        base: Base::Nominal,
        op: "MAKE",
        english: make,
    },
    Suffix {
        ending: "ευω",
        base: Base::Nominal,
        op: "BE/ACT AS",
        english: act_as,
    },
    Suffix {
        ending: "εια",
        base: Base::Nominal,
        op: "QUALITY",
        english: quality,
    },
    Suffix {
        ending: "ια",
        base: Base::Nominal,
        op: "QUALITY",
        english: quality,
    },
    Suffix {
        ending: "ιον",
        base: Base::Nominal,
        op: "DIMINUTIVE",
        english: diminutive,
    },
];

fn suffix(lemma: &str, f: &str, find: &dyn Fn(&str) -> Option<Sense>) -> Option<Sense> {
    for s in SUFFIXES {
        let Some(stem) = f.strip_suffix(s.ending) else {
            continue;
        };
        let min = if matches!(s.ending, "τοσ" | "μοσ" | "ιον") {
            4
        } else {
            3
        };
        if stem.chars().count() < min {
            continue;
        }
        // -ξις/-ψις keep the velar/labial: πρᾶξις ← πρᾱγ-, γράψις ← γραφ-.
        let stem = match s.ending {
            "ξισ" => format!("{stem}γ"),
            "ψισ" => format!("{stem}π"),
            "τηρ" | "τωρ" | "τησ" | "τηριον" | "τεοσ" | "τοσ" | "σισ" | "μα" | "μοσ" => {
                stem.to_string()
            }
            _ => stem.to_string(),
        };
        let base = match s.base {
            Base::Verb => verb_from_stem(&stem, find).or_else(|| match s.ending {
                "ξισ" => {
                    verb_from_stem(&format!("{}κ", &stem[..stem.len() - 'γ'.len_utf8()]), find)
                }
                _ => None,
            }),
            Base::Nominal => find_nominal(&stem, find).or_else(|| find(&format!("{stem}ησ"))),
        };
        let Some(base) = base else { continue };
        // A quality noun takes an adjective; an agent noun a verb.
        let gloss = (s.english)(&base.gloss);
        return Some(composed(
            lemma,
            gloss,
            format!("{} + {} ({})", s.op, base.lemma, base.gloss),
            vec![],
        ));
    }
    None
}

/// Determinative compounds with the linking vowel -ο- (ναυ-μαχία,
/// δημο-κρατία, ψευδο-μαρτυρέω): the second element is the head.
fn linked_compound(lemma: &str, f: &str, find: &dyn Fn(&str) -> Option<Sense>) -> Option<Sense> {
    let chars: Vec<(usize, char)> = f.char_indices().collect();
    for &(i, c) in chars.iter().skip(2) {
        // ναυ-μαχία, πολι-ορκέω keep the stem's own vowel; others link with -ο-.
        let (first, second_c, modifier) = match c {
            'ο' => {
                let first = &f[..i];
                (first, &f[i + c.len_utf8()..], find_nominal(first, find))
            }
            'υ' | 'ι' => {
                let first = &f[..i + c.len_utf8()];
                let m = find(&format!("{first}σ"));
                (first, &f[i + c.len_utf8()..], m)
            }
            _ => continue,
        };
        if second_c.chars().count() < 4 || first.chars().count() < 3 {
            continue;
        }
        let Some(modifier) = modifier else { continue };
        let direct_only = c != 'ο';
        let head = find(second_c).or_else(|| {
            // After a stem vowel (ναυ-, πολι-) only the abstract -ία is
            // stripped from the head: ναυ-μαχία, not βασι-λεῖος.
            if direct_only && !second_c.ends_with("ια") {
                return None;
            }
            // The head often takes a derivational suffix of its own:
            // -μαχία ← μάχη, -κρατία ← κράτος, -φόρος ← φέρω.
            ["ια", "οσ", "ησ", "εω", "ον"]
                .iter()
                .find_map(|e| second_c.strip_suffix(e))
                .and_then(|stem| find_nominal(stem, find).or_else(|| verb_from_stem(stem, find)))
        });
        let Some(head) = head else { continue };
        return Some(composed(
            lemma,
            format!("{}-{}", modifier.gloss, head.gloss),
            format!(
                "COMPOUND {} ({}) + {} ({})",
                modifier.lemma, modifier.gloss, head.lemma, head.gloss
            ),
            vec![],
        ));
    }
    None
}
