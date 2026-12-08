//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The tests row of `mock check` is the verdict of `mock test --read-only`, and `mock test` ends
//! with one of four codes.
//!
//! Every report runs with a `cargo` of the test's own first on `PATH`: it records its arguments,
//! answers the lints row's `cargo mock` with success, and runs the real cargo for everything else.
//! The row's outcome is read from the icon the report prints and the verb's from its exit code,
//! never from the words beside either.

#[path = "common/ambient.rs"]
mod ambient;
mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::Mutex;

/// One run at a time: the fixtures build into one target and the reports share its lock.
static LOCK: Mutex<()> = Mutex::new(());

const PASSES: &str = "#[test]\nfn passes() {}\n";
const FAILS: &str = "#[test]\nfn fails_on_purpose() { assert!(false, \"on purpose\"); }\n";

fn write(p: &Path, s: &str) {
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, s).unwrap();
}

fn git(dir: &Path, args: &[&str]) -> String {
    common::git_in_dir(dir, args)
}

/// A repository whose root is a package with a passing test and a workspace of one member under
/// `mock/crates/`, whose test is `member_test`. A bare `cargo test` in `mock/` runs the root
/// package alone; the verb names the member.
fn fixture(root: &Path, member_test: &str) {
    common::git_init(root);
    write(
        &root.join("Cargo.toml"),
        "[package]\nname = \"rootpkg\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\n\
         [workspace]\nmembers = [\"mock/crates/m1\"]\n",
    );
    write(
        &root.join("src/lib.rs"),
        "#[cfg(test)]\nmod t {\n    #[test]\n    fn root_passes() {}\n}\n",
    );
    write(
        &root.join("mockspace.toml"),
        "[project]\nname = \"fixture\"\n",
    );
    write(&root.join(".gitignore"), "target/\n");
    let m = root.join("mock/crates/m1");
    write(
        &m.join("Cargo.toml"),
        "[package]\nname = \"m1\"\nversion = \"0.0.0\"\nedition = \"2021\"\n",
    );
    write(&m.join("src/lib.rs"), "");
    write(&m.join("tests/member.rs"), member_test);
    git(root, &["add", "."]);
    git(root, &["commit", "-q", "-m", "one"]);
}

/// A repository whose workspace is the mock directory's own, with one member: a bare `cargo test`
/// in `mock/` and the verb both run it.
fn mock_workspace_fixture(root: &Path, member_test: &str) {
    common::git_init(root);
    write(
        &root.join("mock/Cargo.toml"),
        "[workspace]\nresolver = \"2\"\nmembers = [\"crates/m1\"]\n",
    );
    write(
        &root.join("mockspace.toml"),
        "[project]\nname = \"fixture\"\n",
    );
    write(&root.join(".gitignore"), "target/\n");
    let m = root.join("mock/crates/m1");
    write(
        &m.join("Cargo.toml"),
        "[package]\nname = \"m1\"\nversion = \"0.0.0\"\nedition = \"2021\"\n",
    );
    write(&m.join("src/lib.rs"), "");
    write(&m.join("tests/member.rs"), member_test);
    git(root, &["add", "."]);
    git(root, &["commit", "-q", "-m", "one"]);
}

/// A repository with an empty workspace: nothing to test.
fn empty_fixture(root: &Path) {
    common::git_init(root);
    write(
        &root.join("mock/Cargo.toml"),
        "[workspace]\nresolver = \"2\"\nmembers = []\n",
    );
    write(
        &root.join("mockspace.toml"),
        "[project]\nname = \"fixture\"\n",
    );
    write(&root.join(".gitignore"), "target/\n");
    git(root, &["add", "."]);
    git(root, &["commit", "-q", "-m", "one"]);
}

/// The `cargo` of the test's own, in `dir/bin`, and the log it appends to.
fn shim(dir: &Path) -> (PathBuf, PathBuf) {
    shim_logging(dir, "$*")
}

/// The same `cargo`, logging the shell words `logged` stand for on each call.
fn shim_logging(dir: &Path, logged: &str) -> (PathBuf, PathBuf) {
    let bin = dir.join("bin");
    let log = dir.join("cargo-calls.log");
    let real = std::env::var_os("PATH")
        .and_then(|p| {
            std::env::split_paths(&p)
                .map(|d| d.join("cargo"))
                .find(|c| c.is_file())
        })
        .expect("a cargo on PATH");
    common::write_executable(
        &bin.join("cargo"),
        format!(
            "#!/bin/sh\necho \"{logged}\" >> '{}'\nif [ \"$1\" = mock ]; then exit 0; fi\nexec '{}' \"$@\"\n",
            log.display(),
            real.display()
        ),
    );
    (bin, log)
}

