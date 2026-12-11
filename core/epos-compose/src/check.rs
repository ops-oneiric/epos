//! "Check my Greek": rule-based analysis of a Greek sentence written by a
//! learner (PLAN §9.2). Every word is looked up in the morphology engine;
//! the sentence is re-finished with the E6 sandhi rules and compared word by
//! word; and a few grammatical rules are checked over the analyses:
//!
//! - unknown words and impossible accents or breathings;
//! - grave, enclitic accents, movable ν, οὐ/οὐκ/οὐχ, ἐκ/ἐξ, elision;
//! - article–noun agreement;
//! - preposition government;
//! - subject–verb agreement (in simple clauses);
//! - οὐ / μή.
//!
//! The grammatical rules are conservative: a problem is reported only when
//! no reading of the words involved would be correct, so ambiguous words
//! never produce false alarms. "Errors" are mistakes; "notes" are matters
//! of style (an optional movable ν, an unelided vowel).

use epos_morph::analyzer::{Analyzer, Hit};
use epos_morph::greek::{fold, normalize_input};
use epos_morph::tag::{Tag, CASE, GENDER, MOOD, NUMBER, PERSON, POS};
use unicode_normalization::UnicodeNormalization;

use crate::sandhi::{self, initial_vowel, strip_accents, Out, ELIDE};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    Error,
    Note,
}

