//! Tier 3 validation (PLAN §9.4): a fluent rewrite of the literal English
//! is accepted only if it keeps the meaning the rules found. These checks
//! are deliberately mechanical, so a rejection always has a reason a
//! learner can see:
//!
//! - every content word (noun, verb, adjective) whose sense appears in the
//!   literal English still appears, in some inflection, or a listed synonym
//!   does;
//! - the number of negations is the same;
//! - the tense family (past, present, future) of the literal is kept;
//! - no proper name is dropped or added;
//! - numbers are unchanged.

use epos_meaning::english as en;
use std::collections::HashSet;

/// A content word of the Greek and the English senses it may take.
#[derive(Clone, Debug)]
pub struct Content {
    pub lemma: String,
    pub senses: Vec<String>,
}

/// Adjective-like pronouns: their sense is grammatical, and a rewrite may
/// fairly drop them ("the horse which you bought" → "the horse you bought").
pub const PRONOMINAL: &[&str] = &[
    "ὅς",
    "ὅστις",
    "ὅσπερ",
    "αὐτός",
    "οὗτος",
    "ὅδε",
    "ἐκεῖνος",
    "τίς",
    "τις",
    "ἄλλος",
    "ἕκαστος",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
    pub check: &'static str,
    pub detail: String,
}

/// Words in English glosses that carry no content of their own.
const STOP: &[&str] = &[
    "a",
    "an",
    "the",
    "to",
    "of",
    "be",
    "is",
    "am",
    "are",
    "one",
    "one's",
    "oneself",
    "someone",
    "something",
    "up",
    "out",
    "off",
    "on",
    "in",
    "into",
    "at",
    "by",
    "for",
    "with",
    "from",
    "as",
    "and",
    "or",
    "make",
    "get",
    "do",
    "have",
    "go",
    "become",
    "very",
    "away",
    "over",
    "down",
    "about",
    "back",
    "thing",
    "person",
    "kind",
    "sort",
];

/// Groups of words a polished rendering may use for one another. Kept small
/// and literal; the on-device evaluation shows which groups are missing.
const SYNONYMS: &[&[&str]] = &[
    &["man", "person", "fellow", "men", "people"],
    &["woman", "lady", "wife"],
    &["child", "boy", "girl", "kid", "son", "daughter"],
    &["horse", "steed", "mare"],
    &[
        "see", "look", "behold", "notice", "watch", "observe", "spot",
    ],
    &[
        "say", "speak", "tell", "state", "declare", "remark", "talk", "discuss",
    ],
    &["order", "command", "tell", "bid", "instruct", "urge"],
    &["free", "liberate", "release", "set"],
    &["pursue", "chase", "follow", "hunt"],
    &["save", "rescue", "preserve"],
    &["go", "come", "walk", "travel", "march", "proceed", "head"],
    &["big", "large", "great", "huge"],
    &["small", "little", "tiny"],
    &["city", "town"],
    &["house", "home", "household"],
    &["ship", "boat", "vessel"],
    &["road", "way", "path", "route"],
    &["war", "battle", "fight", "combat"],
    &["kill", "slay", "slaughter"],
    &["good", "fine", "noble", "brave", "excellent"],
    &["bad", "evil", "wicked", "base"],
    &["beautiful", "fair", "lovely", "handsome", "fine", "noble"],
    &["friend", "companion", "comrade"],
    &["enemy", "foe"],
    &["begin", "start", "commence"],
    &["end", "finish", "stop", "cease"],
    &["wish", "want", "desire", "wishes", "intend"],
    &["carry", "bear", "bring", "take", "fetch"],
    &["ask", "inquire", "enquire", "question"],
    &["answer", "reply", "respond"],
    &["arrive", "reach", "come"],
    &["flee", "escape", "run"],
    &["old", "aged", "elderly", "ancient"],
    &["quick", "quickly", "fast", "swift", "swiftly"],
    &[
        "know",
        "understand",
        "recognise",
        "recognize",
        "realise",
        "realize",
    ],
    &["think", "believe", "suppose", "consider", "reckon"],
    &["take", "seize", "capture", "grab", "catch"],
    &["give", "hand", "grant", "offer"],
    &["land", "country", "territory"],
    &["sea", "ocean"],
    &["god", "deity", "goddess"],
    &["king", "ruler", "monarch", "lord"],
    &["soldier", "warrior", "troops", "hoplite"],
    &["army", "troops", "forces", "host"],
    &["loose", "loosen", "release", "untie", "free", "set"],
    &["write", "wrote", "inscribe"],
    &["hear", "listen"],
    &["teach", "instruct", "train"],
    &["learn", "study"],
    &["love", "like", "cherish"],
    &["slave", "servant"],
    &["word", "speech", "story", "account"],
    &["field", "farm", "country"],
    &["stay", "remain", "wait"],
    &["send", "dispatch"],
    &["work", "labour", "labor", "toil"],
    &["happy", "fortunate", "blessed", "lucky"],
    &["wise", "clever", "skilled"],
];