fn with_shim(cmd: &mut Command, bin: &Path) {
    let mut path = std::ffi::OsString::from(bin);
    path.push(":");
    path.push(std::env::var_os("PATH").unwrap_or_default());
    cmd.env("PATH", path);
}

fn run(root: &Path, shim_dir: &Path, args: &[&str], env: &[(&str, &str)]) -> Output {
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let (bin, _) = shim(shim_dir);
    let mut cmd = common::mockspace();
    cmd.args(["--dir", "mock"])
        .args(args)
        .current_dir(root)
        .env("CARGO_BUILD_JOBS", "2");
    with_shim(&mut cmd, &bin);
    // A run is started by hand unless the case sets the variables of a hook: whatever of the
    // family this process was started with is removed from what it starts, by name.
    for (name, _) in std::env::vars_os() {
        if name.to_str().is_some_and(|n| n.starts_with("GIT_")) {
            cmd.env_remove(name);
        }
    }
    for (k, v) in env {
        cmd.env(k, v);
    }
    cmd.output().unwrap()
}

fn text(o: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

/// The tests row of a report: its first line and the lines that continue it.
fn tests_row(o: &Output) -> (char, String) {
    let t = text(o);
    let mut lines = t.lines();
    let first = lines
        .by_ref()
        .find(|l| l.trim_start().starts_with(['✓', '!', '✗']) && l.contains(" tests "));
    let first = first.unwrap_or_else(|| panic!("no tests row in:\n{t}"));
    let mut row = first.to_string();
    for l in lines {
        if l.starts_with("               ") {
            row.push('\n');
            row.push_str(l);
        } else {
            break;
        }
    }
    (first.trim_start().chars().next().unwrap(), row)
}

fn code(o: &Output) -> i32 {
    o.status.code().unwrap_or(-1)
}

#[test]
fn the_row_is_red_where_the_verb_is_red_and_a_bare_cargo_test_is_green() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path().join("r");
    fixture(&root, FAILS);
    // The control inside the test: a bare `cargo test` from mock/ is green here.
    let bare = Command::new("cargo")
        .arg("test")
        .current_dir(root.join("mock"))
        .env("CARGO_BUILD_JOBS", "2")
        .output()
        .unwrap();
    assert!(
        bare.status.success(),
        "the fixture's bare cargo test must be green:\n{}",
        text(&bare)
    );
    let verb = run(&root, tmp.path(), &["test"], &[]);
    assert_eq!(code(&verb), 1, "the verb is red:\n{}", text(&verb));
    let report = run(&root, tmp.path(), &["check"], &[]);
    assert_eq!(
        tests_row(&report).0,
        '✗',
        "the row follows the verb:\n{}",
        text(&report)
    );
}

#[test]
fn the_row_is_green_where_the_verb_is_green() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path().join("r");
    fixture(&root, PASSES);
    let verb = run(&root, tmp.path(), &["test"], &[]);
    assert_eq!(code(&verb), 0, "{}", text(&verb));
    let report = run(&root, tmp.path(), &["check"], &[]);
    assert_eq!(tests_row(&report).0, '✓', "{}", text(&report));
}

#[test]
fn the_four_outcomes_of_the_verb_are_four_exit_codes() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let ok = tmp.path().join("ok");
    let red = tmp.path().join("red");
    let none = tmp.path().join("none");
    fixture(&ok, PASSES);
    fixture(&red, FAILS);
    empty_fixture(&none);
    let passes = code(&run(&ok, tmp.path(), &["test"], &[]));
    let failed_tree = code(&run(&red, tmp.path(), &["test"], &[]));
    let nothing = code(&run(&none, tmp.path(), &["test"], &[]));
    // A word only nextest reads, where no tree is under nextest, is refused before anything
    // starts: a run that could not start.
    let refused = code(&run(
        &ok,
        tmp.path(),
        &["test", "--plain", "--retries", "1"],
        &[],
    ));
    assert_eq!([passes, failed_tree, nothing, refused], [0, 1, 3, 4]);
}