#[derive(Clone, Debug)]
pub struct Issue {
    /// Index into `Report::words`.
    pub word: usize,
    pub severity: Severity,
    pub rule: &'static str,
    pub message: String,
    pub suggestion: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Report {
    pub words: Vec<String>,
    pub issues: Vec<Issue>,
    /// The sentence with every suggestion applied.
    pub corrected: String,
    /// False when the input has no accents at all: accents are then not checked.
    pub accents_checked: bool,
}

impl Report {
    pub fn errors(&self) -> usize {
        self.issues
            .iter()
            .filter(|i| i.severity == Severity::Error)
            .count()
    }
}

const ACUTE: char = '\u{0301}';
const GRAVE: char = '\u{0300}';
const CIRC: char = '\u{0342}';
const PUNCT: &[char] = &[
    '.', ',', ';', '·', '\u{0387}', '\u{037E}', ':', '!', '?', '"', '«', '»', '(', ')', '—', '“',
    '”',
];
const APOSTROPHES: &[char] = &['\'', '’', '᾽', '\u{02BC}', '᾿'];
/// Enclitic forms, unaccented (for recognising a chain: μού ἐστιν).
const ENCLITIC_FORMS: &[&str] = &[
    "εἰμι",
    "ἐσμεν",
    "ἐστε",
    "ἐστι",
    "ἐστιν",
    "εἰσι",
    "εἰσιν",
    "φημι",
    "φησι",
    "φησιν",
    "φαμεν",
    "φατε",
    "φασι",
    "φασιν",
    "μου",
    "μοι",
    "με",
    "σου",
    "σοι",
    "σε",
    "τις",
    "τι",
    "τινος",
    "τινι",
    "τινα",
    "τινες",
    "τινων",
    "τισι",
    "τισιν",
    "τινας",
    "του",
    "τῳ",
    "γε",
    "τε",
    "τοι",
    "που",
    "ποτε",
    "πως",
    "πω",
];

/// Nouns that are masculine or feminine (ὁ/ἡ θεός, παῖς, ἵππος …).
const COMMON_GENDER: &[&str] = &[
    "θεός",
    "παῖς",
    "ἵππος",
    "ἄνθρωπος",
    "βοῦς",
    "κύων",
    "ἔλαφος",
    "ἄρκτος",
    "ὄνος",
    "τροφός",
    "ἀλεκτρυών",
    "ὄρνις",
    "ἀρχιτέκτων",
];
const POSTPOSITIVES: &[&str] = &["μέν", "δέ", "γάρ", "οὖν", "τε", "γε", "δή", "τοίνυν"];

/// Split into words and punctuation marks.
pub fn tokenize(text: &str) -> Vec<(String, bool)> {
    let mut out = Vec::new();
    for chunk in text.nfc().collect::<String>().split_whitespace() {
        let mut word = String::new();
        let mut trailing = Vec::new();
        for ch in chunk.chars() {
            if PUNCT.contains(&ch) {
                if word.is_empty() {
                    out.push((ch.to_string(), true));
                } else {
                    trailing.push(ch);
                }
            } else {
                for p in trailing.drain(..) {
                    word.push(p);
                }
                word.push(ch);
            }
        }
        if !word.is_empty() {
            // Unify apostrophes for elision.
            let w: String = word
                .chars()
                .map(|c| if APOSTROPHES.contains(&c) { '’' } else { c })
                .collect();
            out.push((w, false));
        }
        for p in trailing {
            let p = if p == '\u{037E}' { ';' } else { p };
            out.push((p.to_string(), true));
        }
    }
    out
}

fn accent_marks(s: &str) -> usize {
    s.nfd().filter(|c| [ACUTE, GRAVE, CIRC].contains(c)).count()
}

/// Grave written as acute, case kept.
fn acute(s: &str) -> String {
    s.nfd()
        .map(|c| if c == GRAVE { ACUTE } else { c })
        .collect::<String>()
        .nfc()
        .collect()
}

/// The last accent mark removed (ἄνθρωπός → ἄνθρωπος).
fn drop_last_accent(s: &str) -> String {
    let mut d: Vec<char> = s.nfd().collect();
    if let Some(i) = d.iter().rposition(|c| [ACUTE, GRAVE].contains(c)) {
        d.remove(i);
    }
    d.into_iter().collect::<String>().nfc().collect()
}

fn recapitalise(model: &str, s: &str) -> String {
    if model.starts_with(char::is_uppercase) {
        let mut c = s.chars();
        c.next()
            .map(|f| f.to_uppercase().chain(c).collect())
            .unwrap_or_default()
    } else {
        s.to_string()
    }
}

/// Is this reading an enclitic? `bare`: the word was written unaccented.
fn is_enclitic(lemma: &str, surface: &str, tag: &Tag, bare: bool) -> bool {
    let present_ind = tag.get(MOOD) == b'i' && tag.get(3) == b'p';
    let second_sg = tag.get(PERSON) == b'2' && tag.get(NUMBER) == b's';
    match lemma {
        "εἰμί" | "φημί" => present_ind && !second_sg,
        "τις" | "γε" | "τε" | "τοι" | "περ" => true,
        "ποτέ" | "πού" | "πώς" | "ποθέν" | "ποί" | "πω" | "που" | "πως" => {
            bare
        }
        "ἐγώ" | "σύ" => bare && ["μου", "μοι", "με", "σου", "σοι", "σε"].contains(&surface),
        _ => false,
    }
}

/// What the checker knows about one word.
#[derive(Clone, Debug, Default)]
struct Word {
    /// The citation form fed to E6 (case as typed).
    base: Out,
    /// Readings: (lemma, tag).
    readings: Vec<(String, Tag)>,
    known: bool,
    /// Already reported (unknown word, impossible accent).
    reported: bool,
}

fn readings(hits: &[Hit]) -> Vec<(String, Tag)> {
    let mut r: Vec<(String, Tag)> = hits
        .iter()
        .map(|h| (h.lexeme.lemma().to_string(), h.entry.tag()))
        .collect();
    r.sort();
    r.dedup();
    r
}

pub struct Checker<'a> {
    an: &'a Analyzer,
}

impl<'a> Checker<'a> {
    pub fn new(an: &'a Analyzer) -> Self {
        Checker { an }
    }

    /// Does `form` exist with this lemma and tag?
    fn has_form(&self, form: &str, lemma: &str, tag: &Tag) -> bool {
        self.an
            .analyze(form)
            .iter()
            .any(|h| h.exact && h.lexeme.lemma() == lemma && h.entry.tag() == *tag)
    }

