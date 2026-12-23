//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A commit the gate refuses never ends in the repository's own hook, whichever dispatcher holds
//! the hooks path. Every run is a real `git commit` in a repository the test makes, a hook of the
//! repository's own under `.git/hooks` that logs when it runs, and a gate that refuses, two ways:
//! mockspace is not initialised and the commit touches the design surface, and a generated hook
//! that exits non-zero.
//!
//! Where the gate holds the key, the durable hook refuses and runs nothing past its own refusal.
//! Where git-shook holds it and the gate is one of its entries, the gate's entry sorts before the
//! own hook git-shook adopted, and the dispatcher stops at the refusal. The tests that need the real `git shook` fail,
//! saying so, where the machine has none.

use std::path::PathBuf;
use std::process::Output;

use super::tests::{git, git_command, have_shook, register_t, repo};
use super::*;

/// How the clone is held: by the gate itself, or by git-shook with the gate as an entry, the own
/// hook in `.git/hooks` before git-shook adopted the clone or after.
#[derive(Clone, Copy)]
enum Held {
    ByTheGate,
    ByShook {
        own_before_adoption: bool,
    },
}

struct Gated {
    _guard: tempfile::TempDir,
    dir:    PathBuf,
    log:    PathBuf,
}

impl Gated {
    fn new(held: Held) -> Self {
        let guard = repo("refusal-own");
        let dir = guard.path().to_path_buf();
        fs::write(dir.join("mockspace.toml"), "").unwrap();
        fs::write(
            dir.join("shook.toml"),
            "[hooks.pre-commit]\nrun = [\"true\"]\n",
        )
        .unwrap();
        fs::create_dir_all(dir.join("mock")).unwrap();
        fs::write(dir.join("mock/design.md"), "one\n").unwrap();
        git(&dir, &[
            "add",
            "mockspace.toml",
            "shook.toml",
            "mock/design.md",
        ]);
        git(&dir, &["commit", "-q", "-m", "one"]);

        let log = dir.join("own.log");
        let own = || {
            crate::test_exec::write_executable(
                &dir.join(".git/hooks/pre-commit"),
                format!("#!/bin/sh\necho OWN >> '{}'\n", log.display()),
            );
        };
        let hooks = dir.join("durable");
        let _ = mockspace_manifest::gate::install_durable_hooks(&hooks, HOOK_VERSION);
        match held {
            Held::ByTheGate => {
                own();
                git(&dir, &[
                    "config",
                    "--local",
                    "core.hooksPath",
                    hooks.to_str().unwrap(),
                ]);
            },
            Held::ByShook {
                own_before_adoption,
            } => {
                if own_before_adoption {
                    own();
                }
                git(&dir, &["shook", "install", "--yes"]);
                register_t(&dir, &hooks).unwrap();
                if !own_before_adoption {
                    own();
                }
            },
        }
        Gated {
            _guard: guard,
            dir,
            log,
        }
    }

    fn commit(&self) -> Output {
        git_command()
            .args(["commit", "-q", "-m", "two"])
            .current_dir(&self.dir)
            .output()
            .expect("git")
    }

    fn stage(&self, rel: &str) {
        fs::write(self.dir.join(rel), "changed\n").unwrap();
        git(&self.dir, &["add", rel]);
    }

    /// What the repository's own hook logged: one `OWN` a run.
    fn own_ran(&self) -> String {
        fs::read_to_string(&self.log).unwrap_or_default()
    }

    /// A generated hook that refuses, where the gate hands over to the generated hook of its mock
    /// directory.
    fn refusing_generated_hook(&self) {
        crate::test_exec::write_executable(
            &self.dir.join("mock/target/hooks/pre-commit"),
            "#!/bin/sh\necho \"blocked: pre-commit\" >&2\nexit 1\n",
        );
    }

    fn commits(&self) -> String {
        git(&self.dir, &["rev-list", "--count", "HEAD"])
    }
}

fn said(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).to_string()
}

/// Both refusals, one after the other over the same staged change: each refuses the commit, and
/// the repository's own hook logs nothing through either.
fn both_refusals_stop_short_of_the_own_hook(c: &Gated) {
    c.stage("mock/design.md");

    let out = c.commit();
    assert!(
        !out.status.success(),
        "mockspace is not initialised and the commit changes the design: {}",
        said(&out)
    );
    assert!(
        said(&out).contains("BLOCKED: mockspace is not initialised"),
        "{}",
        said(&out)
    );
    assert_eq!(
        c.own_ran(),
        "",
        "the repository's own hook ran before the gate refused"
    );

    c.refusing_generated_hook();
    let out = c.commit();
    assert!(
        !out.status.success(),
        "the generated hook refuses: {}",
        said(&out)
    );
    assert_eq!(
        c.own_ran(),
        "",
        "the repository's own hook ran before the generated hook refused"
    );
    assert_eq!(c.commits(), "1", "and nothing was committed");
}

