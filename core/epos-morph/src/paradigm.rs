//! Morphotactics for the spike: which morphemes combine, in what order, and
//! which accent rule applies. Endings are written as underlying strings that
//! include the thematic vowel (see `grammar/lexicon/spike.toml` for notation).
//!
//! In M1 these tables move out of code into grammar data files.

use serde::Deserialize;
use unicode_normalization::UnicodeNormalization;

use crate::accent;
use crate::greek::{parse, render, Br, Nuc, Seg, Word, V};
use crate::phonology;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Form {
    pub surface: String,
    pub lemma: String,
    pub pos: &'static str,
    /// Morphological tag, e.g. `pres.ind.act.1sg` or `gen.sg.m`.
    pub tag: String,
    /// Morpheme segmentation for display, e.g. `ἐ-λῡ-σα`.
    pub morphemes: String,
    pub gloss: String,
}

#[derive(Debug, Deserialize)]
pub struct Lexicon {
    #[serde(default)]
    pub verb: Vec<VerbEntry>,
    #[serde(default)]
    pub noun: Vec<NounEntry>,
}

#[derive(Debug, Deserialize)]
pub struct VerbEntry {
    pub lemma: String,
    pub stem: String,
    pub class: VerbClass,
    pub gloss: String,
}

#[derive(Debug, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum VerbClass {
    Thematic,
    ContractA,
}

#[derive(Debug, Deserialize)]
pub struct NounEntry {
    pub lemma: String,
    pub stem: String,
    pub gender: String,
    pub gloss: String,
}

impl Lexicon {
    pub fn from_toml(src: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(src)
    }
}

#[derive(Clone, Copy)]
enum AccentRule {
    Recessive,
    Penult,
}

#[derive(Clone, Copy)]
enum StemKind {
    Present,
    /// Contract stems lengthen their final vowel before σ (τιμα- → τιμη-σ-).
    Lengthened,
}

struct Set {
    tag: &'static str,
    augment: bool,
    stem: StemKind,
    rule: AccentRule,
    /// (person/number or "", ending, takes movable ν)
    endings: &'static [(&'static str, &'static str, bool)],
}

const VERB_SETS: &[Set] = &[
    Set {
        tag: "pres.ind.act",
        augment: false,
        stem: StemKind::Present,
        rule: AccentRule::Recessive,
        endings: &[
            ("1sg", "ω", false),
            ("2sg", "εις", false),
            ("3sg", "ει", false),
            ("1pl", "ομεν", false),
            ("2pl", "ετε", false),
            ("3pl", "ου*σι", true),
        ],
    },
    Set {
        tag: "pres.ind.mp",
        augment: false,
        stem: StemKind::Present,
        rule: AccentRule::Recessive,
        endings: &[
            ("1sg", "ομαι", false),
            ("2sg", "ῃ", false),
            ("3sg", "εται", false),
            ("1pl", "ομεθα", false),
            ("2pl", "εσθε", false),
            ("3pl", "ονται", false),
        ],
    },
    Set {
        tag: "impf.ind.act",
        augment: true,
        stem: StemKind::Present,
        rule: AccentRule::Recessive,
        endings: &[
            ("1sg", "ον", false),
            ("2sg", "ες", false),
            ("3sg", "ε", true),
            ("1pl", "ομεν", false),
            ("2pl", "ετε", false),
            ("3pl", "ον", false),
        ],
    },
    Set {
        tag: "impf.ind.mp",
        augment: true,
        stem: StemKind::Present,
        rule: AccentRule::Recessive,
        endings: &[
            ("1sg", "ομην", false),
            ("2sg", "ου*", false),
            ("3sg", "ετο", false),
            ("1pl", "ομεθα", false),
            ("2pl", "εσθε", false),
            ("3pl", "οντο", false),
        ],
    },
    Set {
        tag: "fut.ind.act",
        augment: false,
        stem: StemKind::Lengthened,
        rule: AccentRule::Recessive,
        endings: &[
            ("1sg", "σω", false),
            ("2sg", "σεις", false),
            ("3sg", "σει", false),
            ("1pl", "σομεν", false),
            ("2pl", "σετε", false),
            ("3pl", "σου*σι", true),
        ],
    },
    Set {
        tag: "aor.ind.act",
        augment: true,
        stem: StemKind::Lengthened,
        rule: AccentRule::Recessive,
        endings: &[
            ("1sg", "σα", false),
            ("2sg", "σας", false),
            ("3sg", "σε", true),
            ("1pl", "σαμεν", false),
            ("2pl", "σατε", false),
            ("3pl", "σαν", false),
        ],
    },
    Set {
        tag: "pres.inf.act",
        augment: false,
        stem: StemKind::Present,
        rule: AccentRule::Recessive,
        endings: &[("", "ει*ν", false)],
    },
    Set {
        tag: "pres.inf.mp",
        augment: false,
        stem: StemKind::Present,
        rule: AccentRule::Recessive,
        endings: &[("", "εσθαι", false)],
    },
    Set {
        tag: "fut.inf.act",
        augment: false,
        stem: StemKind::Lengthened,
        rule: AccentRule::Recessive,
        endings: &[("", "σει*ν", false)],
    },
    Set {
        tag: "aor.inf.act",
        augment: false,
        stem: StemKind::Lengthened,
        rule: AccentRule::Penult,
        endings: &[("", "σαι", false)],
    },
];

