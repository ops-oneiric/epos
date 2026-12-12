//! L2: morphological disambiguation (PLAN §9.1). For each token the
//! analyzer proposes (lemma, tag) candidates; an averaged perceptron with
//! readable features (the candidate's tag and lemma, the previous choices,
//! the neighbouring words and their candidates, agreement with a preceding
//! article) picks one, left to right.
//!
//! A memory of forms seen in the training treebank adds candidates the
//! analyzer lacks (mostly proper names and lemmatisation conventions), and
//! a suffix table guesses tags for words neither knows.

use crate::lemma::Equivalences;
use crate::perceptron::{feat, Model, Scorer, Trainer};
use epos_morph::tag::*;
use epos_morph::{Analyzer, Src, Tag};
use std::collections::HashMap;
use std::io::{self, Read, Write};

#[derive(Clone, Debug, PartialEq)]
pub struct Cand {
    pub lemma: String,
    pub tag: Tag,
    pub src: Source,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Analyzer,
    /// An analysis of a variant form (accepted but not generated).
    Variant,
    /// Seen with this form in the training treebank.
    Memory,
    /// Guessed from the word's ending.
    Guess,
    Punct,
}

impl Source {
    fn byte(self) -> u8 {
        match self {
            Source::Analyzer => b'a',
            Source::Variant => b'v',
            Source::Memory => b'm',
            Source::Guess => b'g',
            Source::Punct => b'p',
        }
    }
}

pub fn lower(s: &str) -> String {
    s.chars().flat_map(char::to_lowercase).collect()
}

fn is_punct(form: &str) -> bool {
    form.chars().all(|c| !c.is_alphabetic())
}

/// Forms and endings seen in training.
#[derive(Default)]
pub struct Memory {
    forms: HashMap<String, Vec<(String, Tag, u32)>>,
    suffixes: HashMap<String, Vec<(Tag, u32)>>,
}

fn suffix(form: &str) -> String {
    let f = epos_morph::greek::fold(form);
    let c: Vec<char> = f.chars().collect();
    c[c.len().saturating_sub(4)..].iter().collect()
}

/// Closed classes are never guessed for an unknown word.
fn open_class(t: &Tag) -> bool {
    matches!(t.get(POS), b'n' | b'v' | b'a')
}

impl Memory {
    pub fn add(&mut self, form: &str, lemma: &str, tag: Tag) {
        let v = self.forms.entry(lower(form)).or_default();
        match v.iter_mut().find(|(l, t, _)| l == lemma && *t == tag) {
            Some(x) => x.2 += 1,
            None => v.push((lemma.to_string(), tag, 1)),
        }
        if open_class(&tag) {
            let s = self.suffixes.entry(suffix(form)).or_default();
            match s.iter_mut().find(|(t, _)| *t == tag) {
                Some(x) => x.1 += 1,
                None => s.push((tag, 1)),
            }
        }
    }

    pub fn finish(&mut self) {
        for v in self.suffixes.values_mut() {
            v.sort_by_key(|x| std::cmp::Reverse(x.1));
            v.truncate(8);
        }
    }

    fn write(&self, out: &mut impl Write) -> io::Result<()> {
        let mut text = String::new();
        let mut forms: Vec<_> = self.forms.iter().collect();
        forms.sort_by(|a, b| a.0.cmp(b.0));
        for (f, v) in forms {
            for (l, t, n) in v {
                text.push_str(&format!("F\t{f}\t{l}\t{}\t{n}\n", t.as_str()));
            }
        }
        let mut sufs: Vec<_> = self.suffixes.iter().collect();
        sufs.sort_by(|a, b| a.0.cmp(b.0));
        for (s, v) in sufs {
            for (t, n) in v {
                text.push_str(&format!("S\t{s}\t{}\t{n}\n", t.as_str()));
            }
        }
        out.write_all(&(text.len() as u64).to_le_bytes())?;
        out.write_all(text.as_bytes())
    }

