//! A test target with `harness = false`: its own `main`, no libtest output. It aborts
//! where `SKETCH_SHAPE` is `abort-noharness` and ends normally where it is not.

fn main() {
    println!("e_noharness main ran");
    if std::env::var_os("SKETCH_SHAPE").is_some_and(|v| v == "abort-noharness") {
        std::process::abort();
    }
}