    fn word(
        &self,
        tok: &str,
        issues: &mut Vec<Issue>,
        idx: usize,
        accents: bool,
        before_enclitic: bool,
    ) -> Word {
        let norm = normalize_input(tok);
        let hits = self.an.analyze(tok);
        if hits.is_empty() {
            issues.push(Issue {
                word: idx,
                severity: Severity::Error,
                rule: "unknown",
                message: "not a form the morphology engine knows".into(),
                suggestion: None,
            });
            return Word {
                base: Out::word(acute(tok)),
                reported: true,
                ..Default::default()
            };
        }
        // An enclitic before another enclitic carries an acute (μού ἐστιν).
        let bare = accent_marks(tok) == 0 || before_enclitic && accent_marks(tok) == 1;
        let exact: Vec<Hit> = hits.iter().copied().filter(|h| h.exact).collect();
        let mut w = Word {
            known: true,
            ..Default::default()
        };
        let mut text = acute(tok);
        let mut chosen: Vec<Hit> = Vec::new();
        if !exact.is_empty() {
            chosen = exact;
        } else if accent_marks(tok) >= 2 {
            // A host with a second accent from a following enclitic.
            let plain = drop_last_accent(tok);
            let e: Vec<Hit> = self
                .an
                .analyze(&plain)
                .into_iter()
                .filter(|h| h.exact)
                .collect();
            if !e.is_empty() {
                text = acute(&plain);
                chosen = e;
            }
        }
        if chosen.is_empty() {
            // An enclitic written without its citation accent (ἐστι, ποτε).
            let enc: Vec<Hit> = hits
                .iter()
                .copied()
                .filter(|h| {
                    strip_accents(&normalize_input(h.entry.surface())) == strip_accents(&norm)
                        && is_enclitic(h.lexeme.lemma(), h.entry.surface(), &h.entry.tag(), bare)
                })
                .collect();
            if let Some(h) = enc.first() {
                text = if norm.starts_with("ἔστ") {
                    acute(tok)
                } else {
                    recapitalise(tok, h.entry.surface())
                };
                chosen = enc;
            }
        }
        if chosen.is_empty() {
            w.readings = readings(&hits);
            // Spelling variants (ττ/σσ, deictic -ί), elided words (whose
            // accent moves back: ἔμ’) and οὔ standing alone are not judged.
            let same_letters = hits.iter().any(|h| fold(h.entry.surface()) == fold(tok));
            let alone = ["οὔ", "οὔκ", "οὔχ"].contains(&norm.as_str());
            if accents && same_letters && !tok.ends_with('’') && !alone {
                let mut alts: Vec<String> = hits
                    .iter()
                    .filter(|h| !h.elided)
                    .map(|h| recapitalise(tok, h.entry.surface()))
                    .collect();
                alts.sort();
                alts.dedup();
                alts.truncate(4);
                issues.push(Issue {
                    word: idx,
                    severity: Severity::Error,
                    rule: "accent",
                    message: if alts.is_empty() {
                        "the accent or breathing is not possible on this form".into()
                    } else {
                        format!("accent or breathing: {}?", alts.join(" / "))
                    },
                    suggestion: (alts.len() == 1).then(|| alts[0].clone()),
                });
                w.reported = true;
            }
            w.base = Out::word(text);
            return w;
        }
        w.readings = readings(&chosen);
        let h = chosen
            .iter()
            .find(|h| is_enclitic(h.lexeme.lemma(), h.entry.surface(), &h.entry.tag(), bare))
            .unwrap_or(&chosen[0]);
        let (lemma, tag) = (h.lexeme.lemma().to_string(), h.entry.tag());
        // ἔστι(ν) written with its accent: existence or possibility.
        let enclitic =
            is_enclitic(&lemma, h.entry.surface(), &tag, bare) && !norm.starts_with("ἔστ");
        let lower = normalize_input(&text);
        // Forms E6 derives from a base: οὐκ/οὐχ, ἐξ, elided ἀλλ’ ἀπ’ …
        if lower == "οὐκ" || lower == "οὐχ" {
            text = recapitalise(tok, "οὐ");
        } else if lower == "ἐξ" {
            text = recapitalise(tok, "ἐκ");
        } else if text.ends_with('’') {
            if let Some((full, _, _)) = ELIDE.iter().find(|(f, p, a)| {
                (normalize_input(p) == lower || normalize_input(a) == lower)
                    && chosen.iter().any(|h| h.lexeme.lemma() == *f)
            }) {
                text = recapitalise(tok, full);
            }
        }
        let mut with_nu = None;
        if !text.ends_with('’') {
            if let Some(stem) = text.strip_suffix('ν') {
                if self.has_form(stem, &lemma, &tag) {
                    with_nu = Some(text.clone());
                    text = stem.to_string();
                }
            } else {
                let nu = format!("{text}ν");
                if self.has_form(&nu, &lemma, &tag) {
                    with_nu = Some(nu);
                }
            }
        }
        w.base = Out {
            text,
            with_nu,
            enclitic,
            punct: false,
            keep_acute: ["τίς", "τί"].contains(&lower.as_str())
                && chosen
                    .iter()
                    .any(|h| ["τίς", "τί"].contains(&h.lexeme.lemma())),
        };
        w
    }

