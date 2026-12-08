//! A test that ends the whole binary with an exit code of its own, where
//! `SKETCH_EXIT` names one, and passes where it does not.

#[test]
fn exits_with_the_code_asked_for() {
    if let Some(code) = std::env::var("SKETCH_EXIT")
        .ok()
        .and_then(|v| v.parse::<i32>().ok())
    {
        std::process::exit(code);
    }
}