#[test]
fn a_tree_with_no_test_to_run_is_a_warning_row() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path().join("r");
    empty_fixture(&root);
    let report = run(&root, tmp.path(), &["check"], &[]);
    assert_eq!(tests_row(&report).0, '!', "{}", text(&report));
}

#[test]
fn the_row_keeps_the_verbs_output_and_names_it() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path().join("r");
    // The tracked record is green for a test that has not failed yet: it names no failure.
    fixture(&root, PASSES);
    assert_eq!(code(&run(&root, tmp.path(), &["test"], &[])), 0);
    write(&root.join("mock/crates/m1/tests/member.rs"), FAILS);
    let report = run(&root, tmp.path(), &["check"], &[]);
    let (icon, row) = tests_row(&report);
    assert_eq!(icon, '✗', "{}", text(&report));
    let log = row
        .lines()
        .find_map(|l| l.trim().strip_prefix("output: "))
        .unwrap_or_else(|| panic!("the row names no file:\n{row}"));
    let kept = fs::read_to_string(log).unwrap();
    assert!(
        kept.contains("fails_on_purpose"),
        "the file holds the verb's output:\n{kept}"
    );
    assert!(row.contains("failed tree: workspace members"), "{row}");
    assert!(
        row.contains("failed test: fails_on_purpose") && row.contains("m1::member"),
        "{row}"
    );
    // A second report rewrites the file.
    let again = run(&root, tmp.path(), &["check"], &[]);
    assert_eq!(tests_row(&again).0, '✗');
    let kept2 = fs::read_to_string(log).unwrap();
    assert_eq!(
        kept2.matches("=== workspace members").count(),
        1,
        "rewritten, not appended:\n{kept2}"
    );
}

#[test]
fn a_report_leaves_the_tree_as_its_git_row_found_it() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path().join("r");
    fixture(&root, PASSES);
    // A bench tree of one crate, its own root, so the green run records the benches' pass.
    let bench = root.join("mock/benches/b1");
    write(
        &bench.join("Cargo.toml"),
        "[workspace]\n\n[package]\nname = \"b1\"\nversion = \"0.0.0\"\nedition = \"2021\"\n",
    );
    write(&bench.join("src/lib.rs"), "");
    write(&bench.join("tests/b.rs"), PASSES);
    git(&root, &["add", "."]);
    git(&root, &["commit", "-q", "-m", "a bench tree"]);
    // A green run leaves its records; the member then fails for the first time, and the bench
    // tree moves, so the report runs it and passes it again.
    assert_eq!(code(&run(&root, tmp.path(), &["test"], &[])), 0);
    write(&root.join("mock/crates/m1/tests/member.rs"), FAILS);
    write(&bench.join("tests/b.rs"), "#[test]\nfn passes_too() {}\n");
    let before = records(&root);
    for name in ["failed.json", "benches-green"] {
        assert!(
            before.iter().any(|(p, _)| p.ends_with(name)),
            "the green run left its {name}: {:?}",
            before.iter().map(|(p, _)| p).collect::<Vec<_>>()
        );
    }
    let status = git(&root, &["status", "--porcelain"]);
    let diff = git(&root, &["diff"]);
    let report = run(&root, tmp.path(), &["check"], &[]);
    assert_eq!(tests_row(&report).0, '✗', "{}", text(&report));
    assert_eq!(
        git(&root, &["status", "--porcelain"]),
        status,
        "the report changed the tree"
    );
    assert_eq!(
        git(&root, &["diff"]),
        diff,
        "the report changed a tracked file"
    );
    assert_eq!(
        records(&root),
        before,
        "the report rewrote a record a later run selects by"
    );
    // The control: the verb itself rewrites them, so the assertions above are not about a run
    // that writes nothing either way.
    let log = fs::read_to_string(root.join("mock/target/mockspace-check/tests.log")).unwrap();
    assert!(
        log.contains("=== benches"),
        "the report ran the bench tree:\n{log}"
    );
    assert_eq!(code(&run(&root, tmp.path(), &["test"], &[])), 1);
    let after = records(&root);
    assert_ne!(after, before, "the verb leaves a trace the report does not");
    let benches = |r: &[(PathBuf, Vec<u8>)]| {
        r.iter()
            .find(|(p, _)| p.ends_with("benches-green"))
            .cloned()
    };
    assert_ne!(
        benches(&after),
        benches(&before),
        "the verb records the moved benches' pass"
    );
}