fn tokens(s: &str) -> Vec<String> {
    s.split(|c: char| !(c.is_alphanumeric() || c == '\''))
        .filter(|t| !t.is_empty())
        .map(|t| {
            let t = t.trim_matches('\'');
            t.strip_suffix("'s").unwrap_or(t).to_string()
        })
        .filter(|t| !t.is_empty())
        .collect()
}

fn lower_tokens(s: &str) -> HashSet<String> {
    tokens(&s.to_lowercase()).into_iter().collect()
}

/// The content words of one gloss: "set free, release" → set, free, release.
fn heads(gloss: &str) -> Vec<String> {
    let cleaned: String = {
        let mut depth = 0;
        gloss
            .chars()
            .filter(|&c| {
                match c {
                    '(' | '[' => depth += 1,
                    ')' | ']' => depth -= 1,
                    _ => return depth == 0,
                }
                false
            })
            .collect()
    };
    tokens(&cleaned.to_lowercase())
        .into_iter()
        .filter(|t| t.len() > 1 && !STOP.contains(&t.as_str()))
        .collect()
}

/// A word and its inflections, to match any form in running English.
fn forms(w: &str) -> Vec<String> {
    let mut f = vec![
        w.to_string(),
        en::plural(w),
        en::third_singular(w),
        en::past(w),
        en::past_participle(w),
        en::present_participle(w),
    ];
    if let Some(stem) = w.strip_suffix('y') {
        f.push(format!("{stem}ily"));
    } else {
        f.push(format!("{w}ly"));
    }
    f
}

/// Every word that would show the sense survived: its forms and those of
/// its synonyms.
fn accepted(word: &str) -> HashSet<String> {
    let mut out: HashSet<String> = forms(word).into_iter().collect();
    for group in SYNONYMS {
        if group.contains(&word) {
            for s in *group {
                out.extend(forms(s));
            }
        }
    }
    out
}

fn present(words: &[String], text: &HashSet<String>) -> bool {
    words
        .iter()
        .any(|w| forms(w).iter().any(|f| text.contains(f)))
}

const NEGATIONS: &[&str] = &[
    "not", "no", "never", "nothing", "nobody", "none", "neither", "nor", "cannot", "nowhere",
];