    fn read(inp: &mut impl Read) -> io::Result<Memory> {
        let mut b8 = [0u8; 8];
        inp.read_exact(&mut b8)?;
        let mut buf = vec![0u8; u64::from_le_bytes(b8) as usize];
        inp.read_exact(&mut buf)?;
        let text = String::from_utf8(buf).map_err(|e| io::Error::other(e.to_string()))?;
        let mut m = Memory::default();
        for line in text.lines() {
            let c: Vec<&str> = line.split('\t').collect();
            match (c.first(), c.len()) {
                (Some(&"F"), 5) => m.forms.entry(c[1].into()).or_default().push((
                    c[2].into(),
                    Tag::parse(c[3]).unwrap_or(Tag::new(b'-')),
                    c[4].parse().unwrap_or(1),
                )),
                (Some(&"S"), 4) => m.suffixes.entry(c[1].into()).or_default().push((
                    Tag::parse(c[2]).unwrap_or(Tag::new(b'-')),
                    c[3].parse().unwrap_or(1),
                )),
                _ => {}
            }
        }
        Ok(m)
    }
}

/// Candidate analyses of one form. `held_out` removes one occurrence of a
/// training token from the memory (leave-one-out), so that training sees
/// the memory as it will be for unseen text.
/// A lemma is cited with an acute, never the grave of running text
/// (καὶ → καί, Ἰσραὴλ → Ἰσραήλ).
pub fn acute(w: &str) -> String {
    use unicode_normalization::UnicodeNormalization;
    if !w.nfd().any(|c| c == '\u{300}') {
        return w.to_string();
    }
    w.nfd()
        .map(|c| if c == '\u{300}' { '\u{301}' } else { c })
        .nfc()
        .collect()
}

