//! English inflection for glosses: verb principal parts, noun plurals and
//! articles. Glosses are phrases ("be able", "set up", "law court"); the
//! head word inflects and the rest is carried along.

use std::collections::HashMap;
use std::sync::OnceLock;

const IRREGULAR: &str = include_str!("../../../grammar/meaning/english-verbs.tsv");

/// Regular verbs whose meaning is a state: the imperfect takes the simple
/// past ("he wished"), not the progressive ("he was wishing").
const STATIVE: &[&str] = &[
    "seem",
    "exist",
    "belong",
    "want",
    "wish",
    "love",
    "hate",
    "believe",
    "suppose",
    "desire",
    "fear",
    "appear",
    "remain",
    "live",
    "possess",
    "differ",
    "suffice",
    "need",
    "owe",
    "consider",
    "resemble",
    "deserve",
    "contain",
    "depend",
    "intend",
    "trust",
    "hope",
    "lack",
    "prefer",
    "recognise",
    "remember",
    "rule",
];

struct Verb {
    past: String,
    pp: String,
    stative: bool,
}

fn irregular() -> &'static HashMap<String, Verb> {
    static T: OnceLock<HashMap<String, Verb>> = OnceLock::new();
    T.get_or_init(|| {
        IRREGULAR
            .lines()
            .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
            .filter_map(|l| {
                let c: Vec<&str> = l.split('\t').collect();
                (c.len() >= 3).then(|| {
                    (
                        c[0].to_string(),
                        Verb {
                            past: c[1].into(),
                            pp: c[2].into(),
                            stative: c.get(3) == Some(&"s"),
                        },
                    )
                })
            })
            .collect()
    })
}

fn is_vowel(c: char) -> bool {
    "aeiou".contains(c)
}

/// Words whose last syllable is stressed and so double a final consonant
/// before -ed/-ing although they have more than one syllable.
const DOUBLE_FINAL: &[&str] = &[
    "admit", "commit", "permit", "submit", "omit", "refer", "prefer", "occur", "compel", "expel",
    "repel", "propel", "control", "regret", "equip", "acquit", "abet", "allot", "incur", "deter",
    "confer", "infer", "transfer", "rebel", "patrol", "forbid", "begin",
];

/// Does a regular verb double its final consonant (stop → stopped)?
fn doubles(w: &str) -> bool {
    let c: Vec<char> = w.chars().collect();
    let n = c.len();
    if n < 3 || DOUBLE_FINAL.contains(&w) {
        return DOUBLE_FINAL.contains(&w);
    }
    let (a, b, z) = (c[n - 3], c[n - 2], c[n - 1]);
    let vowels = c.iter().filter(|&&x| is_vowel(x)).count();
    vowels == 1 && !is_vowel(a) && is_vowel(b) && !is_vowel(z) && !"wxy".contains(z)
}

fn regular_ed(w: &str) -> String {
    if w.ends_with('e') {
        format!("{w}d")
    } else if w.ends_with('y') && w.len() > 1 && !w[..w.len() - 1].ends_with(is_vowel) {
        format!("{}ied", &w[..w.len() - 1])
    } else if doubles(w) {
        format!("{w}{}ed", w.chars().last().unwrap())
    } else {
        format!("{w}ed")
    }
}

pub fn past(w: &str) -> String {
    irregular()
        .get(w)
        .map_or_else(|| regular_ed(w), |v| v.past.clone())
}

/// Whether a word looks like a past tense or past participle: an
/// irregular one from the table, or a regular form in -ed.
pub fn is_past_form(w: &str) -> bool {
    static PAST: OnceLock<std::collections::HashSet<String>> = OnceLock::new();
    let set = PAST.get_or_init(|| {
        irregular()
            .iter()
            .flat_map(|(base, v)| {
                // let, set, put, read: a past that is also the base says nothing.
                [v.past.clone(), v.pp.clone()]
                    .into_iter()
                    .filter(move |f| f != base)
            })
            .chain(["was", "were", "had", "did"].map(String::from))
            .collect()
    });
    set.contains(w) || (w.len() > 4 && w.ends_with("ed") && !w.ends_with("eed"))
}

pub fn past_participle(w: &str) -> String {
    irregular()
        .get(w)
        .map_or_else(|| regular_ed(w), |v| v.pp.clone())
}

pub fn present_participle(w: &str) -> String {
    match w {
        "be" => "being".into(),
        "see" | "flee" | "agree" | "free" => format!("{w}ing"),
        _ if w.ends_with("ie") => format!("{}ying", &w[..w.len() - 2]),
        _ if w.ends_with('e') && w.len() > 2 => format!("{}ing", &w[..w.len() - 1]),
        _ if doubles(w) => format!("{w}{}ing", w.chars().last().unwrap()),
        _ => format!("{w}ing"),
    }
}

pub fn third_singular(w: &str) -> String {
    match w {
        "be" => "is".into(),
        "have" => "has".into(),
        "do" => "does".into(),
        "go" => "goes".into(),
        "can" | "must" | "ought" => w.into(),
        _ if w.ends_with('y') && !w[..w.len() - 1].ends_with(is_vowel) => {
            format!("{}ies", &w[..w.len() - 1])
        }
        _ if ["s", "x", "z", "ch", "sh", "o"]
            .iter()
            .any(|e| w.ends_with(e)) =>
        {
            format!("{w}es")
        }
        _ => format!("{w}s"),
    }
}

