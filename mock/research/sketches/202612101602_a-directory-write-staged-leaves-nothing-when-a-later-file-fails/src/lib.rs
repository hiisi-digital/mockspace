//! A directory write in three steps: every changed file is written beside its target, then each is
//! renamed over its target, and a rename that fails puts back what the renames before it changed.
//! Nothing here knows of a store; it is the write of one edit of whole files, as `DirStore::apply`
//! makes it, with the same symlink rule (a file that is a link is written through to what it points at).

use std::fs;
use std::path::{Path, PathBuf};

/// `file` with each link it is replaced by what it points at, as `DirStore` does.
fn through_links(file: &Path) -> PathBuf {
    let mut at = file.to_path_buf();
    for _ in 0 .. 40 {
        match fs::read_link(&at) {
            Ok(to) => {
                at = match at.parent() {
                    Some(parent) => parent.join(to),
                    None => to,
                };
            },
            Err(_) => return at,
        }
    }
    file.to_path_buf()
}

struct Staged {
    target: PathBuf,
    tmp:    PathBuf,
    old:    Option<Vec<u8>>,
}

fn clear(staged: &[Staged]) {
    for s in staged {
        let _ = fs::remove_file(&s.tmp);
    }
}

/// Writes each `(path, bytes)` under `root`. On `Err` no file under `root` holds other bytes than
/// before the call, and no file of the write is left beside its target.
pub fn staged_apply(root: &Path, puts: &[(&str, &[u8])]) -> Result<(), String> {
    let mut staged: Vec<Staged> = Vec::new();
    for (n, (path, bytes)) in puts.iter().enumerate() {
        let target = through_links(
            &path
                .split('/')
                .fold(root.to_path_buf(), |p, part| p.join(part)),
        );
        let old = fs::read(&target).ok();
        if old.as_deref() == Some(*bytes) {
            continue;
        }
        let tmp = target.with_file_name(format!(".sketch-tmp-{}-{n}", std::process::id()));
        #[cfg(feature = "write_in_place")]
        let written = fs::write(&target, bytes);
        #[cfg(not(feature = "write_in_place"))]
        let written = fs::write(&tmp, bytes);
        if let Err(e) = written {
            clear(&staged);
            return Err(format!("writing `{}`: {e}", tmp.display()));
        }
        staged.push(Staged {
            target,
            tmp,
            old,
        });
    }
    for (i, s) in staged.iter().enumerate() {
        #[cfg(feature = "write_in_place")]
        let renamed: std::io::Result<()> = Ok(());
        #[cfg(not(feature = "write_in_place"))]
        let renamed = fs::rename(&s.tmp, &s.target);
        if let Err(e) = renamed {
            #[cfg(not(feature = "skip_rollback"))]
            for done in &staged[.. i] {
                match &done.old {
                    Some(old) => {
                        let _ = fs::write(&done.target, old);
                    },
                    None => {
                        let _ = fs::remove_file(&done.target);
                    },
                }
            }
            clear(&staged);
            return Err(format!("renaming into `{}`: {e}", s.target.display()));
        }
    }
    Ok(())
}
