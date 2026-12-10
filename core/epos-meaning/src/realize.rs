//! Feature → English realisation (PLAN §8.5): a Greek word's sense and
//! morphological tag become an English phrase. Each analysis can give
//! several readings (subjunctive: hortatory or purpose; optative: wish or
//! potential); the first is the default.

use crate::english::{self as en, verb_with};
use crate::glossary::{Sense, Voice};
use epos_morph::tag::*;
use epos_morph::Tag;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reading {
    pub text: String,
    /// Why this reading applies, for learners ("wish", "with ἄν").
    pub note: Option<&'static str>,
}

fn r(text: String) -> Reading {
    Reading { text, note: None }
}

fn rn(text: String, note: &'static str) -> Reading {
    Reading {
        text,
        note: Some(note),
    }
}

/// Perfects with present meaning.
const PERFECT_PRESENT: &[&str] = &["οἶδα", "ἔοικα", "δέδοικα", "εἴωθα", "ἔθω", "σύνοιδα"];

/// Is the verb middle in form throughout its active meaning (a deponent)?
pub fn deponent(lemma: &str) -> bool {
    lemma.ends_with("μαι") || lemma == "κεῖμαι"
}

pub fn realize(tag: &Tag, sense: &Sense) -> Vec<Reading> {
    match tag.get(POS) {
        b'v' => verb(tag, sense),
        b'n' => vec![r(noun(tag, sense))],
        b'a' => vec![r(adjective(tag, sense))],
        b'l' => vec![r(case_phrase(tag.get(CASE), "the"))],
        b'p' => vec![r(pronoun(tag, sense))],
        _ => vec![r(sense.gloss.clone())],
    }
}

// ---------------------------------------------------------------- nominals

fn case_phrase(case: u8, np: &str) -> String {
    match case {
        b'g' => format!("of {np}"),
        b'd' => format!("to/for {np}"),
        b'v' => format!("O {np}"),
        _ => np.to_string(),
    }
}

fn proper(lemma: &str) -> bool {
    lemma.chars().next().is_some_and(char::is_uppercase)
}

fn noun(tag: &Tag, sense: &Sense) -> String {
    let g = &sense.gloss;
    let np = match tag.get(NUMBER) {
        b'p' => en::plural(g),
        b'd' => format!("two {}", en::plural(g)),
        _ if proper(&sense.lemma) || tag.get(CASE) == b'v' => g.clone(),
        _ => en::indefinite(g),
    };
    case_phrase(tag.get(CASE), &np)
}

const ER: &[(&str, &str, &str)] = &[
    ("good", "better", "best"),
    ("bad", "worse", "worst"),
    ("much", "more", "most"),
    ("many", "more", "most"),
    ("little", "less", "least"),
    ("big", "bigger", "biggest"),
    ("great", "greater", "greatest"),
    ("small", "smaller", "smallest"),
    ("few", "fewer", "fewest"),
    ("fast", "faster", "fastest"),
    ("quick", "quicker", "quickest"),
    ("short", "shorter", "shortest"),
    ("long", "longer", "longest"),
    ("young", "younger", "youngest"),
    ("old", "older", "oldest"),
    ("strong", "stronger", "strongest"),
    ("wise", "wiser", "wisest"),
    ("rich", "richer", "richest"),
    ("poor", "poorer", "poorest"),
    ("near", "nearer", "nearest"),
    ("easy", "easier", "easiest"),
    ("clear", "clearer", "clearest"),
    ("sweet", "sweeter", "sweetest"),
    ("weak", "weaker", "weakest"),
    ("hard", "harder", "hardest"),
    ("high", "higher", "highest"),
    ("new", "newer", "newest"),
    ("safe", "safer", "safest"),
    ("true", "truer", "truest"),
    ("dear", "dearer", "dearest"),
];

fn adjective(tag: &Tag, sense: &Sense) -> String {
    let g = &sense.gloss;
    let degree = tag.get(DEGREE);
    if degree == b'-' || degree == b'p' {
        return g.clone();
    }
    let sup = degree == b's';
    if let Some(&(_, c, s)) = ER.iter().find(|(b, _, _)| *b == g) {
        return if sup { s } else { c }.into();
    }
    format!("{} {g}", if sup { "most" } else { "more" })
}

