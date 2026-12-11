//! Epos morphology engine.
//!
//! Generation runs by rule: underlying morphemes → morphotactics → accent →
//! contraction → surface, driven by the paradigm data in `grammar/paradigms`
//! and the lexicon in `grammar/lexicon/wikt`. Analysis inverts generation by
//! indexing every generated form in a finite-state map. See
//! `docs/adr/0001-morphology-toolchain.md` and `docs/adr/0002-lexicon-and-listed-paradigms.md`.

pub mod accent;
pub mod analyzer;
pub mod compound;
pub mod generate;
pub mod greek;
pub mod input;
pub mod lexicon;
pub mod paradigms;
pub mod phonology;
pub mod store;
pub mod tag;

pub use analyzer::{Analyzer, Entry, Hit};
pub use generate::{generate_all, Gen, LexemeForms, Src};
pub use lexicon::Lexicon;
pub use paradigms::Grammar;
pub use tag::Tag;

static GRAMMAR_ROOT: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();

/// Point the engine at a grammar directory (the app's bundled assets). Once
/// set, the compiled morphology is opened as is and never rebuilt. Returns
/// false if a root was already set.
pub fn set_grammar_root(dir: std::path::PathBuf) -> bool {
    GRAMMAR_ROOT.set(dir).is_ok()
}

/// The grammar directory: the one set by [`set_grammar_root`], else
/// `$EPOS_GRAMMAR`, else the repository's `grammar/`.
pub fn grammar_root() -> std::path::PathBuf {
    if let Some(p) = GRAMMAR_ROOT.get() {
        return p.clone();
    }
    std::env::var_os("EPOS_GRAMMAR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../grammar"))
}

/// Build an analyzer from the repository lexicon, optionally restricted to
/// some lemmas (for tests).
pub fn build_analyzer(only: Option<&[&str]>) -> std::io::Result<Analyzer> {
    let mut lex = Lexicon::load(&lexicon::default_dir())?;
    if let Some(l) = only {
        lex = lex.filtered(l);
    }
    let g = Grammar::load();
    Ok(Analyzer::build(generate_all(&g, &lex)))
}

/// Compile the repository lexicon into a morphology file for the app.
/// Returns the file size.
pub fn compile_to(path: &std::path::Path) -> std::io::Result<usize> {
    let lex = Lexicon::load(&lexicon::default_dir())?;
    let g = Grammar::load();
    let bytes = store::Store::build(generate_all(&g, &lex))?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    // Write beside the target and rename, so a mapped old file stays intact.
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, &bytes)?;
    std::fs::rename(&tmp, path)?;
    Ok(bytes.len())
}

/// The compiled morphology cache: `$EPOS_MORPH`, or `grammar/build/morph.bin`.
/// A store named by `$EPOS_MORPH` is used as it is, never rebuilt.
pub fn compiled_path() -> std::path::PathBuf {
    std::env::var_os("EPOS_MORPH")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| grammar_root().join("build/morph.bin"))
}

/// The analyzer for tools: the compiled cache when it is newer than the
/// lexicon, the paradigms and the running program; otherwise built from
/// source and cached. Tests use [`build_analyzer`], which never caches.
pub fn load_analyzer() -> std::io::Result<Analyzer> {
    // One analyzer per process: the translator, composer and checker share
    // its bytes instead of mapping the store once each.
    static SHARED: std::sync::OnceLock<Analyzer> = std::sync::OnceLock::new();
    if let Some(a) = SHARED.get() {
        return Ok(a.clone());
    }
    let a = load_analyzer_uncached()?;
    Ok(SHARED.get_or_init(|| a).clone())
}

fn load_analyzer_uncached() -> std::io::Result<Analyzer> {
    let path = compiled_path();
    if GRAMMAR_ROOT.get().is_some() || std::env::var_os("EPOS_MORPH").is_some() {
        // The app: assets are compiled ahead of time and read-only.
        return Analyzer::open(&path);
    }
    if is_fresh(&path) {
        if let Ok(a) = Analyzer::open(&path) {
            return Ok(a);
        }
    }
    let lex = Lexicon::load(&lexicon::default_dir())?;
    let g = Grammar::load();
    let bytes = store::Store::build(generate_all(&g, &lex))?;
    // A cache that cannot be written (read-only checkout) is not an error.
    let _ = (|| -> std::io::Result<()> {
        std::fs::create_dir_all(path.parent().unwrap_or(std::path::Path::new(".")))?;
        let tmp = path.with_extension("tmp");
        std::fs::write(&tmp, &bytes)?;
        std::fs::rename(&tmp, &path)
    })();
    Ok(Analyzer::from_bytes(bytes))
}

fn is_fresh(path: &std::path::Path) -> bool {
    let mtime = |p: &std::path::Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
    let Some(cache) = mtime(path) else {
        return false;
    };
    let lexdir = lexicon::default_dir();
    let mut sources: Vec<std::path::PathBuf> = Vec::new();
    for dir in [
        lexdir.clone(),
        lexdir.join("../supplement"),
        lexdir.join("../../paradigms"),
    ] {
        if let Ok(rd) = std::fs::read_dir(&dir) {
            sources.extend(rd.flatten().map(|e| e.path()));
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        sources.push(exe);
    }
    sources.iter().all(|s| mtime(s).is_none_or(|t| t < cache))
}

/// The error for an engine file whose header is not `want`: names the
/// version found when it is an older (or newer) Epos file, and how to
/// rebuild, since the app and its bundled files must come from one build.
pub fn format_error(kind: &str, want: &[u8; 8], got: &[u8]) -> std::io::Error {
    let head = got.get(..8).unwrap_or(got);
    let msg = if head.len() == 8 && head[..7] == want[..7] {
        format!(
            "the {kind} file is format {} but this engine reads {}: rebuild the app's files \
             and engine together (tools/ios/bundle-assets.sh, then tools/ios/build-xcframework.sh)",
            String::from_utf8_lossy(head),
            String::from_utf8_lossy(want)
        )
    } else {
        format!("not an Epos {kind} file")
    };
    std::io::Error::other(msg)
}
