//! E4: Greek syntax. Turns clause frames into Greek words with the
//! features each must carry, and E5 inflects them:
//!
//! - cases come from roles and frames: subject nominative, object accusative
//!   (or the genitive/dative a verb governs), indirect object dative,
//!   prepositions with their cases, possessors genitive in attributive position;
//! - aspect: English simple past → aorist, progressive or habitual past and
//!   states → imperfect;
//! - mood: commands imperative, "let us" subjunctive, purpose ἵνα +
//!   subjunctive, future conditions ἐάν + subjunctive;
//! - negation: οὐ with the indicative, μή elsewhere;
//! - agreement: article, adjectives and relative pronoun with their noun,
//!   verb with subject (a neuter plural subject takes a singular verb);
//! - word order: subject – objects – verb by default; question words and
//!   ἆρα first; complements after their verb.

use epos_morph::tag::{GENDER, NUMBER};
use epos_morph::Tag;

use crate::frame::*;
use crate::inflect::want;
use crate::lexicon::{Choice, ADJ, ADV, NOUN, VERB};
use crate::sandhi::Out;
use crate::Composer;

/// One decision, for the rule trace.
#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    pub rule: String,
    pub note: String,
}

/// Person, number and gender of a noun phrase, for agreement.
#[derive(Clone, Copy, Debug)]
pub struct Agr {
    pub person: u8,
    pub plural: bool,
    pub gender: u8,
}

const ARTICLE: [[&str; 4]; 6] = [
    // nom, gen, dat, acc — m sg, f sg, n sg, m pl, f pl, n pl
    ["ὁ", "τοῦ", "τῷ", "τόν"],
    ["ἡ", "τῆς", "τῇ", "τήν"],
    ["τό", "τοῦ", "τῷ", "τό"],
    ["οἱ", "τῶν", "τοῖς", "τούς"],
    ["αἱ", "τῶν", "ταῖς", "τάς"],
    ["τά", "τῶν", "τοῖς", "τά"],
];
const RELATIVE: [[&str; 4]; 6] = [
    ["ὅς", "οὗ", "ᾧ", "ὅν"],
    ["ἥ", "ἧς", "ᾗ", "ἥν"],
    ["ὅ", "οὗ", "ᾧ", "ὅ"],
    ["οἵ", "ὧν", "οἷς", "οὕς"],
    ["αἵ", "ὧν", "αἷς", "ἅς"],
    ["ἅ", "ὧν", "οἷς", "ἅ"],
];
const AUTOS: [[&str; 4]; 6] = [
    ["αὐτός", "αὐτοῦ", "αὐτῷ", "αὐτόν"],
    ["αὐτή", "αὐτῆς", "αὐτῇ", "αὐτήν"],
    ["αὐτό", "αὐτοῦ", "αὐτῷ", "αὐτό"],
    ["αὐτοί", "αὐτῶν", "αὐτοῖς", "αὐτούς"],
    ["αὐταί", "αὐτῶν", "αὐταῖς", "αὐτάς"],
    ["αὐτά", "αὐτῶν", "αὐτοῖς", "αὐτά"],
];
const TIS: [[&str; 4]; 4] = [
    ["τίς", "τίνος", "τίνι", "τίνα"],
    ["τί", "τίνος", "τίνι", "τί"],
    ["τίνες", "τίνων", "τίσι", "τίνας"],
    ["τίνα", "τίνων", "τίσι", "τίνα"],
];

fn case_index(case: u8) -> usize {
    match case {
        b'g' => 1,
        b'd' => 2,
        b'a' => 3,
        _ => 0,
    }
}

fn row(gender: u8, plural: bool) -> usize {
    let g = match gender {
        b'f' => 1,
        b'n' => 2,
        _ => 0,
    };
    g + if plural { 3 } else { 0 }
}

fn personal(person: u8, plural: bool, case: u8) -> &'static str {
    let t: [&str; 4] = match (person, plural) {
        (1, false) => ["ἐγώ", "ἐμοῦ", "ἐμοί", "ἐμέ"],
        (1, true) => ["ἡμεῖς", "ἡμῶν", "ἡμῖν", "ἡμᾶς"],
        (2, false) => ["σύ", "σοῦ", "σοί", "σέ"],
        _ => ["ὑμεῖς", "ὑμῶν", "ὑμῖν", "ὑμᾶς"],
    };
    t[case_index(case)]
}

