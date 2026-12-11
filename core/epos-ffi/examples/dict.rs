//! Try dictionary search from the command line:
//! `cargo run --release -p epos-ffi --example dict -- logos word ἔλυσε`
fn main() {
    for q in std::env::args().skip(1) {
        let t = std::time::Instant::now();
        let r: serde_json::Value = serde_json::from_str(&epos_ffi::call(
            &serde_json::json!({"op": "search", "query": q}).to_string(),
        ))
        .unwrap();
        println!("{q}  ({:.0} ms)", t.elapsed().as_secs_f64() * 1000.0);
        for w in r["words"].as_array().into_iter().flatten().take(8) {
            println!(
                "  {} — {} [{} {}] {}",
                w["lemma"], w["gloss"], w["match"], w["rank"], w["form"]
            );
        }
        if let Some(e) = r.get("error") {
            println!("  error {e}");
        }
    }
}
