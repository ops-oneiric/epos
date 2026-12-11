//! Golden tests for composition (E→G) and "Check my Greek". One composer
//! is built for all cases (building the analyzer takes a few seconds).

use epos_compose::check::{Checker, Severity};
use epos_compose::Composer;

/// English → the exact Greek expected.
const COMPOSE: &[(&str, &str)] = &[
    ("The farmer is in the field.", "ὁ γεωργὸς ἐν τῷ ἀγρῷ ἐστιν."),
    (
        "The slaves loosen the horses.",
        "οἱ δοῦλοι τοὺς ἵππους λύουσιν.",
    ),
    ("We did not flee.", "οὐκ ἐφύγομεν."),
    ("The horses are being loosened.", "οἱ ἵπποι λύονται."),
    ("We must not flee.", "δεῖ ἡμᾶς μὴ φεύγειν."),
    ("I saw the ship.", "τὴν ναῦν εἶδον."),
    (
        "Because of the danger the women fled.",
        "αἱ γυναῖκες διὰ τὸν κίνδυνον ἔφυγον.",
    ),
    ("This is my brother.", "οὗτος ὁ ἀδελφός μού ἐστιν."),
    ("I saw this.", "τοῦτο εἶδον."),
    (
        "The children heard their mother.",
        "οἱ παῖδες τῆς μητρὸς ἤκουσαν.",
    ),
    ("We hear the voice.", "τὴν φωνὴν ἀκούομεν."),
    (
        "The girl came out of the house.",
        "ἡ κόρη ἐκ τῆς οἰκίας ἐξῆλθεν.",
    ),
    ("We saw the Athenians.", "τοὺς Ἀθηναίους εἴδομεν."),
    ("The slaves were working.", "οἱ δοῦλοι εἰργάζοντο."),
    // Everyday English, and ἔρχομαι's Attic suppletion by εἶμι (Smyth 774).
    ("your mom wants to go", "ἡ μήτηρ σου βούλεται ἰέναι."),
    (
        "The soldiers will go to the city.",
        "οἱ στρατιῶται πρὸς τὴν πόλιν ἴασιν.",
    ),
    ("I go to the house.", "πρὸς τὴν οἰκίαν ἔρχομαι."),
];

/// Greek → the rules that must fire (errors only); empty = correct.
const CHECK: &[(&str, &[&str])] = &[
    ("ὁ ἄνθρωπός ἐστιν ἀγαθός.", &[]),
    ("οἱ ἄνθρωποί εἰσιν ἀγαθοί.", &[]),
    ("ὁ πατήρ μου ἀγαθός ἐστιν.", &[]),
    ("τὰ δῶρα καλά ἐστιν.", &[]),
    ("ἄνθρωπός τις ἦλθεν.", &[]),
    ("ὁ γεωργὸς καὶ ὁ δοῦλος βαίνουσιν.", &[]),
    ("οἱ μὲν φεύγουσιν, οἱ δὲ μένουσιν.", &[]),
    ("τὸ τοῦ ἀνδρὸς ὄνομα λέγει.", &[]),
    ("εἰ μὴ λύει, οὐ βαίνομεν.", &[]),
    ("οὐκ ἔστιν, ὦ φίλε.", &[]),
    ("ὁ ανθρωπος τον ιππον λυει.", &[]),
    ("ὁ ἄνθρωπος ἐστιν ἀγαθός.", &["enclitic"]),
    ("τόν ἵππον λύει.", &["grave"]),
    ("οἱ δοῦλοι λύει τὸν ἵππον.", &["agreement"]),
    ("ἐγὼ λύεις τὸν ἵππον.", &["agreement"]),
    ("ἡ ἵππον ἐστὶν ἐν τῷ ἀγρῷ.", &["agreement"]),
    ("τοὺς ἀδελφὸν ὁρῶ.", &["agreement"]),
    ("ἐν τὸν ἀγρόν ἐσμεν.", &["government"]),
    ("εἰς τῷ ἀγρῷ βαίνει.", &["government"]),
    ("μὴ λύει τὸν ἵππον.", &["negation"]),
    ("οὐ λύσῃς τὸν ἵππον.", &["negation"]),
    ("οὐ ἔχω ἵππον.", &["ou"]),
    ("οὐκ λύω τὸν ἵππον.", &["ou"]),
    ("ἐκ ἀγροῦ ἔρχεται.", &["ek"]),
    ("λύουσι αὐτόν.", &["movable-nu"]),
    ("ὁ λογος καλός ἐστιν.", &["accent"]),
    ("ὁ ἄνθρωπος βλορπει.", &["unknown"]),
];

#[test]
fn golden() {
    let c = Composer::load().expect("grammar data");
    let mut failures = Vec::new();
    for (en, want) in COMPOSE {
        let got: Vec<String> = c
            .compose(en)
            .into_iter()
            .map(|r| r.map(|x| x.greek).unwrap_or_else(|e| format!("ERR {e}")))
            .collect();
        if got.join(" ") != *want {
            failures.push(format!("compose {en}: got {got:?}, want {want}"));
        }
    }
    let ck = Checker::new(&c.gen.analyzer);
    for (gr, want) in CHECK {
        let r = ck.check(gr);
        let mut got: Vec<&str> = r
            .issues
            .iter()
            .filter(|i| i.severity == Severity::Error)
            .map(|i| i.rule)
            .collect();
        got.dedup();
        if got != *want {
            failures.push(format!("check {gr}: got {got:?}, want {want:?}"));
        }
    }
    // Composed Greek passes the checker.
    for (en, _) in COMPOSE {
        for r in c.compose(en).into_iter().flatten() {
            let rep = ck.check(&r.greek);
            if rep.errors() > 0 {
                failures.push(format!("composed {} has errors: {:?}", r.greek, rep.issues));
            }
        }
    }
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}