pub fn is_stative(w: &str) -> bool {
    STATIVE.contains(&w) || irregular().get(w).is_some_and(|v| v.stative)
}

/// A verb phrase split into its head and the words that follow it
/// ("set up" → "set" + " up"; "pass (time)" → "pass" + " (time)").
pub struct Phrase<'a> {
    pub head: &'a str,
    pub rest: &'a str,
}

pub fn split_head(p: &str) -> Phrase<'_> {
    let i = p.find(' ').unwrap_or(p.len());
    Phrase {
        head: &p[..i],
        rest: &p[i..],
    }
}

/// Inflect the head of a verb phrase.
pub fn verb_with(p: &str, f: impl Fn(&str) -> String) -> String {
    let ph = split_head(p);
    format!("{}{}", f(ph.head), ph.rest)
}

/// Finite form of "be" for a person/number.
pub fn be_present(person: u8, plural: bool) -> &'static str {
    match (person, plural) {
        (b'1', false) => "am",
        (b'3', false) => "is",
        _ => "are",
    }
}

pub fn be_past(person: u8, plural: bool) -> &'static str {
    if !plural && person != b'2' {
        "was"
    } else {
        "were"
    }
}

const PLURAL_IRREGULAR: &[(&str, &str)] = &[
    ("man", "men"),
    ("woman", "women"),
    ("child", "children"),
    ("person", "people"),
    ("foot", "feet"),
    ("tooth", "teeth"),
    ("mouse", "mice"),
    ("ox", "oxen"),
    ("goose", "geese"),
    ("sheep", "sheep"),
    ("deer", "deer"),
    ("fish", "fish"),
    ("life", "lives"),
    ("wife", "wives"),
    ("knife", "knives"),
    ("leaf", "leaves"),
    ("wolf", "wolves"),
    ("half", "halves"),
    ("self", "selves"),
    ("thief", "thieves"),
    ("calf", "calves"),
    ("hero", "heroes"),
    ("analysis", "analyses"),
    ("basis", "bases"),
    ("crisis", "crises"),
    ("phalanx", "phalanxes"),
    ("money", "money"),
    ("equipment", "equipment"),
    ("property", "property"),
    ("information", "information"),
    ("advice", "advice"),
    ("evidence", "evidence"),
    ("cavalry", "cavalry"),
    ("infantry", "infantry"),
];

fn plural_word(w: &str) -> String {
    if let Some((_, p)) = PLURAL_IRREGULAR.iter().find(|(s, _)| *s == w) {
        return (*p).into();
    }
    if w.ends_with("man") && w.len() > 3 {
        return format!("{}men", &w[..w.len() - 3]);
    }
    if w.ends_with('y') && w.len() > 1 && !w[..w.len() - 1].ends_with(is_vowel) {
        return format!("{}ies", &w[..w.len() - 1]);
    }
    if ["s", "x", "z", "ch", "sh"].iter().any(|e| w.ends_with(e)) {
        return format!("{w}es");
    }
    format!("{w}s")
}

/// Pluralise a noun phrase: the last word before any " of " or parenthesis
/// ("law court" → "law courts", "member of a phratry" → "members of a phratry").
pub fn plural(p: &str) -> String {
    let end = [" of ", " (", " ("]
        .iter()
        .filter_map(|m| p.find(m))
        .min()
        .unwrap_or(p.len());
    let head = &p[..end];
    let start = head.rfind(' ').map_or(0, |i| i + 1);
    format!(
        "{}{}{}",
        &p[..start],
        plural_word(&head[start..]),
        &p[end..]
    )
}

pub fn indefinite(p: &str) -> String {
    let first = p.trim_start_matches('(').chars().next().unwrap_or('x');
    let an = is_vowel(first.to_ascii_lowercase()) && !p.starts_with("one") && !p.starts_with("use")
        || p.starts_with("hour")
        || p.starts_with("honour");
    format!("{} {p}", if an { "an" } else { "a" })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verbs() {
        assert_eq!(past("loosen"), "loosened");
        assert_eq!(past("stop"), "stopped");
        assert_eq!(past("visit"), "visited");
        assert_eq!(past("admit"), "admitted");
        assert_eq!(past("try"), "tried");
        assert_eq!(past("obey"), "obeyed");
        assert_eq!(past("persuade"), "persuaded");
        assert_eq!(past("take"), "took");
        assert_eq!(past_participle("take"), "taken");
        assert_eq!(present_participle("make"), "making");
        assert_eq!(present_participle("run"), "running");
        assert_eq!(present_participle("die"), "dying");
        assert_eq!(present_participle("see"), "seeing");
        assert_eq!(third_singular("teach"), "teaches");
        assert_eq!(third_singular("try"), "tries");
        assert_eq!(verb_with("set up", past), "set up");
        assert_eq!(verb_with("be able", third_singular), "is able");
    }

    #[test]
    fn nouns() {
        assert_eq!(plural("word"), "words");
        assert_eq!(plural("law court"), "law courts");
        assert_eq!(plural("city"), "cities");
        assert_eq!(plural("man"), "men");
        assert_eq!(plural("horseman"), "horsemen");
        assert_eq!(plural("member of a phratry"), "members of a phratry");
        assert_eq!(plural("glass"), "glasses");
        assert_eq!(indefinite("enemy"), "an enemy");
        assert_eq!(indefinite("word"), "a word");
    }
}
