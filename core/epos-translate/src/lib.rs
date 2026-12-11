//! Greek → English by rule (PLAN §9.1, L4–L5): the parsed sentence is
//! walked from its predicate down. Each clause is realised as English
//! subject–verb–object order, with the subject from the nominative (or the
//! verb's ending), negation from οὐ/μή, objects and predicate nouns after
//! the verb, prepositions chosen by the case they govern, articles as
//! "the", oblique cases as "of"/"to", participles and infinitives as
//! English non-finite phrases, and sentence particles (γάρ, δέ, οὖν) as
//! connectives. Every decision is recorded as a step in a rule trace.

pub mod translit;
pub mod validate;

use epos_meaning::glossary::first_gloss;
use epos_meaning::realize::{case_phrase, pronoun, proper};
use epos_meaning::{english as en, realize_with, Glossary, Options, Sense, Source};
use epos_morph::tag::*;
use epos_syntax::{Pipeline, Word};
use std::cell::RefCell;

/// One rule application, for the "Why?" panel.
#[derive(Clone, Debug)]
pub struct Step {
    pub rule: &'static str,
    /// 1-based indices of the Greek words involved.
    pub words: Vec<usize>,
    pub note: String,
}

pub struct Translation {
    pub greek: Vec<String>,
    pub words: Vec<Word>,
    pub english: String,
    pub trace: Vec<Step>,
}

pub struct Translator {
    pub pipeline: Pipeline,
    pub glossary: Glossary,
}

impl Translator {
    /// The content words of a translated sentence (nouns, verbs and
    /// adjectives other than εἰμί) with their senses, for Tier 3 validation.
    pub fn content_words(&self, t: &Translation) -> Vec<validate::Content> {
        t.words
            .iter()
            .filter(|w| {
                matches!(w.tag.get(POS), b'n' | b'v' | b'a')
                    && w.lemma != "εἰμί"
                    && !validate::PRONOMINAL.contains(&w.lemma.as_str())
            })
            .filter_map(|w| {
                let s = self.glossary.lookup(&w.lemma)?;
                let mut senses = vec![s.gloss];
                senses.extend(s.alternatives);
                Some(validate::Content {
                    lemma: w.lemma.clone(),
                    senses,
                })
            })
            .collect()
    }

    pub fn load() -> std::io::Result<Translator> {
        let pipeline = Pipeline::load()?;
        let mut glossary = Glossary::load(&epos_meaning::glossary::default_dir())?;
        let an = &pipeline.analyzer;
        glossary.add_wiktionary(
            (0..an.lexeme_count() as u32)
                .map(|i| an.lexeme(i))
                .map(|l| (l.lemma(), l.gloss())),
        );
        Ok(Translator { pipeline, glossary })
    }

    pub fn translate(&self, text: &str) -> Vec<Translation> {
        Pipeline::sentences(text)
            .into_iter()
            .map(|forms| {
                let words = self.pipeline.analyse(&forms);
                let (english, trace) = self.realise(&words);
                Translation {
                    greek: forms,
                    words,
                    english,
                    trace,
                }
            })
            .collect()
    }

    pub fn realise(&self, words: &[Word]) -> (String, Vec<Step>) {
        let cx = Cx::new(self, words);
        let mut parts = Vec::new();
        let roots: Vec<usize> = cx.children[0].clone();
        for r in roots {
            if cx.is_punct(r) {
                continue;
            }
            let s = cx.node(r, Role::Core);
            if !s.is_empty() {
                parts.push(s);
            }
        }
        // Running text takes one reading where word-by-word glosses list
        // the options (the trace and the word inspector keep them).
        let joined = parts
            .join("; ")
            .replace("he/she/it", "he")
            .replace("him/her/it", "him")
            .replace("to/for ", "to ");
        let mut english = tidy(&joined);
        let question = words.last().is_some_and(|w| w.form == ";");
        if !english.is_empty() {
            english.push(if question { '?' } else { '.' });
        }
        (english, cx.trace.into_inner())
    }
}

