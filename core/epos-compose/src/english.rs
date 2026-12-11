//! E1: a rule-based parser for textbook English. It reads the sentence
//! shapes a learner writes (statements, questions, commands, "let us",
//! infinitive complements, subordinate and relative clauses) into the
//! clause frames of `frame.rs`. Content words are recognised through the
//! English side of the E→G lexicon, with English inflection run backwards.

use std::collections::{HashMap, HashSet};

use epos_meaning::english as en;

use crate::frame::*;
use crate::lexicon::{Lexicon, ADJ, ADV, NOUN, VERB};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum VForm {
    Base,
    Third,
    Past,
    PastPart,
    Ing,
}

/// The English words the parser knows, with inflected forms.
pub struct English {
    /// form of the first word → (key, remaining words of the key, form)
    verbs: HashMap<String, Vec<(String, Vec<String>, VForm)>>,
    /// form of the first word → (key, remaining words, plural)
    nouns: HashMap<String, Vec<(String, Vec<String>, bool)>>,
    adjs: HashSet<String>,
    advs: HashSet<String>,
}

const IRREGULAR_PLURALS: &[(&str, &str)] = &[
    ("child", "children"),
    ("ox", "oxen"),
    ("foot", "feet"),
    ("tooth", "teeth"),
    ("mouse", "mice"),
    ("sheep", "sheep"),
    ("person", "people"),
    ("wolf", "wolves"),
    ("wife", "wives"),
    ("life", "lives"),
    ("thief", "thieves"),
    ("leaf", "leaves"),
    ("knife", "knives"),
    ("half", "halves"),
    ("enemy", "enemy"),
    ("fish", "fish"),
    ("deer", "deer"),
];

fn plural_of(noun: &str) -> String {
    let (head, last) = match noun.rsplit_once(' ') {
        Some((h, l)) => (format!("{h} "), l),
        None => (String::new(), noun),
    };
    if let Some((_, p)) = IRREGULAR_PLURALS.iter().find(|(s, _)| *s == last) {
        return format!("{head}{p}");
    }
    en::plural(noun)
}

impl English {
    /// Does the English lexicon know this word (any form, any part of speech)?
    pub fn knows(&self, w: &str) -> bool {
        self.verbs.contains_key(w)
            || self.nouns.contains_key(w)
            || self.adjs.contains(w)
            || self.advs.contains(w)
    }

