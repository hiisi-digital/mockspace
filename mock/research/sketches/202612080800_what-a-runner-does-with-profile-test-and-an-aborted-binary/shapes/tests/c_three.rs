//! Three tests in one binary. With `SKETCH_SHAPE=abort` the second aborts the whole
//! process after the first has had time to finish, so the binary announces three,
//! reports one and ends by a signal.

use std::time::Duration;

#[test]
fn one_first_passes() {}

#[test]
fn two_middle_aborts_when_asked() {
    if std::env::var_os("SKETCH_SHAPE").is_some_and(|v| v == "abort") {
        std::thread::sleep(Duration::from_millis(300));
        std::process::abort();
    }
}

#[test]
fn three_last_passes_slowly() {
    std::thread::sleep(Duration::from_millis(1500));
}