/// Personal and demonstrative pronouns by case and number; other pronouns
/// keep their gloss.
fn pronoun(tag: &Tag, sense: &Sense) -> String {
    let (case, pl) = (tag.get(CASE), tag.get(NUMBER) == b'p');
    let pick = |sg: [&str; 4], plu: [&str; 4]| -> String {
        let t = if pl { plu } else { sg };
        match case {
            b'g' => t[1],
            b'd' => t[2],
            b'a' => t[3],
            _ => t[0],
        }
        .into()
    };
    match sense.lemma.as_str() {
        "ἐγώ" | "ἡμεῖς" => pick(
            ["I", "of me", "to/for me", "me"],
            ["we", "of us", "to/for us", "us"],
        ),
        "σύ" | "ὑμεῖς" => pick(
            ["you", "of you", "to/for you", "you"],
            ["you", "of you", "to/for you", "you"],
        ),
        "αὐτός" if case == b'n' => match (pl, tag.get(GENDER)) {
            (true, _) => "themselves".into(),
            (_, b'f') => "herself".into(),
            (_, b'n') => "itself".into(),
            _ => "himself".into(),
        },
        "αὐτός" if case != b'-' => {
            let him = match (pl, tag.get(GENDER)) {
                (true, _) => "them",
                (_, b'f') => "her",
                (_, b'n') => "it",
                _ => "him",
            };
            case_phrase(case, him)
        }
        "ὁ" => {
            let he = match (pl, tag.get(GENDER), case) {
                (true, _, b'n') => "they",
                (true, _, _) => "them",
                (_, b'f', b'n') => "she",
                (_, b'f', _) => "her",
                (_, b'n', _) => "it",
                (_, _, b'n') => "he",
                _ => "him",
            };
            case_phrase(case, he)
        }
        "οὗτος" | "ὅδε" => case_phrase(case, if pl { "these" } else { "this" }),
        "ἐκεῖνος" => case_phrase(case, if pl { "those" } else { "that" }),
        _ => case_phrase(case, &sense.gloss),
    }
}

// ------------------------------------------------------------------- verbs

struct Person {
    subject: &'static str,
    reflexive: &'static str,
    p: u8,
    plural: bool,
}

fn person(tag: &Tag) -> Person {
    let n = tag.get(NUMBER);
    let (subject, reflexive) = match (tag.get(PERSON), n) {
        (b'1', b's') => ("I", "myself"),
        (b'2', b's') => ("you", "yourself"),
        (b'3', b's') => ("he/she/it", "himself"),
        (b'1', b'd') => ("we two", "ourselves"),
        (b'2', b'd') => ("you two", "yourselves"),
        (b'3', b'd') => ("they two", "themselves"),
        (b'1', _) => ("we", "ourselves"),
        (b'2', _) => ("you", "yourselves"),
        _ => ("they", "themselves"),
    };
    Person {
        subject,
        reflexive,
        p: tag.get(PERSON),
        plural: n != b's',
    }
}

/// Finite verb phrase with subject, by tense, for an active-like gloss.
fn finite_active(tense: u8, vp: &str, who: &Person) -> String {
    let head = en::split_head(vp).head;
    let third_sg = who.p == b'3' && !who.plural;
    let s = who.subject;
    match tense {
        b'p' => {
            if head == "be" {
                format!(
                    "{s} {}",
                    verb_with(vp, |_| en::be_present(who.p, who.plural).into())
                )
            } else if third_sg {
                format!("{s} {}", verb_with(vp, en::third_singular))
            } else {
                format!("{s} {vp}")
            }
        }
        b'i' if !en::is_stative(head) => format!(
            "{s} {} {}",
            en::be_past(who.p, who.plural),
            verb_with(vp, en::present_participle)
        ),
        b'i' | b'a' => {
            if head == "be" {
                format!(
                    "{s} {}",
                    verb_with(vp, |_| en::be_past(who.p, who.plural).into())
                )
            } else {
                format!("{s} {}", verb_with(vp, en::past))
            }
        }
        b'f' => format!("{s} will {vp}"),
        b'r' => format!(
            "{s} {} {}",
            if third_sg { "has" } else { "have" },
            verb_with(vp, en::past_participle)
        ),
        b'l' => format!("{s} had {}", verb_with(vp, en::past_participle)),
        b't' => format!("{s} will have {}", verb_with(vp, en::past_participle)),
        _ => format!("{s} {vp}"),
    }
}

/// Passive verb phrase: "be" + past participle of the gloss head.
fn passive_vp(vp: &str) -> String {
    format!("be {}", verb_with(vp, en::past_participle))
}

