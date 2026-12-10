//! `epos translate "ὁ ἀνὴρ τὸν παῖδα ἔλυσεν."` — Greek to English, with
//! `--trace` for the rules applied and `--words` for the analysis.

use epos_translate::Translator;
use std::io::{self, BufRead};

fn main() -> io::Result<()> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) != Some("translate") {
        eprintln!("usage: epos translate [--trace] [--words] TEXT   (or text on standard input)");
        return Ok(());
    }
    args.remove(0);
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