pub fn candidates(
    an: &Analyzer,
    mem: &Memory,
    form: &str,
    held_out: Option<(&str, Tag)>,
) -> Vec<Cand> {
    if is_punct(form) {
        return vec![Cand {
            lemma: form.to_string(),
            tag: Tag::new(b'u'),
            src: Source::Punct,
        }];
    }
    let mut out: Vec<Cand> = Vec::new();
    let push = |c: Cand, out: &mut Vec<Cand>| {
        if !out.iter().any(|x| x.lemma == c.lemma && x.tag == c.tag) {
            out.push(c);
        }
    };
    let hits = an.analyze(form);
    // An analysis whose accents match the input beats one that only matches
    // without them, for the same tag (ἐν: the preposition ἐν, not epic ἔν).
    let exact: Vec<Tag> = hits
        .iter()
        .filter(|h| h.exact)
        .map(|h| h.entry.tag())
        .collect();
    // Lemmas the analyzer reaches only by ignoring accents where another
    // lemma with the same tag matches exactly: the treebanks sometimes give
    // them (ποῦ lemmatised πού), but the accent rules them out.
    let inexact: Vec<(String, Tag)> = hits
        .iter()
        .filter(|h| !h.exact && exact.contains(&h.entry.tag()))
        .map(|h| (h.lexeme.lemma().to_string(), h.entry.tag()))
        .filter(|(l, t)| {
            !hits
                .iter()
                .any(|h| h.exact && h.entry.tag() == *t && h.lexeme.lemma() == l)
        })
        .collect();
    let exact_lemmas: Vec<String> = hits
        .iter()
        .filter(|h| h.exact)
        .map(|h| h.lexeme.lemma().to_string())
        .collect();
    for h in hits
        .iter()
        .filter(|h| h.exact || !exact.contains(&h.entry.tag()))
    {
        let src = if h.entry.src() == Src::Variant {
            Source::Variant
        } else {
            Source::Analyzer
        };
        push(
            Cand {
                lemma: h.lexeme.lemma().to_string(),
                tag: h.entry.tag(),
                src,
            },
            &mut out,
        );
    }
    if let Some(v) = mem.forms.get(&lower(form)) {
        // For each tag, only the lemma the treebanks give most often: a
        // minority lemma (ἐν lemmatised εἰς in some Homeric annotation)
        // must not compete with the usual one.
        let count = |l: &str, t: Tag| {
            v.iter()
                .filter(|(l2, t2, _)| l2 == l && *t2 == t)
                .map(|x| x.2)
                .sum::<u32>()
                - u32::from(held_out.is_some_and(|(hl, ht)| hl == l && ht == t))
        };
        for (l, t, n) in v {
            let own = held_out.is_some_and(|(hl, ht)| hl == l && ht == *t);
            if inexact.iter().any(|(il, it)| il == &acute(l) && it == t) {
                continue;
            }
            if own && *n <= 1 {
                continue;
            }
            let c = count(l, *t);
            // ...unless the analyzer reads the form exactly as that lemma
            // (interrogative ποῦ, which some annotation lemmatises πού).
            if !exact_lemmas.iter().any(|e| e == l)
                && v.iter()
                    .any(|(l2, t2, _)| *t2 == *t && l2 != l && count(l2, *t) > c)
            {
                continue;
            }
            push(
                Cand {
                    lemma: acute(l),
                    tag: *t,
                    src: Source::Memory,
                },
                &mut out,
            );
        }
    }
    // A word written in lower case is not read as a name when a common
    // word has the same analysis (ἵππον: ἵππος "horse", not Ἵππος).
    if !form.chars().next().is_some_and(char::is_uppercase) {
        let upper = |l: &str| l.chars().next().is_some_and(char::is_uppercase);
        let common: Vec<Tag> = out
            .iter()
            .filter(|c| !upper(&c.lemma))
            .map(|c| c.tag)
            .collect();
        out.retain(|c| !upper(&c.lemma) || !common.contains(&c.tag));
    }
    if out.is_empty() {
        let lemma = acute(form.trim_end_matches(crate::token::ELISION));
        let tags = mem.suffixes.get(&suffix(form)).cloned().unwrap_or_default();
        for (t, _) in tags.iter().take(6) {
            out.push(Cand {
                lemma: lemma.clone(),
                tag: *t,
                src: Source::Guess,
            });
        }
        if out.is_empty() {
            out.push(Cand {
                lemma,
                tag: Tag::new(b'n'),
                src: Source::Guess,
            });
        }
    }
    out
}

/// Coarse class: part of speech with mood (verbs) or case (nominals).
fn ext(t: &Tag) -> [u8; 3] {
    [t.get(POS), t.get(MOOD), t.get(CASE)]
}

const BOS: [u8; 3] = *b"<s>";

pub struct Context<'a> {
    pub forms: &'a [String],
    pub lower: Vec<String>,
    pub cands: &'a [Vec<Cand>],
}

impl<'a> Context<'a> {
    pub fn new(forms: &'a [String], cands: &'a [Vec<Cand>]) -> Self {
        Context {
            forms,
            lower: forms.iter().map(|f| lower(f)).collect(),
            cands,
        }
    }
}

