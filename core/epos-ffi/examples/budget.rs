//! Times the app's calls against the PLAN §10.3 budgets:
//! `cargo run --release -p epos-ffi --example budget [grammar-dir]`.
use std::time::Instant;

fn main() {
    if let Some(root) = std::env::args().nth(1) {
        epos_morph::set_grammar_root(root.into());
    }
    let reqs = [
        r#"{"op":"input","text":"a)nh/r"}"#,
        r#"{"op":"inspect","word":"λόγου"}"#,
        r#"{"op":"inspect","word":"ἔλυσαν"}"#,
        r#"{"op":"check","text":"ὁ ἄνθρωπος λύει τὸν ἵππον."}"#,
        r#"{"op":"compose","text":"The man sees the horse."}"#,
        r#"{"op":"compose","text":"The soldiers were not willing to flee."}"#,
        r#"{"op":"translate","text":"ὁ ἄνθρωπος βλέπει τὸν ἵππον."}"#,
        r#"{"op":"translate","text":"οἱ δὲ στρατιῶται οὐκ ἤθελον φεύγειν εἰς τὴν πόλιν."}"#,
        r#"{"op":"paradigm","lemma":"λύω"}"#,
    ];
    for r in reqs {
        let t = Instant::now();
        let out = epos_ffi::call(r);
        let v: serde_json::Value = serde_json::from_str(&out).unwrap();
        println!(
            "{:>8.1} ms  ok={}  {}",
            t.elapsed().as_secs_f64() * 1000.0,
            v["ok"],
            &r[..r.len().min(60)]
        );
        if std::env::var_os("EPOS_SHOW").is_some() {
            println!("{}", out.chars().take(500).collect::<String>());
        }
    }
    // Dirty memory (what iOS counts against the app) versus clean pages
    // mapped from the read-only assets.
    if let Ok(status) = std::fs::read_to_string("/proc/self/status") {
        for l in status.lines() {
            if l.starts_with("VmHWM") || l.starts_with("RssAnon") || l.starts_with("RssFile") {
                println!("{l}");
            }
        }
    }
}
