//! A world put back to one moment as often as a test needs it, and what a run since then left in it.
//!
//! Setting a world up costs a clone and a run of the engine for each case; putting back the few
//! files a case touched costs neither. The world keeps its path, its commit clock and every byte, so
//! two runs that did the same leave the same, and [`Moment::left`] says so.

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use super::world::World;

/// What tells an entry nobody touched from one that was written, replaced or given another mode: a
/// write of any kind moves the change time, whatever it does to the rest. A directory's size and time
/// move with what is in it, which is told by its own entries.
type Sign = (u64, u32, Option<(u64, i64, i64)>);

fn sign(m: &fs::Metadata) -> Sign {
    let own = (!m.is_dir()).then(|| (m.len(), m.ctime(), m.ctime_nsec()));
    (m.ino(), m.mode(), own)
}

/// One moment of a [`World`], and the copy it is put back from.
pub struct Moment<'w> {
    w:     &'w World,
    copy:  tempfile::TempDir,
    signs: BTreeMap<PathBuf, Sign>,
    clock: u64,
}

/// Every entry under `root` by its path from there, `skip` left out with what is under it.
fn entries(root: &Path, skip: &dyn Fn(&Path) -> bool) -> BTreeMap<PathBuf, fs::Metadata> {
    let mut out = BTreeMap::new();
    let mut dirs = vec![PathBuf::new()];
    while let Some(d) = dirs.pop() {
        for e in fs::read_dir(root.join(&d)).unwrap().flatten() {
            let rel = d.join(e.file_name());
            if skip(&rel) {
                continue;
            }
            // an entry gone between the two reads is git tidying up behind itself
            let Ok(m) = fs::symlink_metadata(root.join(&rel)) else { continue };
            if m.is_dir() {
                dirs.push(rel.clone());
            }
            out.insert(rel, m);
        }
    }
    out
}

/// What the spy writes for a test to read, which is no part of what a run leaves.
fn is_the_spys(rel: &Path) -> bool {
    rel.parent() == Some(Path::new("")) && rel.as_os_str().as_bytes().starts_with(b"git.")
}

/// The name of an entry with what differs from run to run taken out of it: the second and the process
/// a directory of kept copies is named after, and the process an index of the store is.
fn name_of(rel: &Path) -> Vec<u8> {
    let mut out = Vec::new();
    let mut above: &[u8] = b"";
    for part in rel.components() {
        let part = part.as_os_str().as_bytes();
        let numbers =
            |n: &[u8]| !n.is_empty() && n.iter().all(|c| c.is_ascii_digit() || *c == b'-');
        let index = b"mockspace-store-";
        out.push(b'/');
        if above == b"kept" && numbers(part) {
            out.extend_from_slice(b"<a run>");
        } else if part.strip_prefix(index).is_some_and(numbers) {
            out.extend_from_slice(b"<an index>");
        } else {
            out.extend_from_slice(part);
        }
        above = part;
    }
    out
}

fn remove(at: &Path) {
    match fs::symlink_metadata(at) {
        Ok(m) if m.is_dir() => fs::remove_dir_all(at).unwrap(),
        Ok(_) => fs::remove_file(at).unwrap(),
        Err(_) => {},
    }
}

/// `from` at `to`, with its mode and its time.
fn put(from: &Path, to: &Path) {
    let m = fs::symlink_metadata(from).unwrap();
    if m.is_dir() {
        fs::create_dir(to).unwrap();
        fs::set_permissions(to, m.permissions()).unwrap();
    } else if m.is_symlink() {
        std::os::unix::fs::symlink(fs::read_link(from).unwrap(), to).unwrap();
    } else {
        // through a new file, so a hard link of the one it replaces is not written over
        fs::copy(from, to).unwrap();
        let f = fs::File::options().write(true).open(to);
        let at = fs::FileTimes::new().set_modified(m.modified().unwrap());
        match f {
            Ok(f) => f.set_times(at).unwrap(),
            // a read-only file, as git writes its objects
            Err(_) => {
                fs::set_permissions(to, fs::Permissions::from_mode(0o600)).unwrap();
                fs::File::options()
                    .write(true)
                    .open(to)
                    .unwrap()
                    .set_times(at)
                    .unwrap();
                fs::set_permissions(to, m.permissions()).unwrap();
            },
        }
    }
}