pub fn features(
    out: &mut Vec<u64>,
    cx: &Context,
    i: usize,
    c: &Cand,
    p1: Option<&Cand>,
    p2: Option<&Cand>,
) {
    out.clear();
    let t = c.tag.0;
    let e = ext(&c.tag);
    let pe1 = p1.map_or(BOS, |p| ext(&p.tag));
    let pe2 = p2.map_or(BOS, |p| ext(&p.tag));
    let w = cx.lower[i].as_bytes();
    let lem = c.lemma.as_bytes();
    let suf = suffix(&cx.forms[i]);
    out.push(feat(1, &[&t]));
    out.push(feat(2, &[&t[..1]]));
    out.push(feat(3, &[lem]));
    out.push(feat(4, &[lem, &t]));
    out.push(feat(5, &[w, &t]));
    out.push(feat(6, &[suf.as_bytes(), &t]));
    out.push(feat(7, &[p1.map_or(b"<s>".as_slice(), |p| &p.tag.0), &t]));
    out.push(feat(8, &[&pe1, &e]));
    out.push(feat(9, &[&pe2, &pe1, &e]));
    let prev_w = if i > 0 {
        cx.lower[i - 1].as_bytes()
    } else {
        b"<s>"
    };
    let next_w = cx
        .lower
        .get(i + 1)
        .map_or(b"</s>".as_slice(), |s| s.as_bytes());
    out.push(feat(10, &[prev_w, &e]));
    out.push(feat(11, &[next_w, &e]));
    out.push(feat(12, &[&[c.src.byte()], &t[..1]]));
    out.push(feat(13, &[&[t[NUMBER], t[GENDER], t[CASE]]]));
    out.push(feat(14, &[lem, &pe1[..1]]));
    let cap = cx.forms[i].starts_with(char::is_uppercase);
    out.push(feat(15, &[&[u8::from(cap), u8::from(i == 0)], &t[..1]]));
    if let Some(next) = cx.cands.get(i + 1) {
        let mut seen: Vec<[u8; 3]> = Vec::new();
        for n in next {
            let ne = ext(&n.tag);
            if !seen.contains(&ne) {
                seen.push(ne);
                out.push(feat(16, &[&ne, &e]));
            }
        }
        if next.len() == 1 {
            out.push(feat(17, &[&next[0].tag.0, &e]));
        }
    }
    if let Some(p) = p1 {
        if matches!(p.tag.get(POS), b'l' | b'a' | b'p') {
            let agree = [
                u8::from(p.tag.get(CASE) == t[CASE]),
                u8::from(p.tag.get(NUMBER) == t[NUMBER]),
                u8::from(p.tag.get(GENDER) == t[GENDER] || p.tag.get(GENDER) == b'-'),
            ];
            out.push(feat(18, &[&[p.tag.get(POS)], &agree, &t[..1]]));
        }
        if p.tag.get(POS) == b'r' {
            out.push(feat(19, &[p.lemma.as_bytes(), &[t[CASE]]]));
        }
    }
    // Two back: article + (adjective) + noun.
    if let Some(p) = p2 {
        if p.tag.get(POS) == b'l' {
            let agree = [
                u8::from(p.tag.get(CASE) == t[CASE]),
                u8::from(p.tag.get(NUMBER) == t[NUMBER]),
            ];
            out.push(feat(20, &[&agree, &t[..1]]));
        }
    }
}

pub struct Tagger<S> {
    pub model: S,
    pub memory: Memory,
}

impl<S: Scorer> Tagger<S> {
    /// Choose one candidate per token, left to right.
    pub fn tag(&self, cx: &Context) -> Vec<usize> {
        let mut chosen: Vec<usize> = Vec::with_capacity(cx.forms.len());
        let mut fv = Vec::new();
        for i in 0..cx.forms.len() {
            let p1 = i.checked_sub(1).map(|j| &cx.cands[j][chosen[j]]);
            let p2 = i.checked_sub(2).map(|j| &cx.cands[j][chosen[j]]);
            let mut best = (0, f32::NEG_INFINITY);
            for (k, c) in cx.cands[i].iter().enumerate() {
                features(&mut fv, cx, i, c, p1, p2);
                let s = self.model.score(&fv);
                if s > best.1 {
                    best = (k, s);
                }
            }
            chosen.push(best.0);
        }
        chosen
    }
}

impl Tagger<Model> {
    pub fn write(&self, out: &mut impl Write) -> io::Result<()> {
        out.write_all(b"EPOSTAG2")?;
        self.model.write(out)?;
        self.memory.write(out)
    }

    pub fn read(inp: &mut impl Read) -> io::Result<Self> {
        let mut magic = [0u8; 8];
        inp.read_exact(&mut magic)?;
        if &magic != b"EPOSTAG2" {
            return Err(epos_morph::format_error(
                "tagger model",
                b"EPOSTAG2",
                &magic,
            ));
        }
        Ok(Tagger {
            model: Model::read(inp)?,
            memory: Memory::read(inp)?,
        })
    }

