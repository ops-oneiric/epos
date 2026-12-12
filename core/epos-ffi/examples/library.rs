//! Tag the reader's library (PLAN §5.5): every word of every work gets its
//! lemma and tag in context, worked out once here so the phone never has to.
//!
//! `cargo run --release -p epos-ffi --example library -- <extracted dir> <out file> [--analyzer-only]`
//!
//! `--treebank A.conll,B.conll` puts the treebanks' own lemma and tag on
//! every library sentence they annotate (PLAN §5.5). Give only the training
//! and development files: a path naming the test split is refused, so its
//! sentences keep the engine's analysis. `EPOS_OVERLAY_DIFF=1` prints each
//! change (form, old lemma and tag, new, treebank's) to stdout.
//!
//! `--analyzer-only` needs no trained models: each word takes its first
//! analysis that matches its accents, without context. It is for sample
//! libraries in builds without models (the iOS CI), never for the app.
//!
//! Input: the JSON files of tools/library/extract.py, in the order of
//! library/works.toml. Output: the library file (`grammar/build/library.bin`;
//! format in `epos_ffi::library`). Unit text is normalised (NFC, Greek
//! question mark and ano teleia as `;` and `·`) piece by piece between marks,
//! so that mark offsets still point where they did.
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use epos_ffi::library::{self, Unit, Work};
use epos_morph::Analyzer;
use epos_syntax::token::{normalise, tokenize};
use epos_syntax::Pipeline;

/// What works out each word's lemma and tag.
enum Tagger {
    Context(Pipeline),
    AnalyzerOnly(Analyzer),
}

impl Tagger {
    fn tag(&self, forms: &[String]) -> Vec<(String, String)> {
        match self {
            Tagger::Context(pl) => pl
                .tag(forms)
                .into_iter()
                .map(|(l, t)| (l, t.as_str().to_string()))
                .collect(),
            Tagger::AnalyzerOnly(an) => forms
                .iter()
                .map(|f| {
                    let hits = an.analyze(f);
                    match hits.iter().find(|h| h.exact).or(hits.first()) {
                        Some(h) => (
                            h.lexeme.lemma().to_string(),
                            h.entry.tag().as_str().to_string(),
                        ),
                        None => (f.clone(), "---------".to_string()),
                    }
                })
                .collect(),
        }
    }
}
use serde_json::Value;

/// Sentences end at these; a verse text with none is cut every 60 words so
/// the tagger's context stays local.
const ENDS: [&str; 4] = [".", ";", "·", "!"];
const MAX_SENTENCE: usize = 60;

fn is_word(t: &str) -> bool {
    t.chars().next().is_some_and(char::is_alphabetic)
}

/// Normalise a unit's text between its marks and move the marks' character
/// offsets to match.
fn normalise_marked(u: &mut Value) -> String {
    let raw: Vec<char> = u["text"].as_str().unwrap_or("").chars().collect();
    let empty = Vec::new();
    let marks = u["marks"].as_array().unwrap_or(&empty).clone();
    let mut text = String::new();
    let mut done = 0usize;
    let mut moved = Vec::new();
    for m in marks {
        let at = (m[0].as_u64().unwrap_or(0) as usize).clamp(done, raw.len());
        text.push_str(&normalise(&raw[done..at].iter().collect::<String>()));
        done = at;
        moved.push(serde_json::json!([text.chars().count(), m[1], m[2]]));
    }
    text.push_str(&normalise(&raw[done..].iter().collect::<String>()));
    u["marks"] = Value::Array(moved);
    text
}

struct Tagged {
    work: Value,
    /// Per unit, per token: (lemma, tag) or None for punctuation.
    analyses: Vec<Vec<Option<(String, String)>>>,
}

