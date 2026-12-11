//! Development tool: look up English words.
//!   epos-compose lookup n farmer wolf …
use epos_compose::Composer;

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let c = Composer::load()?;
    if args.first().map(String::as_str) == Some("check") {
        // epos-compose check < lines (id <tab> greek, or greek): errors per line.
        use std::io::BufRead;
        let ck = epos_compose::check::Checker::new(&c.gen.analyzer);
        for line in std::io::stdin().lock().lines().map_while(Result::ok) {
            if line.starts_with('#') || line.trim().is_empty() {
                continue;
            }
            let cols: Vec<&str> = line.split('\t').collect();
            let (id, g) = if cols.len() > 1 {
                (cols[0], cols[1])
            } else {
                ("", cols[0])
            };
            let r = ck.check(g);
            println!("{id}\t{}\t{g}", r.errors());
            for is in &r.issues {
                println!(
                    "\t{} {} [{}] {}{}",
                    if is.severity == epos_compose::check::Severity::Error {
                        "✗"
                    } else {
                        "·"
                    },
                    r.words[is.word],
                    is.rule,
                    is.message,
                    is.suggestion
                        .as_ref()
                        .map_or(String::new(), |s| format!(" → {s}"))
                );
            }
        }
    }
    if args.first().map(String::as_str) == Some("analyze") {
        // epos-compose analyze word…: every analysis, exact ones marked *.
        for w in &args[1..] {
            for h in c.gen.analyzer.analyze(w) {
                println!(
                    "{w}\t{}{}\t{}\t{}\t{:?}",
                    if h.exact { "*" } else { " " },
                    h.entry.gen.surface,
                    h.entry.gen.tag,
                    h.lexeme.lemma,
                    h.entry.gen.src
                );
            }
        }
    }
    if args.first().map(String::as_str) == Some("forms") {
        // epos-compose forms PATTERN lemma…  (PATTERN: 9-char tag, * = any)
        let want = epos_compose::inflect::want(&args[1]);
        for l in &args[2..] {
            let f = c.gen.form(l, &want);
            println!(
                "{l}\t{}\t{}",
                c.gen.knows(l),
                f.map_or("-".into(), |f| format!(
                    "{} {:?} {}",
                    f.surface, f.with_nu, f.tag
                ))
            );
        }
    }
    if args.first().map(String::as_str) == Some("parse") {
        for line in std::io::stdin().lines() {
            let line = line?;
            let text = line.split('\t').nth(2).unwrap_or(&line).to_string();
            if line.starts_with('#') {
                continue;
            }
            println!("== {text}");
            match epos_compose::english::parse(&c.english, &text) {
                Ok(s) => println!("{}", s.main.brief()),
                Err(e) => println!("ERROR {e}"),
            }
        }
    }
    if args.first().map(String::as_str) == Some("tsv") {
        // epos-compose tsv < set.tsv : id, construction, English, reference
        for line in std::io::stdin().lines() {
            let line = line?;
            if line.starts_with('#') || line.trim().is_empty() {
                continue;
            }
            if line.starts_with('#') || line.trim().is_empty() {
                continue;
            }
            let cols: Vec<&str> = line.split('\t').collect();
            let (id, eng, refg) = (
                cols[0],
                cols.get(2).copied().unwrap_or(""),
                cols.get(3).copied().unwrap_or(""),
            );
            for r in c.compose(eng) {
                match r {
                    Ok(comp) => println!("{id}\t{}\t{}\t{}", comp.greek, refg, eng),
                    Err(e) => println!("{id}\tERROR {e}\t{refg}\t{eng}"),
                }
            }
        }
    }
    if args.first().map(String::as_str) == Some("lookup") {
        let pos = args[1].bytes().next().unwrap_or(b'n');
        for w in &args[2..] {
            match c.lex.lookup(w, pos) {
                Some(ch) => println!(
                    "{w}\t{}\t{:?}\t{}{}",
                    ch.lemma,
                    ch.case.map(|c| c as char),
                    ch.source,
                    if ch.plural { " pl" } else { "" }
                ),
                None => println!("{w}\t-"),
            }
        }
    }
    Ok(())
}
