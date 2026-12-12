//! Tag the reader's library (PLAN §5.5): every word of every work gets its
//! lemma and tag in context, worked out once here so the phone never has to.
//!
//! `cargo run --release -p epos-ffi --example library -- <extracted dir> <out file> [--analyzer-only]`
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
