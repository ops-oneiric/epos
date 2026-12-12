//! The library file: what the builder writes, `library` and `read` give back.
use epos_ffi::library::{write, Unit, Work};
use serde_json::Value;

#[test]
fn library_round_trip() {
    let dir = std::env::temp_dir().join(format!("epos-library-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("library.bin");
    let unit = |r: &str, t: &str, marks: Vec<(u32, String, String)>, a: Vec<u32>| Unit {
        reference: r.into(),
        text: t.into(),
        marks,
        analyses: a,
    };
    let works = vec![
        Work {
            id: "plato.test".into(),
            author: "Plato".into(),
            title: "Test".into(),
            levels: vec!["section".into()],
            units: vec![
                unit(
                    "1a",
                    "ὁ ἄνθρωπος λέγει· καλόν.",
                    vec![(11, "page".into(), "1b".into())],
                    vec![1, 2, 3, 4],
                ),
                unit("1b", "τί;", vec![], vec![5]),
            ],
        },
        Work {
            id: "homer.test".into(),
            author: "Homer".into(),
            title: "Lines".into(),
            levels: vec!["book".into(), "line".into()],
            units: vec![unit("1.1", "μῆνιν ἄειδε", vec![], vec![6, 7])],
        },
    ];
    let analyses: Vec<(String, String)> = [
        ("ὁ", "l-s---mn-"),
        ("ἄνθρωπος", "n-s---mn-"),
        ("λέγω", "v3spia---"),
        ("καλός", "a-s---nn-"),
        ("τίς", "p-s---na-"),
        ("μῆνις", "n-s---fa-"),
        ("ἀείδω", "v2spma---"),
    ]
    .iter()
    .map(|(l, t)| (l.to_string(), t.to_string()))
    .collect();
    write(&path, &works, &analyses).unwrap();
    std::env::set_var("EPOS_LIBRARY", &path);

    let list: Value = serde_json::from_str(&epos_ffi::call(r#"{"op":"library"}"#)).unwrap();
    assert_eq!(list["ok"], true, "{list}");
    assert_eq!(list["works"][0]["id"], "plato.test");
    assert_eq!(list["works"][0]["words"], 5);
    assert_eq!(list["works"][1]["levels"][1], "line");

    let r: Value =
        serde_json::from_str(&epos_ffi::call(r#"{"op":"read","work":"plato.test"}"#)).unwrap();
    assert_eq!(r["total"], 2);
    assert_eq!(r["next"], Value::Null);
    let u = &r["units"][0];
    assert_eq!(u["ref"], "1a");
    assert_eq!(u["marks"][0]["at"], 11);
    assert_eq!(u["marks"][0]["label"], "1b");
    let w = &u["words"][1];
    assert_eq!((w["at"].as_u64(), w["len"].as_u64()), (Some(2), Some(8)));
    assert_eq!(w["lemma"], "ἄνθρωπος");
    assert_eq!(u["words"][3]["lemma"], "καλός");
    assert_eq!(r["units"][1]["words"][0]["tag"], "p-s---na-");

    let r: Value = serde_json::from_str(&epos_ffi::call(
        r#"{"op":"read","work":"homer.test","from":0,"count":1}"#,
    ))
    .unwrap();
    assert_eq!(r["units"][0]["words"][1]["lemma"], "ἀείδω");
    let r: Value = serde_json::from_str(&epos_ffi::call(
        r#"{"op":"read","work":"plato.test","from":0,"count":1}"#,
    ))
    .unwrap();
    assert_eq!(r["next"], 1);

    let r: Value = serde_json::from_str(&epos_ffi::call(
        r#"{"op":"read","work":"plato.test","from":1,"count":5}"#,
    ))
    .unwrap();
    assert_eq!(r["units"].as_array().unwrap().len(), 1);
    assert_eq!(r["units"][0]["ref"], "1b");

    let r: Value =
        serde_json::from_str(&epos_ffi::call(r#"{"op":"contents","work":"plato.test"}"#)).unwrap();
    assert_eq!(r["refs"], serde_json::json!(["1a", "1b"]));

    let r: Value = serde_json::from_str(&epos_ffi::call(r#"{"op":"read","work":"nope"}"#)).unwrap();
    assert_eq!(r["ok"], false);
    std::fs::remove_dir_all(&dir).ok();
}