impl<'w> Moment<'w> {
    /// This moment of `w`.
    pub fn of(w: &'w World) -> Self {
        let copy = tempfile::tempdir().unwrap();
        let o = w.sh(&w.base(), "cp", &[
            "-a",
            ".",
            copy.path().join("world").to_str().unwrap(),
        ]);
        assert!(o.ok, "{}", o.all());
        let signs = entries(&w.base(), &is_the_spys)
            .iter()
            .map(|(p, m)| (p.clone(), sign(m)))
            .collect();
        let moment = Moment {
            w,
            copy,
            signs,
            clock: w.clock(),
        };
        moment.settle();
        moment
    }

    /// Waits until a write is stamped later than everything signed. The system stamps files by a clock
    /// that moves some milliseconds at a time, so one written over in the tick it was signed in, with
    /// as many bytes, would carry the same sign.
    fn settle(&self) {
        let latest = self
            .signs
            .values()
            .filter_map(|s| s.2)
            .map(|(_, s, ns)| (s, ns))
            .max();
        let probe = self.copy.path().join("probe");
        loop {
            fs::write(&probe, "").unwrap();
            let m = fs::symlink_metadata(&probe).unwrap();
            if Some((m.ctime(), m.ctime_nsec())) > latest {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    }

    /// The commit time of this moment.
    pub fn at(&self) -> u64 {
        self.clock
    }

    /// The paths a run touched since: gone, new, or not the entry that was there.
    fn touched(&self) -> Vec<PathBuf> {
        let now = entries(&self.w.base(), &is_the_spys);
        let mut out: Vec<PathBuf> = self
            .signs
            .keys()
            .filter(|p| !now.contains_key(*p))
            .cloned()
            .collect();
        out.extend(
            now.iter()
                .filter(|(p, m)| self.signs.get(*p) != Some(&sign(m)))
                .map(|(p, _)| p.clone()),
        );
        out.sort();
        out
    }

    /// Puts the world back to this moment.
    pub fn back(&mut self) {
        let base = self.w.base();
        for p in self.touched() {
            let (from, to) = (self.copy.path().join("world").join(&p), base.join(&p));
            // under a directory put back whole already
            if self.signs.contains_key(&p)
                && fs::symlink_metadata(&to).is_ok_and(|m| m.is_dir())
                && from.is_dir()
                && !from.is_symlink()
            {
                fs::set_permissions(&to, fs::symlink_metadata(&from).unwrap().permissions())
                    .unwrap();
            } else {
                remove(&to);
                if self.signs.contains_key(&p) {
                    put(&from, &to);
                }
            }
            if let Ok(m) = fs::symlink_metadata(&to) {
                self.signs.insert(p, sign(&m));
            }
        }
        self.w.set_clock(self.clock);
        self.settle();
    }

    /// What a run left, as one text: equal for two runs that left the same. A file is told by its
    /// bytes, its mode and what it is, and never by its times; an index by what it holds, since it
    /// also keeps the times of the files.
    /// A name the engine makes of the time and of its process is told without them ([`name_of`]).
    pub fn left(&self) -> String {
        let base = self.w.base();
        let mut d = Sha256::new();
        for p in self.touched() {
            let at = base.join(&p);
            d.update(name_of(&p));
            let Ok(m) = fs::symlink_metadata(&at) else {
                d.update(b"\0gone\0");
                continue;
            };
            d.update(format!("\0{:o}\0", m.mode()));
            if m.is_symlink() {
                d.update(fs::read_link(&at).unwrap().as_os_str().as_bytes());
            } else if m.is_file() {
                let bytes = fs::read(&at).unwrap();
                if bytes.starts_with(b"DIRC") {
                    let o = self
                        .w
                        .command("git", at.parent().unwrap())
                        .env("GIT_INDEX_FILE", &at)
                        .args(["ls-files", "-s", "-t", "-v"])
                        .output()
                        .unwrap();
                    d.update(if o.status.success() { o.stdout } else { bytes });
                } else if let Some(cache) = bytes.strip_prefix(b"mockspace-stat-cache ".as_slice())
                {
                    // the engine's own index of what it hashed: the blob, the size and the name of each file
                    for line in cache.split(|b| *b == b'\n') {
                        let f: Vec<&[u8]> = line.splitn(9, |b| *b == b'\t').collect();
                        d.update(
                            [f[0], f.get(1).unwrap_or(&b"".as_slice()), f.last().unwrap()]
                                .join(&b'\t'),
                        );
                    }
                } else {
                    d.update(bytes);
                }
            }
            d.update(b"\0");
        }
        format!("{:x}", d.finalize())
    }
}
