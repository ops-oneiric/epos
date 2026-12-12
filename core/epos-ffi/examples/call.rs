//! Send one JSON request to the engine and print the reply (development):
//! `cargo run -p epos-ffi --example call -- '{"op":"drill","lesson":"future","count":3}'`
fn main() {
    let req = std::env::args().nth(1).expect("a JSON request");
    println!("{}", epos_ffi::call(&req));
}