fn tag_work(pl: &Tagger, mut work: Value) -> Tagged {
    let units = work["units"].as_array_mut().expect("units");
    // (unit, token, form) for every word in reading order
    let mut stream: Vec<(usize, usize, String)> = Vec::new();
    let mut ends: Vec<usize> = Vec::new();
    let mut analyses: Vec<Vec<Option<(String, String)>>> = Vec::with_capacity(units.len());
    for (ui, u) in units.iter_mut().enumerate() {
        let text = normalise_marked(u);
        let toks = tokenize(&text);
        analyses.push(vec![None; toks.len()]);
        for (ti, t) in toks.iter().enumerate() {
            if is_word(&t.text) {
                stream.push((ui, ti, t.text.clone()));
            } else if ENDS.contains(&t.text.as_str()) && !stream.is_empty() {
                ends.push(stream.len());
            }
        }
        u["text"] = Value::String(text);
    }
    ends.push(stream.len());
    let mut start = 0;
    for end in ends {
        let mut s = start;
        while s < end {
            let e = end.min(s + MAX_SENTENCE);
            let forms: Vec<String> = stream[s..e].iter().map(|x| x.2.clone()).collect();
            for (k, (lemma, tag)) in pl.tag(&forms).into_iter().enumerate() {
                let (ui, ti, _) = &stream[s + k];
                analyses[*ui][*ti] = Some((lemma, tag));
            }
            s = e;
        }
        start = end;
    }
    Tagged { work, analyses }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (input, out) = (Path::new(&args[0]), Path::new(&args[1]));
    let mut files: Vec<_> = fs::read_dir(input)
        .expect("input dir")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    files.sort();
    let pl = if args.iter().any(|a| a == "--analyzer-only") {
        Tagger::AnalyzerOnly(epos_morph::load_analyzer().expect("morphology"))
    } else {
        Tagger::Context(Pipeline::load().expect("engine models"))
    };
    let next = AtomicUsize::new(0);
    let done: Mutex<Vec<Tagged>> = Mutex::new(Vec::new());
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let t0 = std::time::Instant::now();
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::SeqCst);
                let Some(path) = files.get(i) else { break };
                let work: Value =
                    serde_json::from_str(&fs::read_to_string(path).expect("read")).expect("json");
                let t = tag_work(&pl, work);
                eprintln!(
                    "[{:>5.0}s] {}",
                    t0.elapsed().as_secs_f64(),
                    t.work["id"].as_str().unwrap_or("?")
                );
                done.lock().unwrap().push(t);
            });
        }
    });
    let mut done = done.into_inner().unwrap();
    if let Some(i) = args.iter().position(|a| a == "--treebank") {
        let files: Vec<&str> = args.get(i + 1).map_or(vec![], |f| f.split(',').collect());
        let Tagger::Context(p) = &pl else {
            panic!("--treebank needs the trained models (not with --analyzer-only)")
        };
        overlay(&mut done, &files, p);
    }

    // Library order: as library/works.toml lists the works.
    let order: HashMap<String, usize> = works_order();
    done.sort_by_key(|t| order.get(t.work["id"].as_str().unwrap_or("")).copied());

    // One table of analyses for the whole library; ids from 1.
    let mut ids: HashMap<(String, String), u32> = HashMap::new();
    let mut table: Vec<(String, String)> = Vec::new();
    let mut words = 0usize;
    let mut works = Vec::new();
    for t in &done {
        let w = &t.work;
        let s = |k: &str| w[k].as_str().unwrap_or("").to_string();
        let units = w["units"].as_array().unwrap();
        let units = units
            .iter()
            .zip(&t.analyses)
            .map(|(u, an)| Unit {
                reference: u["ref"].as_str().unwrap_or("").to_string(),
                text: u["text"].as_str().unwrap_or("").to_string(),
                marks: u["marks"]
                    .as_array()
                    .map(|ms| {
                        ms.iter()
                            .map(|m| {
                                (
                                    m[0].as_u64().unwrap_or(0) as u32,
                                    m[1].as_str().unwrap_or("").to_string(),
                                    m[2].as_str().unwrap_or("").to_string(),
                                )
                            })
                            .collect()
                    })
                    .unwrap_or_default(),
                analyses: an
                    .iter()
                    .flatten()
                    .map(|k| {
                        words += 1;
                        *ids.entry(k.clone()).or_insert_with(|| {
                            table.push(k.clone());
                            table.len() as u32
                        })
                    })
                    .collect(),
            })
            .collect();
        works.push(Work {
            id: s("id"),
            author: s("author"),
            title: s("title"),
            levels: w["levels"]
                .as_array()
                .map(|l| {
                    l.iter()
                        .filter_map(|x| x.as_str().map(String::from))
                        .collect()
                })
                .unwrap_or_default(),
            units,
        });
    }
    library::write(out, &works, &table).expect("write the library");
    eprintln!(
        "{} works, {words} words, {} analyses, {:.0} s, {} bytes",
        works.len(),
        table.len(),
        t0.elapsed().as_secs_f64(),
        fs::metadata(out).map_or(0, |m| m.len())
    );
}

/// Fold a form for matching an edition against a treebank's text: no
/// accents, breathings or case, and one sigma.
fn key(form: &str) -> String {
    epos_morph::greek::fold(form)
        .chars()
        .filter(|c| c.is_alphabetic())
        .collect()
}

fn hash(words: &[String]) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    words.hash(&mut h);
    h.finish()
}