/// English prepositions → Greek preposition and case.
fn preposition(p: &str) -> (&'static str, u8) {
    match p {
        "in" | "among" | "at" => ("ἐν", b'd'),
        "on" | "upon" => ("ἐπί", b'd'),
        "into" => ("εἰς", b'a'),
        "onto" | "against" => ("ἐπί", b'a'),
        "to" | "toward" | "towards" => ("πρός", b'a'),
        "from" | "away from" => ("ἀπό", b'g'),
        "out of" => ("ἐκ", b'g'),
        "with" => ("μετά", b'g'),
        "without" => ("ἄνευ", b'g'),
        "by" | "beside" => ("παρά", b'd'),
        "for" | "over" => ("ὑπέρ", b'g'),
        "about" => ("περί", b'g'),
        "around" => ("περί", b'a'),
        "through" | "across" | "during" => ("διά", b'g'),
        "because of" | "on account of" => ("διά", b'a'),
        "after" => ("μετά", b'a'),
        "before" | "in front of" => ("πρό", b'g'),
        "under" => ("ὑπό", b'd'),
        "near" => ("ἐγγύς", b'g'),
        "along" => ("κατά", b'a'),
        "between" => ("μεταξύ", b'g'),
        "behind" => ("ὄπισθεν", b'g'),
        "within" => ("ἐντός", b'g'),
        "instead of" => ("ἀντί", b'g'),
        _ => ("ἐν", b'd'),
    }
}

/// People (for ἀκούω + genitive). Pronouns and names count as people too.
const PERSONS: &[&str] = &[
    "man",
    "woman",
    "boy",
    "girl",
    "child",
    "teacher",
    "mother",
    "father",
    "slave",
    "master",
    "friend",
    "enemy",
    "citizen",
    "soldier",
    "general",
    "king",
    "queen",
    "god",
    "goddess",
    "brother",
    "sister",
    "son",
    "daughter",
    "farmer",
    "sailor",
    "messenger",
    "judge",
    "poet",
    "speaker",
    "orator",
    "stranger",
    "guest",
    "old man",
    "young man",
    "maiden",
    "wife",
    "husband",
    "doctor",
    "student",
    "pupil",
    "people",
    "person",
    "Athenian",
    "Spartan",
    "Persian",
    "Greek",
    "herald",
    "ally",
    "philosopher",
];

fn is_person(np: &Np) -> bool {
    match &np.kind {
        NpKind::Pronoun { .. } | NpKind::Name(_) => true,
        NpKind::Noun(k) => PERSONS.contains(&k.as_str()),
        _ => false,
    }
}

/// Things one does something *with* (dative of means, not μετά).
const INSTRUMENTS: &[&str] = &[
    "stone", "sword", "spear", "hand", "stick", "bow", "arrow", "word", "shield", "fire", "rope",
    "whip", "voice",
];

pub struct Cx<'a> {
    c: &'a Composer,
    pub trace: Vec<Step>,
}

/// A word on its way to the output, with the feature request E5 fills.
enum Piece {
    Fixed(Out),
    Lemma {
        lemma: String,
        want: Tag,
        enclitic: bool,
    },
}

impl<'a> Cx<'a> {
    pub fn new(c: &'a Composer) -> Self {
        Cx {
            c,
            trace: Vec::new(),
        }
    }

    fn step(&mut self, rule: &str, note: impl Into<String>) {
        self.trace.push(Step {
            rule: rule.into(),
            note: note.into(),
        });
    }

    fn fixed(s: &str) -> Piece {
        Piece::Fixed(Out::word(s))
    }

    fn enclitic(s: &str) -> Piece {
        Piece::Fixed(Out {
            text: s.into(),
            enclitic: true,
            ..Default::default()
        })
    }

    /// E5: inflect every piece.
    fn realise(&mut self, pieces: Vec<Piece>) -> Vec<Out> {
        let mut out = Vec::new();
        for p in pieces {
            match p {
                Piece::Fixed(o) => out.push(o),
                Piece::Lemma {
                    lemma,
                    want,
                    enclitic,
                } => {
                    let (lemma, want) = self.suppletion(lemma, want);
                    match self.c.gen.form(&lemma, &want).or_else(|| {
                        // An adjective used as a noun (οἱ Ἀθηναῖοι): its masculine.
                        (want.get(epos_morph::tag::POS) == b'n')
                            .then(|| {
                                let w = want
                                    .with(epos_morph::tag::POS, b'a')
                                    .with(epos_morph::tag::GENDER, b'm');
                                self.c.gen.form(&lemma, &w)
                            })
                            .flatten()
                    }) {
                        Some(f) => out.push(Out {
                            text: f.surface,
                            with_nu: f.with_nu,
                            enclitic,
                            ..Default::default()
                        }),
                        None => {
                            self.step("E5.missing", format!("no form of {lemma} for {}", want));
                            out.push(Out::word(format!("[{lemma}]")));
                        }
                    }
                }
            }
        }
        out
    }

