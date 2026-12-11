//! Epos morphology engine.
//!
//! Generation runs by rule: underlying morphemes → morphotactics → accent →
//! contraction → surface, driven by the paradigm data in `grammar/paradigms`
//! and the lexicon in `grammar/lexicon/wikt`. Analysis inverts generation by
//! indexing every generated form in a finite-state map. See
//! `docs/adr/0001-morphology-toolchain.md` and `docs/adr/0002-lexicon-and-listed-paradigms.md`.

pub mod accent;
pub mod analyzer;
pub mod generate;
pub mod greek;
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
pub fn compiled_path() -> std::path::PathBuf {
    std::env::var_os("EPOS_MORPH")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| lexicon::default_dir().join("../../build/morph.bin"))
}

/// The analyzer for tools: the compiled cache when it is newer than the
/// lexicon, the paradigms and the running program; otherwise built from
/// source and cached. Tests use [`build_analyzer`], which never caches.
pub fn load_analyzer() -> std::io::Result<Analyzer> {
    let path = compiled_path();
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
