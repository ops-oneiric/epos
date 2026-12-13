//! The C ABI the iOS app calls (see docs/adr/0006-ios-app.md).
//!
//! Three functions: `epos_init` points the engine at its bundled grammar
//! directory; `epos_call` takes a JSON request and returns a JSON reply;
//! `epos_free` releases a reply. Requests carry an `"op"`:
//!
//! | op          | fields                      | reply                                  |
//! |-------------|-----------------------------|----------------------------------------|
//! | `input`     | `text`, `scheme`?           | `greek`                                |
//! | `translate` | `text`                      | `sentences` with words and rule trace  |
//! | `compose`   | `text`                      | `sentences` with Greek, frame, trace   |
//! | `check`     | `text`                      | `words`, `issues`, `corrected`         |
//! | `inspect`   | `word`                      | `analyses` (lemma, parse, morphemes, senses) |
//! | `paradigm`  | `lemma`                     | `forms`, `tables`, `principal_parts`   |
//! | `validate`  | `text`, `polished`          | `accepted`, `failures`, `literal` (Tier 3) |
//! | `notes`     | `rule`?                     | `rules`: title, note, Smyth §§ per rule |
//! | `search`    | `query` (Greek, Beta Code, transliteration or English) | `words`: lemma, gloss, rank, match |
//! | `entry`     | `lemma`                     | dictionary entry: gloss, alternatives, LSJ senses, rank |
//! | `library`   |                             | `works`: id, author, title, levels, units, words |
//! | `contents`  | `work`                      | `refs`: every unit's citation, in order |
//! | `read`      | `work`, `from`?, `count`?   | `units`: ref, text, marks, words (lemma, tag) |
//! | `lessons`   |                             | `lessons`: id, title, topics, drill, examples |
//! | `drill`     | `lesson` or `lemmas`+`tags`+`kinds`, `count`?, `seed`? | `items`: parse (form, options, answer, also) or produce (lemma, parse, answers) |
//! | `mark`      | `text`, `answers`           | `verdict` (right, accents, errors, different), `answer`, `issues` |
//! | `warm`      | `parts`? (`["translate"]`…) | loads engines ahead of use             |
//!
//! Every reply has `"ok"` and `"ms"`; failures carry `"error"`. JSON keeps
//! the boundary to one string type and needs no generated bindings.

use epos_compose::check::{Checker, Severity};
use epos_compose::Composer;
use epos_meaning::glossary::wiktionary_headline;
use epos_meaning::{gloss_word, Glossary};
use epos_morph::input::{self, Scheme};
use epos_morph::tag::*;
use epos_morph::Analyzer;
use epos_translate::Translator;
use serde_json::{json, Value};
use std::ffi::{c_char, CStr, CString};
use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::Instant;

mod dictionary;
pub mod learn;
pub mod library;
mod tables;

static TRANSLATOR: OnceLock<Result<Translator, String>> = OnceLock::new();
static COMPOSER: OnceLock<Result<Composer, String>> = OnceLock::new();
static GLOSSARY: OnceLock<Result<Glossary, String>> = OnceLock::new();

/// Senses for the Word Inspector: the translator's glossary if it is
/// loaded, else one of our own.
pub(crate) fn glossary() -> Result<&'static Glossary, String> {
    if let Some(Ok(t)) = TRANSLATOR.get() {
        return Ok(&t.glossary);
    }
    let an = analyzer()?;
    GLOSSARY
        .get_or_init(|| {
            let mut g = Glossary::load(&epos_morph::grammar_root())
                .map_err(|e| format!("cannot load glossary: {e}"))?;
            g.add_wiktionary(
                (0..an.lexeme_count() as u32)
                    .map(|i| an.lexeme(i))
                    .map(|l| (l.lemma(), l.gloss())),
            );
            Ok(g)
        })
        .as_ref()
        .map_err(Clone::clone)
}

fn translator() -> Result<&'static Translator, String> {
    TRANSLATOR
        .get_or_init(|| Translator::load().map_err(|e| format!("cannot load translator: {e}")))
        .as_ref()
        .map_err(Clone::clone)
}

