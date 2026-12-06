//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The law of the registry index: it is derived from its sources, so the registry loaded through a
//! kept index equals the registry loaded from nothing, after any run of edits of the sources.
//!
//! Held over generated source sets, not chosen cases: each seed makes a work tree of row files of
//! three kinds, some rows sharing an id, some citing others, some files unreadable, and then edits
//! it step by step, changing, adding, staging, deleting and leaving untracked. After each step the
//! registry loaded through the keeper that saw every earlier step is compared with the registry
//! loaded through a keeper that saw nothing, and with the one loaded with no keeper at all: every
//! row by its id, fields and place, every withheld id, every refusal, and the rows citing each
//! row. A keeper that keys an entry by its path alone, so a changed file finds its old entry, is
//! held to the same law and must break it.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;
use std::sync::Mutex;

use mockspace_registry::resolver::Target;
use mockspace_registry::{
    Closed,
    Kinds,
    Layer,
    Origin,
    Registry,
    RegistryStores,
    Resolver,
    TextView,
    load_registry_kept,
};
use mockspace_verdicts::VerdictCache;

#[path = "../../../../tests/common/ambient.rs"]
mod ambient;

const KINDS: &str = r#"
[[registry.namespace]]
key = "k0"
title = "Kind zero"

[[registry.namespace.field]]
name = "title"
type = "string"
required = true

[[registry.namespace.field]]
name = "cites"
type = "ref[]"

[[registry.namespace]]
key = "k1"
title = "Kind one"

[[registry.namespace.field]]
name = "follows"
type = "k0"

[[registry.namespace.field]]
name = "n"
type = "integer"

[[registry.namespace]]
key = "k2"
title = "Kind two"

[[registry.namespace.field]]
name = "when"
type = "date"
"#;

/// A keeper in memory. Its digest is the parts as written, or, planted, every part but the one
/// that is a content id, so an entry is found by its path whatever its file now holds.
struct Keeper {
    by_path_alone: bool,
    saved:         Mutex<BTreeMap<String, String>>,
}

impl Keeper {
    fn new(by_path_alone: bool) -> Self {
        Keeper {
            by_path_alone,
            saved: Mutex::default(),
        }
    }
}

fn is_content_id(part: &[u8]) -> bool {
    matches!(part.len(), 40 | 64) && part.iter().all(|b| b.is_ascii_hexdigit())
}

impl VerdictCache for Keeper {
    fn digest(&self, parts: &[&[u8]]) -> String {
        parts
            .iter()
            .filter(|p| !(self.by_path_alone && is_content_id(p)))
            .map(|p| format!("{}:{}", p.len(), String::from_utf8_lossy(p)))
            .collect::<Vec<_>>()
            .join("|")
    }

    fn replay(&self, key: &str) -> Option<String> {
        self.saved.lock().unwrap().get(key).cloned()
    }

    fn remember(&self, key: &str, encoded: &str) {
        self.saved
            .lock()
            .unwrap()
            .insert(key.to_string(), encoded.to_string());
    }
}

/// A small generator, so a seed names one world and the law runs over many.
struct Draw(u64);