    pub fn check(&self, sentence: &str) -> Report {
        let toks = tokenize(sentence);
        let accents = toks.iter().any(|(t, p)| !p && accent_marks(t) > 0);
        let mut issues = Vec::new();
        let words: Vec<Word> = toks
            .iter()
            .enumerate()
            .map(|(i, (t, p))| {
                if *p {
                    Word {
                        base: Out::punct(t.clone()),
                        ..Default::default()
                    }
                } else {
                    let before_enclitic = toks.get(i + 1).is_some_and(|(n, p)| {
                        !p && ENCLITIC_FORMS.contains(&strip_accents(&normalize_input(n)).as_str())
                    });
                    self.word(t, &mut issues, i, accents, before_enclitic)
                }
            })
            .collect();
        let bases: Vec<Out> = words.iter().map(|w| w.base.clone()).collect();
        let expected = sandhi::apply(&bases);
        let mut fixed: Vec<Out> = bases.clone();
        for (i, ((tok, punct), exp)) in toks.iter().zip(&expected).enumerate() {
            fixed[i].text = tok.clone();
            if *punct || words[i].reported {
                continue;
            }
            let e = exp.text.nfc().collect::<String>();
            if e == *tok {
                continue;
            }
            let next = toks.get(i + 1).filter(|(_, p)| !p).map(|(t, _)| t.as_str());
            let issue = self.sandhi_issue(tok, &e, next, &words, i, accents);
            if let Some(mut issue) = issue {
                issue.word = i;
                fixed[i].text = e.clone();
                issue.suggestion = Some(e);
                issues.push(issue);
            }
        }
        self.grammar(&toks, &words, &mut issues);
        issues.sort_by_key(|i| i.word);
        for is in &issues {
            if let Some(s) = &is.suggestion {
                fixed[is.word].text = s.clone();
            }
        }
        Report {
            words: toks.into_iter().map(|(t, _)| t).collect(),
            issues,
            corrected: sandhi::join(&fixed),
            accents_checked: accents,
        }
    }