/// How a noun phrase enters its clause: as subject/object/predicate
/// (no case word) or obliquely (genitive "of", dative "to/for").
#[derive(Clone, Copy, PartialEq, Debug)]
enum Role {
    Core,
    Oblique,
}

struct Cx<'a> {
    words: &'a [Word],
    /// children[i] for node i (0 = root), in sentence order.
    children: Vec<Vec<usize>>,
    /// The sentence ends with a question mark.
    question: bool,
    senses: Vec<Option<Sense>>,
    trace: RefCell<Vec<Step>>,
}

/// The first vowel of a word carries an acute (τίνα, not τινά).
fn first_vowel_acute(form: &str) -> bool {
    use unicode_normalization::UnicodeNormalization;
    let mut seen_vowel = false;
    for c in form.nfd() {
        if "αεηιουωΑΕΗΙΟΥΩ".contains(c) {
            if seen_vowel {
                return false;
            }
            seen_vowel = true;
        } else if seen_vowel && c == '\u{301}' {
            return true;
        }
    }
    false
}

/// Interrogative adverbs that open a question.
const WH_ADVERBS: &[&str] = &["ποῦ", "πῶς", "πότε", "πόθεν", "ποῖ", "πῇ", "πόσος", "ποῖος"];

fn base_rel(rel: &str) -> &str {
    rel.split('_').next().unwrap_or(rel)
}

fn capitalise(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}

/// Collapse spaces and stray punctuation.
fn tidy(s: &str) -> String {
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    let s = s.replace(" ,", ",").replace(",,", ",").replace("; ;", ";");
    capitalise(s.trim_matches(|c: char| c == ',' || c == ';' || c.is_whitespace()))
}

impl<'a> Cx<'a> {
    fn new(tr: &'a Translator, words: &'a [Word]) -> Self {
        let n = words.len();
        let mut children = vec![Vec::new(); n + 1];
        for (i, w) in words.iter().enumerate() {
            let h = if w.head > n { 0 } else { w.head };
            children[h].push(i + 1);
        }
        let senses = words
            .iter()
            .map(|w| {
                // A lowercase word is not the god or person of a capitalised
                // lemma (θανάτου: death, not Thanatos).
                let lower_form = w.form.starts_with(char::is_lowercase);
                let lowered: String = w.lemma.chars().flat_map(char::to_lowercase).collect();
                (lower_form && lowered != w.lemma)
                    .then(|| tr.glossary.lookup(&lowered))
                    .flatten()
                    .or_else(|| tr.glossary.lookup(&w.lemma))
                    .or_else(|| {
                        // A spelling variant of a glossed lemma (πάϊς ~ παῖς).
                        let f = epos_morph::greek::fold(&w.lemma);
                        tr.glossary
                            .by_folded(&f)
                            .iter()
                            .find_map(|l| tr.glossary.lookup(l))
                    })
                    .or_else(|| epos_meaning::derive::compose(&tr.glossary, &w.lemma))
            })
            .collect();
        Cx {
            words,
            children,
            senses,
            trace: RefCell::new(Vec::new()),
            question: words.last().is_some_and(|w| w.form == ";"),
        }
    }

    fn w(&self, i: usize) -> &Word {
        &self.words[i - 1]
    }

    fn tag(&self, i: usize) -> epos_morph::Tag {
        self.w(i).tag
    }

    fn pos(&self, i: usize) -> u8 {
        self.tag(i).get(POS)
    }

    fn is_punct(&self, i: usize) -> bool {
        self.pos(i) == b'u' || self.w(i).form.chars().all(|c| !c.is_alphabetic())
    }

    fn lemma(&self, i: usize) -> &str {
        let w = self.w(i);
        // The interrogative keeps its acute on the first syllable (τίς, τίνα);
        // the enclitic indefinite does not (τις, τινά), whatever the tagger chose.
        if w.lemma == "τις" && first_vowel_acute(&w.form) {
            return "τίς";
        }
        &w.lemma
    }