/// Every record a run selects by, with its bytes: the tracked history, the failed members and
/// the benches record.
fn records(root: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    fn walk(dir: &Path, out: &mut Vec<(PathBuf, Vec<u8>)>) {
        let Ok(rd) = fs::read_dir(dir) else { return };
        let mut entries: Vec<_> = rd.flatten().map(|e| e.path()).collect();
        entries.sort();
        for p in entries {
            if p.is_dir() {
                walk(&p, out);
            } else {
                out.push((p.clone(), fs::read(&p).unwrap()));
            }
        }
    }
    let mut out = Vec::new();
    walk(&root.join("mock/test-history"), &mut out);
    walk(&root.join("mock/target/mockspace-test-state"), &mut out);
    walk(&root.join("mock/target/mockspace-test"), &mut out);
    out.retain(|(p, _)| {
        let n = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
        n == "failed.json" || n == "benches-green" || p.to_string_lossy().contains("test-history")
    });
    out
}

#[test]
fn the_report_starts_no_cargo_test_of_its_own() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path().join("r");
    fixture(&root, PASSES);
    let log = tmp.path().join("cargo-calls.log");
    // The runs of tests `mock test --read-only` gives by itself, over the same tree: it records
    // nothing, so the report's own run selects what this one did.
    let verb = run(&root, tmp.path(), &["test", "--read-only"], &[]);
    assert_eq!(code(&verb), 0, "{}", text(&verb));
    let by_the_verb = test_runs(&fs::read_to_string(&log).unwrap());
    assert!(!by_the_verb.is_empty(), "the verb ran the tests");
    fs::remove_file(&log).unwrap();
    let report = run(&root, tmp.path(), &["check"], &[]);
    assert_eq!(tests_row(&report).0, '✓', "{}", text(&report));
    let calls = fs::read_to_string(&log).unwrap();
    assert!(
        !calls.lines().any(|l| l == "test"),
        "the bare `cargo test` of the old row:\n{calls}"
    );
    assert_eq!(
        test_runs(&calls),
        by_the_verb,
        "a run of tests the verb does not give:\n{calls}"
    );
}

/// The calls of a log that run tests, `cargo test` or a nextest run or listing, sorted.
fn test_runs(calls: &str) -> Vec<String> {
    let mut runs: Vec<String> = calls
        .lines()
        .filter(|l| matches!(l.split(' ').next(), Some("test" | "nextest")))
        .map(str::to_string)
        .collect();
    runs.sort();
    runs
}

/// A member test that fails where any variable of the family a hook sets reaches it.
const FAILS_ON_GIT_VARIABLES: &str = "#[test]\nfn no_git_variable_reaches_a_test() {\n    \
    let set: Vec<String> = std::env::vars().map(|(k, _)| k).filter(|k| k.starts_with(\"GIT_\")).collect();\n    \
    assert!(set.is_empty(), \"reached the test: {set:?}\");\n}\n";

#[test]
fn a_report_started_inside_a_hook_tests_as_one_started_by_hand() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path().join("r");
    // A bare `cargo test` in `mock/` reaches the member here, so the old row would show it.
    mock_workspace_fixture(&root, FAILS_ON_GIT_VARIABLES);
    let other = tmp.path().join("other");
    common::git_init(&other);
    let by_hand = run(&root, tmp.path(), &["check"], &[]);
    assert_eq!(tests_row(&by_hand).0, '✓', "by hand:\n{}", text(&by_hand));
    // Another repository's variables, set for the process the test starts and nothing else.
    let git_dir = other.join(".git");
    let index = git_dir.join("index");
    let in_hook = run(&root, tmp.path(), &["check"], &[
        ("GIT_DIR", git_dir.to_str().unwrap()),
        ("GIT_INDEX_FILE", index.to_str().unwrap()),
        // The engine drops the seven that name a repository as it starts; a hook sets more.
        ("GIT_REFLOG_ACTION", "commit"),
        ("GIT_AUTHOR_NAME", "hook"),
        // And those that reach it from its caller, the connection to a remote among them.
        ("GIT_SSH_COMMAND", "ssh -o BatchMode=yes"),
        ("GIT_CONFIG_PARAMETERS", "'user.name'='hook'"),
    ]);
    assert_eq!(
        tests_row(&in_hook).0,
        '✓',
        "inside a hook:\n{}",
        text(&in_hook)
    );
}