fn finite_passive(tense: u8, vp: &str, who: &Person) -> String {
    let pp = verb_with(vp, en::past_participle);
    let s = who.subject;
    match tense {
        b'p' => format!("{s} {} {pp}", en::be_present(who.p, who.plural)),
        b'i' => format!("{s} {} being {pp}", en::be_past(who.p, who.plural)),
        b'a' => format!("{s} {} {pp}", en::be_past(who.p, who.plural)),
        b'f' => format!("{s} will be {pp}"),
        b'r' => format!(
            "{s} {} been {pp}",
            if who.p == b'3' && !who.plural {
                "has"
            } else {
                "have"
            }
        ),
        b'l' => format!("{s} had been {pp}"),
        b't' => format!("{s} will have been {pp}"),
        _ => format!("{s} {} {pp}", en::be_present(who.p, who.plural)),
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Diathesis {
    Active,
    Passive,
}

fn verb(tag: &Tag, sense: &Sense) -> Vec<Reading> {
    let mut tense = tag.get(TENSE);
    if PERFECT_PRESENT.contains(&sense.lemma.as_str()) {
        tense = match tense {
            b'r' => b'p',
            b'l' => b'i',
            b't' => b'f',
            t => t,
        };
    }
    // Impersonal glosses ("it is necessary") take "it" as their subject.
    let (gloss, impersonal) = match sense.gloss.strip_prefix("it ") {
        Some(rest) => (
            rest.strip_prefix("is ")
                .map_or(rest.to_string(), |r| format!("be {r}")),
            true,
        ),
        None => (sense.gloss.clone(), false),
    };
    let mut tag = *tag;
    if impersonal && tag.get(PERSON) == b'-' && tag.get(MOOD) != b'n' && tag.get(MOOD) != b'p' {
        tag = tag.with(PERSON, b'3').with(NUMBER, b's');
    }

    // Choose the meanings to realise: (verb phrase, active or passive form, note).
    let mut plans: Vec<(String, Diathesis, Option<&'static str>)> = Vec::new();
    let voice = tag.get(VOICE);
    if deponent(&sense.lemma) || voice == b'a' || voice == b'-' {
        plans.push((gloss.clone(), Diathesis::Active, None));
    } else {
        let mid = sense.voice_gloss(Voice::Middle);
        let pass = sense.voice_gloss(Voice::Passive);
        let middle_plan = |plans: &mut Vec<_>| match &mid {
            Some(m) => plans.push((m.clone(), Diathesis::Active, Some("middle"))),
            None => plans.push((
                gloss.clone(),
                Diathesis::Active,
                Some("middle: for oneself"),
            )),
        };
        let passive_plan = |plans: &mut Vec<_>| match &pass {
            Some(p) => plans.push((p.clone(), Diathesis::Active, Some("passive"))),
            None => plans.push((gloss.clone(), Diathesis::Passive, Some("passive"))),
        };
        match voice {
            // Most Attic futures in the middle have active meaning (ἔσομαι,
            // λήψομαι, ὄψομαι) unless the verb has a middle sense of its own.
            b'm' if tag.get(TENSE) == b'f' && mid.is_none() => {
                plans.push((gloss.clone(), Diathesis::Active, None))
            }
            b'm' => middle_plan(&mut plans),
            b'p' => passive_plan(&mut plans),
            _ => {
                // Medio-passive: a lexical middle meaning first if there is
                // one, else the passive.
                if mid.is_some() {
                    middle_plan(&mut plans);
                    passive_plan(&mut plans);
                } else {
                    passive_plan(&mut plans);
                    middle_plan(&mut plans);
                }
            }
        }
    }

    let mut out = Vec::new();
    for (vp, d, note) in plans {
        for mut reading in mood(&tag, tense, &vp, d, impersonal) {
            if note == Some("middle: for oneself") && d == Diathesis::Active {
                let who = person(&tag);
                let refl = if tag.get(PERSON) == b'-' {
                    "oneself"
                } else {
                    who.reflexive
                };
                reading.text = format!("{} for {refl}", reading.text);
                reading.note = Some("middle");
            } else if reading.note.is_none() {
                reading.note = note;
            }
            out.push(reading);
        }
    }
    out.dedup_by(|a, b| a.text == b.text);
    out
}

fn mood(tag: &Tag, tense: u8, vp: &str, d: Diathesis, impersonal: bool) -> Vec<Reading> {
    let who = if impersonal {
        Person {
            subject: "it",
            reflexive: "itself",
            p: b'3',
            plural: false,
        }
    } else {
        person(tag)
    };
    let passive = d == Diathesis::Passive;
    let bare = if passive {
        passive_vp(vp)
    } else {
        vp.to_string()
    };
    let perfect = matches!(tense, b'r' | b'l' | b't');
    let perf_bare = || {
        if passive {
            format!("have been {}", verb_with(vp, en::past_participle))
        } else {
            format!("have {}", verb_with(vp, en::past_participle))
        }
    };
    match tag.get(MOOD) {
        b'i' => vec![r(if passive {
            finite_passive(tense, vp, &who)
        } else {
            finite_active(tense, vp, &who)
        })],
        b's' => {
            let v = if perfect { perf_bare() } else { bare.clone() };
            let mut out = Vec::new();
            if who.p == b'1' {
                let me = if who.plural { "us" } else { "me" };
                out.push(rn(format!("let {me} {v}"), "hortatory"));
            }
            out.push(rn(format!("(that) {} may {v}", who.subject), "purpose"));
            if who.p == b'2' && tense == b'a' {
                out.push(rn(format!("do not {v}"), "with μή: prohibition"));
            }
            out
        }
        b'o' => {
            let v = if perfect { perf_bare() } else { bare.clone() };
            vec![
                rn(format!("may {} {v}", who.subject), "wish"),
                rn(format!("{} would {v}", who.subject), "with ἄν: potential"),
            ]
        }
        b'm' => {
            let text = if who.p == b'3' {
                format!("let {} {bare}!", object_form(who.subject))
            } else {
                format!("{bare}!")
            };
            vec![r(text)]
        }
        b'n' => vec![r(match tense {
            b'f' => format!("to be about to {bare}"),
            _ if perfect => format!("to {}", perf_bare()),
            _ => format!("to {bare}"),
        })],
        b'p' => vec![r(participle(tense, vp, passive))],
        _ => vec![r(bare)],
    }
}

fn object_form(subject: &str) -> &str {
    match subject {
        "he/she/it" => "him/her/it",
        "they" => "them",
        "they two" => "the two",
        "we" => "us",
        "we two" => "us two",
        "I" => "I",
        s => s,
    }
}

fn participle(tense: u8, vp: &str, passive: bool) -> String {
    let pp = verb_with(vp, en::past_participle);
    match (tense, passive) {
        (b'p', false) | (b'i', false) => verb_with(vp, en::present_participle),
        (b'p', true) | (b'i', true) => format!("being {pp}"),
        (b'f', false) => format!("about to {vp}"),
        (b'f', true) => format!("about to be {pp}"),
        (_, false) => format!("having {pp}"),
        (_, true) => format!("having been {pp}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::glossary::Source;

    fn sense(lemma: &str, gloss: &str, frames: &[&str]) -> Sense {
        Sense {
            lemma: lemma.into(),
            pos: None,
            gloss: gloss.into(),
            alternatives: vec![],
            frames: frames.iter().map(|s| s.to_string()).collect(),
            source: Source::Curated,
            reviewed: false,
        }
    }

    fn first(tag: &str, s: &Sense) -> String {
        realize(&Tag::parse(tag).unwrap(), s)[0].text.clone()
    }

    #[test]
    fn verbs() {
        let luo = sense("λύω", "loosen", &[]);
        assert_eq!(first("v1paia---", &luo), "we loosened");
        assert_eq!(first("v3sria---", &luo), "he/she/it has loosened");
        assert_eq!(first("v3siia---", &luo), "he/she/it was loosening");
        assert_eq!(first("v1sfia---", &luo), "I will loosen");
        assert_eq!(first("v3paip---", &luo), "they were loosened");
        assert_eq!(first("v1pasa---", &luo), "let us loosen");
        assert_eq!(first("v3saoa---", &luo), "may he/she/it loosen");
        assert_eq!(first("v--anp---", &luo), "to be loosened");
        assert_eq!(first("v-sapamn-", &luo), "having loosened");
        assert_eq!(first("v2sama---", &luo), "loosen!");
        assert_eq!(first("v1saim---", &luo), "I loosened for myself");
        let arxo = sense("ἄρχω", "rule", &["+gen: rule", "mid: begin (+gen)"]);
        assert_eq!(first("v3saim---", &arxo), "he/she/it began");
        let dei = sense("δεῖ", "it is necessary", &[]);
        assert_eq!(first("v3siia---", &dei), "it was necessary");
        let boulomai = sense("βούλομαι", "want", &[]);
        assert_eq!(first("v1spie---", &boulomai), "I want");
        let oida = sense("οἶδα", "know", &[]);
        assert_eq!(first("v1sria---", &oida), "I know");
        let dunamai = sense("δύναμαι", "be able", &[]);
        assert_eq!(first("v3siie---", &dunamai), "he/she/it was able");
        let heko = sense("ἥκω", "have come", &[]);
        assert_eq!(first("v3spia---", &heko), "he/she/it has come");
    }

    #[test]
    fn nominals() {
        let logos = sense("λόγος", "word", &[]);
        assert_eq!(first("n-p---mg-", &logos), "of words");
        assert_eq!(first("n-s---md-", &logos), "to/for a word");
        let polis = sense("πόλις", "city", &[]);
        assert_eq!(first("n-p---fa-", &polis), "cities");
        let agathos = sense("ἀγαθός", "good", &[]);
        assert_eq!(first("a-s---mnc", &agathos), "better");
        let dikaios = sense("δίκαιος", "just", &[]);
        assert_eq!(first("a-p---mns", &dikaios), "most just");
        let ego = sense("ἐγώ", "I", &[]);
        assert_eq!(first("p-p---na-", &ego), "us");
        let autos = sense("αὐτός", "self", &[]);
        assert_eq!(first("p-s---fa-", &autos), "her");
    }
}