#[test]
fn a_refused_commit_never_reaches_the_repositorys_own_hook_where_the_gate_holds_the_key() {
    let c = Gated::new(Held::ByTheGate);

    both_refusals_stop_short_of_the_own_hook(&c);
}

#[test]
fn a_commit_the_gate_lets_through_ends_in_the_repositorys_own_hook_where_the_gate_holds_the_key() {
    // control: the same clone, a commit outside the design surface, which the gate passes
    let c = Gated::new(Held::ByTheGate);
    c.stage("elsewhere.txt");

    let out = c.commit();

    assert!(out.status.success(), "{}", said(&out));
    assert_eq!(
        c.own_ran().lines().filter(|l| *l == "OWN").count(),
        1,
        "the own hook ran once: {}",
        c.own_ran()
    );
}

#[test]
fn a_refused_commit_never_reaches_an_own_hook_that_arrived_after_git_shook_adopted_the_clone() {
    // This arm is the real git-shook's and has no stand-in, since a stand-in runs no hook: where the
    // machine has none the test fails and says so, and never passes having asserted nothing.
    assert!(
        have_shook(),
        "this arm needs the real git shook, on the path or in GIT_SHOOK_DIR"
    );
    // git-shook kept no copy of it, so the gate's chain is the only way to it, and a refusal ends
    // short of the chain
    let c = Gated::new(Held::ByShook {
        own_before_adoption: false,
    });

    both_refusals_stop_short_of_the_own_hook(&c);
}

// Mutation: name the gate's entry `00-mockspace`, which sorts after the `00-existing` git-shook gives
// the hook it adopted; the own hook then runs before the gate refuses.
#[test]
fn a_refused_commit_never_reaches_the_repositorys_own_hook_where_git_shook_holds_the_key() {
    assert!(
        have_shook(),
        "this arm needs the real git shook, on the path or in GIT_SHOOK_DIR"
    );
    let c = Gated::new(Held::ByShook {
        own_before_adoption: true,
    });
    assert!(
        shook_dir(&c.dir)
            .join("entries/pre-commit/00-existing")
            .is_file(),
        "control: git-shook kept the own hook as an entry"
    );

    both_refusals_stop_short_of_the_own_hook(&c);
}

#[test]
fn a_commit_the_gate_lets_through_reaches_the_adopted_hook_once() {
    // control: the same clone, a commit outside the design surface, which the gate passes
    assert!(
        have_shook(),
        "this arm needs the real git shook, on the path or in GIT_SHOOK_DIR"
    );
    let c = Gated::new(Held::ByShook {
        own_before_adoption: true,
    });
    c.stage("elsewhere.txt");

    let out = c.commit();

    assert!(out.status.success(), "{}", said(&out));
    assert_eq!(c.own_ran(), "OWN\n", "the own hook ran once");
}

#[test]
fn a_registration_under_the_earlier_name_is_taken_out_and_the_gate_runs_once() {
    assert!(
        have_shook(),
        "this arm needs the real git shook, on the path or in GIT_SHOOK_DIR"
    );
    let c = Gated::new(Held::ByShook {
        own_before_adoption: true,
    });
    let hooks = c.dir.join("durable");
    let before = files_of(&c.dir, FORMER_NAME);
    for (now, then) in files_of(&c.dir, NAME).iter().zip(&before) {
        let text = fs::read_to_string(now).unwrap();
        fs::write(then, text.replace(NAME, FORMER_NAME)).unwrap();
    }
    assert!(
        !is_registered(&c.dir, &hooks),
        "with the earlier name beside it the registration is not current"
    );

    register_t(&c.dir, &hooks).unwrap();

    assert!(is_registered(&c.dir, &hooks));
    let left: Vec<_> = before.iter().filter(|f| f.exists()).collect();
    assert!(left.is_empty(), "left under the earlier name: {left:?}");
    assert!(
        shook_dir(&c.dir)
            .join("entries/pre-commit/00-existing")
            .is_file(),
        "and the own hook's entry stays"
    );
    // what is taken down takes the earlier name with it
    for then in &before {
        fs::write(then, "x").unwrap();
    }
    unregister(&c.dir).unwrap();
    assert!(!before.iter().any(|f| f.exists()));
}