    /// Classify a difference between what was written and what E6 expects.
    fn sandhi_issue(
        &self,
        tok: &str,
        exp: &str,
        next: Option<&str>,
        words: &[Word],
        i: usize,
        accents: bool,
    ) -> Option<Issue> {
        let issue = |severity, rule, message: &str| {
            Some(Issue {
                word: i,
                severity,
                rule,
                message: message.into(),
                suggestion: None,
            })
        };
        let (ft, fe) = (fold(tok), fold(exp));
        let next_vowel = next.and_then(initial_vowel).is_some();
        if ft != fe {
            if fe == format!("{ft}ν") {
                // Required in -σι, -ε, ἐστί; optional in -ει, -η (ᾔδει(ν)).
                let required = ft.ends_with('ι') && !ft.ends_with("ει") || ft.ends_with('ε');
                return if next_vowel && required {
                    issue(Severity::Error, "movable-nu", "movable ν before a vowel")
                } else {
                    issue(
                        Severity::Note,
                        "movable-nu",
                        "movable ν is usual at the end of a clause",
                    )
                };
            }
            if ft == format!("{fe}ν") {
                return issue(
                    Severity::Note,
                    "movable-nu",
                    "movable ν is usually dropped before a consonant",
                );
            }
            if fe.starts_with("ου") && ft.starts_with("ου") {
                return issue(
                    Severity::Error,
                    "ou",
                    "οὐ before a consonant, οὐκ before a smooth breathing, οὐχ before a rough one",
                );
            }
            if fe.starts_with("εκ") && ft.starts_with("εκ") || fe == "εξ" || ft == "εξ" {
                return issue(
                    Severity::Error,
                    "ek",
                    "ἐκ before a consonant, ἐξ before a vowel",
                );
            }
            if exp.ends_with('’') && !tok.ends_with('’') {
                return issue(Severity::Note, "elision", "usually elided before a vowel");
            }
            if tok.ends_with('’') {
                next?;
                return issue(
                    Severity::Error,
                    "elision",
                    "elide only before a vowel; before a rough breathing π τ κ become φ θ χ",
                );
            }
            return issue(Severity::Error, "sandhi", "form changes in running text");
        }
        if !accents || tok.ends_with('’') {
            return None;
        }
        // Same letters: an accent difference. Not judged: chains of
        // enclitics (οἷόν τέ σοι), an enclitic after an elided word, and
        // accented ἐστί, whose use varies between editions.
        let enc = |k: usize| words.get(k).is_some_and(|w| w.base.enclitic);
        let chain = (enc(i) || enc(i + 1)) && (enc(i + 2) || i > 0 && enc(i - 1) && enc(i));
        let after_elision = i > 0 && enc(i) && words[i - 1].base.text.ends_with('’');
        let accented_esti = enc(i) && fold(tok).starts_with("εστ") && accent_marks(tok) > 0;
        if chain || after_elision || accented_esti {
            return None;
        }
        let near_enclitic =
            words[i].base.enclitic || words.get(i + 1).is_some_and(|w| w.base.enclitic);
        if near_enclitic {
            let msg = if words[i].base.enclitic {
                "an enclitic loses its accent, except a two-syllable one after a paroxytone"
            } else if accent_marks(exp) > accent_marks(tok) {
                "before an enclitic, a proparoxytone or properispomenon takes a second acute"
            } else {
                "before an enclitic, a final acute stays acute"
            };
            return issue(Severity::Error, "enclitic", msg);
        }
        if acute(tok) == acute(exp) {
            return if exp.contains(GRAVE) || exp.nfd().any(|c| c == GRAVE) {
                issue(
                    Severity::Error,
                    "grave",
                    "an acute on the last syllable becomes grave before another word",
                )
            } else {
                issue(
                    Severity::Error,
                    "grave",
                    "a grave is written only before another word",
                )
            };
        }
        issue(Severity::Error, "accent", "accent")
    }

