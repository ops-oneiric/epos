//! Check fluent rewrites from the terminal.
//!
//! `cargo run --release -p epos-ffi --example validate GREEK ENGLISH` checks one
//! rewrite; with `--self FILE` it translates each Greek line of FILE and
//! validates the literal against itself, which must always pass.
use serde_json::{json, Value};

fn call(v: Value) -> Value {
    serde_json::from_str(&epos_ffi::call(&v.to_string())).unwrap()
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a[1] == "--self" {
        let text = std::fs::read_to_string(&a[2]).unwrap();
        let (mut n, mut bad) = (0, 0);
        for g in text
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let lit = call(json!({"op": "translate", "text": g}))["sentences"][0]["english"]
                .as_str()
                .unwrap_or("")
                .to_string();
            let v = call(json!({"op": "validate", "text": g, "polished": lit}));
            n += 1;
            if v["accepted"] != true {
                bad += 1;
                println!("✗ {g}\t{lit}\t{}", v["failures"]);
            }
        }
        println!("{bad} of {n} literals rejected");
    } else {
        println!(
            "{}",
            call(json!({"op": "validate", "text": a[1], "polished": a[2]}))
        );
    }
}
