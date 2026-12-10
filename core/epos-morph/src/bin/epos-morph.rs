//! Command-line access to the morphology engine.
//!
//!   epos-morph analyze <word>...   parse words (accents optional)
//!   epos-morph paradigm <lemma>    print every generated form of a lemma
//!   epos-morph batch               read one word per line on stdin; print
//!                                  word, lemma, tag, exact, source per hit
//!   epos-morph dump                every generated form as TSV
//!   epos-morph stats               lexemes, forms, keys and FST size

use std::io::{self, BufRead, BufWriter, Write};
use std::process::ExitCode;

use epos_morph::greek::normalize_input;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str);
    if !matches!(
        cmd,
        Some("analyze" | "paradigm" | "batch" | "dump" | "stats")
    ) {
        eprintln!("usage: epos-morph analyze <word>... | paradigm <lemma> | batch | dump | stats");
        return ExitCode::FAILURE;
    }
    let a = match epos_morph::build_analyzer(None) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("cannot load lexicon: {e}");
            return ExitCode::FAILURE;
        }
    };
    let mut out = BufWriter::new(io::stdout().lock());
    let r = (|| -> io::Result<bool> {
        match cmd {
            Some("analyze") => {
                for w in &args[1..] {
                    let hits = a.analyze(w);
                    if hits.is_empty() {
                        writeln!(out, "{w}\t(unknown)")?;
                    }
                    for h in hits {
                        let g = &h.entry.gen;
                        let mark = if h.exact { "" } else { "  [diacritics differ]" };
                        writeln!(
                            out,
                            "{w}\t{}\t{} {}\t{}\t{}\t\"{}\"{mark}",
                            g.surface,
                            h.lexeme.lemma,
                            g.tag,
                            g.morphemes,
                            g.src.code(),
                            h.lexeme.gloss
                        )?;
                    }
                }
                Ok(true)
            }
            Some("paradigm") => {
                let Some(l) = args.get(1) else {
                    return Ok(false);
                };
                let lemma = normalize_input(l);
                let mut found = false;
                for e in a.entries() {
                    if normalize_input(&a.lexeme(e.lexeme).lemma) == lemma {
                        found = true;
                        let g = &e.gen;
                        writeln!(
                            out,
                            "{:<26}{:<18}{}",
                            g.tag.readable(),
                            g.surface,
                            g.morphemes
                        )?;
                    }
                }
                if !found {
                    eprintln!("lemma not in lexicon: {l}");
                }
                Ok(found)
            }
            Some("batch") => {
                for line in io::stdin().lock().lines() {
                    let w = line?;
                    let w = w.trim();
                    if w.is_empty() {
                        continue;
                    }
                    let hits = a.analyze(w);
                    if hits.is_empty() {
                        writeln!(out, "{w}\t-\t-\t-\t-")?;
                    }
                    for h in hits {
                        writeln!(
                            out,
                            "{w}\t{}\t{}\t{}\t{}",
                            h.lexeme.lemma,
                            h.entry.gen.tag.as_str(),
                            u8::from(h.exact),
                            h.entry.gen.src.code()
                        )?;
                    }
                }
                Ok(true)
            }
            Some("dump") => {
                for e in a.entries() {
                    writeln!(
                        out,
                        "{}\t{}\t{}\t{}",
                        a.lexeme(e.lexeme).lemma,
                        e.gen.surface,
                        e.gen.tag.as_str(),
                        e.gen.src.code()
                    )?;
                }
                Ok(true)
            }
            _ => {
                writeln!(out, "lexemes:   {}", a.lexeme_count())?;
                writeln!(out, "forms:     {}", a.entries().len())?;
                writeln!(out, "keys:      {}", a.key_count())?;
                writeln!(out, "fst bytes: {}", a.fst_bytes())?;
                Ok(true)
            }
        }
    })();
    match r {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        // Closed pipe (`| head`): not an error.
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