    fn grammar(&self, toks: &[(String, bool)], words: &[Word], issues: &mut Vec<Issue>) {
        let n = toks.len();
        // The next word, skipping postpositive particles.
        let after = |i: usize| -> Option<usize> {
            let mut j = i + 1;
            while j < n && !toks[j].1 && POSTPOSITIVES.contains(&acute(&toks[j].0).as_str()) {
                j += 1;
            }
            (j < n && !toks[j].1).then_some(j)
        };
        let nominal = |t: &Tag| {
            matches!(t.get(POS), b'n' | b'a' | b'p' | b'm' | b'l')
                || t.get(POS) == b'v' && t.get(MOOD) == b'p'
        };
        let only_nominal = |w: &Word| {
            w.known && !w.readings.is_empty() && w.readings.iter().all(|(_, t)| nominal(t))
        };
        let gender_ok = |a: u8, b: u8| a == b || b == b'-' || a == b'-' || (b == b'c' && a != b'n');

        for i in 0..n {
            if toks[i].1 || !words[i].known {
                continue;
            }
            let w = &words[i];
            // Article agreement with the next word.
            let arts: Vec<&Tag> = w
                .readings
                .iter()
                .filter(|(l, t)| l == "ὁ" && t.get(POS) == b'l')
                .map(|(_, t)| t)
                .collect();
            if !arts.is_empty()
                && w.readings
                    .iter()
                    .all(|(_, t)| !matches!(t.get(POS), b'v' | b'r' | b'd'))
            {
                // Not judged: ὁ μέν / οἱ δέ (the article as a pronoun); an
                // attributive genitive or pronoun in between (τὴν τούτων
                // γνώμην, τῶν σφίσι συμφερόντων); an articular infinitive.
                let j = i + 1;
                let infinitive_later = toks[j.min(n)..]
                    .iter()
                    .zip(&words[j.min(n)..])
                    .take_while(|((_, p), _)| !p)
                    .any(|(_, w)| w.readings.iter().any(|(_, t)| t.get(MOOD) == b'n'));
                let neuter_sg = arts
                    .iter()
                    .any(|a| a.get(GENDER) == b'n' && a.get(NUMBER) == b's');
                if j < n && !toks[j].1 && !(neuter_sg && infinitive_later) {
                    let nw = &words[j];
                    let next_is_article = nw.readings.iter().any(|(_, t)| t.get(POS) == b'l')
                        // Names and numerals decline irregularly or not at all.
                        || toks[j].0.starts_with(char::is_uppercase)
                        || nw.readings.iter().any(|(_, t)| t.get(POS) == b'm');
                    let in_between = nw.readings.iter().any(|(_, t)| {
                        t.get(CASE) == b'g' || t.get(POS) == b'p' && t.get(CASE) == b'd'
                    });
                    let common = nw
                        .readings
                        .iter()
                        .any(|(l, _)| COMMON_GENDER.contains(&l.as_str()));
                    if only_nominal(nw) && !next_is_article && !in_between {
                        let ok = arts.iter().any(|a| {
                            nw.readings.iter().any(|(_, t)| {
                                t.get(CASE) == a.get(CASE)
                                    && (t.get(NUMBER) == a.get(NUMBER) || t.get(NUMBER) == b'-')
                                    && (common || gender_ok(a.get(GENDER), t.get(GENDER)))
                            })
                        });
                        if !ok {
                            issues.push(Issue {
                                word: i,
                                severity: Severity::Error,
                                rule: "agreement",
                                message: format!(
                                    "the article {} does not agree with {} in case, number and gender",
                                    toks[i].0, toks[j].0
                                ),
                                suggestion: None,
                            });
                        }
                    }
                }
            }
            // Preposition government.
            let preps: Vec<(&str, &str)> = w
                .readings
                .iter()
                .filter(|(_, t)| t.get(POS) == b'r')
                .filter_map(|(l, _)| government(l).map(|g| (l.as_str(), g)))
                .collect();
            if !preps.is_empty() && w.readings.iter().all(|(_, t)| t.get(POS) == b'r') {
                if let Some(j) = after(i) {
                    // After a preposition, a word that can be the article is.
                    let rs: Vec<&Tag> = {
                        let arts: Vec<&Tag> = words[j]
                            .readings
                            .iter()
                            .filter(|(l, t)| l == "ὁ" && t.get(POS) == b'l')
                            .map(|(_, t)| t)
                            .collect();
                        if arts.is_empty() {
                            words[j].readings.iter().map(|(_, t)| t).collect()
                        } else {
                            arts
                        }
                    };
                    let cased = rs.iter().all(|t| nominal(t) && t.get(CASE) != b'-');
                    if words[j].known && !rs.is_empty() && cased {
                        let governs = |rs: &[&Tag]| {
                            preps.iter().any(|(_, g)| {
                                rs.iter().any(|t| g.as_bytes().contains(&t.get(CASE)))
                            })
                        };
                        // εἰς Καΰστρου πεδίον: a genitive may stand before its noun.
                        let mut ok = governs(&rs);
                        if !ok && rs.iter().any(|t| t.get(CASE) == b'g') {
                            ok = if j + 1 < n && !toks[j + 1].1 {
                                let r2: Vec<&Tag> =
                                    words[j + 1].readings.iter().map(|(_, t)| t).collect();
                                governs(&r2) || !r2.iter().all(|t| nominal(t))
                            } else {
                                true
                            };
                        }
                        if !ok {
                            let (lemma, g) = preps[0];
                            issues.push(Issue {
                                word: j,
                                severity: Severity::Error,
                                rule: "government",
                                message: format!("{lemma} takes the {}", case_names(g)),
                                suggestion: None,
                            });
                        }
                    }
                }
            }
            // οὐ with an imperative or subjunctive.
            let lower = normalize_input(&toks[i].0);
            if ["οὐ", "οὐκ", "οὐχ"].contains(&lower.as_str()) {
                if let Some(j) = after(i) {
                    let nw = &words[j];
                    let modal = !nw.readings.is_empty()
                        && nw
                            .readings
                            .iter()
                            .all(|(_, t)| t.get(POS) == b'v' && matches!(t.get(MOOD), b'm' | b's'));
                    if modal && normalize_input(&toks[j].0) != "μή" {
                        issues.push(Issue {
                            word: i,
                            severity: Severity::Error,
                            rule: "negation",
                            message: "an imperative or subjunctive is negated with μή".into(),
                            suggestion: Some(recapitalise(&toks[i].0, "μή")),
                        });
                    }
                }
            }
            // μή with an indicative in a plain statement.
            if lower == "μή" && !licenses_me(toks, words) {
                if let Some(j) = after(i) {
                    let nw = &words[j];
                    let indicative = !nw.readings.is_empty()
                        && nw
                            .readings
                            .iter()
                            .all(|(_, t)| t.get(POS) == b'v' && t.get(MOOD) == b'i');
                    if indicative {
                        let next_vowel = initial_vowel(&toks[j].0);
                        let ou = match next_vowel {
                            None => "οὐ",
                            Some(false) => "οὐκ",
                            Some(true) => "οὐχ",
                        };
                        issues.push(Issue {
                            word: i,
                            severity: Severity::Error,
                            rule: "negation",
                            message: "a statement of fact is negated with οὐ".into(),
                            suggestion: Some(recapitalise(&toks[i].0, ou)),
                        });
                    }
                }
            }
        }
        self.subject_verb(toks, words, issues);
    }