fn negations(s: &str) -> usize {
    tokens(&s.to_lowercase())
        .iter()
        .filter(|t| NEGATIONS.contains(&t.as_str()) || t.ends_with("n't"))
        .count()
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Family {
    Past,
    Present,
    Future,
}

fn family(s: &str) -> Family {
    let t = tokens(&s.to_lowercase());
    if t.iter()
        .any(|w| matches!(w.as_str(), "will" | "shall" | "won't") || w.ends_with("'ll"))
        || s.to_lowercase().contains("going to ")
    {
        Family::Future
    } else if t.iter().any(|w| en::is_past_form(w)) {
        Family::Past
    } else {
        Family::Present
    }
}

const NUMBERS: &[&str] = &[
    "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven",
    "twelve", "twenty", "hundred", "thousand", "first", "second", "third",
];

/// Capitalised words that are not sentence-initial and not "I": names.
fn names(s: &str) -> HashSet<String> {
    let mut out = HashSet::new();
    let mut initial = true;
    for raw in s.split_whitespace() {
        let w: String = raw.chars().filter(|c| c.is_alphanumeric()).collect();
        let empty = w.is_empty();
        if !initial && w != "I" && w.chars().next().is_some_and(char::is_uppercase) {
            out.insert(w);
        }
        initial = raw.ends_with(['.', '!', '?', ';', ':', '"', '“']) || empty && initial;
    }
    out
}

/// Check `polished` against the `literal` English and the content words it
/// came from. An empty result means the rewrite is accepted.
pub fn validate(content: &[Content], literal: &str, polished: &str) -> Vec<Failure> {
    let mut out = Vec::new();
    if polished.trim().is_empty() {
        out.push(Failure {
            check: "empty",
            detail: "the rewrite is empty".into(),
        });
        return out;
    }
    let lit = lower_tokens(literal);
    let pol = lower_tokens(polished);
    for c in content {
        let words: Vec<String> = c.senses.iter().flat_map(|s| heads(s)).collect();
        // Only senses the literal actually used can be required.
        let used: Vec<&String> = words
            .iter()
            .filter(|w| forms(w).iter().any(|f| lit.contains(f)))
            .collect();
        if used.is_empty() {
            continue;
        }
        let kept = used
            .iter()
            .any(|w| accepted(w).iter().any(|f| pol.contains(f)))
            || present(&words, &pol);
        if !kept {
            out.push(Failure {
                check: "content",
                detail: format!("{} (“{}”) is missing", c.lemma, used[0]),
            });
        }
    }
    let (nl, np) = (negations(literal), negations(polished));
    if nl != np {
        out.push(Failure {
            check: "negation",
            detail: format!("{nl} negation(s) in the literal, {np} in the rewrite"),
        });
    }
    let (fl, fp) = (family(literal), family(polished));
    let tense_ok = match fl {
        Family::Future => fp == Family::Future,
        Family::Past => fp == Family::Past,
        Family::Present => fp != Family::Future,
    };
    if !tense_ok {
        out.push(Failure {
            check: "tense",
            detail: format!("{fl:?} in the literal, {fp:?} in the rewrite").to_lowercase(),
        });
    }
    // A name counts wherever it stands, so one moved to the start of the
    // sentence is neither dropped nor added.
    let all = |s: &str| -> HashSet<String> { tokens(s).into_iter().collect() };
    let (alit, apol) = (all(literal), all(polished));
    let (nlit, npol) = (names(literal), names(polished));
    let dropped: Vec<&String> = nlit.iter().filter(|n| !apol.contains(*n)).collect();
    let added: Vec<&String> = npol.iter().filter(|n| !alit.contains(*n)).collect();
    if !dropped.is_empty() || !added.is_empty() {
        let mut d = Vec::new();
        if !dropped.is_empty() {
            d.push(format!("dropped {}", join(&dropped)));
        }
        if !added.is_empty() {
            d.push(format!("added {}", join(&added)));
        }
        out.push(Failure {
            check: "names",
            detail: d.join("; "),
        });
    }
    let num = |t: &HashSet<String>| -> Vec<String> {
        let mut v: Vec<String> = t
            .iter()
            .filter(|w| NUMBERS.contains(&w.as_str()) || w.chars().all(|c| c.is_ascii_digit()))
            .cloned()
            .collect();
        v.sort();
        v
    };
    if num(&lit) != num(&pol) {
        out.push(Failure {
            check: "numbers",
            detail: format!("{:?} → {:?}", num(&lit), num(&pol)),
        });
    }
    out
}

fn join(v: &[&String]) -> String {
    let mut v: Vec<&str> = v.iter().map(|s| s.as_str()).collect();
    v.sort();
    v.join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(lemma: &str, senses: &[&str]) -> Content {
        Content {
            lemma: lemma.into(),
            senses: senses.iter().map(|s| s.to_string()).collect(),
        }
    }

    fn sample() -> Vec<Content> {
        vec![
            c("ἄνθρωπος", &["man", "human being"]),
            c("βλέπω", &["see", "look"]),
            c("ἵππος", &["horse"]),
        ]
    }

    #[test]
    fn accepts_faithful_rewrites() {
        let lit = "The man sees the horse.";
        for ok in [
            "The man sees the horse.",
            "The man is looking at the horse.",
            "A person sees the horse.",
            "The fellow watches the horses.",
        ] {
            assert_eq!(validate(&sample(), lit, ok), vec![], "{ok}");
        }
    }

    #[test]
    fn rejects_lost_content() {
        let f = validate(&sample(), "The man sees the horse.", "The man sees it.");
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].check, "content");
        assert!(f[0].detail.contains("ἵππος"));
    }

    #[test]
    fn rejects_negation_tense_and_names() {
        let s = sample();
        let lit = "The man did not see the horse.";
        assert_eq!(validate(&s, lit, "The man never saw the horse."), vec![]);
        let f = validate(&s, lit, "The man saw the horse.");
        assert_eq!(f[0].check, "negation");
        let f = validate(&s, "The man saw the horse.", "The man sees the horse.");
        assert_eq!(f[0].check, "tense");
        let f = validate(&s, "The man will see the horse.", "The man sees the horse.");
        assert_eq!(f[0].check, "tense");
        let f = validate(
            &s,
            "Cyrus sees the horse.",
            "Then Darius saw the horse of Cyrus.",
        );
        assert!(f
            .iter()
            .any(|x| x.check == "names" && x.detail.contains("added Darius")));
        let f = validate(&[], "The two men run.", "The three men run.");
        assert_eq!(f[0].check, "numbers");
    }

    #[test]
    fn senses_unused_by_the_literal_are_not_required() {
        // The literal rendered ἔχω idiomatically, without "have".
        let s = vec![c("ἔχω", &["have", "hold"])];
        assert_eq!(validate(&s, "He is well.", "He is fine."), vec![]);
    }

    #[test]
    fn reads_gloss_heads() {
        assert_eq!(
            heads("set free (a slave), release"),
            ["set", "free", "release"]
        );
        assert_eq!(heads("to be able"), ["able"]);
        assert_eq!(tokens("The general's horse"), ["The", "general", "horse"]);
        assert_eq!(family("Let us pursue the enemy."), Family::Present);
    }
}