    fn step(&self, rule: &'static str, words: Vec<usize>, note: impl Into<String>) {
        self.trace.borrow_mut().push(Step {
            rule,
            words,
            note: note.into(),
        });
    }

    /// The sense of word i, or a stand-in: a transliterated name, or the
    /// Greek word itself in brackets.
    fn gloss(&self, i: usize) -> String {
        match &self.senses[i - 1] {
            Some(s) if proper(self.lemma(i)) && is_name_gloss(&s.gloss) => {
                let t = translit::latin(self.lemma(i));
                self.step(
                    "L5.name.transliterate",
                    vec![i],
                    format!("{} → {t}", self.lemma(i)),
                );
                t
            }
            Some(s) => {
                if s.source == Source::Composed {
                    self.step(
                        "L4.sense.composed",
                        vec![i],
                        format!("{} = {}", s.lemma, s.alternatives.join("; ")),
                    );
                }
                s.gloss.trim_end_matches('?').to_string()
            }
            None if proper(self.lemma(i)) => {
                let t = translit::latin(self.lemma(i));
                self.step(
                    "L5.name.transliterate",
                    vec![i],
                    format!("{} → {t}", self.lemma(i)),
                );
                t
            }
            None => format!("[{}]", self.w(i).form),
        }
    }

    /// The glossary lists the lemma as a noun (the tagger may still call
    /// it an adjective: δοῦλος, φίλος, πολέμιος).
    fn noun_like(&self, i: usize) -> bool {
        self.senses[i - 1]
            .as_ref()
            .is_some_and(|s| s.pos == Some(b'n'))
    }

    fn sense_or_stub(&self, i: usize) -> Sense {
        self.senses[i - 1].clone().unwrap_or_else(|| Sense {
            lemma: self.lemma(i).to_string(),
            pos: None,
            gloss: self.gloss(i),
            alternatives: vec![],
            frames: vec![],
            source: Source::Wiktionary,
            reviewed: false,
        })
    }

    fn kids(&self, i: usize) -> &[usize] {
        &self.children[i]
    }

    /// The relation a child plays for its head; a coordination takes its
    /// conjuncts' relation (OBJ_CO → OBJ).
    fn role_of(&self, c: usize) -> String {
        let rel = &self.w(c).rel;
        if base_rel(rel) == "COORD" || base_rel(rel) == "APOS" {
            if let Some(k) = self
                .kids(c)
                .iter()
                .find(|&&k| self.w(k).rel.contains("_CO") || self.w(k).rel.contains("_AP"))
            {
                return base_rel(&self.w(*k).rel).to_string();
            }
        }
        base_rel(rel).to_string()
    }

    fn is_negation(&self, c: usize) -> bool {
        matches!(self.lemma(c), "οὐ" | "οὐκ" | "οὐχ" | "μή" | "οὔ")
    }

    fn finite(&self, i: usize) -> bool {
        self.pos(i) == b'v' && matches!(self.tag(i).get(MOOD), b'i' | b's' | b'o' | b'm')
    }

    /// Realise node i in a role.
    fn node(&self, i: usize, role: Role) -> String {
        let rel = base_rel(&self.w(i).rel).to_string();
        if rel != "COORD" && rel != "APOS" && self.kids(i).iter().all(|&k| self.is_punct(k)) {
            if let Some(k) = self.connective(i) {
                return k.to_string();
            }
        }
        if rel == "COORD" || rel == "APOS" {
            return self.coordination(i, role);
        }
        if self.lemma(i) == "τίς" {
            return self.interrogative(i, role);
        }
        match self.pos(i) {
            _ if self.is_punct(i) => String::new(),
            b'v' if self.finite(i) => self.clause(i),
            b'v' if self.tag(i).get(MOOD) == b'n' => self.infinitive(i),
            b'v' if self.tag(i).get(MOOD) == b'p' => self.participle(i, role),
            b'r' => self.prep_phrase(i),
            b'c' => self.subordinate(i),
            b'n' | b'a' | b'p' | b'l' | b'm' => self.noun_phrase(i, role),
            _ => {
                let mut out = vec![self.gloss(i)];
                for &c in self.kids(i) {
                    if !self.is_punct(c) {
                        out.push(self.node(c, Role::Oblique));
                    }
                }
                out.join(" ")
            }
        }
    }

