//! Golden translations of simple learner sentences. The tagger and parser
//! models are built from the treebanks (`epos-syntax train`, see
//! tools/eval/README.md) and are not committed, so this test is skipped
//! when they are missing.

use epos_translate::Translator;

const GOLDEN: &[(&str, &str)] = &[
    ("ὁ ἀνὴρ τὸν παῖδα ἔλυσεν.", "The man loosened the child."),
    ("οἱ στρατιῶται οὐκ ἔφυγον.", "The soldiers did not flee."),
    (
        "ὁ Κῦρος ἔπεμψε τοὺς στρατιώτας εἰς τὴν πόλιν.",
        "Cyrus sent the soldiers into the city.",
    ),
    ("ἡ γυνὴ καλή ἐστιν.", "The woman is beautiful."),
    (
        "ὁ διδάσκαλος τοὺς παῖδας διδάσκει.",
        "The teacher teaches the children.",
    ),
    (
        "οἱ Ἀθηναῖοι τοὺς πολεμίους ἐνίκησαν.",
        "The Athenians conquered the enemies.",
    ),
    (
        "ὁ δοῦλος ἐκ τῆς οἰκίας ἔρχεται.",
        "The slave comes out of the house.",
    ),
    ("τίς τὸν παῖδα ἔλυσεν;", "Who loosened the child?"),
    ("τίνα ὁρᾷς;", "Whom do you see?"),
    ("ἔλυσέ τις τὸν παῖδα.", "Someone loosened the child."),
    ("ἆρα φιλεῖς τὴν θάλατταν;", "Do you love the sea?"),
    ("ποῦ ἐστιν ὁ δεσπότης;", "Where is the master?"),
];

#[test]
fn golden_sentences() {
    let dir = epos_syntax::models_dir();
    if !dir.join("parser.bin").exists() || !dir.join("tagger.bin").exists() {
        eprintln!("skipped: no models in {}", dir.display());
        return;
    }
    let tr = Translator::load().expect("load translator");
    let mut wrong = Vec::new();
    for (greek, english) in GOLDEN {
        let got: Vec<String> = tr.translate(greek).into_iter().map(|t| t.english).collect();
        let got = got.join(" ");
        if got != *english {
            wrong.push(format!("{greek}\n  want {english}\n  got  {got}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