    /// Attic ἔρχομαι is used only in the present indicative; the other
    /// present moods and the future indicative come from εἶμι (Smyth 774).
    fn suppletion(&mut self, lemma: String, want: Tag) -> (String, Tag) {
        use epos_morph::tag::{MOOD, TENSE, VOICE};
        if lemma != "ἔρχομαι" {
            return (lemma, want);
        }
        let (tense, mood) = (want.get(TENSE), want.get(MOOD));
        let to = match (tense, mood) {
            (b'p', b's' | b'o' | b'm' | b'n' | b'p') => want,
            (b'f', b'i') => want.with(TENSE, b'p'),
            _ => return (lemma, want),
        };
        self.step("E5.suppletion", "ἔρχομαι → εἶμι (Attic)".to_string());
        ("εἶμι".to_string(), to.with(VOICE, b'a'))
    }

    // --- E3 ---------------------------------------------------------------

    fn noun_choice(&mut self, key: &str) -> Option<Choice> {
        let ch = self
            .c
            .lex
            .lookup(key, NOUN)
            .or_else(|| self.c.lex.lookup(key, ADJ))?;
        self.step("E3.noun", format!("{key} → {} ({})", ch.lemma, ch.source));
        Some(ch)
    }

    fn adj_lemma(&mut self, key: &str) -> Option<String> {
        let ch = self.c.lex.lookup(key, ADJ)?;
        self.step(
            "E3.adjective",
            format!("{key} → {} ({})", ch.lemma, ch.source),
        );
        Some(ch.lemma)
    }

    fn verb_choice(&mut self, key: &str) -> Option<Choice> {
        let ch = self.c.lex.lookup(key, VERB).or_else(|| {
            let head = key.split(' ').next()?;
            self.c.lex.lookup(head, VERB)
        })?;
        self.step(
            "E3.verb",
            format!(
                "{key} → {} ({}{})",
                ch.lemma,
                ch.source,
                match ch.case {
                    Some(b'g') => ", object in the genitive",
                    Some(b'd') => ", object in the dative",
                    _ => "",
                }
            ),
        );
        Some(ch)
    }

    // --- noun phrases -----------------------------------------------------

    fn noun_pattern(plural: bool, case: u8) -> Tag {
        want(&format!(
            "n*{}****{}*",
            if plural { 'p' } else { 's' },
            case as char
        ))
    }

    fn adj(&mut self, lemma: &str, agr: Agr, case: u8) -> Piece {
        let num = if agr.plural { 'p' } else { 's' };
        for deg in ['-', 'p', '*'] {
            let w = want(&format!(
                "a*{num}***{}{}{deg}",
                agr.gender as char, case as char
            ));
            if self.c.gen.form(lemma, &w).is_some() {
                return Piece::Lemma {
                    lemma: lemma.into(),
                    want: w,
                    enclitic: false,
                };
            }
        }
        // Participles and pronominal adjectives.
        Piece::Lemma {
            lemma: lemma.into(),
            want: want(&format!(
                "**{num}***{}{}*",
                agr.gender as char, case as char
            )),
            enclitic: false,
        }
    }

    fn article(agr: Agr, case: u8) -> Piece {
        let c = if case == b'v' { b'n' } else { case };
        Cx::fixed(ARTICLE[row(agr.gender, agr.plural)][case_index(c)])
    }

