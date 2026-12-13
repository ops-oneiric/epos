//! Build the lessons file (PLAN §5.5, M10): `grammar/learn/lessons.toml`
//! checked against the reference grammar and the engine, with example
//! sentences from the library, written as `build/lessons.json`.
//!
//! `cargo run --release -p epos-ffi --example lessons -- <lessons.toml> <out.json> [library.bin]`
//!
//! Translation sentences come from `sentences.tsv` beside the lessons
//! file: every Greek answer must pass Check my Greek, and how often the
//! composer reaches one is printed (`EPOS_SENTENCES_DIFF=1` lists misses).
//!
//! Checks, failing the build: every topic id is in `build/reference.json`;
//! every tag pattern is well formed; every drill lemma is in the lexicon and
//! has forms that match the drill's patterns.
//!
//! Examples: sentences of 5–16 words in one unit of the library with a word
//! whose lemma and tag match the lesson's `examples`. Attic prose first
//! (Xenophon, Plato), then Aristotle, the tragedians, the New Testament and
//! the Septuagint, Homer last; within that, sentences with the fewest rare
//! words. A sentence needs a finite verb (no fragments such as answers), and
//! at most two come from one work; one per lemma when the lesson names no
//! lemmas, else an even share. Lessons that name no lemmas skip `SKIP`.
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

use epos_ffi::learn::{patterns, Pattern};
use epos_ffi::library;
use epos_syntax::tagger::acute;
use serde_json::{json, Value};

const MAX_EXAMPLES: usize = 6;
const MIN_WORDS: usize = 5;
const MAX_WORDS: usize = 16;
/// Lemmas ranked below this in the library count as rare.
const COMMON: usize = 1500;
/// Irregular and impersonal verbs that would crowd out the regular ones a
/// lesson without lemmas is about.
const SKIP: &[&str] = &[
    "εἰμί",
    "φημί",
    "χρή",
    "δεῖ",
    "εἶπον",
    "ἐρῶ",
    "οἶδα",
    "ἔοικα",
    "εἶμι",
    "ἔπω",
];

fn author_rank(author: &str) -> u8 {
    match author {
        "Xenophon" | "Plato" => 0,
        "Aristotle" => 1,
        "Sophocles" | "Euripides" | "Aeschylus" => 2,
        "New Testament" | "Septuagint" => 3,
        _ => 4,
    }
}

