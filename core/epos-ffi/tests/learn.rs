//! Drills (M10): every lesson's drill is well formed and its answers are the
//! engine's own forms.
use serde_json::{json, Value};
use std::collections::HashSet;

fn call(req: Value) -> Value {
    let reply: Value = serde_json::from_str(&epos_ffi::call(&req.to_string())).unwrap();
    assert_eq!(reply["ok"], true, "{req} → {reply}");
    reply
}

fn lessons() -> Vec<toml::Value> {
    let path = epos_morph::grammar_root().join("learn/lessons.toml");
    let text = std::fs::read_to_string(path).unwrap();
    let parsed: toml::Value = toml::from_str(&text).unwrap();
    parsed["lesson"].as_array().unwrap().clone()
}

fn strings(v: Option<&toml::Value>) -> Vec<String> {
    v.and_then(toml::Value::as_array)
        .map(|a| a.iter().map(|s| s.as_str().unwrap().to_string()).collect())
        .unwrap_or_default()
}

/// Each surface a lemma's paradigm gives for each tag.
fn forms(lemma: &str) -> Vec<(String, String)> {
    call(json!({"op": "paradigm", "lemma": lemma}))["forms"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| {
            (
                f["form"].as_str().unwrap().to_string(),
                f["tag"].as_str().unwrap().to_string(),
            )
        })
        .collect()
}

#[test]
fn every_lesson_drills() {
    let mut ids = HashSet::new();
    for l in lessons() {
        let id = l["id"].as_str().unwrap();
        assert!(ids.insert(id.to_string()), "{id} twice");
        for key in ["drill", "examples"] {
            if let Some(spec) = l.get(key) {
                for t in strings(spec.get("tags"))
                    .iter()
                    .chain(&strings(spec.get("with_tags")))
                {
                    epos_ffi::learn::Pattern::parse(t).unwrap_or_else(|e| panic!("{id}: {e}"));
                }
            }
        }
        let Some(d) = l.get("drill") else { continue };
        let tags = strings(d.get("tags"));
        for lemma in strings(d.get("lemmas")) {
            let reply = call(json!({"op": "drill", "lemmas": [lemma], "tags": tags,
                                    "kinds": strings(d.get("kinds")), "count": 4, "seed": 3}));
            assert!(reply["cells"].as_u64().unwrap() > 0, "{id}: {lemma}");
        }
    }
}

#[test]
fn parse_items_have_one_right_option() {
    let pats = ["v[123][sp]pia---".to_string()];
    let reply = call(json!({"op": "drill", "lemmas": ["λύω"], "tags": pats,
                            "kinds": ["parse"], "count": 12, "seed": 42}));
    let paradigm = forms("λύω");
    let pattern = epos_ffi::learn::Pattern::parse(&pats[0]).unwrap();
    for item in reply["items"].as_array().unwrap() {
        assert_eq!(item["kind"], "parse");
        let form = item["form"].as_str().unwrap();
        let options = item["options"].as_array().unwrap();
        assert_eq!(options.len(), 4, "{item}");
        let answer = item["answer"].as_u64().unwrap() as usize;
        let tags: Vec<&str> = options.iter().map(|o| o["tag"].as_str().unwrap()).collect();
        assert_eq!(tags.iter().collect::<HashSet<_>>().len(), 4, "{item}");
        for (i, tag) in tags.iter().enumerate() {
            assert!(pattern.matches(tag), "{tag}");
            let has = paradigm.iter().any(|(f, t)| f == form && t == tag);
            assert_eq!(has, i == answer, "{form} as {tag}: {item}");
        }
    }
}