const O_DECL_MASC: &[(&str, &str)] = &[
    ("nom.sg", "ος"),
    ("gen.sg", "ου*"),
    ("dat.sg", "ῳ"),
    ("acc.sg", "ον"),
    ("voc.sg", "ε"),
    ("nom.pl", "οι"),
    ("gen.pl", "ων"),
    ("dat.pl", "οις"),
    ("acc.pl", "ου*ς"),
    ("voc.pl", "οι"),
];

const O_DECL_NEUT: &[(&str, &str)] = &[
    ("nom.sg", "ον"),
    ("gen.sg", "ου*"),
    ("dat.sg", "ῳ"),
    ("acc.sg", "ον"),
    ("voc.sg", "ον"),
    ("nom.pl", "α"),
    ("gen.pl", "ων"),
    ("dat.pl", "οις"),
    ("acc.pl", "α"),
    ("voc.pl", "α"),
];

fn augment() -> Seg {
    let mut n = Nuc::new(V::E);
    n.br = Br::Smooth;
    Seg::N(n)
}

/// Underlying segmentation with length marks, for the inspector.
fn show(w: &Word) -> String {
    let mut s = String::new();
    for (i, seg) in w.iter().enumerate() {
        if let Seg::C(c) = seg {
            // Final sigma only at the end of the morpheme.
            s.push(if *c == 'σ' && i + 1 == w.len() {
                'ς'
            } else {
                *c
            });
            continue;
        }
        let mut one = render(&vec![*seg]);
        if let Seg::N(n) = seg {
            if n.long && matches!(n.v, V::A | V::I | V::U) && !n.isub {
                one.push('\u{0304}');
            }
        }
        s.push_str(&one);
    }
    s.nfc().collect()
}

fn movable_nu_ok(w: &Word) -> bool {
    matches!(w.last(), Some(Seg::N(n)) if (n.v == V::E && !n.long) || n.v == V::I)
}

pub fn verb_forms(e: &VerbEntry) -> Vec<Form> {
    let present = parse(&e.stem);
    let mut lengthened = present.clone();
    if e.class == VerbClass::ContractA {
        phonology::lengthen_final_vowel(&mut lengthened);
    }
    let mut out = Vec::new();
    for set in VERB_SETS {
        let stem = match set.stem {
            StemKind::Present => &present,
            StemKind::Lengthened => &lengthened,
        };
        for &(pn, ending, nu) in set.endings {
            let mut w: Word = Vec::new();
            let mut parts = Vec::new();
            if set.augment {
                w.push(augment());
                parts.push("ἐ".to_string());
            }
            w.extend(stem.iter().copied());
            parts.push(show(stem));
            let end = parse(ending);
            parts.push(show(&end));
            w.extend(end);

            match set.rule {
                AccentRule::Recessive => accent::recessive(&mut w),
                AccentRule::Penult => accent::on_penult(&mut w),
            }
            if e.class == VerbClass::ContractA {
                phonology::contract(&mut w);
            }

            let tag = if pn.is_empty() {
                set.tag.to_string()
            } else {
                format!("{}.{}", set.tag, pn)
            };
            let mut push = |w: &Word, extra: &str| {
                out.push(Form {
                    surface: render(w),
                    lemma: e.lemma.nfc().collect(),
                    pos: "verb",
                    tag: tag.clone(),
                    morphemes: format!("{}{}", parts.join("-"), extra),
                    gloss: e.gloss.clone(),
                });
            };
            push(&w, "");
            if nu && movable_nu_ok(&w) {
                let mut wn = w.clone();
                wn.push(Seg::C('ν'));
                push(&wn, "(ν)");
            }
        }
    }
    out
}

pub fn noun_forms(e: &NounEntry) -> Vec<Form> {
    let (syl, acc) = accent::lexical_accent(&parse(&e.lemma)).unwrap_or((0, Default::default()));
    let stem = parse(&e.stem);
    let table = if e.gender == "n" {
        O_DECL_NEUT
    } else {
        O_DECL_MASC
    };
    table
        .iter()
        .map(|&(tag, ending)| {
            let end = parse(ending);
            let mut w = stem.clone();
            w.extend(end.iter().copied());
            let oxytone_circ = tag.starts_with("gen") || tag.starts_with("dat");
            accent::persistent(&mut w, syl, acc, oxytone_circ);
            Form {
                surface: render(&w),
                lemma: e.lemma.nfc().collect(),
                pos: "noun",
                tag: format!("{tag}.{}", e.gender),
                morphemes: format!("{}-{}", show(&stem), show(&end)),
                gloss: e.gloss.clone(),
            }
        })
        .collect()
}

pub fn all_forms(lex: &Lexicon) -> Vec<Form> {
    let mut v: Vec<Form> = lex.verb.iter().flat_map(verb_forms).collect();
    v.extend(lex.noun.iter().flat_map(noun_forms));
    v
}