    /// A noun phrase in a case. Returns its words and agreement features.
    fn np(&mut self, np: &Np, case: u8) -> (Vec<Piece>, Agr) {
        let mut out = Vec::new();
        let agr = match &np.kind {
            NpKind::Pronoun { person, gender } => {
                let agr = Agr {
                    person: *person,
                    plural: np.plural,
                    gender: *gender,
                };
                let c = if case == b'v' { b'n' } else { case };
                let w = if *person == 3 {
                    AUTOS[row(*gender, np.plural)][case_index(c)]
                } else {
                    personal(*person, np.plural, c)
                };
                out.push(Cx::fixed(w));
                (out, agr)
            }
            NpKind::Wh(w) => {
                let neuter = w == "what";
                let agr = Agr {
                    person: 3,
                    plural: false,
                    gender: if neuter { b'n' } else { b'm' },
                };
                let t = TIS[if neuter { 1 } else { 0 }][case_index(case)];
                self.step("E4.interrogative", format!("{w} → {t}"));
                out.push(Piece::Fixed(Out {
                    text: t.into(),
                    keep_acute: true,
                    ..Default::default()
                }));
                (out, agr)
            }
            NpKind::Relative | NpKind::Empty => {
                let agr = Agr {
                    person: 3,
                    plural: np.plural,
                    gender: b'm',
                };
                let mut out = out;
                if let Some(d) = &np.dem {
                    // A demonstrative pronoun: οὗτος (agreeing with a
                    // predicate noun), τοῦτο as an object ("I saw this").
                    let agr = Agr {
                        gender: if case == b'n' { b'm' } else { b'n' },
                        ..agr
                    };
                    let lemma = if *d == Dem::This {
                        "οὗτος"
                    } else {
                        "ἐκεῖνος"
                    };
                    out.push(self.adj(lemma, agr, case));
                }
                (out, agr)
            }
            NpKind::Name(n) => {
                let lemma = self.c.lex.name(n).map(String::from);
                let agr = Agr {
                    person: 3,
                    plural: np.plural,
                    gender: lemma
                        .as_deref()
                        .and_then(|l| self.c.gen.gender(l))
                        .unwrap_or(b'm'),
                };
                match lemma {
                    Some(l) => {
                        self.step("E3.name", format!("{n} → {l}"));
                        out.push(Piece::Lemma {
                            lemma: l,
                            want: Cx::noun_pattern(np.plural, case),
                            enclitic: false,
                        });
                    }
                    None => out.push(Cx::fixed(n)),
                }
                (out, agr)
            }
            NpKind::Noun(key) | NpKind::Adj(key) => {
                let substantive = matches!(np.kind, NpKind::Adj(_));
                let choice = if substantive {
                    self.c
                        .lex
                        .lookup(key, ADJ)
                        .or_else(|| self.c.lex.lookup(key, NOUN))
                } else {
                    self.noun_choice(key)
                };
                let Some(choice) = choice else {
                    out.push(Cx::fixed(&format!("[{key}]")));
                    return (
                        out,
                        Agr {
                            person: 3,
                            plural: np.plural,
                            gender: b'm',
                        },
                    );
                };
                let plural = np.plural || choice.plural;
                let is_adj = choice.pos == b'a';
                let gender = if is_adj {
                    b'm'
                } else {
                    self.c.gen.gender(&choice.lemma).unwrap_or(b'm')
                };
                let agr = Agr {
                    person: 3,
                    plural,
                    gender,
                };
                // Peoples take the article: οἱ Ἀθηναῖοι.
                let definite = np.definite
                    || (is_adj
                        && plural
                        && key.starts_with(char::is_alphabetic)
                        && choice.lemma.starts_with(char::is_uppercase));
                let mut head = Vec::new();
                // πᾶς: predicative with the article, attributive without.
                if np.all {
                    if let Some(p) = self.adj_lemma("all").or(Some("πᾶς".into())) {
                        head.push(self.adj(&p, agr, case));
                    }
                }
                if let Some(d) = &np.dem {
                    let lemma = if *d == Dem::This {
                        "οὗτος"
                    } else {
                        "ἐκεῖνος"
                    };
                    head.push(self.adj(lemma, agr, case));
                    self.step(
                        "E4.demonstrative",
                        format!("{lemma} in predicative position"),
                    );
                }
                if definite {
                    head.push(Cx::article(agr, case));
                }
                // ὁ τοῦ γεωργοῦ ἀγρός: possessor between article and noun.
                let mut after = Vec::new();
                if let Some(owner) = &np.possessor {
                    let (g, _) = self.np(owner, b'g');
                    if definite {
                        self.step(
                            "E4.genitive",
                            "possessor in attributive position (between article and noun)",
                        );
                        head.extend(g);
                    } else {
                        after.extend(g);
                    }
                }
                if let Some((p, pl)) = np.poss_pron {
                    match (p, pl) {
                        (1, false) => after.push(Cx::enclitic("μου")),
                        (2, false) => after.push(Cx::enclitic("σου")),
                        (1, true) => head.push(self.adj("ἡμέτερος", agr, case)),
                        (2, true) => head.push(self.adj("ὑμέτερος", agr, case)),
                        _ => self.step("E4.possessive", "his/her/their: the article alone"),
                    }
                }
                for a in &np.adjs {
                    if let Some(l) = self.adj_lemma(a) {
                        head.push(self.adj(&l, agr, case));
                    } else {
                        head.push(Cx::fixed(&format!("[{a}]")));
                    }
                }
                if is_adj {
                    head.push(self.adj(&choice.lemma, agr, case));
                    if !choice.lemma.starts_with(char::is_uppercase) {
                        self.step("E4.substantive", format!("{} used as a noun", choice.lemma));
                    }
                } else {
                    head.push(Piece::Lemma {
                        lemma: choice.lemma.clone(),
                        want: Cx::noun_pattern(plural, case),
                        enclitic: false,
                    });
                }
                out.extend(head);
                out.extend(after);
                (out, agr)
            }
        };
        let (mut out, mut agr) = agr;
        if let Some(rel) = &np.relative {
            let words = self.relative(rel, agr);
            out.extend(words);
        }
        for other in &np.coord {
            out.push(Cx::fixed("καί"));
            let (w, a) = self.np(other, case);
            out.extend(w);
            agr.plural = true;
            if agr.gender != a.gender {
                agr.gender = b'm';
            }
            agr.person = agr.person.min(a.person);
        }
        if !np.coord.is_empty() {
            agr.plural = true;
        }
        (out, agr)
    }