/// Replace the tagger's lemma and tag with a treebank's on each library
/// sentence it annotates: matched word for word (folded), at least four
/// words long, and found at exactly one place in the library.
///
/// A treebank's tags follow its own conventions; the library keeps the
/// engine's, which the Word Inspector matches. So a word takes the engine's
/// candidate that agrees with the treebank (as training judges agreement):
/// the tagger's own choice if it agrees, else the first that does. Where no
/// candidate agrees, the tagger's choice stays.
fn overlay(done: &mut [Tagged], files: &[&str], pl: &Pipeline) {
    use epos_syntax::tagger::{candidates, is_correct, Source};
    let eq = epos_syntax::lemma::Equivalences::load(&epos_morph::grammar_root());
    const SEED: usize = 4;
    let mut sentences = Vec::new();
    for f in files {
        assert!(
            !f.to_lowercase().contains("test"),
            "{f}: the held-out test split must not be used for the library"
        );
        let text = fs::read_to_string(f).expect("treebank");
        sentences.extend(epos_syntax::conll::read(&text));
    }
    // Every library word in reading order, per work: (unit, token, folded).
    let streams: Vec<Vec<(usize, usize, String)>> = done
        .iter()
        .map(|t| {
            let units = t.work["units"].as_array().unwrap();
            let mut out = Vec::new();
            for (ui, u) in units.iter().enumerate() {
                for (ti, tok) in tokenize(u["text"].as_str().unwrap_or(""))
                    .iter()
                    .enumerate()
                {
                    if is_word(&tok.text) {
                        out.push((ui, ti, key(&tok.text)));
                    }
                }
            }
            out
        })
        .collect();
    let mut index: HashMap<u64, Vec<(u32, u32)>> = HashMap::new();
    for (w, s) in streams.iter().enumerate() {
        let keys: Vec<String> = s.iter().map(|x| x.2.clone()).collect();
        for p in 0..keys.len().saturating_sub(SEED - 1) {
            index
                .entry(hash(&keys[p..p + SEED]))
                .or_default()
                .push((w as u32, p as u32));
        }
    }
    let (mut matched, mut words, mut ambiguous, mut changed, mut unresolved) = (0, 0, 0, 0, 0);
    for s in &sentences {
        let gold: Vec<&epos_syntax::conll::Gold> =
            s.tokens.iter().filter(|g| is_word(&g.form)).collect();
        if gold.len() < SEED {
            continue;
        }
        let keys: Vec<String> = gold.iter().map(|g| key(&g.form)).collect();
        let Some(starts) = index.get(&hash(&keys[..SEED])) else {
            continue;
        };
        let hits: Vec<(usize, usize)> = starts
            .iter()
            .map(|&(w, p)| (w as usize, p as usize))
            .filter(|&(w, p)| {
                let st = &streams[w];
                p + keys.len() <= st.len()
                    && st[p..p + keys.len()]
                        .iter()
                        .zip(&keys)
                        .all(|(a, b)| a.2 == *b)
            })
            .collect();
        if hits.len() != 1 {
            ambiguous += usize::from(hits.len() > 1);
            continue;
        }
        let (w, p) = hits[0];
        for (k, g) in gold.iter().enumerate() {
            let (ui, ti, _) = streams[w][p + k];
            let slot = &mut done[w].analyses[ui][ti];
            let cands = candidates(&pl.analyzer, &pl.tagger.memory, &g.form, None);
            let agree = |c: &epos_syntax::tagger::Cand| is_correct(&eq, c, &g.lemma, &g.tag);
            let current = slot.as_ref().and_then(|(l, t)| {
                cands
                    .iter()
                    .find(|c| c.lemma == *l && c.tag.as_str() == t.as_str())
            });
            if current.is_some_and(agree) {
                continue;
            }
            // A new lemma must be one the analyzer derives from the form: the
            // treebanks' own slips (ἂν lemmatised ἐν) stay out.
            let analysable = |c: &epos_syntax::tagger::Cand| {
                current.is_some_and(|cur| cur.lemma == c.lemma)
                    || pl
                        .analyzer
                        .analyze(&g.form)
                        .iter()
                        .any(|h| eq.same(h.lexeme.lemma(), &c.lemma))
            };
            // Of those that agree, the closest: the treebank's lemma exactly
            // (δίκαιος, not the name Δίκαιος); then the analyzer's own
            // reading, whose tag the Word Inspector shows; then the
            // treebank's tag exactly.
            let gold_lemma = epos_syntax::tagger::acute(&g.lemma);
            let closeness = |c: &&epos_syntax::tagger::Cand| {
                (
                    c.lemma == gold_lemma,
                    matches!(c.src, Source::Analyzer | Source::Variant),
                    c.tag.as_str() == g.tag.as_str(),
                )
            };
            let Some(c) = cands
                .iter()
                .filter(|c| agree(c) && analysable(c))
                .max_by_key(closeness)
            else {
                unresolved += 1;
                continue;
            };
            let new = (c.lemma.clone(), c.tag.as_str().to_string());
            if let (Some(old), Ok(_)) = (slot.as_ref(), std::env::var("EPOS_OVERLAY_DIFF")) {
                println!(
                    "{}\t{}\t{}\t{}\t{}\t{}\t{}",
                    g.form,
                    old.0,
                    old.1,
                    new.0,
                    new.1,
                    g.lemma,
                    g.tag.as_str()
                );
            }
            *slot = Some(new);
            changed += 1;
        }
        matched += 1;
        words += gold.len();
    }
    eprintln!(
        "treebanks: {} sentences, {matched} found in the library ({words} words: {changed} analyses changed, {unresolved} with no engine analysis that agrees), {ambiguous} found more than once",
        sentences.len()
    );
}

/// The position of each work id in library/works.toml (or `EPOS_WORKS`).
fn works_order() -> HashMap<String, usize> {
    let path = std::env::var("EPOS_WORKS")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../library/works.toml"));
    let text = fs::read_to_string(&path).unwrap_or_default();
    text.lines()
        .filter_map(|l| l.strip_prefix("id = \"").and_then(|r| r.strip_suffix('"')))
        .enumerate()
        .map(|(i, id)| (id.to_string(), i))
        .collect()
}
