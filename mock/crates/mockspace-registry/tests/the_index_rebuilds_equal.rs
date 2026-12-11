//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The law of the registry index: it is a function of its sources, so the registry loaded through
//! a kept index equals the registry loaded from nothing, after any run of edits of the sources.
//!
//! Held over generated worlds, not chosen cases, on a directory and on a ref. Each seed makes a
//! work tree of row files of three kinds, their headers written in every spelling the design reads
//! as one kind, some files opening with a byte order mark, some rows sharing an id, some citing
//! others, some files unreadable, and then edits it step by step: a file rewritten and staged or
//! left unstaged, added, left untracked, deleted, renamed by git with the same bytes, flagged
//! skip-worktree or assume-unchanged and then edited or taken off the disk, and row files reached
//! through a link; between steps the schema of a kind and the kinds declared change. A ref's seeds
//! write and remove files of a directory mounted on a ref, which moves its tip at every edit.
//! After each step:
//!
//! - the registry loaded through the keeper that saw every earlier step, through a fresh keeper
//!   and with none equals the registry loaded from nothing by this test's own reading of the
//!   sources, which shares no listing with the load: every row by its id, fields and place, every
//!   withheld id, every refusal, and the rows citing each row;
//! - a partial load of a drawn set of kinds, through each of the three, holds the same rows of
//!   those kinds as that full load from nothing;
//! - a load again through the kept index carries only the sources whose read was refused, and a
//!   ref's reads none.
//!
//! A keeper that finds an entry by its path alone, so a changed file finds its old entry, is held
//! to the same law and must break it.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::{Command, Output};
use std::sync::Mutex;

use mockspace_registry::resolver::Target;
use mockspace_registry::test_world::{self, World};
use mockspace_registry::{
    Closed,
    IndexKeeper,
    Kinds,
    Layer,
    Origin,
    Registry,
    RegistryEnv as _,
    RegistryStores,
    RegistryWriter,
    Resolver,
    Table,
    TextView,
    load_registry_kept,
};

#[path = "../../../../tests/common/ambient.rs"]
mod ambient;

/// The kinds, as declared at first.
const KINDS: &str = r#"
[[registry.namespace]]
key = "k_zero"
title = "Kind zero"

[[registry.namespace.field]]
name = "title"
type = "string"
required = true

[[registry.namespace.field]]
name = "cites"
type = "ref[]"

[[registry.namespace]]
key = "k_one"
title = "Kind one"

[[registry.namespace.field]]
name = "follows"
type = "k_zero"

[[registry.namespace.field]]
name = "n"
type = "integer"

[[registry.namespace]]
key = "k_two"
title = "Kind two"

[[registry.namespace.field]]
name = "when"
type = "date"
"#;

/// The declarations a step may load under: as at first, with a schema changed (a field's type and
/// whether one is required), and with a kind no longer declared.
fn declarations(d: &mut Draw) -> String {
    match d.below(3) {
        0 => KINDS.to_string(),
        1 => {
            KINDS
                .replace("type = \"integer\"", "type = \"string\"")
                .replace("required = true\n", "")
        },
        _ => {
            KINDS[.. KINDS
                .find("[[registry.namespace]]\nkey = \"k_two\"")
                .unwrap()]
                .to_string()
        },
    }
}

/// A keeper in memory. Its digest is the parts as written, or, planted, every part but the one
/// that is the content a key is made of, so an entry is found by its path whatever its file now
/// holds.
struct Keeper {
    by_path_alone: bool,
    saved:         Mutex<BTreeMap<String, Vec<u8>>>,
}

impl Keeper {
    fn new(by_path_alone: bool) -> Self {
        Keeper {
            by_path_alone,
            saved: Mutex::default(),
        }
    }
}

impl IndexKeeper for Keeper {
    fn digest(&self, parts: &[&[u8]]) -> String {
        // the key is a tag, its kind, the form, the path and then the content: bytes or an id
        let content = (parts.len() == 5 && matches!(parts[1], b"bytes" | b"tree")).then_some(4);
        parts
            .iter()
            .enumerate()
            .filter(|(i, _)| !(self.by_path_alone && Some(*i) == content))
            .map(|(_, p)| format!("{}:{}", p.len(), String::from_utf8_lossy(p)))
            .collect::<Vec<_>>()
            .join("|")
    }

