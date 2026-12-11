use std::sync::OnceLock;

use epos_morph::{build_analyzer, Analyzer};

fn analyzer() -> &'static Analyzer {
    static A: OnceLock<Analyzer> = OnceLock::new();
    A.get_or_init(|| {
        build_analyzer(Some(&[
            "λύω",
            "τιμάω",
            "ἄνθρωπος",
            "δέ",
            "ἐπί",
            "οὗτος",
            "νῦν",
            "θάλασσα",
        ]))
        .expect("lexicon")
    })
}

fn readings(word: &str) -> Vec<(String, String, bool)> {
    analyzer()
        .analyze(word)
        .into_iter()
        .map(|h| {
            (
                h.lexeme.lemma().to_string(),
                h.entry.tag().readable(),
                h.exact,
            )
        })
        .collect()
}

#[test]
fn exact_single_reading() {
    assert_eq!(
        readings("ἐλύσαμεν"),
        vec![("λύω".into(), "aor.ind.act.1pl".into(), true)]
    );
}

#[test]
fn ambiguity_is_reported() {
    // τιμᾷ: present active 3sg and present middle/passive 2sg.
    let r = readings("τιμᾷ");
    assert!(r.contains(&("τιμάω".into(), "pres.ind.act.3sg".into(), true)));
    assert!(r.contains(&("τιμάω".into(), "pres.ind.mp.2sg".into(), true)));
}

#[test]
fn unaccented_input_still_found() {
    // ἄνθρωπος is masculine or feminine.
    let r = readings("ανθρωπου");
    assert_eq!(
        r,
        vec![
            ("ἄνθρωπος".into(), "noun gen.sg.m".into(), false),
            ("ἄνθρωπος".into(), "noun gen.sg.f".into(), false)
        ]
    );
}

#[test]
fn grave_and_capitals() {
    assert!(readings("ἀνθρώπους")[0].2);
    assert!(readings("Ἄνθρωπος").iter().any(|r| r.1 == "noun nom.sg.m"));
}

#[test]
fn elision_restores_the_vowel() {
    assert!(readings("δ’").iter().any(|r| r.0 == "δέ" && r.2));
    // Aspirated before a rough breathing: ἐφ’ ἡμῖν
    assert!(readings("ἐφ’").iter().any(|r| r.0 == "ἐπί" && r.2));
    // Elision written as a breathing mark (δ̓)
    assert!(readings("δ\u{0313}").iter().any(|r| r.0 == "δέ"));
}

#[test]
fn spelling_variants_and_deictic_iota() {
    assert!(readings("θάλαττα").iter().any(|r| r.0 == "θάλασσα"));
    assert!(readings("οὑτοσί").iter().any(|r| r.0 == "οὗτος"));
}

/// A compiled store written to disk and memory-mapped analyses exactly like
/// the one built in memory, and keeps each lexeme's forms in generation order.
#[test]
fn compiled_store_round_trip() {
    use epos_morph::{generate_all, store::Store, Grammar, Lexicon};
    let lex = Lexicon::load(&epos_morph::lexicon::default_dir())
        .expect("lexicon")
        .filtered(&["λύω", "ἄνθρωπος", "βοῦς", "ἐπί"]);
    let forms = generate_all(&Grammar::load(), &lex);
    let order: Vec<String> = forms[0].forms.iter().map(|g| g.surface.clone()).collect();
    let bytes = Store::build(forms).expect("store");
    let path = std::env::temp_dir().join(format!("epos-morph-test-{}.bin", std::process::id()));
    std::fs::write(&path, &bytes).expect("write");
    let mapped = Analyzer::open(&path).expect("open");
    let built = Analyzer::from_bytes(bytes);
    for w in ["λύομεν", "ἀνθρώπου", "βοῦς", "ἐφ’", "ανθρωπος"] {
        let a: Vec<String> = mapped.analyze(w).iter().map(|h| format!("{h:?}")).collect();
        let b: Vec<String> = built.analyze(w).iter().map(|h| format!("{h:?}")).collect();
        assert!(!a.is_empty(), "{w}");
        assert_eq!(a, b, "{w}");
    }
    let first = mapped.lexeme(0);
    let gen: Vec<&str> = mapped
        .lexeme_entries(first.id)
        .map(|e| e.surface())
        .collect();
    assert_eq!(gen, order);
    std::fs::remove_file(&path).ok();
}
