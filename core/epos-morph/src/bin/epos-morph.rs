//! Command-line access to the morphology spike.
//!
//!   epos-morph analyze <word>...   parse words (accents optional)
//!   epos-morph paradigm <lemma>    print every generated form of a lemma
//!   epos-morph stats               form count and FST size

use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let a = epos_morph::spike_analyzer();
    match args.first().map(String::as_str) {
        Some("analyze") if args.len() > 1 => {
            for w in &args[1..] {
                let hits = a.analyze(w);
                if hits.is_empty() {
                    println!("{w}\t(unknown)");
                }
                for h in hits {
                    let f = h.form;
                    let mark = if h.exact { "" } else { "  [diacritics differ]" };
                    println!(
                        "{w}\t{}\t{} {}\t{}\t\"{}\"{mark}",
                        f.surface, f.lemma, f.tag, f.morphemes, f.gloss
                    );
                }
            }
            ExitCode::SUCCESS
        }
        Some("paradigm") if args.len() == 2 => {
            let lemma = epos_morph::greek::normalize_input(&args[1]);
            let mut found = false;
            for f in a.forms() {
                if epos_morph::greek::normalize_input(&f.lemma) == lemma {
                    found = true;
                    println!("{:<22}{:<16}{}", f.tag, f.surface, f.morphemes);
                }
            }
            if found {
                ExitCode::SUCCESS
            } else {
                eprintln!("lemma not in lexicon: {}", args[1]);
                ExitCode::FAILURE
            }
        }
        Some("stats") => {
            println!("forms:     {}", a.forms().len());
            println!("keys:      {}", a.key_count());
            println!("fst bytes: {}", a.fst_bytes());
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("usage: epos-morph analyze <word>... | paradigm <lemma> | stats");
            ExitCode::FAILURE
        }
    }
}