    fn replay(&self, key: &str) -> Option<Vec<u8>> {
        self.saved.lock().unwrap().get(key).cloned()
    }

    fn keep(&self, key: &str, record: &[u8]) {
        self.saved
            .lock()
            .unwrap()
            .insert(key.to_string(), record.to_vec());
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

    fn pick<'a>(&mut self, from: &[&'a str]) -> &'a str {
        from[self.below(from.len() as u64) as usize]
    }
}

fn git_out(dir: &Path, args: &[&str]) -> Output {
    Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"])
        .args(args)
        .output()
        .expect("git runs")
}

fn git(dir: &Path, args: &[&str]) {
    let out = git_out(dir, args);
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// A header of `kind` in one of the spellings the design reads as that kind.
fn header(kind: &str, d: &mut Draw) -> String {
    match d.below(6) {
        0 => kind.to_string(),
        1 => kind.to_uppercase(),
        2 => kind.replace('_', "-"),
        3 => format!(" {kind} "),
        4 => format!("\"{kind}\""),
        _ => format!("'{}'", kind.replace('_', "-").to_uppercase()),
    }
}

/// One row of a drawn kind, its id drawn from a small pool so ids repeat and nest.
fn row(d: &mut Draw) -> String {
    const KEYS: [&str; 6] = ["a", "b", "c", "a::x", "d", "b::y"];
    let key = d.pick(&KEYS);
    match d.below(3) {
        0 => {
            let h = header("k_zero", d);
            let cites = d.pick(&KEYS);
            if d.below(4) == 0 {
                format!("[[{h}]]\nid = \"{key}\"\n")
            } else {
                format!(
                    "[[{h}]]\nid = \"{key}\"\ntitle = \"T {key}\"\ncites = [\"k_zero::{cites}\"]\n"
                )
            }
        },
        1 => {
            let h = header("k_one", d);
            format!(
                "[[{h}]]\nid = \"{key}\"\nfollows = \"{}\"\nn = {}\n",
                d.pick(&KEYS[.. 3]),
                d.below(9)
            )
        },
        // every value the raw form holds, each refused as undeclared and still read and kept
        _ if d.below(2) == 0 => {
            let h = header("k_two", d);
            format!(
                "[[{h}]]\nid = \"{key}\"\nwhen = 1979-05-27T07:32:00-08:00\nat = 07:32:0{}\nx = {}.5\nnan = nan\nt = {{ a = [1, \"b\"], c = {{ d = true }} }}\n",
                d.below(9),
                d.below(9)
            )
        },
        _ => {
            let h = header("k_two", d);
            format!(
                "[[{h}]]\nid = \"{key}\"\nwhen = \"2026-12-0{}\"\n",
                1 + d.below(9)
            )
        },
    }
}

/// The text of one file: rows, now and then opening with a byte order mark, or now and then bytes
/// no carrier reads.
fn file(d: &mut Draw) -> String {
    if d.below(9) == 0 {
        return "[[k_zero]\nid = ".to_string();
    }
    let mark = if d.below(4) == 0 { "\u{feff}" } else { "" };
    let rows = (0 .. 1 + d.below(3))
        .map(|_| row(d))
        .collect::<Vec<_>>()
        .join("\n");
    format!("{mark}{rows}")
}

const NAMES: [&str; 6] = ["f0.toml", "f1.toml", "s/f2.toml", "s/f3.toml", "s/t/f4.toml", "f5.toml"];

fn write(top: &Path, rel: &str, text: &str) {
    let path = top.join("mock/registry").join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// One edit of the tree, drawn.
fn edit(top: &Path, d: &mut Draw) {
    let rel = d.pick(&NAMES);
    let path = top.join("mock/registry").join(rel);
    let in_index = format!("mock/registry/{rel}");
    match d.below(10) {
        0 => {
            write(top, rel, &file(d));
            git(top, &["add", "-A"]);
        },
        1 => write(top, rel, &file(d)),
        2 => {
            let _ = std::fs::remove_file(&path);
        },
        3 => write(top, &format!("loose_{}.toml", d.below(3)), &file(d)),
        4 => {
            git(top, &["add", "-A"]);
            let to = format!("mock/registry/{}", d.pick(&NAMES));
            // the same bytes under another path; refused where either end does not fit
            let _ = git_out(top, &["mv", "-k", &in_index, &to]);
        },
        5 | 6 => {
            git(top, &["add", "-A"]);
            let flag = if d.below(2) == 0 { "--skip-worktree" } else { "--assume-unchanged" };
            let _ = git_out(top, &["update-index", flag, &in_index]);
            if d.below(3) == 0 {
                let _ = std::fs::remove_file(&path);
            } else {
                write(top, rel, &file(d));
            }
        },
        7 => {
            let _ = git_out(top, &[
                "update-index",
                "--no-skip-worktree",
                "--no-assume-unchanged",
                &in_index,
            ]);
        },
        _ => {
            let ext = top.join("ext");
            std::fs::create_dir_all(&ext).unwrap();
            std::fs::write(ext.join(format!("e{}.toml", d.below(2))), file(d)).unwrap();
            let link = top.join("mock/registry/lnk");
            if !link.exists() {
                std::os::unix::fs::symlink("../../ext", &link).unwrap();
            }
            if d.below(2) == 0 {
                git(top, &["add", "-A"]);
            }
        },
    }
}

/// The registry from nothing, by this test's own walk: every `*.toml` under the registry's
/// directory, links walked into, none under a directory whose name begins with a dot, gathered
/// one file at a time in the walk's order.
fn from_nothing(top: &Path, kinds: &Kinds) -> Registry<Closed> {
    fn walk(dir: &Path, rel: &str, out: &mut Vec<String>) {
        let Ok(entries) = std::fs::read_dir(dir) else { return };
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            let path = e.path();
            let at = if rel.is_empty() { name.clone() } else { format!("{rel}/{name}") };
            if std::fs::metadata(&path).is_ok_and(|m| m.is_dir()) {
                if !name.starts_with('.') {
                    walk(&path, &at, out);
                }
            } else if name.ends_with(".toml") {
                out.push(at);
            }
        }
    }
    let root = top.join("mock/registry");
    let mut files = Vec::new();
    walk(&root, "", &mut files);
    files.sort_by(|a, b| a.split('/').cmp(b.split('/')));
    let mut reg = Registry::new(kinds.clone());
    for rel in files {
        let place = rel.split('/').fold(root.clone(), |p, part| p.join(part));
        let Ok(bytes) = std::fs::read(&place) else { continue };
        reg.gather(&Origin::Own, &Table, &place.to_string_lossy(), &bytes);
    }
    reg.close()
}

/// Everything a reader can see of a closed registry, as text that compares, in one order.
fn seen(reg: &Registry<Closed>, project: &str) -> Vec<String> {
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
    let resolver = Resolver::new(reg, Some(project), &[]);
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
    out.sort();
    out
}

/// The rows of the kinds in `wanted`, with their fields and places.
fn rows_of(reg: &Registry<Closed>, wanted: &BTreeSet<String>) -> Vec<String> {
    let mut out: Vec<String> = TextView::of(reg)
        .rows()
        .filter(|r| wanted.contains(&r.kind))
        .map(|r| {
            format!(
                "{} {}:{} {:?}",
                r.qualified(),
                r.source.display(),
                r.line,
                r.fields
            )
        })
        .collect();
    out.sort();
    out
}

fn kept(keeper: Option<&Keeper>) -> Option<&dyn IndexKeeper> {
    keeper.map(|k| k as &dyn IndexKeeper)
}

/// The three ways a registry is loaded that must give one registry: through the keeper that saw
/// every earlier step, through a fresh one, and with none.
fn ways<'a>(keeper: &'a Keeper, fresh: &'a Keeper) -> [(&'static str, Option<&'a Keeper>); 3] {
    [
        ("the kept index", Some(keeper)),
        ("a fresh keeper", Some(fresh)),
        ("no keeper", None),
    ]
}