    fn relative(&mut self, rel: &Clause, antecedent: Agr) -> Vec<Piece> {
        let case = match rel.gap {
            Some(Gap::Object) => self
                .verb_choice(&rel.verb)
                .and_then(|c| c.case)
                .unwrap_or(b'a'),
            _ => b'n',
        };
        let pron = RELATIVE[row(antecedent.gender, antecedent.plural)][case_index(case)];
        self.step("E4.relative", format!("ὅς agrees with its antecedent in gender and number; its case ({}) comes from its own clause", case as char));
        let mut out = vec![Cx::fixed(pron)];
        let mut c = rel.clone();
        if rel.gap == Some(Gap::Subject) {
            c.subject = None;
        }
        out.extend(self.clause_words(&c, Some(antecedent)));
        out
    }

    // --- verbs ------------------------------------------------------------

    fn tense_char(t: Tense) -> u8 {
        match t {
            Tense::Present => b'p',
            Tense::Past => b'a',
            Tense::Imperfect => b'i',
            Tense::Future => b'f',
            Tense::Perfect => b'r',
            Tense::Pluperfect => b'l',
        }
    }

    /// The finite verb (or infinitive with mood b'n'): tries voices in the
    /// order the meaning allows and falls back aorist → imperfect.
    fn verb(&mut self, ch: &Choice, tense: u8, mood: u8, agr: Agr, passive: bool) -> Piece {
        let middle = ch.middle || !self.c.gen.has_active(&ch.lemma);
        let voices: &[u8] = match (passive, middle, tense) {
            (false, _, b'a') if ch.aor_passive => b"pma",
            (true, _, b'a' | b'f') => b"pe",
            (true, _, _) => b"ep",
            (false, true, b'a' | b'f') => b"mpe",
            (false, true, _) => b"emp",
            (false, false, _) => b"amep",
        };
        let (p, n) = if mood == b'n' {
            ('-', '-')
        } else {
            (
                (b'0' + agr.person) as char,
                if agr.plural { 'p' } else { 's' },
            )
        };
        let tenses: Vec<u8> = match tense {
            b'a' => vec![b'a', b'i'],
            b'r' => vec![b'r', b'a'],
            b'l' => vec![b'l', b'a'],
            t => vec![t],
        };
        for &t in &tenses {
            for &v in voices {
                let w = want(&format!(
                    "v{p}{n}{}{}{}---",
                    t as char, mood as char, v as char
                ));
                if self.c.gen.form(&ch.lemma, &w).is_some() {
                    if t != tense {
                        self.step(
                            "E5.fallback",
                            format!(
                                "{} has no {} form here; using {}",
                                ch.lemma, tense as char, t as char
                            ),
                        );
                    }
                    return Piece::Lemma {
                        lemma: ch.lemma.clone(),
                        want: w,
                        enclitic: false,
                    };
                }
            }
        }
        Piece::Lemma {
            lemma: ch.lemma.clone(),
            want: want(&format!("v{p}{n}{}{}a---", tense as char, mood as char)),
            enclitic: false,
        }
    }

    fn copula(&self, tense: u8, mood: u8, agr: Agr) -> Piece {
        let (p, n) = (
            (b'0' + agr.person) as char,
            if agr.plural { 'p' } else { 's' },
        );
        let t = if tense == b'a' { b'i' } else { tense };
        let w = if mood == b'n' {
            want("v--pna---")
        } else {
            want(&format!("v{p}{n}{}{}*---", t as char, mood as char))
        };
        // Present indicative forms except εἶ are enclitic.
        let enclitic = t == b'p' && mood == b'i' && !(agr.person == 2 && !agr.plural);
        Piece::Lemma {
            lemma: "εἰμί".into(),
            want: w,
            enclitic,
        }
    }

    // --- clauses ----------------------------------------------------------