/// The lint-rules dependency by path, as the launcher hands it.
fn dep_spec() -> String {
    let lint_rules = mockspace_manifest::toml_text::basic_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/lint-rules"
    ));
    format!("{{ package = \"mockspace-lint-rules\", path = {lint_rules} }}")
}

#[test]
fn a_pack_that_will_not_build_ends_the_test_verb_with_four_and_no_other_verb() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path().join("r");
    fixture(&root, PASSES);
    write(&root.join("mock/lints/broken.rs"), "this is not rust\n");
    git(&root, &["add", "."]);
    git(&root, &[
        "commit",
        "-q",
        "-m",
        "a lint that does not compile",
    ]);
    let target = Path::new(env!("CARGO_BIN_EXE_mockspace"))
        .parent()
        .and_then(Path::parent)
        .unwrap()
        .to_path_buf();
    let dep = dep_spec();
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let engine = |args: &[&str]| {
        let mut cmd = common::mockspace();
        cmd.args(["--mockspace-lint-rules-dep", dep.as_str(), "--dir", "mock"])
            .args(args)
            .current_dir(&root)
            .env("CARGO_TARGET_DIR", &target)
            .env("CARGO_BUILD_JOBS", "2");
        cmd.output().unwrap()
    };
    let verb = engine(&["test"]);
    let lint_only = engine(&["--lint-only"]);
    assert_eq!(code(&verb), 4, "the test verb:\n{}", text(&verb));
    assert_eq!(
        code(&lint_only),
        1,
        "the hooks' verb keeps its code:\n{}",
        text(&lint_only)
    );
}

#[test]
fn a_tree_whose_cargo_cannot_be_started_ends_the_test_verb_with_four() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path().join("r");
    empty_fixture(&root);
    // A tool crate that is its own root: a tree of the verb found by its directory alone.
    let tool = root.join("mock/tools/t");
    write(
        &tool.join("Cargo.toml"),
        "[workspace]\n\n[package]\nname = \"t\"\nversion = \"0.0.0\"\nedition = \"2021\"\n",
    );
    write(&tool.join("src/lib.rs"), PASSES);
    git(&root, &["add", "."]);
    git(&root, &["commit", "-q", "-m", "a tool crate"]);
    // A `PATH` that has git and no cargo, so the tree's `cargo test` cannot be started.
    let bin = tmp.path().join("no-cargo");
    fs::create_dir_all(&bin).unwrap();
    let real_git = std::env::var_os("PATH")
        .and_then(|p| {
            std::env::split_paths(&p)
                .map(|d| d.join("git"))
                .find(|c| c.is_file())
        })
        .expect("a git on PATH");
    std::os::unix::fs::symlink(real_git, bin.join("git")).unwrap();
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let without_cargo = |root: &Path| {
        let mut cmd = common::mockspace();
        cmd.args(["--dir", "mock", "test"])
            .current_dir(root)
            .env("PATH", &bin);
        for (name, _) in std::env::vars_os() {
            if name.to_str().is_some_and(|n| n.starts_with("GIT_")) {
                cmd.env_remove(name);
            }
        }
        cmd.output().unwrap()
    };
    let verb = without_cargo(&root);
    let said = text(&verb);
    assert!(
        said.contains("=== tool"),
        "the tool tree was reached:\n{said}"
    );
    assert_eq!(code(&verb), 4, "a tree that could not be started:\n{said}");
    assert!(
        said.contains("could not be started"),
        "the verb says so:\n{said}"
    );
    // The bench tree alone, whose crates the bench verb starts cargo in.
    let benches = tmp.path().join("b");
    empty_fixture(&benches);
    let bench = benches.join("mock/benches/b1");
    write(
        &bench.join("Cargo.toml"),
        "[workspace]\n\n[package]\nname = \"b1\"\nversion = \"0.0.0\"\nedition = \"2021\"\n",
    );
    write(&bench.join("src/lib.rs"), "");
    write(&bench.join("tests/b.rs"), PASSES);
    git(&benches, &["add", "."]);
    git(&benches, &["commit", "-q", "-m", "a bench crate"]);
    let verb = without_cargo(&benches);
    let said = text(&verb);
    assert!(
        said.contains("=== benches"),
        "the bench tree was reached:\n{said}"
    );
    assert_eq!(
        code(&verb),
        4,
        "a bench tree that could not be started:\n{said}"
    );
    assert!(
        said.contains("could not be started"),
        "the verb says so:\n{said}"
    );
    // The members under nextest, whose runner cannot be started where the listing before it
    // could: a `cargo` of the test's own runs the real one with the whole `PATH`, and removes
    // itself once the listing has run, so `cargo nextest run` finds no cargo on the verb's `PATH`.
    let whole = std::env::var_os("PATH").unwrap_or_default();
    let real = std::env::split_paths(&whole)
        .map(|d| d.join("cargo"))
        .find(|c| c.is_file())
        .expect("a cargo on PATH");
    let has_nextest = Command::new(&real)
        .args(["nextest", "--version"])
        .output()
        .is_ok_and(|o| o.status.success());
    if !has_nextest {
        // Written to the process's own standard error and not through `eprintln!`, which the
        // test harness captures and drops for a test that passes.
        use std::io::Write;
        let _ = writeln!(
            std::io::stderr().lock(),
            "cargo nextest is not installed here, so the case of the members under it is not run"
        );
        return;
    }
    let members = tmp.path().join("m");
    mock_workspace_fixture(&members, PASSES);
    let gone = tmp.path().join("gone");
    let shim = gone.join("cargo");
    common::write_executable(
        &shim,
        format!(
            "#!/bin/sh\nPATH='{}'\nexport PATH\nif [ \"$1 $2\" = 'nextest list' ]; then\n    \
             '{}' \"$@\"\n    s=$?\n    rm -f '{}'\n    exit $s\nfi\nexec '{}' \"$@\"\n",
            whole.to_str().unwrap(),
            real.display(),
            shim.display(),
            real.display()
        ),
    );
    let without: Vec<PathBuf> = std::iter::once(gone.clone())
        .chain(std::env::split_paths(&whole).filter(|d| !d.join("cargo").is_file()))
        .collect();
    let mut cmd = common::mockspace();
    cmd.args(["--dir", "mock", "test"])
        .current_dir(&members)
        .env("PATH", std::env::join_paths(without).unwrap());
    for (name, _) in std::env::vars_os() {
        if name.to_str().is_some_and(|n| n.starts_with("GIT_")) {
            cmd.env_remove(name);
        }
    }
    let verb = cmd.output().unwrap();
    let said = text(&verb);
    assert!(
        !shim.exists(),
        "the members were listed under nextest:\n{said}"
    );
    assert_eq!(
        code(&verb),
        4,
        "members whose runner could not be started:\n{said}"
    );
    assert!(
        said.contains("cargo nextest could not be started"),
        "the verb says so:\n{said}"
    );
}