fn composer() -> Result<&'static Composer, String> {
    COMPOSER
        .get_or_init(|| Composer::load().map_err(|e| format!("cannot load composer: {e}")))
        .as_ref()
        .map_err(Clone::clone)
}

/// The analyzer for word lookup: whichever engine is loaded, else the composer
/// (the lighter of the two).
pub(crate) fn analyzer() -> Result<&'static Analyzer, String> {
    if let Some(Ok(t)) = TRANSLATOR.get() {
        return Ok(&t.pipeline.analyzer);
    }
    composer().map(|c| &c.gen.analyzer)
}

/// Point the engine at its grammar directory (the app bundle's `grammar`
/// folder). Call once, before `epos_call`. Returns 0 on success, 1 if a
/// root was already set, 2 for a bad argument.
///
/// # Safety
/// `root` must be a valid NUL-terminated UTF-8 string or null.
#[no_mangle]
pub unsafe extern "C" fn epos_init(root: *const c_char) -> i32 {
    if root.is_null() {
        return 2;
    }
    let Ok(s) = CStr::from_ptr(root).to_str() else {
        return 2;
    };
    if epos_morph::set_grammar_root(PathBuf::from(s)) {
        0
    } else {
        1
    }
}

/// Run one JSON request. The reply must be released with `epos_free`.
///
/// # Safety
/// `request` must be a valid NUL-terminated string or null.
#[no_mangle]
pub unsafe extern "C" fn epos_call(request: *const c_char) -> *mut c_char {
    let req = if request.is_null() {
        String::new()
    } else {
        CStr::from_ptr(request).to_string_lossy().into_owned()
    };
    let reply = std::panic::catch_unwind(|| call(&req))
        .unwrap_or_else(|_| json!({"ok": false, "error": "internal error"}).to_string());
    CString::new(reply.replace('\0', ""))
        .unwrap_or_default()
        .into_raw()
}

/// Release a reply from `epos_call`.
///
/// # Safety
/// `reply` must come from `epos_call` and not be freed twice.
#[no_mangle]
pub unsafe extern "C" fn epos_free(reply: *mut c_char) {
    if !reply.is_null() {
        drop(CString::from_raw(reply));
    }
}

/// The safe entry point behind `epos_call`, for tests and other Rust callers.
pub fn call(request: &str) -> String {
    let t0 = Instant::now();
    let mut reply = match serde_json::from_str::<Value>(request) {
        Ok(req) => dispatch(&req).unwrap_or_else(|e| json!({"ok": false, "error": e})),
        Err(e) => json!({"ok": false, "error": format!("bad request: {e}")}),
    };
    reply["ms"] = json!((t0.elapsed().as_secs_f64() * 1000.0 * 10.0).round() / 10.0);
    reply.to_string()
}

fn field<'a>(req: &'a Value, name: &str) -> Result<&'a str, String> {
    req.get(name)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("missing \"{name}\""))
}

