//! Paradigm tables for the explorer: a lemma's forms laid out the way a
//! grammar prints them. Verbs get person × number per tense, mood and
//! voice; nouns case × number; adjectives, pronouns, the article and
//! participles case and number × gender. Verbs also get principal parts.

use epos_morph::tag::*;
use serde_json::{json, Value};

type Key = Box<dyn Fn(&Tag) -> Option<usize>>;

/// One axis of a table: the tag position it reads and its values, in order.
struct Axis {
    labels: Vec<String>,
    key: Key,
}

/// `values` are (codes, label): the tag bytes at `pos`, one string per
/// code, separated by `|` when several share a row (the dual's n./a./v.).
fn axis(values: &[(&str, &str)], pos: &'static [usize]) -> Axis {
    let codes: Vec<Vec<Vec<u8>>> = values
        .iter()
        .map(|(c, _)| c.split('|').map(|x| x.as_bytes().to_vec()).collect())
        .collect();
    Axis {
        labels: values.iter().map(|(_, l)| l.to_string()).collect(),
        key: Box::new(move |t: &Tag| {
            let got: Vec<u8> = pos.iter().map(|&i| t.get(i)).collect();
            codes.iter().position(|c| c.contains(&got))
        }),
    }
}

const PERSONS: &[(&str, &str)] = &[("1", "1st"), ("2", "2nd"), ("3", "3rd")];
const NUMBERS: &[(&str, &str)] = &[("s", "singular"), ("d", "dual"), ("p", "plural")];
const CASES: &[(&str, &str)] = &[
    ("n", "nom."),
    ("g", "gen."),
    ("d", "dat."),
    ("a", "acc."),
    ("v", "voc."),
];
const GENDERS: &[(&str, &str)] = &[
    ("m", "masc."),
    ("f", "fem."),
    ("c", "m./f."),
    ("n", "neut."),
];
const CASE_NUMBERS: &[(&str, &str)] = &[
    ("sn", "nom. sg."),
    ("sg", "gen. sg."),
    ("sd", "dat. sg."),
    ("sa", "acc. sg."),
    ("sv", "voc. sg."),
    ("dn|da|dv", "n./a./v. du."),
    ("dg|dd", "g./d. du."),
    ("pn", "nom. pl."),
    ("pg", "gen. pl."),
    ("pd", "dat. pl."),
    ("pa", "acc. pl."),
    ("pv", "voc. pl."),
];

const TENSES: &[u8] = b"pifarlt";
const MOODS: &[u8] = b"isomnp";
const VOICES: &[u8] = b"amep";

fn name(i: usize, c: u8) -> &'static str {
    match (i, c) {
        (TENSE, b'p') => "present",
        (TENSE, b'i') => "imperfect",
        (TENSE, b'f') => "future",
        (TENSE, b'a') => "aorist",
        (TENSE, b'r') => "perfect",
        (TENSE, b'l') => "pluperfect",
        (TENSE, b't') => "future perfect",
        (MOOD, b'i') => "indicative",
        (MOOD, b's') => "subjunctive",
        (MOOD, b'o') => "optative",
        (MOOD, b'm') => "imperative",
        (MOOD, b'n') => "infinitive",
        (MOOD, b'p') => "participle",
        (VOICE, b'a') => "active",
        (VOICE, b'm') => "middle",
        (VOICE, b'e') => "middle-passive",
        (VOICE, b'p') => "passive",
        (GENDER, b'm') => "masculine",
        (GENDER, b'f') => "feminine",
        (GENDER, b'n') => "neuter",
        (GENDER, b'c') => "common gender",
        (DEGREE, b'c') => "comparative",
        (DEGREE, b's') => "superlative",
        _ => "",
    }
}

fn rank(set: &[u8], c: u8) -> usize {
    set.iter().position(|&x| x == c).unwrap_or(set.len())
}

/// Lay `forms` out on `rows` × `cols`, dropping empty rows and columns.
fn table(title: String, forms: &[(&str, Tag)], rows: Axis, cols: Axis) -> Option<Value> {
    let mut cells = vec![vec![Vec::<String>::new(); cols.labels.len()]; rows.labels.len()];
    let mut any = false;
    for (f, t) in forms {
        if let (Some(r), Some(c)) = ((rows.key)(t), (cols.key)(t)) {
            let cell = &mut cells[r][c];
            if !cell.iter().any(|x| x == f) {
                cell.push(f.to_string());
            }
            any = true;
        }
    }
    if !any {
        return None;
    }
    let keep_r: Vec<usize> = (0..rows.labels.len())
        .filter(|&r| cells[r].iter().any(|c| !c.is_empty()))
        .collect();
    let keep_c: Vec<usize> = (0..cols.labels.len())
        .filter(|&c| cells.iter().any(|row| !row[c].is_empty()))
        .collect();
    Some(json!({
        "title": title,
        "rows": keep_r.iter().map(|&r| &rows.labels[r]).collect::<Vec<_>>(),
        "cols": keep_c.iter().map(|&c| &cols.labels[c]).collect::<Vec<_>>(),
        "cells": keep_r.iter().map(|&r| keep_c.iter().map(|&c| &cells[r][c]).collect::<Vec<_>>()).collect::<Vec<_>>(),
    }))
}