    pub fn new(lex: &Lexicon) -> English {
        let mut verbs: HashMap<String, Vec<(String, Vec<String>, VForm)>> = HashMap::new();
        for key in lex.keys(VERB) {
            let words: Vec<&str> = key.split(' ').collect();
            if words.len() > 3 || words[0] == "be" && words.len() == 1 {
                continue;
            }
            // "go into", "come to the aid of": the preposition belongs to the
            // phrase that follows, unless the table pairs them on purpose
            // ("listen to" + genitive).
            if words.len() > 1
                && PREPS.contains(&words[1])
                && lex
                    .lookup(key, VERB)
                    .is_some_and(|c| c.source != "e2g table" && c.source != "glossary (frame)")
            {
                continue;
            }
            let head = words[0];
            let tail: Vec<String> = words[1..].iter().map(|s| s.to_string()).collect();
            let forms = [
                (head.to_string(), VForm::Base),
                (en::third_singular(head), VForm::Third),
                (en::past(head), VForm::Past),
                (en::past_participle(head), VForm::PastPart),
                (en::present_participle(head), VForm::Ing),
            ];
            for (f, vf) in forms {
                let v = verbs.entry(f).or_default();
                if !v.iter().any(|(k, _, x)| k == key && *x == vf) {
                    v.push((key.to_string(), tail.clone(), vf));
                }
            }
        }
        let mut nouns: HashMap<String, Vec<(String, Vec<String>, bool)>> = HashMap::new();
        let noun_keys: HashSet<&str> = lex.keys(NOUN).collect();
        for key in lex.keys(NOUN) {
            if key.split(' ').count() > 3 {
                continue;
            }
            // "gods" as its own key hides the plural of "god".
            if key
                .strip_suffix('s')
                .is_some_and(|stem| noun_keys.contains(stem))
            {
                continue;
            }
            for (form, plural) in [(key.to_string(), false), (plural_of(key), true)] {
                let words: Vec<&str> = form.split(' ').collect();
                let tail = words[1..].iter().map(|s| s.to_string()).collect();
                nouns.entry(words[0].to_string()).or_default().push((
                    key.to_string(),
                    tail,
                    plural,
                ));
            }
        }
        // Longest keys first, so "old man" wins over "old"; then an irregular
        // past ("saw", "found", "left") before a verb of the same spelling,
        // unless the curated table names that verb.
        for v in verbs.values_mut() {
            let pasts: Vec<String> = v
                .iter()
                .filter(|(_, _, f)| matches!(f, VForm::Past | VForm::PastPart))
                .map(|(k, _, _)| k.split(' ').next().unwrap_or("").to_string())
                .collect();
            v.sort_by_key(|(k, t, f)| {
                let head = k.split(' ').next().unwrap_or("");
                let demote = pasts.iter().any(|p| p != head)
                    && *f == VForm::Base
                    && lex.lookup(k, VERB).is_none_or(|c| c.source != "e2g table");
                (std::cmp::Reverse(t.len()), demote)
            });
        }
        for v in nouns.values_mut() {
            v.sort_by_key(|(_, t, _)| std::cmp::Reverse(t.len()));
        }
        English {
            verbs,
            nouns,
            adjs: lex
                .keys(ADJ)
                .filter(|k| !k.contains(' '))
                .map(String::from)
                .collect(),
            advs: lex
                .keys(ADV)
                .filter(|k| !k.contains(' '))
                .map(String::from)
                .collect(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Tok {
    /// Lowercase text, or the punctuation mark.
    pub w: String,
    /// As written (for names).
    pub orig: String,
}

const CONTRACTIONS: &[(&str, &str)] = &[
    ("don't", "do not"),
    ("doesn't", "does not"),
    ("didn't", "did not"),
    ("won't", "will not"),
    ("can't", "can not"),
    ("cannot", "can not"),
    ("isn't", "is not"),
    ("aren't", "are not"),
    ("wasn't", "was not"),
    ("weren't", "were not"),
    ("haven't", "have not"),
    ("hasn't", "has not"),
    ("let's", "let us"),
    ("i'm", "i am"),
    ("you're", "you are"),
    ("we're", "we are"),
    ("they're", "they are"),
];

pub fn tokenize(text: &str) -> Vec<Tok> {
    let text = text.replace(['’', '‘'], "'");
    let mut out = Vec::new();
    for raw in text.split_whitespace() {
        let mut word = raw.to_string();
        let mut trailing = Vec::new();
        while let Some(c) = word.chars().last().filter(|c| ",.!?;:".contains(*c)) {
            trailing.push(c.to_string());
            word.pop();
        }
        let lower = word.to_lowercase();
        if let Some((_, full)) = CONTRACTIONS.iter().find(|(c, _)| *c == lower) {
            for (k, w) in full.split(' ').enumerate() {
                let orig = if k == 0 && word.starts_with(char::is_uppercase) {
                    let mut c = w.chars();
                    c.next()
                        .map(|f| f.to_uppercase().chain(c).collect())
                        .unwrap_or_default()
                } else {
                    w.to_string()
                };
                out.push(Tok {
                    w: w.to_string(),
                    orig,
                });
            }
        } else if let Some(stem) = word.strip_suffix("'s") {
            out.push(Tok {
                w: stem.to_lowercase(),
                orig: stem.to_string(),
            });
            out.push(Tok {
                w: "'s".into(),
                orig: "'s".into(),
            });
        } else if let Some(stem) = word.strip_suffix("s'") {
            out.push(Tok {
                w: format!("{}s", stem.to_lowercase()),
                orig: format!("{stem}s"),
            });
            out.push(Tok {
                w: "'s".into(),
                orig: "'s".into(),
            });
        } else if !word.is_empty() {
            out.push(Tok {
                w: lower,
                orig: word,
            });
        }
        for t in trailing.into_iter().rev() {
            out.push(Tok {
                w: t.clone(),
                orig: t,
            });
        }
    }
    out
}

const AUX: &[&str] = &[
    "am", "is", "are", "was", "were", "be", "been", "being", "do", "does", "did", "will", "shall",
    "would", "can", "could", "must", "have", "has", "had",
];
/// Verbs whose simple past is a Greek imperfect (an aorist would mean
/// "began to …": ἦρξε "became ruler").
const STATES: &[&str] = &[
    "be",
    "have",
    "rule",
    "want",
    "wish",
    "love",
    "hate",
    "fear",
    "know",
    "believe",
    "hope",
    "live",
    "dwell",
    "be afraid",
    "be able",
    "need",
];
const BE: &[&str] = &["am", "is", "are", "was", "were", "be", "been", "being"];
const SUBORDINATORS: &[&str] = &[
    "because", "when", "if", "while", "although", "since", "until", "whenever",
];
const WH: &[&str] = &[
    "who", "whom", "what", "which", "where", "when", "why", "how", "whose",
];
/// Prepositions, longest first.
pub const PREPS: &[&str] = &[
    "on account of",
    "in front of",
    "because of",
    "out of",
    "away from",
    "instead of",
    "in",
    "into",
    "on",
    "onto",
    "to",
    "towards",
    "toward",
    "from",
    "with",
    "without",
    "by",
    "for",
    "about",
    "through",
    "after",
    "before",
    "under",
    "over",
    "near",
    "against",
    "around",
    "across",
    "along",
    "among",
    "between",
    "beside",
    "behind",
    "during",
    "at",
    "upon",
    "within",
];
/// Verbs whose "to"-phrase is a dative indirect object.
const DATIVE_TO: &[&str] = &[
    "give",
    "offer",
    "show",
    "say",
    "tell",
    "speak",
    "bring",
    "promise",
    "sacrifice",
    "write",
];
/// Verbs that take two objects (give him the book).
const DOUBLE_OBJECT: &[&str] = &[
    "give", "offer", "show", "tell", "bring", "send", "teach", "promise",
];

fn pronoun(w: &str) -> Option<(u8, bool, u8)> {
    Some(match w {
        "i" | "me" | "myself" => (1, false, b'm'),
        "we" | "us" | "ourselves" => (1, true, b'm'),
        "you" | "yourself" => (2, false, b'm'),
        "yourselves" => (2, true, b'm'),
        "he" | "him" | "himself" => (3, false, b'm'),
        "she" | "her" | "herself" => (3, false, b'f'),
        "it" | "itself" => (3, false, b'n'),
        "they" | "them" | "themselves" => (3, true, b'm'),
        _ => return None,
    })
}

fn possessive(w: &str) -> Option<(u8, bool)> {
    Some(match w {
        "my" => (1, false),
        "our" => (1, true),
        "your" => (2, false),
        "his" | "her" | "its" => (3, false),
        "their" => (3, true),
        _ => return None,
    })
}

pub struct Parser<'a> {
    toks: Vec<Tok>,
    i: usize,
    e: &'a English,
}

/// A parsed sentence: the main clause (with its coordinated and
/// subordinate clauses inside) and the final punctuation.
#[derive(Clone, Debug, PartialEq)]
pub struct Sentence {
    pub main: Clause,
    pub end: char,
}

struct Vg {
    verb: String,
    tense: Tense,
    passive: bool,
    negated: bool,
    modal: Option<Modal>,
    form: Option<VForm>,
}

impl<'a> Parser<'a> {
    pub fn new(e: &'a English, toks: Vec<Tok>) -> Self {
        Parser { toks, i: 0, e }
    }

    fn at(&self, k: usize) -> &str {
        self.toks.get(self.i + k).map_or("", |t| t.w.as_str())
    }

    fn cur(&self) -> &str {
        self.at(0)
    }

    fn eat(&mut self, w: &str) -> bool {
        if self.cur() == w {
            self.i += 1;
            true
        } else {
            false
        }
    }

    fn done(&self) -> bool {
        self.i >= self.toks.len() || matches!(self.cur(), "." | "!" | "?")
    }

    /// A verb form at position k (with its key's remaining words).
    fn verb_at(&self, k: usize) -> Option<(String, usize, VForm)> {
        let w = self.at(k);
        let cands = self.e.verbs.get(w)?;
        for (key, tail, vf) in cands {
            if tail
                .iter()
                .enumerate()
                .all(|(j, t)| self.at(k + 1 + j) == t)
            {
                return Some((key.clone(), 1 + tail.len(), *vf));
            }
        }
        None
    }

    fn noun_at(&self, k: usize) -> Option<(String, usize, bool)> {
        let w = self.at(k);
        let cands = self.e.nouns.get(w)?;
        for (key, tail, pl) in cands {
            if tail
                .iter()
                .enumerate()
                .all(|(j, t)| self.at(k + 1 + j) == t)
            {
                return Some((key.clone(), 1 + tail.len(), *pl));
            }
        }
        None
    }

    fn is_adj(&self, w: &str) -> bool {
        self.e.adjs.contains(w)
    }

    fn is_adv(&self, w: &str) -> bool {
        self.e.advs.contains(w)
            || (w.len() > 4 && w.ends_with("ly") && !self.e.nouns.contains_key(w))
    }

    fn is_name(&self, k: usize) -> bool {
        let Some(t) = self.toks.get(self.i + k) else {
            return false;
        };
        let first = self.i + k == 0;
        t.orig.starts_with(char::is_uppercase)
            && t.w != "i"
            && (!first
                || (!self.e.nouns.contains_key(&t.w)
                    && !self.e.verbs.contains_key(&t.w)
                    && pronoun(&t.w).is_none()
                    && !AUX.contains(&t.w.as_str())
                    && !WH.contains(&t.w.as_str())
                    && !["the", "a", "an", "let", "do", "please"].contains(&t.w.as_str())
                    && possessive(&t.w).is_none()
                    && !SUBORDINATORS.contains(&t.w.as_str())
                    && !["this", "that", "these", "those", "all", "every"].contains(&t.w.as_str())))
    }

    fn prep_at(&self, k: usize) -> Option<(&'static str, usize)> {
        PREPS.iter().find_map(|p| {
            let words: Vec<&str> = p.split(' ').collect();
            words
                .iter()
                .enumerate()
                .all(|(j, w)| self.at(k + j) == *w)
                .then_some((*p, words.len()))
        })
    }

    /// Could a noun phrase start here?
    fn np_start(&self, k: usize) -> bool {
        let w = self.at(k);
        [
            "the", "a", "an", "this", "that", "these", "those", "all", "every", "each", "many",
        ]
        .contains(&w)
            || possessive(w).is_some()
            || pronoun(w).is_some()
            || self.noun_at(k).is_some()
            || self.is_adj(w)
            || self.is_name(k)
    }

    /// Does a finite verb (or auxiliary) start here?
    fn verb_start(&self, k: usize) -> bool {
        let w = self.at(k);
        AUX.contains(&w)
            || matches!(
                self.verb_at(k),
                Some((_, _, VForm::Third | VForm::Past | VForm::Base))
            )
    }

    // --- noun phrases ---------------------------------------------------

    pub fn np(&mut self, subject: bool) -> Option<Np> {
        let start = self.i;
        let mut np = Np::default();
        if self.eat("all") {
            np.all = true;
            np.plural = true;
        } else if self.cur() == "every" || self.cur() == "each" {
            self.i += 1;
            np.all = true;
        }
        let w = self.cur().to_string();
        match w.as_str() {
            "the" => {
                np.definite = true;
                self.i += 1;
            }
            "a" | "an" => self.i += 1,
            "this" | "these" if self.np_start(1) || self.noun_at(1).is_some() => {
                np.dem = Some(Dem::This);
                np.definite = true;
                np.plural = w == "these";
                self.i += 1;
            }
            "that" | "those" if self.noun_at(1).is_some() || self.is_adj(self.at(1)) => {
                np.dem = Some(Dem::That);
                np.definite = true;
                np.plural = w == "those";
                self.i += 1;
            }
            // A demonstrative standing alone: "This is my brother."
            "this" | "these" | "that" | "those" if subject || self.at(1) == "." => {
                np.dem = Some(if w == "this" || w == "these" {
                    Dem::This
                } else {
                    Dem::That
                });
                np.plural = w == "these" || w == "those";
                np.kind = NpKind::Empty;
                self.i += 1;
                return Some(np);
            }
            _ => {
                if let Some(p) = possessive(&w) {
                    // "her" is a pronoun unless a noun phrase follows.
                    if w != "her" || self.noun_at(1).is_some() || self.is_adj(self.at(1)) {
                        np.poss_pron = Some(p);
                        np.definite = true;
                        self.i += 1;
                    }
                }
            }
        }
        if np.poss_pron.is_none() && !np.definite && self.i == start {
            if let Some((person, plural, gender)) = pronoun(self.cur()) {
                self.i += 1;
                let mut p = Np::pronoun(person, plural, gender);
                self.np_tail(&mut p, subject);
                return Some(p);
            }
            if matches!(self.cur(), "who" | "whom" | "what") {
                np.kind = NpKind::Wh(self.cur().to_string());
                self.i += 1;
                return Some(np);
            }
        }
        // Adjectives and the head noun.
        loop {
            if let Some((key, n, pl)) = self.noun_at(0) {
                // A noun followed by another noun is a modifier we skip
                // ("law court" is one key; otherwise take the last noun).
                let next_noun =
                    self.noun_at(n).is_some() && !self.verb_start(n) && !self.is_adj(self.at(n));
                if !next_noun || self.is_name(n) {
                    self.i += n;
                    np.kind = NpKind::Noun(key);
                    np.plural |= pl;
                    break;
                }
            }
            if self.is_name(0) {
                let orig = self.toks[self.i].orig.clone();
                self.i += 1;
                // "Athenians": a people, from the adjective "Athenian".
                let stem = orig.to_lowercase();
                if let Some(s) = stem.strip_suffix('s').filter(|s| self.is_adj(s)) {
                    np.kind = NpKind::Adj(s.to_string());
                    np.plural = true;
                } else if self.is_adj(&stem) {
                    np.kind = NpKind::Adj(stem);
                } else {
                    np.kind = NpKind::Name(orig);
                }
                break;
            }
            let w = self.cur().to_string();
            if self.is_adj(&w) && !self.verb_start(0) || w == "many" {
                self.i += 1;
                np.adjs.push(w);
                continue;
            }
            break;
        }
        if np.kind == NpKind::Empty {
            if let Some(a) = np.adjs.pop() {
                // "the good", "the wise": an adjective used as a noun.
                np.kind = NpKind::Adj(a);
            } else {
                self.i = start;
                return None;
            }
        }
        // "the farmer's daughter"
        if self.cur() == "'s" {
            self.i += 1;
            let owner = np;
            let mut head = self.np(false)?;
            head.definite = true;
            head.possessor = Some(Box::new(owner));
            return Some(head);
        }
        self.np_tail(&mut np, subject);
        Some(np)
    }

    /// "of …", relative clauses and coordination after a head.
    fn np_tail(&mut self, np: &mut Np, subject: bool) {
        if self.cur() == "of" && self.np_start(1) {
            self.i += 1;
            if let Some(owner) = self.np(false) {
                np.possessor = Some(Box::new(owner));
            }
        }
        if matches!(self.cur(), "who" | "whom" | "which" | "that") && !np.is_pronoun() {
            let save = self.i;
            self.i += 1;
            if let Some(rel) = self.relative() {
                np.relative = Some(Box::new(rel));
            } else {
                self.i = save;
            }
        }
        if matches!(self.cur(), "and" | "or") && self.np_start(1) {
            let save = self.i;
            self.i += 1;
            if let Some(other) = self.np(subject) {
                // In object position, "and" + subject + verb is a new clause.
                if subject || !self.verb_start(0) {
                    // Each conjunct keeps its own number; agreement with the
                    // whole is plural (E4).
                    np.coord.push(other);
                    return;
                }
            }
            self.i = save;
        }
    }

    fn relative(&mut self) -> Option<Clause> {
        let mut c = Clause {
            kind: Kind::Relative,
            ..Default::default()
        };
        if self.np_start(0) && !self.verb_start(0) {
            // Object gap: "whom you saw".
            c.subject = Some(self.np(true)?);
            c.gap = Some(Gap::Object);
        } else {
            c.gap = Some(Gap::Subject);
            c.subject = Some(Np {
                kind: NpKind::Relative,
                ..Default::default()
            });
        }
        let vg = self.vg()?;
        self.apply(&mut c, vg);
        self.complements(&mut c, true);
        Some(c)
    }

    // --- verb groups ----------------------------------------------------

    fn vg(&mut self) -> Option<Vg> {
        let start = self.i;
        let mut vg = Vg {
            verb: String::new(),
            tense: Tense::Present,
            passive: false,
            negated: false,
            modal: None,
            form: None,
        };
        let mut aux_tense: Option<Tense> = None;
        let mut progressive = false;
        let mut perfect = false;
        let mut be: Option<Tense> = None;
        loop {
            let w = self.cur().to_string();
            match w.as_str() {
                "not" | "never" => {
                    vg.negated = true;
                    self.i += 1;
                }
                "will" | "shall" | "would" => {
                    aux_tense = Some(Tense::Future);
                    self.i += 1;
                }
                "can" | "could" => {
                    vg.modal = Some(Modal::Able);
                    aux_tense = Some(if w == "could" {
                        Tense::Past
                    } else {
                        Tense::Present
                    });
                    self.i += 1;
                }
                "must" => {
                    vg.modal = Some(Modal::Must);
                    self.i += 1;
                }
                "do" | "does" | "did" if self.next_is_verb(1) => {
                    aux_tense = Some(if w == "did" {
                        Tense::Past
                    } else {
                        Tense::Present
                    });
                    self.i += 1;
                }
                "have" | "has" | "had" if self.at(1) == "to" => {
                    vg.modal = Some(Modal::Must);
                    aux_tense = Some(if w == "had" {
                        Tense::Past
                    } else {
                        Tense::Present
                    });
                    self.i += 2;
                }
                "have" | "has" | "had"
                    if self.next_form(1, VForm::PastPart)
                        || self.at(1) == "been"
                        || (self.at(1) == "not" && self.next_form(2, VForm::PastPart)) =>
                {
                    perfect = true;
                    aux_tense = Some(if w == "had" {
                        Tense::Pluperfect
                    } else {
                        Tense::Perfect
                    });
                    self.i += 1;
                }
                "used" if self.at(1) == "to" => {
                    aux_tense = Some(Tense::Imperfect);
                    self.i += 2;
                }
                _ if BE.contains(&w.as_str()) => {
                    let t = match w.as_str() {
                        "was" | "were" => Tense::Past,
                        "been" => aux_tense.unwrap_or(Tense::Perfect),
                        "be" => aux_tense.unwrap_or(Tense::Present),
                        _ => Tense::Present,
                    };
                    self.i += 1;
                    if self.eat("not") {
                        vg.negated = true;
                    }
                    if self.cur() == "able" && self.at(1) == "to" {
                        vg.modal = Some(Modal::Able);
                        aux_tense = Some(t);
                        self.i += 2;
                        continue;
                    }
                    if self.cur() == "being" && self.next_form(1, VForm::PastPart) {
                        // "are being loosened": progressive passive.
                        self.i += 1;
                        vg.passive = true;
                        be = Some(if t == Tense::Past {
                            Tense::Imperfect
                        } else {
                            t
                        });
                        continue;
                    }
                    if self.cur() == "going" && self.at(1) == "to" {
                        aux_tense = Some(Tense::Future);
                        self.i += 2;
                        continue;
                    }
                    if let Some((_, _, VForm::Ing)) = self.verb_at(0) {
                        progressive = true;
                        be = Some(t);
                        continue;
                    }
                    if let Some((_, _, VForm::PastPart | VForm::Past)) = self.verb_at(0) {
                        if !self.is_adj(self.cur()) || self.at(1) == "by" {
                            vg.passive = true;
                            be = Some(t);
                            continue;
                        }
                    }
                    // The copula (or a "be …" verb such as "be afraid").
                    let phrase = format!("be {}", self.cur());
                    if self
                        .e
                        .verbs
                        .get("be")
                        .is_some_and(|v| v.iter().any(|(k, _, _)| *k == phrase))
                    {
                        self.i += 1;
                        vg.verb = phrase;
                    } else {
                        vg.verb = "be".into();
                    }
                    vg.tense = if perfect {
                        aux_tense.unwrap_or(Tense::Perfect)
                    } else {
                        aux_tense.filter(|a| *a == Tense::Future).unwrap_or(t)
                    };
                    if vg.tense == Tense::Past && vg.verb == "be" {
                        vg.tense = Tense::Imperfect;
                    }
                    return Some(vg);
                }
                _ => break,
            }
        }
        let (key, n, form) = match self.verb_at(0) {
            Some(v) => v,
            None => {
                self.i = start;
                return None;
            }
        };
        self.i += n;
        vg.verb = key;
        vg.form = Some(form);
        vg.tense = if progressive {
            match be {
                Some(Tense::Past) => Tense::Imperfect,
                _ => aux_tense.unwrap_or(Tense::Present),
            }
        } else if vg.passive {
            if perfect {
                aux_tense.unwrap_or(Tense::Perfect)
            } else {
                match (aux_tense, be) {
                    (Some(Tense::Future), _) => Tense::Future,
                    (_, Some(Tense::Past)) => Tense::Past,
                    (_, Some(t)) => t,
                    (Some(t), None) => t,
                    _ => Tense::Present,
                }
            }
        } else if let Some(t) = aux_tense {
            t
        } else {
            match form {
                VForm::Past => Tense::Past,
                VForm::PastPart => Tense::Past,
                _ => Tense::Present,
            }
        };
        // States have no punctual past: "ruled", "loved" are imperfect.
        if vg.tense == Tense::Past && !vg.passive && STATES.contains(&vg.verb.as_str()) {
            vg.tense = Tense::Imperfect;
        }
        Some(vg)
    }

    fn next_is_verb(&self, k: usize) -> bool {
        let k = if self.at(k) == "not" { k + 1 } else { k };
        matches!(self.verb_at(k), Some((_, _, VForm::Base))) || ["be", "have"].contains(&self.at(k))
    }

    fn next_form(&self, k: usize, f: VForm) -> bool {
        self.e
            .verbs
            .get(self.at(k))
            .is_some_and(|v| v.iter().any(|(_, _, x)| *x == f))
    }

    fn apply(&self, c: &mut Clause, vg: Vg) {
        c.verb = vg.verb;
        c.tense = vg.tense;
        c.passive = vg.passive;
        c.negated |= vg.negated;
        c.modal = vg.modal;
    }

    /// An infinitive after "to": "to see the city".
    fn infinitive(&mut self) -> Option<Clause> {
        let save = self.i;
        let neg = self.eat("not");
        let mut c = Clause {
            kind: Kind::Infinitive,
            negated: neg,
            ..Default::default()
        };
        if self.eat("be") {
            c.verb = "be".into();
        } else {
            match self.verb_at(0) {
                Some((key, n, VForm::Base)) => {
                    self.i += n;
                    c.verb = key;
                }
                _ => {
                    self.i = save;
                    return None;
                }
            }
        }
        self.complements(&mut c, false);
        Some(c)
    }

    // --- complements ----------------------------------------------------

    fn complements(&mut self, c: &mut Clause, stop_at_verb: bool) {
        let copula = c.verb == "be";
        while !self.done() {
            let w = self.cur().to_string();
            if stop_at_verb && self.verb_start(0) && !self.np_start(0) {
                break;
            }
            if w == "," {
                // A following subordinate or coordinated clause.
                if SUBORDINATORS.contains(&self.at(1))
                    || ["and", "but"].contains(&self.at(1))
                    || self.at(1) == "so"
                {
                    self.i += 1;
                    continue;
                }
                break;
            }
            if (w == "and" || w == "but" || w == "or") && !stop_at_verb {
                if copula && self.is_adj(self.at(1)) && !c.pred_adjs.is_empty() {
                    self.i += 1;
                    continue;
                }
                let save = self.i;
                self.i += 1;
                if let Some(mut other) = self.clause_after_conj(c) {
                    other.kind = c.kind;
                    c.coord.push((w, other));
                    continue;
                }
                self.i = save;
                break;
            }
            if ["in", "so"].contains(&w.as_str()) && self.at(1) == "order" && self.at(2) == "to"
                || w == "so" && self.at(1) == "as" && self.at(2) == "to"
            {
                self.i += 3;
                if let Some(mut inf) = self.infinitive() {
                    inf.kind = Kind::Purpose;
                    c.subs.push((inf, false));
                    continue;
                }
                break;
            }
            if w == "so" && self.at(1) == "that" {
                self.i += 2;
                if let Some(mut s) = self.statement() {
                    s.kind = Kind::Purpose;
                    c.subs.push((s, false));
                }
                continue;
            }
            if SUBORDINATORS.contains(&w.as_str()) && !stop_at_verb {
                self.i += 1;
                if let Some(mut s) = self.statement() {
                    s.kind = Kind::Subordinate;
                    s.sub = Some(w);
                    c.subs.push((s, false));
                }
                continue;
            }
            if w == "to"
                && (self.verb_at(1).is_some_and(|(_, _, f)| f == VForm::Base)
                    || self.at(1) == "be"
                    || self.at(1) == "not")
                && !self.np_start(1)
            {
                self.i += 1;
                if let Some(inf) = self.infinitive() {
                    c.complement = Some(Box::new(inf));
                    continue;
                }
                break;
            }
            if w == "to"
                && self.verb_at(1).is_some_and(|(_, _, f)| f == VForm::Base)
                && self.complement_verb(&c.verb)
            {
                self.i += 1;
                if let Some(inf) = self.infinitive() {
                    c.complement = Some(Box::new(inf));
                    continue;
                }
            }
            // "come out of the house": the particle and "of" make "out of".
            if self.cur() == "of" && c.verb.ends_with(" out") {
                self.i += 1;
                if let Some(np) = self.np(false) {
                    c.preps.push(Pp {
                        prep: "out of".into(),
                        np,
                    });
                }
                continue;
            }
            if let Some((p, n)) = self.prep_at(0) {
                // "the farmer's house" etc. are noun phrases, not prepositions.
                self.i += n;
                let Some(np) = self.np(false) else {
                    // An adverb with no object ("the enemy were near"), or a
                    // stranded preposition ("the house which he went to").
                    if self.e.advs.contains(p) {
                        c.adverbs.push(p.to_string());
                    }
                    continue;
                };
                if p == "by" && c.passive {
                    c.agent = Some(np);
                } else if p == "to" && DATIVE_TO.contains(&c.verb.as_str()) && c.indirect.is_none()
                {
                    c.indirect = Some(np);
                } else {
                    c.preps.push(Pp {
                        prep: p.to_string(),
                        np,
                    });
                }
                continue;
            }
            if self.is_adv(&w) && !self.np_start(0)
                || ["here", "there", "now", "today", "home"].contains(&w.as_str())
                    && !self.noun_at(1).is_some()
            {
                c.adverbs.push(w);
                self.i += 1;
                continue;
            }
            if copula && self.is_adj(&w) && self.noun_at(1).is_none() {
                c.pred_adjs.push(w);
                self.i += 1;
                continue;
            }
            if self.np_start(0) {
                let Some(np) = self.np(false) else { break };
                if copula {
                    if c.pred_np.is_none() {
                        c.pred_np = Some(np);
                    }
                } else if c.objects.len() == 1
                    && c.indirect.is_none()
                    && DOUBLE_OBJECT.contains(&c.verb.as_str())
                {
                    // "give him the book": the first object is the indirect one.
                    let first = c.objects.remove(0);
                    c.indirect = Some(first);
                    c.objects.push(np);
                } else {
                    c.objects.push(np);
                }
                continue;
            }
            // Unknown word: keep it as an object so it is not lost.
            let orig = self.toks[self.i].orig.clone();
            self.i += 1;
            c.objects.push(Np {
                kind: NpKind::Name(format!("[{orig}]")),
                ..Default::default()
            });
        }
    }

    fn complement_verb(&self, v: &str) -> bool {
        [
            "want",
            "wish",
            "order",
            "command",
            "learn",
            "begin",
            "try",
            "decide",
            "persuade",
            "be able",
            "hurry",
            "teach",
            "allow",
            "fear",
            "be afraid",
            "intend",
            "hope",
            "plan",
            "seem",
        ]
        .contains(&v)
    }

    /// After "and"/"but": a full clause, or a verb phrase sharing the subject.
    fn clause_after_conj(&mut self, main: &Clause) -> Option<Clause> {
        let save = self.i;
        if self.np_start(0) {
            let subj = self.np(true);
            if subj.is_some() && self.verb_start(0) {
                let vg = self.vg()?;
                let mut c = Clause {
                    subject: subj,
                    ..Default::default()
                };
                self.apply(&mut c, vg);
                self.complements(&mut c, false);
                return Some(c);
            }
            self.i = save;
        }
        if self.verb_start(0) && !self.np_start(0)
            || matches!(self.cur(), "not" | "did" | "do" | "does")
        {
            let vg = self.vg()?;
            let mut c = Clause {
                subject: main.subject.clone(),
                ..Default::default()
            };
            self.apply(&mut c, vg);
            self.complements(&mut c, false);
            return Some(c);
        }
        self.i = save;
        None
    }

    /// Subject + verb group + complements.
    fn statement(&mut self) -> Option<Clause> {
        let mut c = Clause::default();
        if self.np_start(0) {
            c.subject = self.np(true);
        } else if WH.contains(&self.cur()) && matches!(self.cur(), "who" | "what") {
            c.subject = Some(Np {
                kind: NpKind::Wh(self.cur().to_string()),
                ..Default::default()
            });
            self.i += 1;
        }
        let vg = self.vg()?;
        self.apply(&mut c, vg);
        self.complements(&mut c, false);
        Some(c)
    }
}

/// Parse one English sentence.
pub fn parse(e: &English, text: &str) -> Result<Sentence, String> {
    let mut toks = tokenize(text);
    let end = match toks.last().map(|t| t.w.as_str()) {
        Some("?") => '?',
        Some("!") => '!',
        _ => '.',
    };
    if !matches!(toks.last().map(|t| t.w.as_str()), Some("." | "!" | "?")) {
        toks.push(Tok {
            w: ".".into(),
            orig: ".".into(),
        });
    }
    // A trailing vocative: ", slave!" / ", citizens."
    let mut vocative = None;
    if let Some(comma) = toks.iter().rposition(|t| t.w == ",") {
        let tail = Parser::new(e, toks[comma + 1..toks.len() - 1].to_vec());
        let mut p = tail;
        if p.toks
            .first()
            .is_some_and(|t| !["the", "a", "an"].contains(&t.w.as_str()) && pronoun(&t.w).is_none())
        {
            if let Some(np) = p.np(false) {
                if p.i == p.toks.len()
                    && !p.toks.iter().any(|t| AUX.contains(&t.w.as_str()))
                    && matches!(np.kind, NpKind::Noun(_) | NpKind::Name(_))
                    && p.toks.len() <= 3
                {
                    vocative = Some(np);
                    toks.drain(comma..toks.len() - 1);
                }
            }
        }
    }
    // A leading vocative: "Boy, …" / "Citizens, …"
    if vocative.is_none() {
        if let Some(comma) = toks.iter().position(|t| t.w == ",").filter(|&c| c <= 2) {
            let mut p = Parser::new(e, toks[..comma].to_vec());
            if let Some(np) = p.np(false) {
                if p.i == p.toks.len()
                    && !np.definite
                    && matches!(np.kind, NpKind::Noun(_) | NpKind::Name(_))
                {
                    vocative = Some(np);
                    toks.drain(..=comma);
                }
            }
        }
    }

    let mut p = Parser::new(e, toks);
    let mut main = sentence_clause(&mut p, end)?;
    main.vocative = vocative;
    Ok(Sentence { main, end })
}

fn sentence_clause(p: &mut Parser, end: char) -> Result<Clause, String> {
    // A fronted prepositional phrase: "After the battle(,) the general …",
    // "Because of the storm …". If that reading fails, try the others.
    if let Some((prep, n)) = p.prep_at(0) {
        let start = p.i;
        p.i += n;
        if let Some(np) = p.np(false) {
            p.eat(",");
            if let Ok(mut main) = sentence_clause(p, end) {
                main.preps.insert(
                    0,
                    Pp {
                        prep: prep.to_string(),
                        np,
                    },
                );
                return Ok(main);
            }
        }
        p.i = start;
    }
    // Subordinate clause first: "When the farmer saw the wolf, he fled."
    let w = p.cur().to_string();
    if SUBORDINATORS.contains(&w.as_str()) && !(w == "when" && end == '?') {
        p.i += 1;
        let mut sub = p.statement().ok_or("cannot read the subordinate clause")?;
        sub.kind = Kind::Subordinate;
        sub.sub = Some(w);
        p.eat(",");
        let mut main = sentence_clause(p, end)?;
        main.subs.insert(0, (sub, true));
        return Ok(main);
    }
    if p.cur() == "please" {
        p.i += 1;
    }
    // "Let us …"
    if p.cur() == "let" && p.at(1) == "us" {
        p.i += 2;
        let neg = p.eat("not");
        let vg = p.vg().ok_or("cannot read the verb after 'let us'")?;
        let mut c = Clause {
            kind: Kind::Hortatory,
            subject: Some(Np::pronoun(1, true, b'm')),
            ..Default::default()
        };
        p.apply(&mut c, vg);
        c.negated |= neg;
        c.tense = Tense::Present;
        p.complements(&mut c, false);
        return Ok(c);
    }
    // "Do not …" (prohibition) / imperative
    if (p.cur() == "do" && p.at(1) == "not" && p.verb_at(2).is_some_and(|v| v.2 == VForm::Base))
        || p.cur() == "never" && p.verb_at(1).is_some()
    {
        p.i += if p.cur() == "do" { 2 } else { 1 };
        let vg = p.vg().ok_or("cannot read the verb")?;
        let mut c = Clause {
            kind: Kind::Prohibition,
            negated: true,
            ..Default::default()
        };
        p.apply(&mut c, vg);
        c.negated = true;
        c.tense = Tense::Present;
        p.complements(&mut c, false);
        return Ok(c);
    }
    if !p.np_start(0)
        || (p.verb_at(0).is_some_and(|v| v.2 == VForm::Base)
            && !["the", "a", "an"].contains(&p.cur())
            && pronoun(p.cur()).is_none()
            && !p.is_name(0))
    {
        if p.verb_at(0).is_some_and(|v| v.2 == VForm::Base)
            && !AUX.contains(&p.cur())
            && !WH.contains(&p.cur())
        {
            let vg = p.vg().ok_or("cannot read the verb")?;
            let mut c = Clause {
                kind: Kind::Command,
                ..Default::default()
            };
            p.apply(&mut c, vg);
            c.tense = Tense::Present;
            p.complements(&mut c, false);
            return Ok(c);
        }
        if p.cur() == "be" {
            p.i += 1;
            let mut c = Clause {
                kind: Kind::Command,
                verb: "be".into(),
                ..Default::default()
            };
            p.complements(&mut c, false);
            return Ok(c);
        }
    }
    // Questions: put the words back into statement order.
    if end == '?' {
        let mut wh = None;
        if WH.contains(&p.cur()) {
            wh = Some(p.cur().to_string());
            p.i += 1;
        }
        let rest: Vec<Tok> = p.toks[p.i..].to_vec();
        let mut q = Parser::new(p.e, rest);
        if AUX.contains(&q.cur()) && (q.np_start(1) || q.at(1) == "not" && q.np_start(2)) {
            let aux = q.toks[0].clone();
            q.i = 1;
            let neg = q.eat("not");
            let subj_start = q.i;
            if q.np(true).is_some() {
                let subj_end = q.i;
                let mut toks: Vec<Tok> = q.toks[subj_start..subj_end].to_vec();
                toks.push(aux);
                if neg {
                    toks.push(Tok {
                        w: "not".into(),
                        orig: "not".into(),
                    });
                }
                toks.extend(q.toks[subj_end..].iter().cloned());
                let mut r = Parser::new(p.e, toks);
                let mut c = r.statement().ok_or("cannot read the question")?;
                c.kind = Kind::Question;
                if let Some(w) = wh {
                    if matches!(w.as_str(), "who" | "whom" | "what" | "which") {
                        c.gap = Some(Gap::Object);
                    }
                    c.wh = Some(w);
                }
                return Ok(c);
            }
        }
        // "Who wrote the letter?": the question word is the subject.
        let mut c = Clause {
            kind: Kind::Question,
            ..Default::default()
        };
        if let Some(w) = &wh {
            if matches!(w.as_str(), "who" | "what") {
                c.subject = Some(Np {
                    kind: NpKind::Wh(w.clone()),
                    ..Default::default()
                });
            }
        } else {
            c.subject = q.np(true);
        }
        let vg = q.vg().ok_or("cannot read the question")?;
        q.apply(&mut c, vg);
        q.complements(&mut c, false);
        if let Some(w) = wh {
            if c.subject.is_none() {
                c.wh = Some(w);
            }
        }
        return Ok(c);
    }
    let c = p.statement().ok_or_else(|| unreadable(p.e, &p.toks))?;
    Ok(c)
}

/// English words the parser reads without the lexicon.
const FUNCTION_WORDS: &[&str] = &[
    "a",
    "an",
    "the",
    "this",
    "that",
    "these",
    "those",
    "my",
    "your",
    "his",
    "her",
    "its",
    "our",
    "their",
    "i",
    "you",
    "he",
    "she",
    "it",
    "we",
    "they",
    "me",
    "him",
    "us",
    "them",
    "myself",
    "yourself",
    "himself",
    "herself",
    "itself",
    "ourselves",
    "themselves",
    "who",
    "whom",
    "whose",
    "what",
    "which",
    "where",
    "when",
    "why",
    "how",
    "not",
    "no",
    "and",
    "or",
    "but",
    "if",
    "because",
    "while",
    "so",
    "to",
    "of",
    "in",
    "on",
    "at",
    "by",
    "with",
    "from",
    "into",
    "for",
    "about",
    "against",
    "through",
    "after",
    "before",
    "under",
    "over",
    "out",
    "up",
    "down",
    "do",
    "does",
    "did",
    "have",
    "has",
    "had",
    "will",
    "would",
    "shall",
    "should",
    "can",
    "could",
    "may",
    "might",
    "must",
    "am",
    "is",
    "are",
    "was",
    "were",
    "be",
    "been",
    "being",
    "all",
    "some",
    "many",
    "much",
    "every",
    "each",
    "very",
    "also",
    "there",
    "here",
    "o",
];

/// Why a sentence could not be read: the words Epos does not know, or
/// that it has no verb.
fn unreadable(e: &English, toks: &[Tok]) -> String {
    let unknown: Vec<&str> = toks
        .iter()
        .filter(|t| t.w.chars().all(char::is_alphabetic) && !t.orig.starts_with(char::is_uppercase))
        .filter(|t| !FUNCTION_WORDS.contains(&t.w.as_str()) && !e.knows(&t.w))
        .map(|t| t.orig.as_str())
        .collect();
    if !unknown.is_empty() {
        let list = unknown
            .iter()
            .map(|w| format!("'{w}'"))
            .collect::<Vec<_>>()
            .join(", ");
        let s = if unknown.len() > 1 { "s" } else { "" };
        return format!(
            "Epos does not know the English word{s} {list} yet. Try another word for it."
        );
    }
    let text = toks
        .iter()
        .map(|t| t.orig.as_str())
        .filter(|w| !matches!(*w, "." | "!" | "?"))
        .collect::<Vec<_>>()
        .join(" ");
    format!("Epos composes whole sentences, and could not find the verb in '{text}'. Try a sentence such as 'The mother is here.'")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens() {
        let t: Vec<String> = tokenize("The farmer's ox doesn't run, boy!")
            .into_iter()
            .map(|t| t.w)
            .collect();
        assert_eq!(
            t,
            ["the", "farmer", "'s", "ox", "does", "not", "run", ",", "boy", "!"]
        );
    }

    #[test]
    fn plurals() {
        assert_eq!(plural_of("child"), "children");
        assert_eq!(plural_of("old man"), "old men");
        assert_eq!(plural_of("wolf"), "wolves");
    }
}