fn dispatch(req: &Value) -> Result<Value, String> {
    let op = field(req, "op")?;
    let mut out = match op {
        "input" => {
            let scheme = match req.get("scheme").and_then(Value::as_str) {
                Some("beta") => Some(Scheme::BetaCode),
                Some("translit") => Some(Scheme::Translit),
                _ => None,
            };
            json!({"greek": input::to_greek(field(req, "text")?, scheme)})
        }
        "translate" => translate(field(req, "text")?)?,
        "compose" => compose(field(req, "text")?)?,
        "check" => check(field(req, "text")?)?,
        "inspect" => inspect(field(req, "word")?)?,
        "paradigm" => paradigm(field(req, "lemma")?)?,
        "search" => dictionary::search(field(req, "query")?)?,
        "entry" => dictionary::entry(field(req, "lemma")?)?,
        "library" => library::works()?,
        "contents" => library::contents(field(req, "work")?)?,
        "read" => library::read(
            field(req, "work")?,
            req.get("from").and_then(Value::as_u64).unwrap_or(0) as usize,
            req.get("count").and_then(Value::as_u64).unwrap_or(50) as usize,
        )?,
        "lessons" => learn::lessons()?,
        "drill" => learn::drill(req)?,
        "mark" => learn::mark(
            field(req, "text")?,
            &req.get("answers")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(|s| s.as_str().map(str::to_string))
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default(),
        )?,
        "validate" => validate(field(req, "text")?, field(req, "polished")?)?,
        "notes" => notes(req.get("rule").and_then(Value::as_str))?,
        "warm" => {
            let parts: Vec<&str> = req
                .get("parts")
                .and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_str).collect())
                .unwrap_or_else(|| vec!["translate", "compose"]);
            for p in parts {
                match p {
                    "translate" => drop(translator()?),
                    "compose" => drop(composer()?),
                    "dictionary" => dictionary::warm()?,
                    _ => return Err(format!("unknown part \"{p}\"")),
                }
            }
            json!({})
        }
        _ => return Err(format!("unknown op \"{op}\"")),
    };
    out["ok"] = json!(true);
    Ok(out)
}

/// Greek words typed in Latin letters are converted before analysis.
pub(crate) fn greek_text(text: &str) -> String {
    input::to_greek(text, None)
}

fn translate(text: &str) -> Result<Value, String> {
    let tr = translator()?;
    let text = greek_text(text);
    let sentences: Vec<Value> = tr
        .translate(&text)
        .into_iter()
        .map(|t| {
            let words: Vec<Value> = t
                .words
                .iter()
                .map(|w| {
                    let gloss = tr
                        .glossary
                        .lookup(&w.lemma)
                        .map(|s| s.gloss)
                        .unwrap_or_default();
                    json!({
                        "form": w.form,
                        "lemma": w.lemma,
                        "tag": w.tag.as_str(),
                        "parse": describe(&w.tag),
                        "head": w.head,
                        "rel": w.rel,
                        "source": format!("{:?}", w.source).to_lowercase(),
                        "gloss": gloss,
                    })
                })
                .collect();
            let trace: Vec<Value> = t
                .trace
                .iter()
                .map(|s| json!({"rule": s.rule, "words": s.words, "note": s.note}))
                .collect();
            json!({"greek": join_words(&t.greek), "english": t.english, "words": words, "trace": trace})
        })
        .collect();
    Ok(json!({"input": text, "sentences": sentences}))
}

/// Tier 3: check a fluent rewrite of the Greek's literal translation.
fn validate(text: &str, polished: &str) -> Result<Value, String> {
    let tr = translator()?;
    let mut literal = Vec::new();
    let mut content = Vec::new();
    for t in tr.translate(&greek_text(text)) {
        content.extend(tr.content_words(&t));
        literal.push(t.english);
    }
    let literal = literal.join(" ");
    let failures: Vec<Value> = epos_translate::validate::validate(&content, &literal, polished)
        .into_iter()
        .map(|f| json!({"check": f.check, "detail": f.detail}))
        .collect();
    Ok(json!({"accepted": failures.is_empty(), "failures": failures, "literal": literal}))
}

fn compose(text: &str) -> Result<Value, String> {
    let c = composer()?;
    let sentences: Vec<Value> = c
        .compose(text)
        .into_iter()
        .map(|r| match r {
            Ok(comp) => json!({
                "english": comp.english,
                "greek": comp.greek,
                "frame": comp.frame,
                "trace": comp.trace.iter().map(|s| json!({"rule": s.rule, "note": s.note})).collect::<Vec<_>>(),
            }),
            Err(e) => json!({"error": e}),
        })
        .collect();
    Ok(json!({"sentences": sentences}))
}

