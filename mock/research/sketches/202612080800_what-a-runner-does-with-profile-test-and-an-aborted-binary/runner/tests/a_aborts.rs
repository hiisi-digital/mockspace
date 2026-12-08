//! Aborts the whole test binary where the probe asks, as a stack overflow does,
//! and passes where it does not.

#[test]
fn aborts_when_asked() {
    if std::env::var_os("SKETCH_ABORT").is_some() {
        std::process::abort();
    }
}
