//! Golden paradigms (standard Attic forms, cf. Smyth §§383, 385, 229–230).
//! Each expected form was written from the grammar tables, not from the
//! generator's output.

use epos_morph::{all_forms, Form, Lexicon, SPIKE_LEXICON};
use unicode_normalization::UnicodeNormalization;

fn forms() -> Vec<Form> {
    all_forms(&Lexicon::from_toml(SPIKE_LEXICON).unwrap())
}

/// All surfaces for lemma + tag (movable-ν variants included).
fn get(all: &[Form], lemma: &str, tag: &str) -> Vec<String> {
    let lemma: String = lemma.nfc().collect();
    all.iter()
        .filter(|f| f.lemma == lemma && f.tag == tag)
        .map(|f| f.surface.clone())
        .collect()
}

fn check(lemma: &str, prefix: &str, expected: &[(&str, &str)]) {
    let all = forms();
    let mut failures = Vec::new();
    for (suffix, want) in expected {
        let tag = if suffix.is_empty() {
            prefix.to_string()
        } else if prefix.is_empty() {
            suffix.to_string()
        } else {
            format!("{prefix}.{suffix}")
        };
        let want: Vec<String> = want.split('/').map(|w| w.nfc().collect()).collect();
        let got = get(&all, lemma, &tag);
        if got != want {
            failures.push(format!("{lemma} {tag}: want {want:?}, got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

const PN: [&str; 6] = ["1sg", "2sg", "3sg", "1pl", "2pl", "3pl"];

fn six(lemma: &str, prefix: &str, forms: [&str; 6]) {
    let pairs: Vec<(&str, &str)> = PN.iter().copied().zip(forms).collect();
    check(lemma, prefix, &pairs);
}

#[test]
fn luo_present() {
    six(
        "λύω",
        "pres.ind.act",
        ["λύω", "λύεις", "λύει", "λύομεν", "λύετε", "λύουσι/λύουσιν"],
    );
    six(
        "λύω",
        "pres.ind.mp",
        ["λύομαι", "λύῃ", "λύεται", "λυόμεθα", "λύεσθε", "λύονται"],
    );
}

#[test]
fn luo_imperfect() {
    six(
        "λύω",
        "impf.ind.act",
        ["ἔλυον", "ἔλυες", "ἔλυε/ἔλυεν", "ἐλύομεν", "ἐλύετε", "ἔλυον"],
    );
    six(
        "λύω",
        "impf.ind.mp",
        [
            "ἐλυόμην",
            "ἐλύου",
            "ἐλύετο",
            "ἐλυόμεθα",
            "ἐλύεσθε",
            "ἐλύοντο",
        ],
    );
}

#[test]
fn luo_future_aorist() {
    six(
        "λύω",
        "fut.ind.act",
        [
            "λύσω",
            "λύσεις",
            "λύσει",
            "λύσομεν",
            "λύσετε",
            "λύσουσι/λύσουσιν",
        ],
    );
    six(
        "λύω",
        "aor.ind.act",
        [
            "ἔλυσα",
            "ἔλυσας",
            "ἔλυσε/ἔλυσεν",
            "ἐλύσαμεν",
            "ἐλύσατε",
            "ἔλυσαν",
        ],
    );
}

#[test]
fn luo_infinitives() {
    check("λύω", "pres.inf.act", &[("", "λύειν")]);
    check("λύω", "pres.inf.mp", &[("", "λύεσθαι")]);
    check("λύω", "fut.inf.act", &[("", "λύσειν")]);
    check("λύω", "aor.inf.act", &[("", "λῦσαι")]);
}

#[test]
fn timao_present() {
    six(
        "τιμάω",
        "pres.ind.act",
        [
            "τιμῶ",
            "τιμᾷς",
            "τιμᾷ",
            "τιμῶμεν",
            "τιμᾶτε",
            "τιμῶσι/τιμῶσιν",
        ],
    );
    six(
        "τιμάω",
        "pres.ind.mp",
        [
            "τιμῶμαι",
            "τιμᾷ",
            "τιμᾶται",
            "τιμώμεθα",
            "τιμᾶσθε",
            "τιμῶνται",
        ],
    );
}

#[test]
fn timao_imperfect() {
    six(
        "τιμάω",
        "impf.ind.act",
        ["ἐτίμων", "ἐτίμας", "ἐτίμα", "ἐτιμῶμεν", "ἐτιμᾶτε", "ἐτίμων"],
    );
    six(
        "τιμάω",
        "impf.ind.mp",
        [
            "ἐτιμώμην",
            "ἐτιμῶ",
            "ἐτιμᾶτο",
            "ἐτιμώμεθα",
            "ἐτιμᾶσθε",
            "ἐτιμῶντο",
        ],
    );
}

#[test]
fn timao_future_aorist() {
    six(
        "τιμάω",
        "fut.ind.act",
        [
            "τιμήσω",
            "τιμήσεις",
            "τιμήσει",
            "τιμήσομεν",
            "τιμήσετε",
            "τιμήσουσι/τιμήσουσιν",
        ],
    );
    six(
        "τιμάω",
        "aor.ind.act",
        [
            "ἐτίμησα",
            "ἐτίμησας",
            "ἐτίμησε/ἐτίμησεν",
            "ἐτιμήσαμεν",
            "ἐτιμήσατε",
            "ἐτίμησαν",
        ],
    );
}

#[test]
fn timao_infinitives() {
    check("τιμάω", "pres.inf.act", &[("", "τιμᾶν")]);
    check("τιμάω", "pres.inf.mp", &[("", "τιμᾶσθαι")]);
    check("τιμάω", "fut.inf.act", &[("", "τιμήσειν")]);
    check("τιμάω", "aor.inf.act", &[("", "τιμῆσαι")]);
}

const CASES: [&str; 10] = [
    "nom.sg", "gen.sg", "dat.sg", "acc.sg", "voc.sg", "nom.pl", "gen.pl", "dat.pl", "acc.pl",
    "voc.pl",
];

fn decl(lemma: &str, gender: &str, forms: [&str; 10]) {
    let tags: Vec<String> = CASES.iter().map(|c| format!("{c}.{gender}")).collect();
    let pairs: Vec<(&str, &str)> = tags.iter().map(String::as_str).zip(forms).collect();
    check(lemma, "", &pairs);
}

#[test]
fn second_declension() {
    decl(
        "λόγος",
        "m",
        [
            "λόγος",
            "λόγου",
            "λόγῳ",
            "λόγον",
            "λόγε",
            "λόγοι",
            "λόγων",
            "λόγοις",
            "λόγους",
            "λόγοι",
        ],
    );
    decl(
        "ἄνθρωπος",
        "m",
        [
            "ἄνθρωπος",
            "ἀνθρώπου",
            "ἀνθρώπῳ",
            "ἄνθρωπον",
            "ἄνθρωπε",
            "ἄνθρωποι",
            "ἀνθρώπων",
            "ἀνθρώποις",
            "ἀνθρώπους",
            "ἄνθρωποι",
        ],
    );
    decl(
        "ποταμός",
        "m",
        [
            "ποταμός",
            "ποταμοῦ",
            "ποταμῷ",
            "ποταμόν",
            "ποταμέ",
            "ποταμοί",
            "ποταμῶν",
            "ποταμοῖς",
            "ποταμούς",
            "ποταμοί",
        ],
    );
    decl(
        "δῶρον",
        "n",
        [
            "δῶρον",
            "δώρου",
            "δώρῳ",
            "δῶρον",
            "δῶρον",
            "δῶρα",
            "δώρων",
            "δώροις",
            "δῶρα",
            "δῶρα",
        ],
    );
}

#[test]
fn lemma_is_first_form() {
    let all = forms();
    for lemma in ["λύω", "λόγος", "ἄνθρωπος", "ποταμός", "δῶρον"] {
        let first = all.iter().find(|f| f.lemma == lemma).unwrap();
        assert_eq!(first.surface, lemma);
    }
}