    /// τίς, τί: who, what; adverbial τί is "why".
    fn interrogative(&self, i: usize, role: Role) -> String {
        let tag = self.tag(i);
        let neuter = tag.get(GENDER) == b'n';
        let adverbial = neuter && matches!(base_rel(&self.w(i).rel), "ADV" | "AuxY" | "AuxZ");
        let w = match (adverbial, neuter, tag.get(CASE)) {
            (true, _, _) => "why",
            (_, true, b'g') => "of what",
            (_, true, b'd') if role == Role::Oblique => "to what",
            (_, true, _) => "what",
            (_, false, b'g') => "whose",
            (_, false, b'd') if role == Role::Oblique => "to whom",
            (_, false, b'a' | b'd') => "whom",
            _ => "who",
        };
        self.step("L5.interrogative", vec![i], format!("τίς → {w}"));
        w.to_string()
    }

    fn coordination(&self, i: usize, role: Role) -> String {
        let conj = match self.lemma(i) {
            "καί" | "τε" | "δέ" => "and",
            "γάρ" => "for",
            "ἤ" | "ἠέ" => "or",
            "ἀλλά" => "but",
            "οὔτε" | "οὐδέ" | "μήτε" | "μηδέ" => "nor",
            _ if self.is_punct(i) => ",",
            _ => "and",
        };
        let parts: Vec<String> = self
            .kids(i)
            .iter()
            .filter(|&&k| {
                let r = &self.w(k).rel;
                r.contains("_CO") || r.contains("_AP")
            })
            .map(|&k| self.node(k, role))
            .filter(|s| !s.is_empty())
            .collect();
        let shared: Vec<String> = self
            .kids(i)
            .iter()
            .filter(|&&k| {
                let r = &self.w(k).rel;
                !r.contains("_CO")
                    && !r.contains("_AP")
                    && !self.is_punct(k)
                    && !matches!(self.lemma(k), "τε" | "καί")
            })
            .map(|&k| self.node(k, Role::Oblique))
            .filter(|s| !s.is_empty())
            .collect();
        self.step(
            "L3.coordination",
            vec![i],
            format!("{} conjuncts joined with \"{conj}\"", parts.len()),
        );
        let joined = match parts.len() {
            0 => self.gloss(i),
            1 => parts[0].clone(),
            _ if conj == "," => parts.join(", "),
            _ => format!(
                "{} {conj} {}",
                parts[..parts.len() - 1].join(", "),
                parts[parts.len() - 1]
            ),
        };
        if shared.is_empty() {
            joined
        } else {
            format!("{} {joined}", shared.join(" "))
        }
    }