/// What each way gives against the registry `truth`, a full load and a partial one of `wanted`.
fn agree(
    stores: &RegistryStores,
    kinds: &Kinds,
    truth: &Registry<Closed>,
    wanted: &BTreeSet<String>,
    keeper: &Keeper,
    project: &str,
    at: &str,
) -> Result<(), String> {
    let want = seen(truth, project);
    let fresh = Keeper::new(false);
    for (name, through) in ways(keeper, &fresh) {
        let (reg, _) =
            load_registry_kept(stores, kinds, None, kept(through)).expect("the registry loads");
        let got = seen(&reg, project);
        if got != want {
            return Err(format!(
                "{at}, through {name}:\n got: {got:#?}\n from nothing: {want:#?}"
            ));
        }
    }
    let truth_rows = rows_of(truth, wanted);
    let fresh = Keeper::new(false);
    for (name, through) in ways(keeper, &fresh) {
        let (reg, _) = load_registry_kept(stores, kinds, Some(wanted), kept(through))
            .expect("the registry loads");
        let got = rows_of(&reg, wanted);
        if got != truth_rows {
            return Err(format!(
                "{at}, partial {wanted:?} through {name}:\n got: {got:#?}\n from nothing: {truth_rows:#?}"
            ));
        }
    }
    Ok(())
}

