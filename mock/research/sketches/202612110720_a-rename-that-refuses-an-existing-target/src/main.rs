//! Which ways of renaming a file refuse a target that exists, and what each leaves behind.
//!
//! Run from this directory with `cargo run --offline -- <scratch directory>`. Each case writes two
//! files, `from` and `to`, renames one onto the other, and prints the outcome and what each name
//! then holds. The scratch directory is emptied first.

use std::ffi::CString;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::{fs, io};

fn fresh(dir: &Path, to_exists: bool) {
    let _ = fs::remove_dir_all(dir);
    fs::create_dir_all(dir).unwrap();
    fs::write(dir.join("from"), "the text being moved\n").unwrap();
    if to_exists {
        fs::write(dir.join("to"), "the text already there\n").unwrap();
    }
}

fn held(dir: &Path, name: &str) -> String {
    match fs::read_to_string(dir.join(name)) {
        Ok(text) => format!("{:?}", text.trim_end()),
        Err(e) => format!("absent ({})", e.kind()),
    }
}

fn report(case: &str, dir: &Path, outcome: io::Result<()>) {
    let outcome = match outcome {
        Ok(()) => "ok".to_string(),
        Err(e) => format!("refused: {} (os error {:?})", e.kind(), e.raw_os_error()),
    };
    println!(
        "{case}: {outcome}; from = {}; to = {}",
        held(dir, "from"),
        held(dir, "to")
    );
}

/// `renameat2` with `RENAME_NOREPLACE`: one call, which the kernel refuses where the target
/// exists.
fn rename_noreplace(from: &Path, to: &Path) -> io::Result<()> {
    let from = CString::new(from.as_os_str().as_bytes()).unwrap();
    let to = CString::new(to.as_os_str().as_bytes()).unwrap();
    // SAFETY: two valid NUL-terminated paths, resolved against the working directory.
    let rc = unsafe {
        libc::renameat2(
            libc::AT_FDCWD,
            from.as_ptr(),
            libc::AT_FDCWD,
            to.as_ptr(),
            libc::RENAME_NOREPLACE,
        )
    };
    if rc == 0 { Ok(()) } else { Err(io::Error::last_os_error()) }
}

/// A hard link to the new name, then the old name removed: two calls.
fn link_then_unlink(from: &Path, to: &Path) -> io::Result<()> {
    fs::hard_link(from, to)?;
    fs::remove_file(from)
}

fn main() {
    let dir = std::env::args().nth(1).expect("a scratch directory");
    let dir = Path::new(&dir);
    for (case, to_exists) in [("target absent", false), ("target present", true)] {
        fresh(dir, to_exists);
        report(
            &format!("std::fs::rename, {case}"),
            dir,
            fs::rename(dir.join("from"), dir.join("to")),
        );
        fresh(dir, to_exists);
        report(
            &format!("renameat2 RENAME_NOREPLACE, {case}"),
            dir,
            rename_noreplace(&dir.join("from"), &dir.join("to")),
        );
        fresh(dir, to_exists);
        report(
            &format!("hard_link then remove_file, {case}"),
            dir,
            link_then_unlink(&dir.join("from"), &dir.join("to")),
        );
    }
    // A link made and the removal not reached, as a crash between the two calls would leave it.
    fresh(dir, false);
    let made = fs::hard_link(dir.join("from"), dir.join("to"));
    report("hard_link alone, the second call never made", dir, made);
}