    /// The words of a clause, in Greek order. `antecedent`: for a relative
    /// clause, the noun it describes (its gap is already the pronoun).
    fn clause_words(&mut self, c: &Clause, antecedent: Option<Agr>) -> Vec<Piece> {
        let mut out: Vec<Piece> = Vec::new();
        let imperative = matches!(c.kind, Kind::Command | Kind::Prohibition);
        let subjunctive_kind = matches!(c.kind, Kind::Hortatory | Kind::Purpose);

        // Subject and agreement.
        let mut subj_words = Vec::new();
        let mut agr = Agr {
            person: 3,
            plural: false,
            gender: b'm',
        };
        if let Some(s) = &c.subject {
            let (w, a) = self.np(s, b'n');
            agr = a;
            // Pronoun subjects are carried by the verb ending.
            let drop = s.is_pronoun() && s.coord.is_empty() || matches!(s.kind, NpKind::Relative);
            if !drop {
                subj_words = w;
            } else if s.is_pronoun() {
                self.step(
                    "E4.pro-drop",
                    "the subject pronoun is carried by the verb ending",
                );
            }
        }
        if let Some(a) = antecedent {
            if c.gap == Some(Gap::Subject) {
                agr = a;
            }
        }
        if imperative {
            let plural = c.vocative.as_ref().is_some_and(|v| v.plural);
            agr = Agr {
                person: 2,
                plural,
                gender: b'm',
            };
        }
        // A neuter plural subject takes a singular verb.
        let mut vagr = agr;
        if agr.gender == b'n'
            && agr.plural
            && agr.person == 3
            && c.subject.as_ref().is_some_and(|s| s.coord.is_empty())
        {
            vagr.plural = false;
            self.step("E4.agreement", "neuter plural subject → singular verb");
        }

        let mood = if imperative {
            b'm'
        } else if subjunctive_kind {
            b's'
        } else if c.kind == Kind::Infinitive {
            b'n'
        } else {
            b'i'
        };
        let mut tense = Cx::tense_char(c.tense);
        if imperative || c.kind == Kind::Infinitive {
            tense = b'p';
        }
        if subjunctive_kind {
            tense = if c.verb == "have" || c.verb == "be" {
                b'p'
            } else {
                b'a'
            };
        }
        let neg_word = if mood == b'i' { "οὐ" } else { "μή" };

        // The verb itself.
        let mut verb_lemma = String::new();
        let (verb_piece, obj_case) = if c.verb == "be" {
            (Some(self.copula(tense, mood, vagr)), b'n')
        } else {
            match self.verb_choice(&c.verb) {
                Some(ch) => {
                    verb_lemma = ch.lemma.clone();
                    let p = self.verb(&ch, tense, mood, vagr, c.passive);
                    (Some(p), ch.case.unwrap_or(b'a'))
                }
                None => (Some(Cx::fixed(&format!("[{}]", c.verb))), b'a'),
            }
        };
        if c.passive {
            self.step("E4.passive", "passive verb; agent ὑπό + genitive");
        }

        // Objects, indirect object, prepositional phrases, adverbs.
        let mut middle: Vec<Piece> = Vec::new();
        if let Some(a) = &c.agent {
            middle.push(Cx::fixed("ὑπό"));
            middle.extend(self.np(a, b'g').0);
        }
        for pp in &c.preps {
            let (mut gp, mut case) = preposition(&pp.prep);
            // "throw at", "shoot at": against → ἐπί + accusative.
            if pp.prep == "at"
                && ["throw", "shoot", "hurl", "rush", "run", "charge"].contains(&c.verb.as_str())
            {
                (gp, case) = ("ἐπί", b'a');
            }
            if pp.prep == "with"
                && matches!(&pp.np.kind, NpKind::Noun(k) if INSTRUMENTS.contains(&k.as_str()))
            {
                self.step("E4.dative-of-means", "with + instrument → dative alone");
                middle.extend(self.np(&pp.np, b'd').0);
                continue;
            }
            self.step(
                "E4.preposition",
                format!(
                    "{} → {gp} + {}",
                    pp.prep,
                    match case {
                        b'g' => "genitive",
                        b'd' => "dative",
                        _ => "accusative",
                    }
                ),
            );
            middle.push(Cx::fixed(gp));
            middle.extend(self.np(&pp.np, case).0);
        }
        if let Some(io) = &c.indirect {
            self.step("E4.indirect-object", "indirect object → dative");
            middle.extend(self.np(io, b'd').0);
        }
        let mut objects: Vec<Piece> = Vec::new();
        for o in &c.objects {
            // ἀκούω: the genitive of the person heard, the accusative of the sound.
            let obj_case = if verb_lemma == "ἀκούω" && obj_case == b'a' && is_person(o) {
                self.step("E4.object-case", "ἀκούω + genitive of the person heard");
                b'g'
            } else {
                obj_case
            };
            if obj_case != b'a' {
                self.step(
                    "E4.object-case",
                    format!(
                        "the verb takes its object in the {}",
                        if obj_case == b'g' {
                            "genitive"
                        } else {
                            "dative"
                        }
                    ),
                );
            }
            objects.extend(self.np(o, if c.verb == "be" { b'n' } else { obj_case }).0);
        }
        for a in &c.adverbs {
            match self.c.lex.lookup(a, ADV) {
                Some(ch) => middle.push(Cx::fixed(&ch.lemma)),
                None => middle.push(Cx::fixed(&format!("[{a}]"))),
            }
        }

        // Copula complement.
        let mut pred = Vec::new();
        if let Some(p) = &c.pred_np {
            pred.extend(self.np(p, b'n').0);
        }
        let it_subject = matches!(
            &c.subject,
            Some(Np {
                kind: NpKind::Pronoun {
                    person: 3,
                    gender: b'n'
                },
                ..
            })
        ) && !c.pred_adjs.is_empty();
        let pagr = if it_subject {
            Agr {
                person: 3,
                plural: false,
                gender: b'n',
            }
        } else {
            agr
        };
        for (k, a) in c.pred_adjs.iter().enumerate() {
            if k > 0 {
                pred.push(Cx::fixed("καί"));
            }
            match self.adj_lemma(a) {
                Some(l) => pred.push(self.adj(&l, pagr, b'n')),
                None => pred.push(Cx::fixed(&format!("[{a}]"))),
            }
        }
        if !c.pred_adjs.is_empty() {
            self.step(
                "E4.predicate",
                "predicate adjective agrees with the subject, without the article",
            );
        }

        // Complement infinitive.
        let mut comp = Vec::new();
        if let Some(inf) = &c.complement {
            self.step("E4.infinitive", "complement infinitive");
            comp = self.clause_words(inf, None);
        }

        // Modal constructions.
        let mut verb_words: Vec<Piece> = Vec::new();
        match c.modal {
            Some(Modal::Able) => {
                let ch = Choice {
                    lemma: "δύναμαι".into(),
                    pos: b'v',
                    case: None,
                    plural: false,
                    middle: true,
                    aor_passive: false,
                    source: "modal",
                };
                let t = if c.tense == Tense::Past { b'i' } else { tense };
                self.step("E4.modal", "can / be able → δύναμαι + infinitive");
                if c.negated {
                    verb_words.push(Cx::fixed(neg_word));
                }
                verb_words.push(self.verb(&ch, t, mood, vagr, false));
                if let Some(Piece::Lemma { lemma, .. }) = verb_piece {
                    let ch = self.c.lex.lookup(&c.verb, VERB).unwrap_or(Choice {
                        lemma,
                        pos: b'v',
                        case: None,
                        plural: false,
                        middle: false,
                        aor_passive: false,
                        source: "",
                    });
                    comp.splice(0..0, objects.drain(..));
                    comp.push(self.verb(&ch, b'p', b'n', vagr, c.passive));
                }
            }
            Some(Modal::Must) => {
                self.step("E4.modal", "must → δεῖ + accusative + infinitive");
                let t = if c.tense == Tense::Past {
                    "ἔδει"
                } else {
                    "δεῖ"
                };
                verb_words.push(Cx::fixed(t));
                if let Some(s) = &c.subject {
                    subj_words.clear();
                    let (w, _) = self.np(s, b'a');
                    comp.extend(w);
                }
                comp.append(&mut objects);
                comp.append(&mut middle);
                if c.negated {
                    comp.push(Cx::fixed("μή"));
                }
                if let Some(Piece::Lemma { lemma, .. }) = verb_piece {
                    let ch = self.c.lex.lookup(&c.verb, VERB).unwrap_or(Choice {
                        lemma,
                        pos: b'v',
                        case: None,
                        plural: false,
                        middle: false,
                        aor_passive: false,
                        source: "",
                    });
                    comp.push(self.verb(&ch, b'p', b'n', vagr, c.passive));
                }
            }
            None => {
                if c.negated {
                    self.step(
                        "E4.negation",
                        format!(
                            "{} with the {}",
                            neg_word,
                            if mood == b'i' {
                                "indicative"
                            } else {
                                "non-indicative mood"
                            }
                        ),
                    );
                    verb_words.push(Cx::fixed(neg_word));
                }
                if let Some(v) = verb_piece {
                    verb_words.push(v);
                }
            }
        }

        // Question word / subordinator / relative pronoun come first.
        let mut front: Vec<Piece> = Vec::new();
        for (s, before) in &c.subs {
            if *before {
                front.extend(self.subordinate(s, c));
                front.push(Piece::Fixed(Out::punct(",")));
            }
        }
        if c.kind == Kind::Question {
            match c.wh.as_deref() {
                Some("where") => front.push(Cx::fixed("ποῦ")),
                Some("when") => front.push(Cx::fixed("πότε")),
                Some("why") => {
                    front.push(Cx::fixed("διά"));
                    front.push(Piece::Fixed(Out {
                        text: "τί".into(),
                        keep_acute: true,
                        ..Default::default()
                    }));
                }
                Some("how") => front.push(Cx::fixed("πῶς")),
                Some(w) if c.gap == Some(Gap::Object) => {
                    let neuter = w == "what";
                    let t = TIS[if neuter { 1 } else { 0 }][case_index(obj_case)];
                    front.push(Piece::Fixed(Out {
                        text: t.into(),
                        keep_acute: true,
                        ..Default::default()
                    }));
                }
                _ => {
                    if !matches!(c.subject.as_ref().map(|s| &s.kind), Some(NpKind::Wh(_))) {
                        front.push(Cx::fixed("ἆρα"));
                    }
                }
            }
            self.step("E4.question", "question word (or ἆρα) first");
        }

        // Assemble. Default order: subject – middle – objects – (pred) – verb – complement.
        let verb_final = comp.is_empty() && !imperative;
        out.extend(front);
        if imperative {
            out.extend(verb_words);
            out.extend(objects);
            out.extend(middle);
        } else {
            out.extend(subj_words);
            if verb_final {
                out.extend(objects);
                out.extend(middle);
                out.extend(pred);
                out.extend(verb_words);
            } else {
                out.extend(middle);
                out.extend(pred);
                out.extend(verb_words);
                out.extend(objects);
                out.extend(comp);
            }
        }
        for (s, before) in &c.subs {
            if !*before {
                out.extend(self.subordinate(s, c));
            }
        }
        for (conj, other) in &c.coord {
            out.push(Cx::fixed(match conj.as_str() {
                "but" => "ἀλλά",
                "or" => "ἤ",
                _ => "καί",
            }));
            let mut o = other.clone();
            o.kind = if c.kind == Kind::Question {
                Kind::Statement
            } else {
                c.kind
            };
            out.extend(self.clause_words(&o, None));
        }
        out
    }

