//! List the lexemes behind a lemma, with their forms:
//! `cargo run --release -p epos-ffi --example lexemes -- νόος`
fn main() {
    let lemma = std::env::args().nth(1).unwrap_or_else(|| "νόος".into());
    let an = epos_morph::load_analyzer().unwrap();
    let want = epos_morph::greek::normalize_input(&lemma);
    for i in 0..an.lexeme_count() as u32 {
        let l = an.lexeme(i);
        if epos_morph::greek::normalize_input(l.lemma()) != want {
            continue;
        }
        let forms: Vec<String> = an
            .lexeme_entries(i)
            .map(|e| format!("{}:{}:{}", e.surface(), e.tag().as_str(), e.src().code()))
            .collect();
        println!(
            "#{i} {} — {} ({} forms)\n  {}",
            l.lemma(),
            l.gloss().chars().take(80).collect::<String>(),
            forms.len(),
            forms.join(" ")
        );
    }
}
