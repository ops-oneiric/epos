//! Gloss Greek words in English: `epos-gloss λόγων ἐλύσαμεν`, or one word
//! per line on standard input.

use epos_meaning::{gloss_word, Glossary};
use std::io::{self, BufRead, Write};

fn main() -> io::Result<()> {
    let an = epos_morph::build_analyzer(None)?;
    let mut gl = Glossary::load(&epos_meaning::glossary::default_dir())?;
    gl.add_wiktionary(
        (0..an.lexeme_count() as u32)
            .map(|i| an.lexeme(i))
            .map(|l| (l.lemma.as_str(), l.gloss.as_str())),
    );
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let compose = args.first().is_some_and(|a| a == "--compose");
    if compose {
        args.remove(0);
    }
    let words: Box<dyn Iterator<Item = String>> = if args.is_empty() {
        Box::new(io::stdin().lock().lines().map_while(Result::ok))
    } else {
        Box::new(args.into_iter())
    };
    let out = io::stdout();
    let mut out = out.lock();
    for w in words {
        let w = w.trim();
        if w.is_empty() {
            continue;
        }
        if compose {
            // Compose a gloss for a lemma from its parts alone, never from
            // its own entry (held-out evaluation, PLAN §13 M2).
            let own = |x: &str| if x == w { None } else { gl.lookup(x) };
            let c = epos_meaning::derive::compose_with(&gl, w, &own, 0);
            let theirs = gl.uncurated(w).map(|s| s.gloss).unwrap_or_default();
            let lsj = gl.lsj(w).unwrap_or("");
            match c {
                Some(s) => writeln!(
                    out,
                    "{w}\t{}\t{}\t{theirs}\t{lsj}",
                    s.gloss,
                    s.alternatives.join("; ")
                )?,
                None => writeln!(out, "{w}\t\t\t{theirs}\t{lsj}")?,
            }
            continue;
        }
        let gs = gloss_word(&an, &gl, w);
        if gs.is_empty() {
            writeln!(out, "{w}\t?")?;
        }
        for g in gs {
            let src = g
                .sense
                .as_ref()
                .map_or("-".into(), |s| format!("{:?}", s.source).to_lowercase());
            let readings: Vec<String> = g
                .readings
                .iter()
                .map(|r| match r.note {
                    Some(n) => format!("{} [{n}]", r.text),
                    None => r.text.clone(),
                })
                .collect();
            if writeln!(
                out,
                "{w}\t{} {}\t{}\t{src}\t{}",
                g.hit.lexeme.lemma,
                g.hit.entry.gen.tag.readable(),
                readings.join(" | "),
                g.hit.entry.gen.tag.as_str()
            )
            .is_err()
            {
                return Ok(());
            }
        }
    }
    Ok(())
}