    /// Load a model file: the weights stay in the mapped file.
    pub fn load(path: &std::path::Path) -> io::Result<Self> {
        let bytes = crate::perceptron::map_file(path)?;
        let b = AsRef::<[u8]>::as_ref(&*bytes);
        if b.get(..8) != Some(b"EPOSTAG2".as_slice()) {
            return Err(epos_morph::format_error("tagger model", b"EPOSTAG2", b));
        }
        let mut at = 8;
        let model = Model::in_place(&bytes, &mut at)?;
        let memory = Memory::read(&mut &b[at..])?;
        Ok(Tagger { model, memory })
    }
}

/// A training sentence: forms, gold lemmas and tags, and candidates.
pub struct Example {
    pub forms: Vec<String>,
    pub cands: Vec<Vec<Cand>>,
    /// Indices of the candidates that agree with the gold analysis.
    pub correct: Vec<Vec<usize>>,
}

pub fn is_correct(eq: &Equivalences, c: &Cand, lemma: &str, tag: &Tag) -> bool {
    if tag.get(POS) == b'u' {
        return c.src == Source::Punct;
    }
    eq.same(&c.lemma, lemma) && c.tag.matches_gold(tag)
}

pub fn train(examples: &[Example], memory: Memory, epochs: usize) -> Tagger<Model> {
    let mut tg = Tagger {
        model: Trainer::default(),
        memory,
    };
    let mut fv = Vec::new();
    let mut gv = Vec::new();
    let mut order: Vec<usize> = (0..examples.len()).collect();
    let mut seed: u64 = 0x2545_f491_4f6c_dd1d;
    for epoch in 0..epochs {
        // Deterministic shuffle (xorshift).
        for i in (1..order.len()).rev() {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            order.swap(i, (seed % (i as u64 + 1)) as usize);
        }
        let mut right = 0usize;
        let mut total = 0usize;
        for &e in &order {
            let ex = &examples[e];
            let cx = Context::new(&ex.forms, &ex.cands);
            let mut chosen: Vec<usize> = Vec::with_capacity(ex.forms.len());
            for i in 0..ex.forms.len() {
                let p1 = i.checked_sub(1).map(|j| &ex.cands[j][chosen[j]]);
                let p2 = i.checked_sub(2).map(|j| &ex.cands[j][chosen[j]]);
                let mut scores = Vec::with_capacity(ex.cands[i].len());
                for c in &ex.cands[i] {
                    features(&mut fv, &cx, i, c, p1, p2);
                    scores.push(tg.model.score(&fv));
                }
                let best = argmax(&scores);
                tg.model.tick();
                if !ex.correct[i].is_empty() {
                    total += 1;
                    if ex.correct[i].contains(&best) {
                        right += 1;
                    } else {
                        let target = *ex.correct[i]
                            .iter()
                            .max_by(|a, b| scores[**a].total_cmp(&scores[**b]))
                            .unwrap();
                        features(&mut gv, &cx, i, &ex.cands[i][target], p1, p2);
                        features(&mut fv, &cx, i, &ex.cands[i][best], p1, p2);
                        tg.model.update(&gv, 1.0);
                        tg.model.update(&fv, -1.0);
                    }
                }
                chosen.push(best);
            }
        }
        eprintln!(
            "tagger epoch {}: {:.2}% of resolvable tokens right",
            epoch + 1,
            100.0 * right as f64 / total.max(1) as f64
        );
    }
    Tagger {
        model: tg.model.average(1e-4),
        memory: tg.memory,
    }
}

fn argmax(s: &[f32]) -> usize {
    let mut best = 0;
    for (i, v) in s.iter().enumerate() {
        if *v > s[best] {
            best = i;
        }
    }
    best
}
