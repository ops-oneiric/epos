//! Command-line access to the morphology engine.
//!
//!   epos-morph analyze <word>...   parse words (accents optional)
//!   epos-morph paradigm <lemma>    print every generated form of a lemma
//!   epos-morph batch               read one word per line on stdin; print
//!                                  word, lemma, tag, exact, source per hit
//!   epos-morph dump                every generated form as TSV
//!   epos-morph stats               lexemes, forms, keys and FST size
//!   epos-morph compile <file>      write the compiled morphology (for the app)

use std::io::{self, BufRead, BufWriter, Write};
use std::process::ExitCode;

use epos_morph::greek::normalize_input;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str);
    if !matches!(
        cmd,
        Some("analyze" | "paradigm" | "batch" | "dump" | "stats" | "compile")
    ) {
        eprintln!(
            "usage: epos-morph analyze <word>... | paradigm <lemma> | batch | dump | stats | compile <file>"
        );
        return ExitCode::FAILURE;
    }
    if cmd == Some("compile") {
        let Some(path) = args.get(1) else {
            eprintln!("usage: epos-morph compile <file>");
            return ExitCode::FAILURE;
        };
        return match epos_morph::compile_to(std::path::Path::new(path)) {
            Ok(n) => {
                eprintln!("wrote {path} ({:.1} MB)", n as f64 / 1e6);
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("cannot compile: {e}");
                ExitCode::FAILURE
            }
        };
    }
    let a = match epos_morph::load_analyzer() {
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
                        let g = h.entry;
                        let mark = if h.exact { "" } else { "  [diacritics differ]" };
                        writeln!(
                            out,
                            "{w}\t{}\t{} {}\t{}\t{}\t\"{}\"{mark}",
                            g.surface(),
                            h.lexeme.lemma(),
                            g.tag(),
                            g.morphemes(),
                            g.src().code(),
                            h.lexeme.gloss()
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
                for lex in 0..a.lexeme_count() as u32 {
                    if normalize_input(a.lexeme(lex).lemma()) != lemma {
                        continue;
                    }
                    found = true;
                    for e in a.lexeme_entries(lex) {
                        writeln!(
                            out,
                            "{:<26}{:<18}{}",
                            e.tag().readable(),
                            e.surface(),
                            e.morphemes()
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
                            h.lexeme.lemma(),
                            h.entry.tag().as_str(),
                            u8::from(h.exact),
                            h.entry.src().code()
                        )?;
                    }
                }
                Ok(true)
            }
            Some("dump") => {
                let all = (0..a.lexeme_count() as u32).flat_map(|l| a.lexeme_entries(l));
                for e in all {
                    writeln!(
                        out,
                        "{}\t{}\t{}\t{}",
                        e.lexeme().lemma(),
                        e.surface(),
                        e.tag().as_str(),
                        e.src().code()
                    )?;
                }
                Ok(true)
            }
            _ => {
                writeln!(out, "lexemes:   {}", a.lexeme_count())?;
                writeln!(out, "forms:     {}", a.entry_count())?;
                writeln!(out, "keys:      {}", a.key_count())?;
                writeln!(out, "fst bytes: {}", a.fst_bytes())?;
                writeln!(out, "store:     {} bytes", a.byte_len())?;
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