impl Draw {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"])
        .args(args)
        .output()
        .expect("git runs");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// One row of a drawn kind, its id drawn from a small pool so ids repeat and nest.
fn row(d: &mut Draw) -> String {
    const KEYS: [&str; 6] = ["a", "b", "c", "a::x", "d", "b::y"];
    let key = KEYS[d.below(KEYS.len() as u64) as usize];
    match d.below(3) {
        0 => {
            let cites = KEYS[d.below(KEYS.len() as u64) as usize];
            if d.below(4) == 0 {
                format!("[[k0]]\nid = \"{key}\"\n")
            } else {
                format!("[[k0]]\nid = \"{key}\"\ntitle = \"T {key}\"\ncites = [\"k0::{cites}\"]\n")
            }
        },
        1 => {
            format!(
                "[[k1]]\nid = \"{key}\"\nfollows = \"{}\"\nn = {}\n",
                KEYS[d.below(3) as usize],
                d.below(9)
            )
        },
        // every value the raw form holds, each refused as undeclared and still read and kept
        _ if d.below(2) == 0 => {
            format!(
                "[[k2]]\nid = \"{key}\"\nwhen = 1979-05-27T07:32:00-08:00\nat = 07:32:0{}\nx = {}.5\nnan = nan\nt = {{ a = [1, \"b\"], c = {{ d = true }} }}\n",
                d.below(9),
                d.below(9)
            )
        },
        _ => {
            format!(
                "[[k2]]\nid = \"{key}\"\nwhen = \"2026-12-0{}\"\n",
                1 + d.below(9)
            )
        },
    }
}

/// The text of one file: rows, or now and then bytes no carrier reads.
fn file(d: &mut Draw) -> String {
    if d.below(9) == 0 {
        return "[[k0]\nid = ".to_string();
    }
    (0 .. 1 + d.below(3))
        .map(|_| row(d))
        .collect::<Vec<_>>()
        .join("\n")
}

const NAMES: [&str; 6] = ["f0.toml", "f1.toml", "s/f2.toml", "s/f3.toml", "s/t/f4.toml", "f5.toml"];

fn write(top: &Path, rel: &str, text: &str) {
    let path = top.join("mock/registry").join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// One edit of the tree, drawn: a file rewritten and staged or left unstaged, a file added and
/// staged, a file deleted from the work tree, or a file left untracked.
fn edit(top: &Path, d: &mut Draw) {
    let rel = NAMES[d.below(NAMES.len() as u64) as usize];
    let path = top.join("mock/registry").join(rel);
    match d.below(5) {
        0 | 1 => {
            write(top, rel, &file(d));
            if d.below(2) == 0 {
                git(top, &["add", "-A"]);
            }
        },
        2 => {
            write(top, rel, &file(d));
            git(top, &["add", "-A"]);
        },
        3 => {
            let _ = std::fs::remove_file(&path);
        },
        _ => write(top, &format!("loose_{}.toml", d.below(3)), &file(d)),
    }
}

/// Everything a reader can see of a closed registry, as text that compares.
fn seen(reg: &Registry<Closed>) -> Vec<String> {
    let view = TextView::of(reg);
    let mut out: Vec<String> = view
        .rows()
        .map(|r| {
            format!(
                "row {} {}:{} {:?}",
                r.qualified(),
                r.source.display(),
                r.line,
                r.fields
            )
        })
        .collect();
    out.extend(reg.withheld().map(|id| format!("withheld {id:?}")));
    out.extend(
        reg.refusals()
            .iter()
            .map(|r| format!("refused {} {r}", r.kind())),
    );
    let resolver = Resolver::new(reg, Some("fixture"), &[]);
    for id in view.ids() {
        if let Ok(Target::Citing(c)) = resolver.resolve(&Origin::Own, &format!("refsto({id})")) {
            let mut by: Vec<String> = c
                .iter()
                .map(|c| format!("{:?} {}", c.row.id(), c.field))
                .collect();
            by.sort();
            out.push(format!("cited {id} by {by:?}"));
        }
    }
    out
}

fn loaded(top: &Path, kinds: &Kinds, keeper: Option<&dyn VerdictCache>) -> Vec<String> {
    let stores = RegistryStores::directory(&top.join("mock"));
    let (reg, _) = load_registry_kept(&stores, kinds, None, keeper).expect("the registry loads");
    seen(&reg)
}

/// What a load through `keeper` read, and how many files of the registry no carrier could read,
/// which are the only sources a keeper holds no entry of.
fn read_again(top: &Path, kinds: &Kinds, keeper: &dyn VerdictCache) -> (usize, usize) {
    let stores = RegistryStores::directory(&top.join("mock"));
    let (reg, reads) =
        load_registry_kept(&stores, kinds, None, Some(keeper)).expect("the registry loads");
    let unread: std::collections::BTreeSet<String> = reg
        .refusals()
        .iter()
        .filter(|r| matches!(r.kind(), "unreadable-source" | "not-rows"))
        .filter_map(|r| r.place().map(|p| p.file().to_string()))
        .collect();
    (reads.read(), unread.len())
}

/// The law over one seed: `Err` names the step and the difference where it does not hold.
fn law(seed: u64, by_path_alone: bool) -> Result<(), String> {
    let d0 = mockspace_manifest::scratch::tempdir().unwrap();
    let top = d0.path().join("repo");
    std::fs::create_dir_all(top.join("mock/registry")).unwrap();
    git(&top, &["init", "-q", "-b", "dev"]);
    let mut d = Draw(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    for rel in NAMES.iter().take(1 + d.below(NAMES.len() as u64) as usize) {
        write(&top, rel, &file(&mut d));
    }
    git(&top, &["add", "-A"]);
    let kinds = Kinds::from_layers(&[Layer {
        label: "config",
        text:  KINDS,
    }])
    .0;
    let kept = Keeper::new(by_path_alone);
    for step in 0 .. 8 {
        let through_index = loaded(&top, &kinds, Some(&kept));
        let from_nothing = loaded(&top, &kinds, Some(&Keeper::new(false)));
        let unkept = loaded(&top, &kinds, None);
        if through_index != from_nothing || from_nothing != unkept {
            return Err(format!(
                "seed {seed}, step {step}:\n through the index: {through_index:#?}\n from nothing: {from_nothing:#?}"
            ));
        }
        // every source that reads is kept, so loading again reads only those that do not
        let (read, unread) = read_again(&top, &kinds, &kept);
        if read != unread {
            return Err(format!(
                "seed {seed}, step {step}: read {read} again, {unread} unreadable"
            ));
        }
        edit(&top, &mut d);
    }
    Ok(())
}

#[test]
fn the_registry_through_a_kept_index_equals_the_registry_rebuilt_from_nothing() {
    for seed in 0 .. 40 {
        if let Err(why) = law(seed, false) {
            panic!("{why}");
        }
    }
}

#[test]
fn a_keeper_finding_an_entry_by_its_path_alone_breaks_the_law() {
    let broken = (0 .. 40).filter(|s| law(*s, true).is_err()).count();
    assert!(
        broken > 0,
        "the planted keeper passed every seed, so the law tests nothing"
    );
}
