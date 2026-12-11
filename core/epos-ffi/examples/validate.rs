//! Check a fluent rewrite: `cargo run --release -p epos-ffi --example validate GREEK ENGLISH`.
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let req = serde_json::json!({"op": "validate", "text": a[1], "polished": a[2]});
    println!("{}", epos_ffi::call(&req.to_string()));
}