fn single() -> Axis {
    Axis {
        labels: vec![String::new()],
        key: Box::new(|_| Some(0)),
    }
}

/// Tables for every form of one lemma, in grammar-book order.
pub fn tables(forms: &[(&str, Tag)]) -> Vec<Value> {
    let mut out = Vec::new();
    let verbal: Vec<&(&str, Tag)> = forms.iter().filter(|(_, t)| t.get(POS) == b'v').collect();
    if !verbal.is_empty() {
        let mut keys: Vec<(u8, u8, u8)> = verbal
            .iter()
            .map(|(_, t)| (t.get(TENSE), t.get(MOOD), t.get(VOICE)))
            .collect();
        keys.sort_by_key(|&(t, m, v)| (rank(TENSES, t), rank(MOODS, m), rank(VOICES, v)));
        keys.dedup();
        for (te, mo, vo) in keys {
            let these: Vec<(&str, Tag)> = verbal
                .iter()
                .filter(|(_, t)| (t.get(TENSE), t.get(MOOD), t.get(VOICE)) == (te, mo, vo))
                .map(|&&(f, t)| (f, t))
                .collect();
            let title = [name(TENSE, te), name(MOOD, mo), name(VOICE, vo)]
                .iter()
                .filter(|s| !s.is_empty())
                .copied()
                .collect::<Vec<_>>()
                .join(" ");
            let t = match mo {
                b'n' => table(title, &these, single(), single()),
                b'p' => table(
                    title,
                    &these,
                    axis(CASE_NUMBERS, &[NUMBER, CASE]),
                    axis(GENDERS, &[GENDER]),
                ),
                _ => table(
                    title,
                    &these,
                    axis(PERSONS, &[PERSON]),
                    axis(NUMBERS, &[NUMBER]),
                ),
            };
            out.extend(t);
        }
    }
    let nominal: Vec<(&str, Tag)> = forms
        .iter()
        .filter(|(_, t)| t.get(POS) != b'v' && t.get(CASE) != b'-')
        .copied()
        .collect();
    let nouns: Vec<(&str, Tag)> = nominal
        .iter()
        .filter(|(_, t)| t.get(POS) == b'n')
        .copied()
        .collect();
    if !nouns.is_empty() {
        let mut genders: Vec<u8> = nouns.iter().map(|(_, t)| t.get(GENDER)).collect();
        genders.sort_by_key(|&g| rank(b"mfcn", g));
        genders.dedup();
        for g in genders {
            let these: Vec<(&str, Tag)> = nouns
                .iter()
                .filter(|(_, t)| t.get(GENDER) == g)
                .copied()
                .collect();
            let title = match name(GENDER, g) {
                "" => "noun".to_string(),
                n => format!("noun, {n}"),
            };
            out.extend(table(
                title,
                &these,
                axis(CASES, &[CASE]),
                axis(NUMBERS, &[NUMBER]),
            ));
        }
    }
    let gendered: Vec<(&str, Tag)> = nominal
        .iter()
        .filter(|(_, t)| t.get(POS) != b'n')
        .copied()
        .collect();
    let mut degrees: Vec<u8> = gendered.iter().map(|(_, t)| t.get(DEGREE)).collect();
    degrees.sort_by_key(|&d| rank(b"-pcs", d));
    degrees.dedup();
    for d in degrees {
        let these: Vec<(&str, Tag)> = gendered
            .iter()
            .filter(|(_, t)| t.get(DEGREE) == d)
            .copied()
            .collect();
        let title = match name(DEGREE, d) {
            "" => "declension".to_string(),
            n => n.to_string(),
        };
        out.extend(table(
            title,
            &these,
            axis(CASE_NUMBERS, &[NUMBER, CASE]),
            axis(GENDERS, &[GENDER]),
        ));
    }
    out
}

/// The six principal parts of a verb, as `{label, forms}`; a part the
/// lexicon lacks has no forms. Deponents fall back to the middle.
pub fn principal_parts(forms: &[(&str, Tag)]) -> Vec<Value> {
    let find = |tense: u8, voices: &[u8]| -> Vec<String> {
        for &v in voices {
            let mut hit: Vec<String> = forms
                .iter()
                .filter(|(_, t)| {
                    t.get(POS) == b'v'
                        && t.get(TENSE) == tense
                        && t.get(MOOD) == b'i'
                        && t.get(VOICE) == v
                        && t.get(PERSON) == b'1'
                        && t.get(NUMBER) == b's'
                })
                .map(|(f, _)| f.to_string())
                .collect();
            hit.dedup();
            if !hit.is_empty() {
                return hit;
            }
        }
        Vec::new()
    };
    if !forms.iter().any(|(_, t)| t.get(POS) == b'v') {
        return Vec::new();
    }
    [
        ("present", find(b'p', b"aem")),
        ("future", find(b'f', b"am")),
        ("aorist", find(b'a', b"am")),
        ("perfect active", find(b'r', b"a")),
        ("perfect middle-passive", find(b'r', b"emp")),
        ("aorist passive", find(b'a', b"p")),
    ]
    .into_iter()
    .map(|(label, forms)| json!({"label": label, "forms": forms}))
    .collect()
}
