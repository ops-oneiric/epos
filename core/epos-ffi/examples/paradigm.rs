//! Print a lemma's paradigm tables: `cargo run --release -p epos-ffi --example paradigm λύω`.
fn main() {
    let lemma = std::env::args().nth(1).unwrap_or_else(|| "λύω".into());
    let req = serde_json::json!({"op": "paradigm", "lemma": lemma});
    let r: serde_json::Value = serde_json::from_str(&epos_ffi::call(&req.to_string())).unwrap();
    for p in r["principal_parts"].as_array().into_iter().flatten() {
        println!("{:24} {}", p["label"].as_str().unwrap(), p["forms"]);
    }
    for t in r["tables"].as_array().into_iter().flatten() {
        println!("\n## {}  cols {}", t["title"].as_str().unwrap(), t["cols"]);
        for (row, cells) in t["rows"]
            .as_array()
            .unwrap()
            .iter()
            .zip(t["cells"].as_array().unwrap())
        {
            println!("  {:10} {}", row.as_str().unwrap(), cells);
        }
    }
}