    /// Subject–verb agreement, only in a clause with one finite verb, one
    /// article-marked or pronoun subject, and nothing that complicates it.
    fn subject_verb(&self, toks: &[(String, bool)], words: &[Word], issues: &mut Vec<Issue>) {
        let mut start = 0;
        while start < toks.len() {
            let mut end = start;
            while end < toks.len() && !toks[end].1 {
                end += 1;
            }
            self.clause_agreement(toks, words, start, end, issues);
            start = end + 1;
        }
    }

    fn clause_agreement(
        &self,
        toks: &[(String, bool)],
        words: &[Word],
        start: usize,
        end: usize,
        issues: &mut Vec<Issue>,
    ) {
        const BLOCK: &[&str] = &[
            "καί",
            "τε",
            "ἤ",
            "οὐδέ",
            "μηδέ",
            "οὔτε",
            "μήτε",
            "ὅτι",
            "ἐπεί",
            "ὅτε",
            "εἰ",
            "ἐάν",
            "ἵνα",
            "ὅπως",
            "ὡς",
            "διότι",
            "ὥστε",
            "ὅταν",
            "ἐπειδή",
            "ὦ",
            "πρίν",
        ];
        let range = start..end;
        if range.clone().any(|i| {
            let l = acute(&normalize_input(&toks[i].0));
            BLOCK.contains(&l.as_str())
                || words[i].readings.iter().any(|(lem, _)| {
                    ["ὅς", "ὅστις", "ὅσπερ", "ὅσος", "οἷος"].contains(&lem.as_str())
                })
        }) {
            return;
        }
        let finite = |w: &Word| {
            !w.readings.is_empty()
                && w.readings
                    .iter()
                    .all(|(_, t)| t.get(POS) == b'v' && matches!(t.get(MOOD), b'i' | b's' | b'o'))
        };
        let verbs: Vec<usize> = range.clone().filter(|&i| finite(&words[i])).collect();
        if verbs.len() != 1 {
            return;
        }
        let v = verbs[0];
        // Subjects: (person, number, neuter, index).
        let mut subjects: Vec<(u8, u8, bool, usize)> = Vec::new();
        for i in range.clone() {
            let l = normalize_input(&toks[i].0);
            let pron = match l.as_str() {
                "ἐγώ" => Some((b'1', b's')),
                "σύ" => Some((b'2', b's')),
                "ἡμεῖς" => Some((b'1', b'p')),
                "ὑμεῖς" => Some((b'2', b'p')),
                _ => None,
            };
            if let Some((p, num)) = pron {
                subjects.push((p, num, false, i));
                continue;
            }
            let num = match l.as_str() {
                "ὁ" | "ἡ" => b's',
                "οἱ" | "αἱ" => b'p',
                _ => continue,
            };
            let Some(j) = (i + 1 < end).then_some(i + 1) else {
                continue;
            };
            let nw = &words[j];
            if nw.readings.iter().any(|(_, t)| {
                matches!(t.get(POS), b'n' | b'a') && t.get(CASE) == b'n' && t.get(NUMBER) == num
            }) {
                // Name the noun phrase (οἱ παῖδες), not the article alone.
                subjects.push((b'3', num, false, j));
            }
        }
        // A neuter plural subject (τά …) is ambiguous with the accusative: skipped.
        if subjects.len() != 1 {
            return;
        }
        let (person, number, neuter, si) = subjects[0];
        let ok = words[v].readings.iter().any(|(_, t)| {
            let tn = t.get(NUMBER);
            t.get(PERSON) == person && (tn == number || tn == b'd' || neuter && tn == b's')
        });
        if !ok {
            issues.push(Issue {
                word: v,
                severity: Severity::Error,
                rule: "agreement",
                message: format!(
                    "the verb does not agree with its subject {} in person and number",
                    if si > 0 && matches!(toks[si - 1].0.as_str(), "ὁ" | "ἡ" | "οἱ" | "αἱ")
                    {
                        format!("{} {}", toks[si - 1].0, toks[si].0)
                    } else {
                        toks[si].0.clone()
                    }
                ),
                suggestion: None,
            });
        }
    }
}