fn strings(v: &Value) -> Vec<String> {
    v.as_array()
        .map(|a| {
            a.iter()
                .filter_map(|s| s.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

fn topic_titles(reference: &Value, out: &mut HashMap<String, String>) {
    match reference {
        Value::Object(m) => {
            if let (Some(id), Some(title)) = (
                m.get("id").and_then(Value::as_str),
                m.get("title").and_then(Value::as_str),
            ) {
                out.insert(id.to_string(), title.to_string());
            }
            m.values().for_each(|v| topic_titles(v, out));
        }
        Value::Array(a) => a.iter().for_each(|v| topic_titles(v, out)),
        _ => {}
    }
}

struct Spec {
    lemmas: HashSet<String>,
    tags: Vec<Pattern>,
    bare: bool,
    /// The sentence must also have another word of one of these lemmas, or
    /// with a tag that matches one of these patterns.
    with: HashSet<String>,
    with_tags: Vec<Pattern>,
}

/// A candidate example, ordered by preference (the hash spreads ties).
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Candidate {
    author: u8,
    rare: usize,
    hash: u64,
    work: usize,
    unit: usize,
    /// Byte spans: the sentence, and the word in the unit's text.
    sentence: (usize, usize),
    word: (usize, usize),
    lemma: String,
    tag: String,
}

fn hash(s: &str, n: usize) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325 ^ n as u64;
    for b in s.bytes() {
        h = (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
    }
    h
}

fn utf16(s: &str) -> usize {
    s.encode_utf16().count()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 2 {
        eprintln!("usage: lessons <lessons.toml> <out.json> [library.bin]");
        std::process::exit(2);
    }
    let text = fs::read_to_string(&args[0]).expect("read lessons");
    let parsed: toml::Value = toml::from_str(&text).expect("parse lessons");
    let lessons: Value = serde_json::to_value(&parsed["lesson"]).expect("lessons");
    let lessons = lessons.as_array().expect("[[lesson]]").clone();

    let root = epos_morph::grammar_root();
    let reference: Value = serde_json::from_str(
        &fs::read_to_string(root.join("build/reference.json")).expect("read reference.json"),
    )
    .expect("parse reference.json");
    let mut titles = HashMap::new();
    topic_titles(&reference, &mut titles);

    let mut problems = Vec::new();
    let mut ids = HashSet::new();
    let mut specs: Vec<Option<Spec>> = Vec::new();
    for l in &lessons {
        let id = l["id"].as_str().unwrap_or("?");
        if !ids.insert(id.to_string()) {
            problems.push(format!("{id}: lesson id used twice"));
        }
        for t in strings(&l["topics"]) {
            if !titles.contains_key(&t) {
                problems.push(format!("{id}: no topic \"{t}\""));
            }
        }
        if let Some(d) = l.get("drill") {
            let tags = strings(&d["tags"]);
            for k in strings(&d["kinds"]) {
                if k != "parse" && k != "produce" {
                    problems.push(format!("{id}: no drill kind \"{k}\""));
                }
            }
            for lemma in strings(&d["lemmas"]) {
                let reply: Value = serde_json::from_str(&epos_ffi::call(
                    &json!({"op": "drill", "lemmas": [lemma], "tags": tags, "count": 1, "seed": 1})
                        .to_string(),
                ))
                .unwrap();
                if reply["ok"] != true {
                    problems.push(format!("{id}: drill {lemma}: {}", reply["error"]));
                }
            }
        }
        specs.push(match l.get("examples") {
            Some(e) => match patterns(&strings(&e["tags"])) {
                Ok(tags) => match patterns(&strings(&e["with_tags"])) {
                    Ok(with_tags) => Some(Spec {
                        lemmas: strings(&e["lemmas"]).into_iter().collect(),
                        tags,
                        bare: e["bare"] == true,
                        with: strings(&e["with"]).into_iter().collect(),
                        with_tags,
                    }),
                    Err(err) => {
                        problems.push(format!("{id}: {err}"));
                        None
                    }
                },
                Err(err) => {
                    problems.push(format!("{id}: {err}"));
                    None
                }
            },
            None => None,
        });
    }
    // Translation sentences (sentences.tsv beside the lessons file): every
    // Greek answer passes Check my Greek; how often the composer reaches
    // one of them is measured, not required.
    let mut sentences: HashMap<String, Vec<Value>> = HashMap::new();
    let (mut n_sentences, mut composed) = (0, 0);
    let tsv = Path::new(&args[0]).with_file_name("sentences.tsv");
    if let Ok(text) = fs::read_to_string(&tsv) {
        let call = |req: Value| -> Value {
            serde_json::from_str(&epos_ffi::call(&req.to_string())).unwrap()
        };
        for line in text
            .lines()
            .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        {
            let cols: Vec<&str> = line.split('\t').collect();
            let [lesson, english, greek] = cols[..] else {
                problems.push(format!("sentences.tsv: not three columns: {line}"));
                continue;
            };
            if !ids.contains(lesson) {
                problems.push(format!("sentences.tsv: no lesson \"{lesson}\""));
            }
            let answers: Vec<&str> = greek.split(" | ").map(str::trim).collect();
            for a in &answers {
                let r = call(json!({"op": "check", "text": a}));
                if r["errors"].as_u64() != Some(0) {
                    problems.push(format!("sentences.tsv: {a}: {}", r["issues"]));
                }
            }
            let c = call(json!({"op": "compose", "text": english}));
            let greek_out: String = c["sentences"]
                .as_array()
                .map(|s| {
                    s.iter()
                        .filter_map(|x| x["greek"].as_str())
                        .collect::<Vec<_>>()
                        .join(" ")
                })
                .unwrap_or_default();
            let m = call(json!({"op": "mark", "text": greek_out, "answers": answers}));
            let composes = m["verdict"] == "right";
            n_sentences += 1;
            composed += usize::from(composes);
            if std::env::var_os("EPOS_SENTENCES_DIFF").is_some() && !composes {
                println!("{lesson}\t{english}\t{greek_out}\t{}", answers[0]);
            }
            sentences
                .entry(lesson.to_string())
                .or_default()
                .push(json!({
                    "english": english, "greek": answers, "composes": composes,
                }));
        }
    }
    if !problems.is_empty() {
        for p in &problems {
            eprintln!("lessons: {p}");
        }
        std::process::exit(1);
    }

    let mut found: Vec<Vec<Candidate>> = vec![Vec::new(); lessons.len()];
    let mut works = Vec::new();
    if let Some(lib) = args.get(2) {
        let lib = Path::new(lib);
        // Library frequency of each lemma, for "rare".
        let mut freq: HashMap<String, usize> = HashMap::new();
        library::scan(lib, |u| {
            for w in &u.words {
                *freq.entry(w.2.to_string()).or_default() += 1;
            }
        })
        .expect("scan library");
        let mut ranked: Vec<(&String, &usize)> = freq.iter().collect();
        ranked.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
        let common: HashSet<String> = ranked
            .iter()
            .take(COMMON)
            .map(|(l, _)| (*l).clone())
            .collect();

        library::scan(lib, |u| {
            if u.index == 0 {
                works.push((
                    u.work.id.clone(),
                    u.work.author.clone(),
                    u.work.title.clone(),
                ));
            }
            let work = works.len() - 1;
            let author = author_rank(&u.work.author);
            // Sentences: spans between full stops, question marks and
            // the high stop.
            let mut start = 0;
            let mut w = 0;
            for (i, ch) in u.text.char_indices().chain([(u.text.len(), '.')]) {
                if !matches!(ch, '.' | ';' | '·' | '!') {
                    continue;
                }
                let end = (i + ch.len_utf8()).min(u.text.len());
                let first = w;
                while w < u.words.len() && u.words[w].0 < end {
                    w += 1;
                }
                let words = &u.words[first..w];
                let span = (start, end);
                start = end;
                if words.len() < MIN_WORDS || words.len() > MAX_WORDS {
                    continue;
                }
                let s = &u.text[span.0..span.1];
                if s.contains(['[', ']', '<', '>', '†', '*', '⟨', '⟩'])
                    || words.iter().any(|w| w.2.is_empty() || w.3.starts_with('-'))
                {
                    continue;
                }
                let finite = |t: &str| {
                    t.starts_with('v')
                        && matches!(t.as_bytes().get(4), Some(b'i' | b's' | b'o' | b'm'))
                };
                if !words.iter().any(|w| finite(w.3)) {
                    continue;
                }
                let rare = words.iter().filter(|w| !common.contains(w.2)).count();
                for (k, spec) in specs.iter().enumerate() {
                    let Some(spec) = spec else { continue };
                    for (j, &(a, b, lemma, tag)) in words.iter().enumerate() {
                        let lemma_ok = if spec.lemmas.is_empty() {
                            !SKIP.contains(&lemma)
                        } else {
                            spec.lemmas.contains(lemma)
                        };
                        let after_article = j > 0 && words[j - 1].3.starts_with('l');
                        // An uninflected word is written as its lemma (or
                        // starts with it, as ἐάνπερ): a check on the tagger.
                        let surface = || acute(&u.text[a..b]).to_lowercase();
                        let written =
                            !matches!(tag.as_bytes().first(), Some(b'c' | b'd' | b'r' | b'g'))
                                || surface().starts_with(lemma);
                        let company = (spec.with.is_empty() && spec.with_tags.is_empty())
                            || words.iter().enumerate().any(|(i, w)| {
                                i != j
                                    && (spec.with.contains(w.2)
                                        || spec.with_tags.iter().any(|p| p.matches(w.3)))
                            });
                        if lemma_ok
                            && !(spec.bare && after_article)
                            && spec.tags.iter().any(|p| p.matches(tag))
                            && written
                            && company
                        {
                            found[k].push(Candidate {
                                author,
                                rare,
                                hash: hash(s, k),
                                work,
                                unit: u.index,
                                sentence: span,
                                word: (a, b),
                                lemma: lemma.to_string(),
                                tag: tag.to_string(),
                            });
                            // Keep memory in bounds: only the best survive.
                            if found[k].len() > 40_000 {
                                found[k].sort();
                                found[k].truncate(10_000);
                            }
                            break;
                        }
                    }
                }
            }
        })
        .expect("scan library");
    }

    // The chosen examples need their text: read each unit again.
    let mut chosen: Vec<Vec<Candidate>> = Vec::new();
    for (mut c, spec) in found.into_iter().zip(&specs) {
        let named = spec.as_ref().map_or(0, |s| s.lemmas.len());
        let per = if named == 0 {
            1
        } else {
            MAX_EXAMPLES.div_ceil(named)
        };
        c.sort();
        let mut per_work: HashMap<usize, usize> = HashMap::new();
        let mut per_lemma: HashMap<String, usize> = HashMap::new();
        let mut out = Vec::new();
        for cand in c {
            let w = per_work.entry(cand.work).or_default();
            let l = per_lemma.entry(cand.lemma.clone()).or_default();
            if *w >= 2 || *l >= per {
                continue;
            }
            *w += 1;
            *l += 1;
            out.push(cand);
            if out.len() == MAX_EXAMPLES {
                break;
            }
        }
        chosen.push(out);
    }
    let wanted: HashSet<(usize, usize)> =
        chosen.iter().flatten().map(|c| (c.work, c.unit)).collect();
    let mut texts: HashMap<(usize, usize), String> = HashMap::new();
    if let Some(lib) = args.get(2) {
        let mut work = usize::MAX;
        library::scan(Path::new(lib), |u| {
            if u.index == 0 {
                work = work.wrapping_add(1);
            }
            if wanted.contains(&(work, u.index)) {
                texts.insert((work, u.index), u.text.to_string());
            }
        })
        .expect("scan library");
    }

    let mut out = Vec::new();
    let mut total = 0;
    for (l, picks) in lessons.iter().zip(&chosen) {
        let mut lesson = l.clone();
        lesson["topics"] = json!(strings(&l["topics"])
            .iter()
            .map(|t| json!({"id": t, "title": titles[t]}))
            .collect::<Vec<_>>());
        lesson["sentences"] = json!(sentences
            .get(l["id"].as_str().unwrap_or(""))
            .cloned()
            .unwrap_or_default());
        let examples: Vec<Value> = picks
            .iter()
            .map(|c| {
                let text = &texts[&(c.work, c.unit)];
                let raw = &text[c.sentence.0..c.sentence.1];
                let lead = raw.len() - raw.trim_start().len();
                let s0 = c.sentence.0 + lead;
                let (id, author, title) = &works[c.work];
                json!({
                    "work": id, "author": author, "title": title, "unit": c.unit,
                    "text": raw.trim(),
                    "at": utf16(&text[s0..c.word.0]),
                    "len": utf16(&text[c.word.0..c.word.1]),
                    "lemma": c.lemma, "tag": c.tag,
                })
            })
            .collect();
        if l.get("examples").is_some() && examples.is_empty() && args.len() > 2 {
            eprintln!("lessons: {}: no examples found", l["id"]);
        }
        total += examples.len();
        lesson["examples"] = json!(examples);
        out.push(lesson);
    }
    fs::write(
        &args[1],
        serde_json::to_string(&json!({ "lessons": out })).unwrap(),
    )
    .expect("write lessons.json");
    eprintln!(
        "{} lessons, {total} examples, {n_sentences} sentences ({composed} composed by the engine) → {}",
        out.len(),
        args[1]
    );
}