#[test]
fn produce_items_accept_every_form() {
    let reply = call(
        json!({"op": "drill", "lemmas": ["λόγος"], "tags": ["n-[sp]---m[ngdav]-"],
                            "kinds": ["produce"], "count": 10, "seed": 5}),
    );
    let paradigm = forms("λόγος");
    for item in reply["items"].as_array().unwrap() {
        let tag = item["parse"]["tag"].as_str().unwrap();
        let mut want: Vec<&str> = paradigm
            .iter()
            .filter(|(_, t)| t == tag)
            .map(|(f, _)| f.as_str())
            .collect();
        want.sort();
        want.dedup();
        let mut got: Vec<&str> = item["answers"]
            .as_array()
            .unwrap()
            .iter()
            .map(|a| a.as_str().unwrap())
            .collect();
        got.sort();
        // Variant spellings stay out of the answers, so `got` may be fewer.
        assert!(
            !got.is_empty() && got.iter().all(|g| want.contains(g)),
            "{tag}: {got:?} vs {want:?}"
        );
    }
    // The same seed deals the same drill.
    let again = call(
        json!({"op": "drill", "lemmas": ["λόγος"], "tags": ["n-[sp]---m[ngdav]-"],
                            "kinds": ["produce"], "count": 10, "seed": 5}),
    );
    assert_eq!(reply["items"], again["items"]);
}

#[test]
fn bad_drills_are_refused() {
    for req in [
        json!({"op": "drill", "lemmas": ["λύω"], "tags": ["v[12"]}),
        json!({"op": "drill", "lemmas": ["λύω"], "tags": ["n-s---mn-"]}),
        json!({"op": "drill", "lemmas": ["ξξξ"], "tags": ["v1spia---"]}),
        json!({"op": "drill", "tags": ["v1spia---"]}),
    ] {
        let reply: Value = serde_json::from_str(&epos_ffi::call(&req.to_string())).unwrap();
        assert_eq!(reply["ok"], false, "{req}");
    }
}

#[test]
fn marking_ignores_word_order_and_movable_nu() {
    let answers = ["οἱ στρατιῶται τοὺς ἵππους ἔχουσιν."];
    let verdict = |text: &str| {
        call(json!({"op": "mark", "text": text, "answers": answers}))["verdict"].clone()
    };
    assert_eq!(verdict("τοὺς ἵππους ἔχουσι οἱ στρατιῶται"), "right");
    assert_eq!(verdict("οι στρατιωται τους ιππους εχουσιν"), "accents");
    assert_eq!(verdict("οἱ στρατιῶται τοὺς ἵππος ἔχουσιν"), "errors");
    assert_eq!(verdict("οἱ στρατιῶται τοὺς βοῦς ἔχουσιν"), "different");
}

/// The translation sentences: every Greek answer passes Check my Greek,
/// and none is taken from the held-out English → Greek test set.
#[test]
fn sentences_are_sound_and_not_held_out() {
    let root = epos_morph::grammar_root();
    let text = std::fs::read_to_string(root.join("learn/sentences.tsv")).unwrap();
    let held_out = std::fs::read_to_string(root.join("../eval/e2g/test.tsv")).unwrap_or_default();
    let fold = |s: &str| epos_morph::greek::fold(s.trim().trim_end_matches(['.', '!', ';', '?']));
    let held: HashSet<String> = held_out
        .lines()
        .filter(|l| !l.starts_with('#'))
        .flat_map(|l| l.split('\t').skip(2).map(fold).collect::<Vec<_>>())
        .collect();
    let ids: HashSet<String> = lessons()
        .iter()
        .map(|l| l["id"].as_str().unwrap().to_string())
        .collect();
    let mut n = 0;
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
    {
        let cols: Vec<&str> = line.split('\t').collect();
        assert_eq!(cols.len(), 3, "{line}");
        assert!(ids.contains(cols[0]), "no lesson {}", cols[0]);
        assert!(
            !held.contains(&fold(cols[1])),
            "held-out English: {}",
            cols[1]
        );
        for greek in cols[2].split(" | ") {
            assert!(!held.contains(&fold(greek)), "held-out Greek: {greek}");
            let r = call(json!({"op": "check", "text": greek}));
            assert_eq!(r["errors"], 0, "{greek}: {}", r["issues"]);
        }
        n += 1;
    }
    assert!(n >= 80, "{n} sentences");
}