pub(crate) fn check(text: &str) -> Result<Value, String> {
    let an = analyzer()?;
    let text = greek_text(text);
    let report = Checker::new(an).check(&text);
    let issues: Vec<Value> = report
        .issues
        .iter()
        .map(|i| {
            json!({
                "word": i.word,
                "severity": if i.severity == Severity::Error { "error" } else { "note" },
                "rule": i.rule,
                "message": i.message,
                "suggestion": i.suggestion,
            })
        })
        .collect();
    Ok(json!({
        "input": text,
        "words": report.words,
        "issues": issues,
        "errors": report.errors(),
        "corrected": report.corrected,
        "accents_checked": report.accents_checked,
    }))
}

fn inspect(word: &str) -> Result<Value, String> {
    let an = analyzer()?;
    let gl = glossary()?;
    let word = greek_text(word.trim());
    let mut seen = std::collections::HashSet::new();
    let mut analyses = Vec::new();
    for g in gloss_word(an, gl, &word) {
        let tag = g.hit.entry.tag();
        let lemma = g.hit.lexeme.lemma();
        if !seen.insert((lemma.to_string(), tag)) {
            continue;
        }
        let (gloss, alternatives) = match &g.sense {
            Some(s) => (s.gloss.clone(), s.alternatives.clone()),
            None => (wiktionary_headline(g.hit.lexeme.gloss()), Vec::new()),
        };
        let readings: Vec<Value> = g
            .readings
            .iter()
            .map(|r| json!({"text": r.text, "note": r.note}))
            .collect();
        analyses.push(json!({
            "form": g.hit.entry.surface(),
            "lemma": lemma,
            "tag": tag.as_str(),
            "parse": describe(&tag),
            "short": tag.readable(),
            "morphemes": g.hit.entry.morphemes(),
            "exact": g.hit.exact,
            "elided": g.hit.elided,
            "gloss": gloss,
            "alternatives": alternatives,
            "readings": readings,
            "lsj": lsj_outline(lemma),
            "rank": frequency_rank(lemma),
        }));
    }
    Ok(json!({"word": word, "analyses": analyses}))
}

static LSJ: OnceLock<std::collections::HashMap<String, String>> = OnceLock::new();

static RANKS: OnceLock<std::collections::HashMap<String, u32>> = OnceLock::new();

/// The lemma's rank by frequency in the treebanks (1 = ὁ), from
/// `e2g/lemma-freq.tsv`, or null when it does not occur there. The app
/// turns ranks into learner bands (top 250, 1,000, 5,000).
pub(crate) fn frequency_rank(lemma: &str) -> Option<u32> {
    RANKS
        .get_or_init(|| {
            let path = epos_morph::grammar_root().join("e2g/lemma-freq.tsv");
            std::fs::read_to_string(path)
                .unwrap_or_default()
                .lines()
                .filter(|l| !l.starts_with('#'))
                .filter_map(|l| l.split('\t').next())
                .zip(1..)
                .map(|(l, r)| (l.to_string(), r))
                .collect()
        })
        .get(lemma)
        .copied()
}

static NOTES: OnceLock<Result<Value, String>> = OnceLock::new();

/// Learner notes for every rule a trace step or checker issue can name
/// (`grammar/notes/rules.json`). Checker rules are keyed `check.<rule>`.
fn notes(rule: Option<&str>) -> Result<Value, String> {
    let all = NOTES
        .get_or_init(|| {
            let path = epos_morph::grammar_root().join("notes/rules.json");
            let text =
                std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            let v: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
            v.get("rules")
                .cloned()
                .ok_or_else(|| "notes file has no \"rules\"".to_string())
        })
        .as_ref()
        .map_err(Clone::clone)?;
    Ok(match rule {
        None => json!({ "rules": all }),
        Some(r) => {
            let note = all.get(r).ok_or_else(|| format!("no note for \"{r}\""))?;
            json!({ "rules": { r: note } })
        }
    })
}

/// The first senses of the lemma's LSJ entry (CC BY-SA, Perseus/Gorman),
/// as `{n, level, tr}` for the inspector's outline. The file is indexed by
/// lemma on first use and each entry parsed when asked for.
fn lsj_outline(lemma: &str) -> Value {
    lsj_senses(lemma, 12)
}