/// The sources whose read the carrier refused, by file.
fn refused_files(reg: &Registry<Closed>) -> BTreeSet<String> {
    reg.refusals()
        .iter()
        .filter(|r| matches!(r.kind(), "unreadable-source" | "not-rows"))
        .filter_map(|r| r.place().map(|p| p.file().to_string()))
        .collect()
}

/// The law over one seed on a directory: `Err` names the step and the difference where it does
/// not hold.
fn law_on_a_directory(seed: u64, by_path_alone: bool) -> Result<(), String> {
    let d0 = mockspace_manifest::scratch::tempdir().unwrap();
    let top = d0.path().join("repo");
    std::fs::create_dir_all(top.join("mock/registry")).unwrap();
    git(&top, &["init", "-q", "-b", "dev"]);
    let mut d = Draw(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    for rel in NAMES.iter().take(1 + d.below(NAMES.len() as u64) as usize) {
        write(&top, rel, &file(&mut d));
    }
    git(&top, &["add", "-A"]);
    let keeper = Keeper::new(by_path_alone);
    let stores = RegistryStores::directory(&top.join("mock"));
    for step in 0 .. 10 {
        let text = declarations(&mut d);
        let kinds = Kinds::from_layers(&[Layer {
            label: "config",
            text:  &text,
        }])
        .0;
        let truth = from_nothing(&top, &kinds);
        let names: Vec<String> = kinds.iter().map(|k| k.name.to_string()).collect();
        let wanted: BTreeSet<String> = names.iter().filter(|_| d.below(2) == 0).cloned().collect();
        agree(
            &stores,
            &kinds,
            &truth,
            &wanted,
            &keeper,
            "fixture",
            &format!("seed {seed}, step {step}"),
        )?;
        // a source that reads is kept, so loading again carries the sources refused alone
        let (reg, reads) =
            load_registry_kept(&stores, &kinds, None, Some(&keeper)).expect("the registry loads");
        let refused = refused_files(&reg);
        if reads.carried() != refused.len() || reads.carried() + reads.kept() != reads.read() {
            return Err(format!(
                "seed {seed}, step {step}: carried {} again, {} read, {} kept, {} refused",
                reads.carried(),
                reads.read(),
                reads.kept(),
                refused.len()
            ));
        }
        edit(&top, &mut d);
    }
    Ok(())
}

/// The files a ref's seeds write, under the mounted directory.
const REF_NAMES: [&str; 4] = ["ticket/a.toml", "ticket/b.toml", "ticket/s/c.toml", "ticket/d.toml"];

/// The text of one file of tickets: rows from a small pool of ids, so ids repeat.
fn tickets(d: &mut Draw) -> String {
    const IDS: [&str; 4] = ["t1", "t2", "t3", "t4"];
    (0 .. 1 + d.below(3))
        .map(|_| {
            format!(
                "[[ticket]]\nid = \"{}\"\ntitle = \"T {}\"\n\n",
                d.pick(&IDS),
                d.below(5)
            )
        })
        .collect()
}

/// The registry from nothing for a ref: the files at the remote's tip, read through git by this
/// test and gathered one at a time, under the places the clone gives them.
fn from_nothing_on_a_ref(w: &World, stores: &RegistryStores, kinds: &Kinds) -> Registry<Closed> {
    let mut reg = Registry::new(kinds.clone());
    let mut files: Vec<&str> = REF_NAMES.to_vec();
    files.sort_by(|a, b| a.split('/').cmp(b.split('/')));
    for rel in files {
        let inside = rel.strip_prefix("ticket/").unwrap();
        let Some(text) = w.remote_file(inside) else { continue };
        let place = stores.source_of(rel).to_string_lossy().into_owned();
        reg.gather(&Origin::Own, &Table, &place, text.as_bytes());
    }
    reg.close()
}

/// The law over one seed on a ref: each edit writes or removes a file of the mounted directory, so
/// the tip moves at every step.
fn law_on_a_ref(seed: u64, by_path_alone: bool) -> Result<(), String> {
    let w = World::new();
    let cfg = w.env_of("a", true);
    let stores = test_world::stores(&cfg);
    let kinds = Kinds::from_layers(&cfg.declarations()).0;
    let mut d = Draw(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let keeper = Keeper::new(by_path_alone);
    for step in 0 .. 6 {
        let rel = d.pick(&REF_NAMES);
        let edit = if d.below(4) == 0 {
            vec![(rel.to_string(), None)]
        } else {
            test_world::put(rel, &tickets(&mut d))
        };
        // a write the registry's checks refuse changes nothing, and the step goes on
        let _ = RegistryWriter::new(&cfg, &stores).write(&edit, "m");
        let truth = from_nothing_on_a_ref(&w, &stores, &kinds);
        let wanted: BTreeSet<String> = ["ticket".to_string()].into();
        agree(
            &stores,
            &kinds,
            &truth,
            &wanted,
            &keeper,
            "fixture",
            &format!("ref seed {seed}, step {step}"),
        )?;
        let (_, reads) =
            load_registry_kept(&stores, &kinds, None, Some(&keeper)).expect("the registry loads");
        if reads.read() != 0 || reads.carried() != 0 || reads.kept() != reads.listed() {
            return Err(format!(
                "ref seed {seed}, step {step}: a load again of a ref read {} and carried {}: {reads}",
                reads.read(),
                reads.carried()
            ));
        }
    }
    Ok(())
}

#[test]
fn the_registry_through_a_kept_index_equals_the_registry_rebuilt_from_nothing() {
    for seed in 0 .. 40 {
        if let Err(why) = law_on_a_directory(seed, false) {
            panic!("{why}");
        }
    }
}

#[test]
fn the_registry_of_a_ref_through_a_kept_index_equals_the_registry_rebuilt_from_nothing() {
    for seed in 0 .. 8 {
        if let Err(why) = law_on_a_ref(seed, false) {
            panic!("{why}");
        }
    }
}

#[test]
fn a_keeper_finding_an_entry_by_its_path_alone_breaks_the_law() {
    let broken = (0 .. 40)
        .filter(|s| law_on_a_directory(*s, true).is_err())
        .count();
    assert!(
        broken > 0,
        "the planted keeper passed every seed on a directory, so the law tests nothing"
    );
    let broken = (0 .. 8).filter(|s| law_on_a_ref(*s, true).is_err()).count();
    assert!(
        broken > 0,
        "the planted keeper passed every seed on a ref, so the law tests nothing"
    );
}