    fn subordinate(&mut self, s: &Clause, main: &Clause) -> Vec<Piece> {
        let mut c = s.clone();
        let main_future =
            main.tense == Tense::Future || matches!(main.kind, Kind::Command | Kind::Hortatory);
        let mut out = Vec::new();
        match (s.kind, s.sub.as_deref()) {
            (Kind::Purpose, _) => {
                self.step("E4.purpose", "purpose → ἵνα + subjunctive (μή if negative)");
                out.push(Cx::fixed("ἵνα"));
                if c.subject.is_none() {
                    c.subject = main.subject.clone();
                    if let Some(sub) = &mut c.subject {
                        if !sub.is_pronoun() {
                            // The same subject as the main clause: a pronoun.
                            let (_, a) = self.np(sub, b'n');
                            *sub = Np::pronoun(a.person, a.plural, a.gender);
                        }
                    }
                }
                c.kind = Kind::Purpose;
            }
            (_, Some("if")) if main_future && s.tense == Tense::Present => {
                self.step("E4.condition", "future condition → ἐάν + subjunctive");
                out.push(Cx::fixed("ἐάν"));
                c.kind = Kind::Purpose; // subjunctive
            }
            (_, Some("if")) => {
                self.step("E4.condition", "condition → εἰ + indicative");
                out.push(Cx::fixed("εἰ"));
                c.kind = Kind::Statement;
            }
            (_, Some("when" | "whenever")) if s.tense == Tense::Present && main_future => {
                self.step("E4.temporal", "future time → ὅταν + subjunctive");
                out.push(Cx::fixed("ὅταν"));
                c.kind = Kind::Purpose;
            }
            (_, Some(w)) => {
                let g = match w {
                    "because" => "διότι",
                    "when" | "since" | "whenever" => "ἐπεί",
                    "while" | "until" => "ἕως",
                    "although" => "καίπερ",
                    _ => "ἐπεί",
                };
                self.step("E4.subordinate", format!("{w} → {g} + indicative"));
                out.push(Cx::fixed(g));
                c.kind = Kind::Statement;
            }
            _ => {}
        }
        out.extend(self.clause_words(&c, None));
        out
    }

    /// The whole sentence as Greek words (E4 + E5), before E6.
    pub fn sentence(&mut self, s: &crate::english::Sentence) -> Vec<Out> {
        let mut pieces = self.clause_words(&s.main, None);
        if let Some(v) = &s.main.vocative {
            self.step("E4.vocative", "address → ὦ + vocative");
            pieces.push(Piece::Fixed(Out::punct(",")));
            pieces.push(Cx::fixed("ὦ"));
            let (w, _) = self.np(v, b'v');
            pieces.extend(w);
        }
        pieces.push(Piece::Fixed(Out::punct(if s.end == '?' {
            ";"
        } else {
            "."
        })));
        let _ = (GENDER, NUMBER);
        self.realise(pieces)
    }
}
