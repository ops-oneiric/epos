//! Composition from parts, with each target's own entry withheld.

use epos_meaning::derive::compose_with;
use epos_meaning::glossary::{default_dir, Glossary};

fn composed(gl: &Glossary, lemma: &str) -> String {
    let own = |x: &str| if x == lemma { None } else { gl.lookup(x) };
    compose_with(gl, lemma, &own, 0).map_or_else(String::new, |s| s.gloss)
}

#[test]
fn operators() {
    let gl = Glossary::load(&default_dir()).unwrap();
    for (lemma, want) in [
        ("ἀπάγω", "lead away"),
        ("ἐξάγω", "lead out"),
        ("συμπέμπω", "send together"),
        ("δικαστής", "one who judges"),
        ("βουλευτής", "one who plans"),
        ("ναυμαχία", "ship-battle"),
        ("ἄτιμος", "without honour"),
        ("εὐτυχέω", "have good fortune"),
        ("δηλόω", "make clear"),
        ("δουλεύω", "be a slave"),
    ] {
        assert_eq!(composed(&gl, lemma), want, "{lemma}");
    }
    // Rough breathing is not the privative prefix.
    assert!(!composed(&gl, "ἁπλόος").starts_with("not"));
}
