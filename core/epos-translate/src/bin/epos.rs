//! `epos translate "ὁ ἀνὴρ τὸν παῖδα ἔλυσεν."` — Greek to English, with
//! `--trace` for the rules applied and `--words` for the analysis.
//! `epos compose "The farmer loosens the horse."` — English to Greek.
//! `epos check "ὁ ἄνθρωπος ἐστιν ἀγαθός."` — Check my Greek.
//! Each reads standard input, one sentence per line, when given no text.

use epos_translate::Translator;
use std::io::{self, BufRead};

fn main() -> io::Result<()> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().cloned().unwrap_or_default();
    if !["translate", "compose", "check"].contains(&cmd.as_str()) {
        eprintln!(
            "usage: epos translate [--trace] [--words] TEXT\n       epos compose [--trace] TEXT\n       epos check TEXT\n(text on standard input if none is given)"
        );
        return Ok(());
    }
    args.remove(0);
    if cmd != "translate" {
        return compose_or_check(&cmd, args);
    }
    let trace = args.iter().any(|a| a == "--trace");
    let show_words = args.iter().any(|a| a == "--words");
    let tsv = args.iter().any(|a| a == "--tsv");
    args.retain(|a| !a.starts_with("--"));
    let tr = Translator::load()?;
    let inputs: Vec<String> = if args.is_empty() {
        io::stdin().lock().lines().map_while(Result::ok).collect()
    } else {
        vec![args.join(" ")]
    };
    for input in inputs {
        if tsv {
            // id <tab> greek [<tab> anything]: one English line per input line.
            let mut cols = input.split('\t');
            let (id, greek) = match (cols.next(), cols.next()) {
                (Some(id), Some(g)) => (id, g),
                (Some(g), None) => ("", g),
                _ => continue,
            };
            let english: Vec<String> = tr.translate(greek).into_iter().map(|t| t.english).collect();
            println!("{id}\t{}", english.join(" "));
            continue;
        }
        for t in tr.translate(&input) {
            println!("{}", t.english);
            if show_words {
                for (i, w) in t.words.iter().enumerate() {
                    println!(
                        "  {:>2} {:<14} {:<12} {:<9} → {:>2} {}",
                        i + 1,
                        w.form,
                        w.lemma,
                        w.tag.as_str(),
                        w.head,
                        w.rel
                    );
                }
            }
            if trace {
                for s in &t.trace {
                    let ws: Vec<&str> = s.words.iter().map(|&i| t.greek[i - 1].as_str()).collect();
                    println!("  [{}] {} — {}", s.rule, ws.join(" "), s.note);
                }
            }
        }
    }
    Ok(())
}

fn compose_or_check(cmd: &str, mut args: Vec<String>) -> io::Result<()> {
    use epos_compose::check::{Checker, Severity};
    let trace = args.iter().any(|a| a == "--trace");
    args.retain(|a| !a.starts_with("--"));
    let c = epos_compose::Composer::load()?;
    let inputs: Vec<String> = if args.is_empty() {
        io::stdin().lock().lines().map_while(Result::ok).collect()
    } else {
        vec![args.join(" ")]
    };
    let checker = Checker::new(&c.gen.analyzer);
    for input in inputs {
        if cmd == "compose" {
            for r in c.compose(&input) {
                match r {
                    Ok(comp) => {
                        println!("{}", comp.greek);
                        if trace {
                            println!("  frame: {}", comp.frame);
                            for s in &comp.trace {
                                println!("  [{}] {}", s.rule, s.note);
                            }
                        }
                    }
                    Err(e) => println!("? ({e})"),
                }
            }
            continue;
        }
        let r = checker.check(&input);
        if r.issues.is_empty() {
            println!("✓ {input}");
        } else {
            println!("{} {}", if r.errors() > 0 { "✗" } else { "✓" }, input);
            for is in &r.issues {
                let mark = if is.severity == Severity::Error {
                    "error"
                } else {
                    "note"
                };
                let fix = is
                    .suggestion
                    .as_ref()
                    .map_or(String::new(), |s| format!(" → {s}"));
                println!("  {mark}: {}: {}{fix}", r.words[is.word], is.message);
            }
            if r.corrected != input {
                println!("  corrected: {}", r.corrected);
            }
        }
        if !r.accents_checked {
            println!("  (no accents typed: accents were not checked)");
        }
    }
    Ok(())
}