    /// A connective particle with nothing depending on it (when it heads a
    /// coordination it is realised as one instead).
    fn leaf_connective(&self, c: usize) -> Option<&'static str> {
        if self.kids(c).iter().all(|&k| self.is_punct(k)) {
            self.connective(c)
        } else {
            None
        }
    }

    /// Sentence-level particles and adverbs that become connectives.
    fn connective(&self, c: usize) -> Option<&'static str> {
        Some(match self.lemma(c) {
            "γάρ" => "for",
            "δέ" => "and",
            "οὖν" => "so",
            "ἀλλά" => "but",
            "τοίνυν" => "well then",
            "μέντοι" => "however",
            "καίτοι" => "and yet",
            "ἄρα" => "then",
            "μέν" | "ἄν" | "γε" | "δή" | "τε" | "που" | "τοι" | "περ" | "ἆρα" => {
                ""
            }
            _ => return None,
        })
    }

    /// A finite clause.
    fn clause(&self, v: usize) -> String {
        let tag = self.tag(v);
        let mut front: Vec<String> = Vec::new();
        let mut connectives: Vec<String> = Vec::new();
        let mut subject: Option<String> = None;
        let mut objects: Vec<String> = Vec::new();
        let mut pnom: Vec<String> = Vec::new();
        let mut after: Vec<String> = Vec::new();
        let mut negated = false;
        let mut an = false;
        let mut relative_front: Option<String> = None;
        let mut wh = false;
        for &c in self.kids(v) {
            if self.is_punct(c) {
                continue;
            }
            if self.is_negation(c) {
                negated = true;
                self.step("L5.negation", vec![c, v], "οὐ/μή → not");
                continue;
            }
            if self.lemma(c) == "ἄν" {
                an = true;
                continue;
            }
            if let Some(k) = self.leaf_connective(c) {
                if !k.is_empty() {
                    self.step("L5.particle", vec![c], format!("{} → {k}", self.lemma(c)));
                    connectives.push(k.to_string());
                }
                continue;
            }
            let role = self.role_of(c);
            let before_verb = c < v;
            if (self.lemma(c) == "τίς" && role != "SBJ") || WH_ADVERBS.contains(&self.lemma(c)) {
                // The question word goes first: "what do you say?"
                relative_front = Some(self.node(c, Role::Core));
                wh = true;
                continue;
            }
            match role.as_str() {
                "SBJ" => {
                    let s = self.node(c, Role::Core);
                    self.step("L5.subject", vec![c, v], format!("nominative subject: {s}"));
                    subject = Some(s);
                }
                "OBJ" | "OCOMP" => {
                    let o = self.node(c, Role::Core);
                    if matches!(self.lemma(c), "ὅς" | "ὅστις" | "ὅσπερ") {
                        relative_front = Some(o);
                    } else {
                        objects.push(o);
                    }
                }
                // A definite nominative with a copula and no subject is the
                // subject (ποῦ ἐστιν ὁ δεσπότης; "where is the master?").
                "PNOM"
                    if subject.is_none()
                        && self.lemma(v) == "εἰμί"
                        && self.tag(c).get(CASE) == b'n'
                        && self.kids(c).iter().any(|&k| self.lemma(k) == "ὁ")
                        && !self.kids(v).iter().any(|&k| self.role_of(k) == "SBJ") =>
                {
                    let s = self.node(c, Role::Core);
                    self.step(
                        "L5.subject",
                        vec![c, v],
                        format!("definite nominative with the copula is the subject: {s}"),
                    );
                    subject = Some(s);
                }
                "PNOM" => pnom.push(self.node(c, Role::Core)),
                _ => {
                    let a = self.node(c, Role::Oblique);
                    if a.is_empty() {
                        continue;
                    }
                    let clausal = matches!(self.pos(c), b'c') || self.tag(c).get(MOOD) == b'p';
                    if before_verb && clausal {
                        front.push(a);
                    } else {
                        after.push(a);
                    }
                }
            }
        }
        let sense = self.sense_or_stub(v);
        // A main-clause question inverts subject and auxiliary, unless
        // the question word is the subject ("who loosened the child?").
        let main = self.w(v).head == 0 || self.w(v).head > self.words.len();
        let subject_wh = self
            .kids(v)
            .iter()
            .any(|&c| self.lemma(c) == "τίς" && self.role_of(c) == "SBJ");
        let question = self.question && main && !subject_wh && (wh || !an);
        if question {
            self.step(
                "L5.question",
                vec![v],
                "direct question → subject–auxiliary inversion",
            );
        }
        let opts = Options {
            subject: subject.clone(),
            negated,
            question,
        };
        let readings = if sense.gloss.starts_with('[') {
            // Unknown verb: keep the Greek, uninflected English is worse.
            vec![]
        } else {
            realize_with(&tag, &sense, &opts)
        };
        let pick = match tag.get(MOOD) {
            b'o' if an => {
                self.step("L5.mood.potential", vec![v], "optative + ἄν → would");
                1
            }
            _ => 0,
        };
        let mut verb = readings.get(pick).or(readings.first()).map_or_else(
            || match &subject {
                Some(s) => format!("{s} {}", sense.gloss),
                None => sense.gloss.clone(),
            },
            |r| r.text.clone(),
        );
        verb = verb.trim_start_matches("(that) ").to_string();
        if tag.get(MOOD) == b'i' && an {
            self.step("L5.mood.contrary", vec![v], "indicative + ἄν → would have");
            if let Some(s) = &subject {
                verb = verb.replacen(s.as_str(), &format!("{s} would have"), 1);
            }
        }
        self.step(
            "L5.verb",
            vec![v],
            format!("{} {} → {verb}", self.lemma(v), tag.readable()),
        );
        let mut out = Vec::new();
        out.extend(connectives);
        if !front.is_empty() {
            out.push(format!("{},", front.join(", ")));
        }
        if let Some(r) = relative_front {
            out.push(r);
        }
        out.push(verb);
        out.extend(pnom);
        out.extend(objects);
        out.extend(after);
        out.join(" ")
    }

    fn infinitive(&self, v: usize) -> String {
        let mut negated = false;
        let mut subject = None;
        let mut rest = Vec::new();
        for &c in self.kids(v) {
            if self.is_punct(c) || self.lemma(c) == "ἄν" {
                continue;
            }
            if self.is_negation(c) {
                negated = true;
                continue;
            }
            if self.leaf_connective(c).is_some() {
                continue;
            }
            match self.role_of(c).as_str() {
                "SBJ" => subject = Some(self.node(c, Role::Core)),
                "OBJ" | "PNOM" | "OCOMP" => rest.push(self.node(c, Role::Core)),
                _ => rest.push(self.node(c, Role::Oblique)),
            }
        }
        // The article makes a noun of the infinitive: τὸ λέγειν "speaking".
        let sense = self.sense_or_stub(v);
        let r = if sense.gloss.starts_with('[') {
            vec![]
        } else {
            realize_with(
                &self.tag(v),
                &sense,
                &Options {
                    negated,
                    ..Default::default()
                },
            )
        };
        let mut vp = r.first().map_or(sense.gloss.clone(), |r| r.text.clone());
        if let Some(s) = &subject {
            self.step("L5.infinitive.subject", vec![v], "accusative + infinitive");
            vp = format!("{s} {vp}");
        }
        self.step("L5.infinitive", vec![v], vp.clone());
        std::iter::once(vp)
            .chain(rest)
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn participle(&self, v: usize, role: Role) -> String {
        let tag = self.tag(v);
        let mut negated = false;
        let mut article = false;
        let mut subject = None;
        let mut rest = Vec::new();
        for &c in self.kids(v) {
            if self.is_punct(c) || self.lemma(c) == "ἄν" || self.leaf_connective(c).is_some() {
                continue;
            }
            if self.is_negation(c) {
                negated = true;
                continue;
            }
            if self.pos(c) == b'l' && self.kids(c).is_empty() {
                article = true;
                continue;
            }
            match self.role_of(c).as_str() {
                "SBJ" => subject = Some(self.node(c, Role::Core)),
                "OBJ" | "PNOM" | "OCOMP" => rest.push(self.node(c, Role::Core)),
                _ => rest.push(self.node(c, Role::Oblique)),
            }
        }
        let sense = self.sense_or_stub(v);
        let r = if sense.gloss.starts_with('[') {
            vec![]
        } else {
            realize_with(
                &tag,
                &sense,
                &Options {
                    negated,
                    ..Default::default()
                },
            )
        };
        let p = r.first().map_or(sense.gloss.clone(), |r| r.text.clone());
        let phrase = std::iter::once(p).chain(rest).collect::<Vec<_>>().join(" ");
        if article {
            let who = match (tag.get(NUMBER), tag.get(GENDER)) {
                (b'p', b'n') => "the things",
                (b'p', _) => "those",
                (_, b'n') => "the thing",
                _ => "the one",
            };
            self.step(
                "L5.participle.substantive",
                vec![v],
                format!("article + participle → {who} …"),
            );
            return case_word(tag.get(CASE), role, &format!("{who} {phrase}"));
        }
        if tag.get(CASE) == b'g' && subject.is_some() {
            self.step(
                "L5.genitive-absolute",
                vec![v],
                "genitive subject + participle → with …",
            );
            return format!("with {} {phrase}", subject.unwrap_or_default());
        }
        self.step("L5.participle.circumstantial", vec![v], phrase.clone());
        match subject {
            Some(s) => format!("{s} {phrase}"),
            None => phrase,
        }
    }

    /// Preposition: the gloss for the case its object is in.
    fn prep_phrase(&self, p: usize) -> String {
        let objs: Vec<usize> = self
            .kids(p)
            .iter()
            .copied()
            .filter(|&c| !self.is_punct(c))
            .collect();
        let case = objs
            .iter()
            .map(|&c| self.tag(c).get(CASE))
            .find(|&c| c != b'-');
        let sense = self.sense_or_stub(p);
        let label = match case {
            Some(b'g') => "+gen:",
            Some(b'd') => "+dat:",
            Some(b'a') => "+acc:",
            _ => "",
        };
        let gloss = sense
            .frames
            .iter()
            .find_map(|f| {
                f.strip_prefix(label)
                    .filter(|_| !label.is_empty())
                    .map(first_gloss)
            })
            .unwrap_or(sense.gloss.clone());
        self.step(
            "L5.preposition",
            vec![p],
            format!("{} {label} → {gloss}", self.lemma(p)),
        );
        let inner: Vec<String> = objs.iter().map(|&c| self.node(c, Role::Core)).collect();
        format!("{gloss} {}", inner.join(" "))
    }

    /// Subordinating conjunction (ὅτι, ἐπεί, εἰ, ἵνα, ὥστε) and its clause.
    fn subordinate(&self, c: usize) -> String {
        let sense = self.sense_or_stub(c);
        let inner: Vec<String> = self
            .kids(c)
            .iter()
            .filter(|&&k| !self.is_punct(k))
            .map(|&k| self.node(k, Role::Core))
            .collect();
        if inner.is_empty() {
            return sense.gloss;
        }
        self.step(
            "L5.subordinate",
            vec![c],
            format!("{} → {}", self.lemma(c), sense.gloss),
        );
        format!("{} {}", sense.gloss, inner.join(" "))
    }

    /// Noun phrase: determiner, adjectives, head, genitives and other
    /// modifiers, relative clauses.
    fn noun_phrase(&self, n: usize, role: Role) -> String {
        let tag = self.tag(n);
        let case = tag.get(CASE);
        let plural = tag.get(NUMBER) == b'p';
        let mut det: Option<String> = None;
        let mut adjs: Vec<String> = Vec::new();
        let mut post: Vec<String> = Vec::new();
        let mut negated = false;
        for &c in self.kids(n) {
            if self.is_punct(c) {
                continue;
            }
            if self.is_negation(c) {
                negated = true;
                continue;
            }
            if self.leaf_connective(c).is_some() {
                continue;
            }
            match self.pos(c) {
                b'l' if self.kids(c).is_empty() => {
                    det = Some("the".into());
                    self.step("L5.article", vec![c, n], "article → the");
                }
                b'p' if matches!(self.lemma(c), "οὗτος" | "ὅδε" | "ἐκεῖνος") => {
                    let d = match (self.lemma(c), plural) {
                        ("ἐκεῖνος", false) => "that",
                        ("ἐκεῖνος", true) => "those",
                        (_, false) => "this",
                        (_, true) => "these",
                    };
                    det = Some(d.into());
                    self.step(
                        "L5.demonstrative",
                        vec![c, n],
                        format!("{} → {d}", self.lemma(c)),
                    );
                }
                b'a' | b'm' if self.tag(c).get(CASE) == case && self.kids(c).is_empty() => {
                    adjs.push(self.gloss(c));
                }
                _ => {
                    let m = if self.finite(c) {
                        self.step(
                            "L5.relative-clause",
                            vec![c, n],
                            "finite verb modifying a noun",
                        );
                        format!(", {}", self.clause(c))
                    } else {
                        self.node(c, Role::Oblique)
                    };
                    if !m.is_empty() {
                        post.push(m);
                    }
                }
            }
        }
        let head = match self.pos(n) {
            b'p' => {
                let s = self.sense_or_stub(n);
                // pronoun() adds its own case word for oblique cases.
                let p = pronoun(&tag, &s);
                return join_np(
                    if role == Role::Core {
                        strip_case(&p)
                    } else {
                        p
                    },
                    &adjs,
                    &post,
                );
            }
            b'l' => {
                // The article on its own: a pronoun (ὁ δέ "and he").
                let s = self.sense_or_stub(n);
                let p = pronoun(&tag, &s);
                return if role == Role::Core {
                    strip_case(&p)
                } else {
                    p
                };
            }
            b'a' if det.is_some() && (self.noun_like(n) || proper(self.lemma(n))) => {
                // Adjectives used as nouns (δοῦλος, πολέμιος, Ἀθηναῖος).
                let g = self.gloss(n);
                if plural {
                    en::plural(&g)
                } else {
                    g
                }
            }
            b'a' if det.is_some() => {
                // Substantival adjective: οἱ ἀγαθοί "the good men".
                let noun = match (tag.get(GENDER), plural) {
                    (b'n', false) => "thing",
                    (b'n', true) => "things",
                    (b'f', false) => "woman",
                    (b'f', true) => "women",
                    (_, false) => "man",
                    (_, true) => "men",
                };
                self.step(
                    "L5.substantive",
                    vec![n],
                    format!("article + adjective → … {noun}"),
                );
                format!(
                    "{} {noun}",
                    epos_meaning::realize::adjective(&tag, &self.sense_or_stub(n))
                )
            }
            b'a' => epos_meaning::realize::adjective(&tag, &self.sense_or_stub(n)),
            _ => {
                let g = self.gloss(n);
                if plural {
                    en::plural(&g)
                } else {
                    g
                }
            }
        };
        let is_name = proper(self.lemma(n));
        let det = det.or_else(|| {
            (self.pos(n) == b'n' && !plural && !is_name && !head.starts_with('[')).then(|| {
                let a = en::indefinite(&head);
                a.split(' ').next().unwrap_or("a").to_string()
            })
        });
        // Names take no article, but peoples do: οἱ Ἀθηναῖοι "the Athenians".
        let det = if is_name && !plural { None } else { det };
        let mut np = String::new();
        if negated {
            np.push_str("not ");
        }
        if let Some(d) = det {
            np.push_str(&d);
            np.push(' ');
        }
        for a in &adjs {
            np.push_str(a);
            np.push(' ');
        }
        np.push_str(&head);
        let np = join_np(np, &[], &post);
        case_word(case, role, &np)
    }
}

/// Wiktionary glosses that describe a name rather than translate it.
fn is_name_gloss(g: &str) -> bool {
    let g = g.to_lowercase();
    g.contains("given name")
        || g.starts_with("name of")
        || g.contains("surname")
        || g.contains("patronymic")
}

fn join_np(head: String, adjs: &[String], post: &[String]) -> String {
    let mut s = String::new();
    for a in adjs {
        s.push_str(a);
        s.push(' ');
    }
    s.push_str(&head);
    for p in post {
        s.push(' ');
        s.push_str(p);
    }
    s
}

/// Oblique cases take an English case word; core roles take none.
fn case_word(case: u8, role: Role, np: &str) -> String {
    match role {
        Role::Core => np.to_string(),
        // The vocative is too often a mis-tag to print "O".
        Role::Oblique if case == b'v' => np.to_string(),
        Role::Oblique => case_phrase(case, np),
    }
}

fn strip_case(s: &str) -> String {
    for p in ["of ", "to/for "] {
        if let Some(r) = s.strip_prefix(p) {
            return r.to_string();
        }
    }
    s.to_string()
}
