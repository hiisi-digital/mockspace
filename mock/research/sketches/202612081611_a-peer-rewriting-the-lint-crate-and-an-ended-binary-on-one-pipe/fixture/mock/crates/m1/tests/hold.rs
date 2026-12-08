//! A test that holds the run open where the driver asks it to. With `SKETCH_HOLD_DIR` set it
//! writes `started` in that directory and waits, for at most two minutes, until the driver
//! writes `release` there. Without the variable it returns at once.

use std::path::PathBuf;
use std::time::Duration;

#[test]
fn holds_until_released() {
    let Some(dir) = std::env::var_os("SKETCH_HOLD_DIR").map(PathBuf::from) else {
        return;
    };
    std::fs::write(dir.join("started"), "").unwrap();
    for _ in 0 .. 1200 {
        if dir.join("release").exists() {
            return;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    panic!("the driver never released the test");
}