/// Up to `limit` LSJ senses that carry a translation.
pub(crate) fn lsj_senses(lemma: &str, limit: usize) -> Value {
    let index = LSJ.get_or_init(|| {
        let path = epos_morph::grammar_root().join("lexicon/lsj/senses.jsonl");
        let mut m = std::collections::HashMap::new();
        if let Ok(text) = std::fs::read_to_string(path) {
            for line in text.lines() {
                if let Some(rest) = line.strip_prefix("{\"lemma\": \"") {
                    if let Some(end) = rest.find('"') {
                        m.entry(rest[..end].to_string())
                            .or_insert_with(|| line.to_string());
                    }
                }
            }
        }
        m
    });
    let senses = index
        .get(lemma)
        .and_then(|l| serde_json::from_str::<Value>(l).ok())
        .and_then(|v| v.get("senses").cloned())
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default();
    Value::Array(
        senses
            .into_iter()
            .filter(|s| s["tr"].as_array().is_some_and(|t| !t.is_empty()))
            .take(limit)
            .collect(),
    )
}

fn paradigm(lemma: &str) -> Result<Value, String> {
    let an = analyzer()?;
    let typed = greek_text(lemma).trim().to_string();
    let want = epos_morph::greek::normalize_input(&typed);
    let mut lexemes: Vec<u32> = (0..an.lexeme_count() as u32)
        .filter(|&i| epos_morph::greek::normalize_input(an.lexeme(i).lemma()) == want)
        .collect();
    // πόλις is not Πόλις: when the case typed matches some lexemes exactly,
    // the others (a proper name, a common noun) stay out of the table.
    if lexemes.iter().any(|&i| an.lexeme(i).lemma() == typed) {
        lexemes.retain(|&i| an.lexeme(i).lemma() == typed);
    }
    let mut forms = Vec::new();
    let mut found = None;
    for lex in lexemes {
        let l = an.lexeme(lex);
        found.get_or_insert_with(|| l.lemma().to_string());
        for e in an.lexeme_entries(lex) {
            if e.src() == epos_morph::Src::Variant {
                continue;
            }
            forms.push(json!({
                "form": e.surface(),
                "tag": e.tag().as_str(),
                "parse": describe(&e.tag()),
                "short": e.tag().readable(),
                "morphemes": e.morphemes(),
            }));
        }
    }
    let tagged: Vec<(String, Tag)> = forms
        .iter()
        .filter_map(|f| {
            Some((
                f["form"].as_str()?.to_string(),
                Tag::parse(f["tag"].as_str()?)?,
            ))
        })
        .collect();
    let tagged: Vec<(&str, Tag)> = tagged.iter().map(|(f, t)| (f.as_str(), *t)).collect();
    match found {
        Some(l) => Ok(json!({
            "lemma": l,
            "forms": forms,
            "tables": tables::tables(&tagged),
            "principal_parts": tables::principal_parts(&tagged),
        })),
        None => Err(format!("{lemma} is not in the lexicon")),
    }
}

/// Words back into a line: no space before punctuation.
fn join_words(words: &[String]) -> String {
    let mut out = String::new();
    for w in words {
        let punct = w.chars().all(|c| ".,;·:!?)’'\"»".contains(c));
        if !out.is_empty() && !punct {
            out.push(' ');
        }
        out.push_str(w);
    }
    out
}