/// Cases a preposition takes: g, d, a.
fn government(lemma: &str) -> Option<&'static str> {
    Some(match lemma {
        "ἐν" => "d",
        "σύν" | "ξύν" => "d",
        "εἰς" | "ἐς" => "a",
        "ἐκ" | "ἐξ" | "ἀπό" | "πρό" | "ἀντί" | "ἄνευ" => "g",
        "διά" | "μετά" | "κατά" | "ὑπέρ" => "ga",
        "ἀμφί" => "gda",
        "περί" | "ἐπί" | "παρά" | "πρός" | "ὑπό" => "gda",
        _ => return None,
    })
}

fn case_names(g: &str) -> String {
    let names: Vec<&str> = g
        .bytes()
        .map(|c| match c {
            b'g' => "genitive",
            b'd' => "dative",
            _ => "accusative",
        })
        .collect();
    match names.len() {
        1 => names[0].to_string(),
        _ => format!(
            "{} or {}",
            names[..names.len() - 1].join(", "),
            names[names.len() - 1]
        ),
    }
}

/// Is there anything in the sentence that allows μή with an indicative
/// (conditions, purpose, fear, generic relatives, questions, wishes)?
fn licenses_me(toks: &[(String, bool)], words: &[Word]) -> bool {
    const WORDS: &[&str] = &[
        "εἰ",
        "ἐάν",
        "ἤν",
        "ἄν",
        "ἵνα",
        "ὅπως",
        "ὅταν",
        "ὅτε",
        "ἐπειδάν",
        "ὥστε",
        "ἆρα",
        "μῶν",
        "πρίν",
        "εἴθε",
        "ὅρα",
        "ὁρᾶτε",
    ];
    toks.iter().zip(words).any(|((t, p), w)| {
        (*p && t == ";")
            || WORDS.contains(&acute(&normalize_input(t)).as_str())
            || w.readings.iter().any(|(l, _)| {
                [
                    "ὅς",
                    "ὅστις",
                    "φοβέω",
                    "φοβέομαι",
                    "δέδοικα",
                    "δείδω",
                    "εὐλαβέομαι",
                ]
                .contains(&l.as_str())
            })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens() {
        let t = tokenize("ἀλλ' οὐκ ἔστιν, ὦ φίλε.");
        let words: Vec<&str> = t.iter().map(|(w, _)| w.as_str()).collect();
        assert_eq!(words, ["ἀλλ’", "οὐκ", "ἔστιν", ",", "ὦ", "φίλε", "."]);
    }

    #[test]
    fn cases() {
        assert_eq!(case_names("gda"), "genitive, dative or accusative");
        assert_eq!(case_names("d"), "dative");
    }
}