#[test]
fn the_build_limit_reaches_every_cargo_the_test_verb_starts() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path().join("r");
    fixture(&root, PASSES);
    // Beside the members, a bench crate and a lint file, whose library the load builds and whose
    // copy is tested through the plain `cargo test` every tool tree is tested through too.
    write(
        &root.join("mock/benches/b1/Cargo.toml"),
        "[workspace]\n\n[package]\nname = \"b1\"\nversion = \"0.0.0\"\nedition = \"2021\"\n",
    );
    write(&root.join("mock/benches/b1/src/lib.rs"), "");
    write(&root.join("mock/benches/b1/tests/b.rs"), PASSES);
    // Its text names this run's directory, so no library an earlier run built is found by
    // identity and the load builds one.
    write(
        &root.join("mock/lints/the_build_limit_probe.rs"),
        &format!("// {}\n{BUILD_LIMIT_LINT}", tmp.path().display()),
    );
    git(&root, &["add", "."]);
    git(&root, &["commit", "-q", "-m", "a tree of each kind"]);
    let target = Path::new(env!("CARGO_BIN_EXE_mockspace"))
        .parent()
        .and_then(Path::parent)
        .unwrap()
        .to_path_buf();
    let dep = dep_spec();
    let (bin, log) = shim_logging(tmp.path(), "jobs=${CARGO_BUILD_JOBS-unset} $*");
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut cmd = common::mockspace();
    cmd.args(["--mockspace-lint-rules-dep", dep.as_str(), "--dir", "mock", "test"])
        .current_dir(&root)
        .env("CARGO_TARGET_DIR", &target)
        .env("CARGO_BUILD_JOBS", "3");
    with_shim(&mut cmd, &bin);
    let verb = cmd.output().unwrap();
    assert_eq!(code(&verb), 0, "{}", text(&verb));
    let calls = fs::read_to_string(&log).unwrap();
    // Each place that starts cargo is among the calls: the lint library's build, the members, the
    // lint copy and the bench crate.
    let started = |what: &str| calls.lines().any(|l| l.contains(what));
    assert!(
        started(" rustc --release --lib "),
        "the lint library's build:\n{calls}"
    );
    assert!(
        started(" test --no-fail-fast --locked"),
        "the copy:\n{calls}"
    );
    assert!(
        started("benches/b1/Cargo.toml"),
        "the bench crate:\n{calls}"
    );
    assert!(started("-p m1"), "the members:\n{calls}");
    let unreached: Vec<&str> = calls
        .lines()
        .filter(|l| !l.starts_with("jobs=3 "))
        .collect();
    assert!(
        unreached.is_empty(),
        "cargo started without the build limit:\n{}",
        unreached.join("\n")
    );
}