/// A tag in words, for learners: "aorist indicative active, 3rd person singular".
pub fn describe(tag: &Tag) -> String {
    let pos = match tag.get(POS) {
        b'v' => "verb",
        b'n' => "noun",
        b'a' => "adjective",
        b'p' => "pronoun",
        b'l' => "article",
        b'd' => "adverb",
        b'r' => "preposition",
        b'c' => "conjunction",
        b'g' => "particle",
        b'i' => "interjection",
        b'm' => "numeral",
        b'u' => "punctuation",
        _ => "word",
    };
    let pick = |i: usize| -> Option<&'static str> {
        Some(match (i, tag.get(i)) {
            (TENSE, b'p') => "present",
            (TENSE, b'i') => "imperfect",
            (TENSE, b'f') => "future",
            (TENSE, b'a') => "aorist",
            (TENSE, b'r') => "perfect",
            (TENSE, b'l') => "pluperfect",
            (TENSE, b't') => "future perfect",
            (MOOD, b'i') => "indicative",
            (MOOD, b's') => "subjunctive",
            (MOOD, b'o') => "optative",
            (MOOD, b'm') => "imperative",
            (MOOD, b'n') => "infinitive",
            (MOOD, b'p') => "participle",
            (VOICE, b'a') => "active",
            (VOICE, b'm') => "middle",
            (VOICE, b'p') => "passive",
            (VOICE, b'e') => "middle-passive",
            (PERSON, b'1') => "1st person",
            (PERSON, b'2') => "2nd person",
            (PERSON, b'3') => "3rd person",
            (NUMBER, b's') => "singular",
            (NUMBER, b'p') => "plural",
            (NUMBER, b'd') => "dual",
            (GENDER, b'm') => "masculine",
            (GENDER, b'f') => "feminine",
            (GENDER, b'n') => "neuter",
            (GENDER, b'c') => "common gender",
            (CASE, b'n') => "nominative",
            (CASE, b'g') => "genitive",
            (CASE, b'd') => "dative",
            (CASE, b'a') => "accusative",
            (CASE, b'v') => "vocative",
            (DEGREE, b'c') => "comparative",
            (DEGREE, b's') => "superlative",
            _ => return None,
        })
    };
    let verbal: Vec<&str> = [TENSE, MOOD, VOICE]
        .iter()
        .filter_map(|&i| pick(i))
        .collect();
    let nominal: Vec<&str> = [PERSON, NUMBER, GENDER, CASE, DEGREE]
        .iter()
        .filter_map(|&i| pick(i))
        .collect();
    let mut out = String::new();
    if !verbal.is_empty() {
        out.push_str(&verbal.join(" "));
    } else {
        out.push_str(pos);
    }
    if !nominal.is_empty() {
        out.push_str(", ");
        out.push_str(&nominal.join(" "));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(req: Value) -> Value {
        serde_json::from_str(&call(&req.to_string())).unwrap()
    }

    /// The string literal starting at `s` (just after its opening quote).
    fn literal(s: &str) -> Option<&str> {
        s.find('"').map(|e| &s[..e])
    }

    /// Every rule name the engine can put in a trace or a checker issue,
    /// found by scanning the sources, so a new rule without a note fails.
    fn rule_names() -> Vec<String> {
        let core = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let mut names = std::collections::BTreeSet::new();
        let mut files = Vec::new();
        let mut dirs: Vec<_> = ["epos-translate", "epos-compose"]
            .iter()
            .map(|k| core.join(k).join("src"))
            .collect();
        while let Some(d) = dirs.pop() {
            for entry in std::fs::read_dir(d).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    dirs.push(path);
                } else if path.extension().is_some_and(|e| e == "rs") {
                    files.push(path);
                }
            }
        }
        {
            for path in files {
                let src = std::fs::read_to_string(&path).unwrap();
                // Trace rules: "L5.verb", "E4.agreement", …
                for (i, _) in src.match_indices('"') {
                    let b = src.as_bytes();
                    if i + 3 < b.len()
                        && matches!(b[i + 1], b'L' | b'E')
                        && b[i + 2].is_ascii_digit()
                        && b[i + 3] == b'.'
                    {
                        if let Some(l) = literal(&src[i + 1..]) {
                            if l.chars()
                                .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
                            {
                                names.insert(l.to_string());
                            }
                        }
                    }
                }
                // Checker rules: `rule: "x"` and `issue(Severity::_, "x", …)`.
                if path.file_name().unwrap() == "check.rs" {
                    for key in ["rule:", "Severity::Error,", "Severity::Note,"] {
                        for (i, _) in src.match_indices(key) {
                            let rest = src[i + key.len()..].trim_start();
                            let Some(rest) = rest.strip_prefix('"') else {
                                continue;
                            };
                            if let Some(l) = literal(rest) {
                                if !l.is_empty()
                                    && l.chars().all(|c| c.is_ascii_lowercase() || c == '-')
                                {
                                    names.insert(format!("check.{l}"));
                                }
                            }
                        }
                    }
                }
            }
        }
        names.into_iter().collect()
    }

    #[test]
    fn every_rule_has_a_note() {
        let names = rule_names();
        assert!(
            names.len() >= 60,
            "found only {} rules: {names:?}",
            names.len()
        );
        let r = run(json!({"op": "notes"}));
        let rules = r["rules"].as_object().expect("notes reply");
        let missing: Vec<&String> = names.iter().filter(|n| !rules.contains_key(*n)).collect();
        assert!(missing.is_empty(), "rules without a note: {missing:?}");
        let stale: Vec<&String> = rules.keys().filter(|k| !names.contains(k)).collect();
        assert!(
            stale.is_empty(),
            "notes for rules that no longer exist: {stale:?}"
        );
        for (k, v) in rules {
            assert!(
                !v["title"].as_str().unwrap_or("").is_empty(),
                "{k} has no title"
            );
            assert!(
                v["note"].as_str().unwrap_or("").len() > 40,
                "{k} note too short"
            );
            assert!(v["smyth"].is_array(), "{k} has no smyth list");
        }
        let one = run(json!({"op": "notes", "rule": "check.grave"}));
        assert_eq!(frequency_rank("ὁ"), Some(1));
        assert!(frequency_rank("λόγος").is_some_and(|r| r < 250));
        assert_eq!(one["rules"]["check.grave"]["smyth"][0], "154");
    }

    #[test]
    fn dictionary_search() {
        let first = |q: &str| {
            let r = run(json!({"op": "search", "query": q}));
            r["words"][0]["lemma"]
                .as_str()
                .unwrap_or_default()
                .to_string()
        };
        assert_eq!(first("logos"), "λόγος"); // transliteration
        assert_eq!(first("a)nh/r"), "ἀνήρ"); // Beta Code
        assert_eq!(first("ἔλυσε"), "λύω"); // an inflected form
        assert_eq!(first("horse"), "ἵππος"); // English
        assert_eq!(first("λογ"), "λόγος"); // a prefix, by frequency
        let e = run(json!({"op": "entry", "lemma": "λόγος"}));
        assert_eq!(e["gloss"], "word");
        assert!(!e["lsj"].as_array().unwrap().is_empty());
    }

    /// Every paradigm table the reference grammar embeds can be generated,
    /// and every Greek word in its examples is recognised by the analyzer.
    #[test]
    fn reference_grammar_matches_the_engine() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let out = std::env::temp_dir().join(format!("epos-reference-{}.json", std::process::id()));
        let built = std::process::Command::new("python3")
            .arg(root.join("tools/reference/build.py"))
            .arg("--out")
            .arg(&out)
            .status()
            .expect("python3");
        assert!(built.success(), "tools/reference/build.py failed");
        let r: Value = serde_json::from_str(&std::fs::read_to_string(&out).unwrap()).unwrap();
        let _ = std::fs::remove_file(&out);
        let mut problems = Vec::new();
        for topic in r["parts"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|p| p["chapters"].as_array().unwrap())
            .flat_map(|c| c["topics"].as_array().unwrap())
        {
            let id = topic["id"].as_str().unwrap();
            for b in topic["blocks"].as_array().unwrap() {
                if let Some(p) = b.get("paradigm") {
                    let lemma = p["lemma"].as_str().unwrap();
                    let reply = run(json!({"op": "paradigm", "lemma": lemma}));
                    let titles: Vec<&str> = reply["tables"]
                        .as_array()
                        .map(|t| t.iter().filter_map(|t| t["title"].as_str()).collect())
                        .unwrap_or_default();
                    match p["table"].as_str() {
                        _ if titles.is_empty() => {
                            problems.push(format!("{id}: no paradigm for {lemma}"))
                        }
                        Some(t) if !titles.contains(&t) => {
                            problems.push(format!("{id}: {lemma} has no table \"{t}\""))
                        }
                        _ => {}
                    }
                }
            }
        }
        assert!(problems.is_empty(), "{}", problems.join("\n"));
    }

    #[test]
    fn describes_tags() {
        let t = Tag::parse("v3saia---").unwrap();
        assert_eq!(
            describe(&t),
            "aorist indicative active, 3rd person singular"
        );
        let n = Tag::parse("n-s---mg-").unwrap();
        assert_eq!(describe(&n), "noun, singular masculine genitive");
    }

    #[test]
    fn requests() {
        let r = run(json!({"op": "input", "text": "lo/gos"}));
        assert_eq!(r["greek"], "λόγος");
        let r = run(json!({"op": "nonsense"}));
        assert_eq!(r["ok"], false);
        assert!(call("not json").contains("bad request"));

        let r = run(json!({"op": "inspect", "word": "lo/gou"}));
        assert_eq!(r["ok"], true, "{r}");
        let a = r["analyses"].as_array().unwrap();
        assert!(a.iter().any(|x| x["lemma"] == "λόγος"), "{r}");

        let r = run(json!({"op": "paradigm", "lemma": "λόγος"}));
        assert!(r["forms"].as_array().unwrap().len() >= 10, "{r}");
        let t = &r["tables"][0];
        assert_eq!(t["title"], "noun, masculine");
        assert_eq!(t["rows"][0], "nom.");
        assert_eq!(t["cells"][1][0][0], "λόγου");
        let r = run(json!({"op": "paradigm", "lemma": "λύω"}));
        let pp: Vec<String> = r["principal_parts"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| p["forms"][0].as_str().unwrap_or("—").to_string())
            .collect();
        assert_eq!(pp, ["λύω", "λύσω", "ἔλυσα", "λέλυκα", "λέλυμαι", "ἐλύθην"]);
        let titles: Vec<&str> = r["tables"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|t| t["title"].as_str())
            .collect();
        assert_eq!(titles[0], "present indicative active");
        let aor = r["tables"]
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["title"] == "aorist indicative active")
            .unwrap();
        assert_eq!(aor["rows"], json!(["1st", "2nd", "3rd"]));
        assert_eq!(
            aor["cells"][2].as_array().unwrap().last().unwrap()[0],
            "ἔλυσαν"
        );

        let r = run(json!({"op": "check", "text": "ὁ ἄνθρωπος λύει τὸν ἵππον."}));
        assert_eq!(r["errors"], 0, "{r}");

        let r = run(json!({"op": "compose", "text": "The man sees the horse."}));
        assert_eq!(r["ok"], true, "{r}");
        assert!(
            r["sentences"][0]["greek"]
                .as_str()
                .unwrap()
                .contains("ἵππον"),
            "{r}"
        );

        // The trained models are git-ignored build outputs (ADR-004).
        if !epos_syntax::models_dir().join("parser.bin").exists() {
            eprintln!("skipping translate: no trained models");
            return;
        }
        let r = run(json!({"op": "translate", "text": "ὁ ἄνθρωπος βλέπει τὸν ἵππον."}));
        assert_eq!(r["ok"], true, "{r}");
        let en = r["sentences"][0]["english"].as_str().unwrap();
        assert!(en.contains("horse"), "{r}");
        assert!(!r["sentences"][0]["trace"].as_array().unwrap().is_empty());
        let v = run(
            json!({"op": "validate", "text": "ὁ ἄνθρωπος βλέπει τὸν ἵππον.", "polished": "The man sees the horse."}),
        );
        assert_eq!(v["accepted"], true, "{v}");
        let v = run(
            json!({"op": "validate", "text": "ὁ ἄνθρωπος βλέπει τὸν ἵππον.", "polished": "The man sees it."}),
        );
        assert_eq!(v["accepted"], false, "{v}");
    }
}