/// A lint file that only has to compile.
const BUILD_LIMIT_LINT: &str = r#"use mockspace::{CrateLint, Lint, LintContext, LintError};
pub fn lint() -> Box<dyn CrateLint> { Box::new(Probe) }
struct Probe;
impl Lint for Probe {
    fn name(&self) -> &'static str { "the-build-limit-probe" }
}
impl CrateLint for Probe {
    fn check(&self, _ctx: &LintContext) -> Vec<LintError> { Vec::new() }
}
#[test]
fn the_probe_lint_passes() {}
"#;

/// A maker tool whose product git ignores, so `mock test` runs it ahead of the trees, and which
/// cannot make it.
const A_MAKER_THAT_CANNOT_MAKE: &str = r#"use mockspace::tool::{Outcome, Purpose, Tool, ToolContext, ToolReport};

pub struct Ahead;
impl Tool for Ahead {
    fn name(&self) -> &'static str { "ahead" }
    fn description(&self) -> &'static str { "write what git ignores" }
    fn purpose(&self) -> Purpose { Purpose::Make { writes: &["built/out.txt"], roots: &[] } }
    fn run(&self, _: &ToolContext<'_>) -> ToolReport {
        ToolReport {
            outcome: Outcome::Inconclusive { reason: "the source of built/out.txt is missing".to_string() },
            output: String::new(),
        }
    }
}

mockspace::lint_pack! {
    tools: [Ahead],
}
"#;

#[test]
fn a_maker_tool_that_fails_ends_the_test_verb_with_four_and_says_its_error() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path().join("r");
    mock_workspace_fixture(&root, PASSES);
    let tool = root.join("mock/tools/ahead");
    write(
        &tool.join("Cargo.toml"),
        &format!(
            "[package]\nname = \"probe-ahead\"\nversion = \"0.0.0\"\nedition = \"2024\"\npublish = false\n\n\
             [dependencies]\nmockspace = {}\n",
            dep_spec()
        ),
    );
    write(&tool.join("src/lib.rs"), A_MAKER_THAT_CANNOT_MAKE);
    write(&root.join(".gitignore"), "target/\nCargo.lock\nbuilt/\n");
    git(&root, &["add", "."]);
    git(&root, &["commit", "-q", "-m", "a maker that cannot make"]);
    let target = Path::new(env!("CARGO_BIN_EXE_mockspace"))
        .parent()
        .and_then(Path::parent)
        .unwrap()
        .to_path_buf();
    let dep = dep_spec();
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut cmd = common::mockspace();
    cmd.args(["--mockspace-lint-rules-dep", dep.as_str(), "--dir", "mock", "test"])
        .current_dir(&root)
        .env("CARGO_TARGET_DIR", &target)
        .env("CARGO_BUILD_JOBS", "2");
    let verb = cmd.output().unwrap();
    let said = text(&verb);
    assert!(
        said.contains("running it before the checks"),
        "the maker ran ahead:\n{said}"
    );
    assert_eq!(code(&verb), 4, "a run that could not run:\n{said}");
    assert!(
        said.contains("the source of built/out.txt is missing"),
        "the tool's own error:\n{said}"
    );
    assert!(
        said.contains("`ahead`") && said.contains("could not run"),
        "the verb says why:\n{said}"
    );
    assert!(
        !said.contains("=== workspace members"),
        "no tree started:\n{said}"
    );
}
