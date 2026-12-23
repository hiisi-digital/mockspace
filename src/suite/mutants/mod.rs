//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! Each mutant a member declares, set in turn while the member's tests run.
//!
//! A mutant is a cfg that breaks one thing a crate promises ([`declared`]). A test shows it
//! when it fails with the mutant set, passes with none, and fails again: anything less says
//! something of the test or of the machine and not of the mutant. A mutant no test shows
//! fails the run, which names it.
//!
//! The test that showed a mutant last is asked before the rest ([`witness`]), so a member's
//! test binaries are all built for a mutant once and one of them after that.

pub mod declared;
mod plain;
mod trial;
mod witness;
mod wrapper;

use std::cell::Cell;
use std::collections::BTreeMap;
use std::fmt;
use std::path::PathBuf;

use declared::{Declared, Mutant};
use trial::{Bench, Came, Ended, Red, Trial, Which};
use witness::{Record, Shown, Witness};

use super::args::Invocation;
use super::{debug, graph, nextest};
use crate::config::Config;

/// What the mutants of a run came to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// No member asked about declares one.
    None,
    /// Each was shown by a test.
    Shown,
    /// One was not.
    Failed,
    /// They could not be run at all.
    CouldNotRun,
}

/// Why the words of a line leave no whole run of a member's tests, without which nothing can
/// be said of a mutant that no test turned red for.
pub fn narrowed(inv: &Invocation) -> Option<&'static str> {
    if inv.narrowed() {
        Some("the run is narrowed to some of the tests")
    } else if nextest::selects_targets(&inv.passed) {
        Some("the run names which targets are built")
    } else if inv.passed.iter().any(|w| w == "--no-run") {
        Some("the run builds the tests and runs none")
    } else {
        None
    }
}

/// The mutants the members this run asks about declare.
fn asked_about(cfg: &Config, inv: &Invocation) -> Result<(graph::Graph, Declared), String> {
    let graph = graph::Graph::read(&cfg.mock_dir)?;
    let members = super::candidates(&graph, inv);
    let declared = declared::read(&graph, &members, &graph.manifest(&cfg.mock_dir))?;
    Ok((graph, declared))
}

/// The line of a run that leaves the mutants out for `why`, where there are any or where that
/// cannot be told.
pub fn left_out(cfg: &Config, inv: &Invocation, why: &str) -> Option<String> {
    match asked_about(cfg, inv) {
        Ok((_, declared)) => {
            let n = declared.count();
            (n > 0).then(|| format!("mutants : {n} not run ({why})"))
        },
        Err(e) => Some(format!("mutants : not known ({e})")),
    }
}

/// Runs the mutants of the members `inv` asks about.
pub fn run(cfg: &Config, inv: &Invocation) -> Outcome {
    let (graph, declared) = match asked_about(cfg, inv) {
        Ok(read) => read,
        Err(e) => {
            eprintln!("mock test: {e}, so the mutants are not known");
            return Outcome::CouldNotRun;
        },
    };
    if declared == Declared::default() {
        if inv.mutants {
            println!("\nmutants : no crate asked about declares one");
        }
        return Outcome::None;
    }
    println!("\n=== mutants : {} declared ===", declared.count(),);
    println!("    (each crate's tests once more for each cfg it declares as a mutant)");
    for named in cfg.test.mutant_features.keys() {
        if !graph.members.contains(named) {
            eprintln!(
                "note: [test.mutant_features] names `{named}`, which is not a member of this workspace"
            );
        }
    }

    let state = crate::build_dir::ensure_under_target(&cfg.mock_dir, &["mockspace-test-state"]);
    // Two runs of one tree build in one place and write the same logs, so one waits.
    let _alone = match crate::build_dir::lock_run(&state.join("mutants.lock"), "run of mutants") {
        Ok(held) => held,
        Err(e) => {
            eprintln!(
                "mock test: could not lock {}: {e}, so no mutant was run",
                state.display()
            );
            return Outcome::CouldNotRun;
        },
    };
    let kept = state.join("mutants");
    // The logs of a run before this one may name mutants that are gone.
    let _ = std::fs::remove_dir_all(&kept);
    let builds = Builds::of(cfg);
    let config = config_text(cfg, inv, &graph.members);
    let mut run = Run {
        bench:    Bench {
            mock_dir: &cfg.mock_dir,
            settings: &cfg.test,
            passed:   &inv.passed,
            config:   config.as_deref(),
            nextest:  !inv.plain && nextest::installed(&cfg.mock_dir),
            builds:   &builds.0,
            kept:     &kept,
            trials:   Cell::new(0),
        },
        record:   Record::load(&state),
        controls: BTreeMap::new(),
    };

    let mut counts: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut failed = !declared.nobody.is_empty();
    for m in &declared.nobody {
        println!("    NAMED BY NO CRATE  {m}  the workspace declares it");
    }
    for (package, mutants) in &declared.of {
        builds.clear();
        run.controls.clear();
        let sets = cfg.test.mutant_features.get(package);
        for m in mutants {
            let verdict = run.settle(package, m, sets.map_or(&[], Vec::as_slice));
            println!("    {}  {package}  {m}  {verdict}", verdict.word());
            *counts.entry(verdict.counted()).or_default() += 1;
            failed |= !matches!(verdict, Verdict::Shown(_));
        }
    }
    let count = |what| counts.get(what).copied().unwrap_or_default();
    println!(
        "    {} shown, {} not shown, {} not judged",
        count("shown"),
        count("not shown"),
        count("not judged")
    );
    // A read-only run keeps no record another run selects by.
    if !inv.read_only
        && let Err(e) = run.record.save()
    {
        eprintln!("note: what showed each mutant is not kept: {e}");
    }
    if failed { Outcome::Failed } else { Outcome::Shown }
}

/// What is said of one mutant.
#[derive(Debug, PartialEq, Eq)]
enum Verdict {
    Shown(Shown),
    NotShown(PathBuf),
    DoesNotBuild(PathBuf),
    /// The test failed under the mutant once and passed the next time.
    Unsteady(Witness, PathBuf),
    /// The test does not pass with no mutant set, and what it does in place of it.
    NoControl(Witness, String, PathBuf),
    NotRun(String, PathBuf),
}

impl Verdict {
    fn word(&self) -> &'static str {
        match self {
            Verdict::Shown(_) => "shown",
            Verdict::NotShown(_) => "NOT SHOWN",
            Verdict::DoesNotBuild(_) => "DOES NOT BUILD",
            Verdict::Unsteady(..) => "UNSTEADY",
            Verdict::NoControl(..) => "NOT JUDGED",
            Verdict::NotRun(..) => "NOT RUN",
        }
    }

    fn counted(&self) -> &'static str {
        match self {
            Verdict::Shown(_) => "shown",
            Verdict::NotShown(_) => "not shown",
            _ => "not judged",
        }
    }
}

impl fmt::Display for Verdict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Verdict::Shown(s) => {
                write!(f, "by {}", s.witness)?;
                match &s.features {
                    Some(set) => write!(f, ", with {set}"),
                    None => Ok(()),
                }
            },
            Verdict::NotShown(log) => write!(f, "every test passes  ({})", log.display()),
            Verdict::DoesNotBuild(log) => {
                write!(f, "the crate or a test of it  ({})", log.display())
            },
            Verdict::Unsteady(test, log) => {
                write!(f, "{test} failed and then passed  ({})", log.display())
            },
            Verdict::NoControl(test, does, log) => {
                write!(f, "{test} {does} with no mutant set  ({})", log.display())
            },
            Verdict::NotRun(why, log) => write!(f, "{why}  ({})", log.display()),
        }
    }
}

/// Whether a test passes with no mutant set, or what it does in place of it and the log of that.
type Control = Result<(), (String, PathBuf)>;

struct Run<'a> {
    bench:    Bench<'a>,
    record:   Record,
    /// How each test asked with no mutant set came out, for the member being run.
    controls: BTreeMap<(Option<String>, Witness), Control>,
}

impl Run<'_> {
    /// One mutant of a member: the test that showed it last, then every test under the
    /// features of the run and under each of `sets`.
    fn settle(&mut self, package: &str, mutant: &Mutant, sets: &[String]) -> Verdict {
        let name = mutant.to_string();
        if let Some(last) = self.record.last(package, &name).cloned() {
            let features = last.features.as_deref();
            let which = Which::One(&last.witness);
            let ended = self
                .bench
                .run(Trial::of(package, features, Some(mutant), which));
            // Anything but a mutant shown is for the whole of the tests to say.
            if let Came::Red(reds) = ended.came
                && let Some(red) = reds.into_iter().next()
                && let shown @ Verdict::Shown(_) = self.confirm(package, mutant, features, red)
            {
                return shown;
            }
        }
        let mut green = PathBuf::new();
        for features in std::iter::once(None).chain(sets.iter().map(|s| Some(s.as_str()))) {
            match self.by_any(package, mutant, features) {
                Verdict::NotShown(log) => green = log,
                verdict => {
                    if let Verdict::Shown(shown) = &verdict {
                        self.record.note(package, &name, shown.clone());
                    }
                    return verdict;
                },
            }
        }
        Verdict::NotShown(green)
    }

    /// A mutant under one set of features, by whichever test of the member shows it. The tests are
    /// run up to the first that fails. Where what failed says nothing of the mutant they are all
    /// run, since a test after it may, and where none does the first is what is said.
    fn by_any(&mut self, package: &str, mutant: &Mutant, features: Option<&str>) -> Verdict {
        let mut asked: Vec<Witness> = Vec::new();
        let mut said: Option<Verdict> = None;
        for which in [Which::First, Which::Every] {
            let Ended {
                came,
                log,
            } = self
                .bench
                .run(Trial::of(package, features, Some(mutant), which));
            let verdict = match came {
                Came::Green => Verdict::NotShown(log),
                Came::DoesNotBuild => Verdict::DoesNotBuild(log),
                // `Absent` is of one test alone, and not of the whole
                other @ (Came::Absent | Came::NotRun(_)) => {
                    Verdict::NotRun(other.said().to_string(), log)
                },
                Came::Red(reds) => {
                    for red in reds {
                        if asked.contains(&red.test) {
                            continue;
                        }
                        asked.push(red.test.clone());
                        match self.confirm(package, mutant, features, red) {
                            shown @ Verdict::Shown(_) => return shown,
                            other => _ = said.get_or_insert(other),
                        }
                    }
                    continue;
                },
            };
            return said.unwrap_or(verdict);
        }
        // A run that failed names a test, so there is a verdict where the loop ends.
        said.unwrap_or_else(|| Verdict::NotRun("no test was named".to_string(), PathBuf::new()))
    }

    /// Whether a test that turned red says something of the mutant: it passes with none set,
    /// and fails again with it. One that hung is not made to hang twice.
    fn confirm(
        &mut self,
        package: &str,
        mutant: &Mutant,
        features: Option<&str>,
        red: Red,
    ) -> Verdict {
        let Red {
            test,
            hung,
        } = red;
        let alone = |mutant| Trial::of(package, features, mutant, Which::One(&test));
        let bench = &self.bench;
        let control = self
            .controls
            .entry((features.map(str::to_string), test.clone()))
            .or_insert_with(|| {
                let ended = bench.run(alone(None));
                match ended.came {
                    Came::Green => Ok(()),
                    other => Err((other.said().to_string(), ended.log)),
                }
            });
        if let Err((does, log)) = control {
            return Verdict::NoControl(test, does.clone(), log.clone());
        }
        if !hung {
            let again = self.bench.run(alone(Some(mutant)));
            match again.came {
                Came::Red(_) => {},
                Came::Green => return Verdict::Unsteady(test, again.log),
                other => {
                    let why = format!("{test} failed, and asked again it {}", other.said());
                    return Verdict::NotRun(why, again.log);
                },
            }
        }
        Verdict::Shown(Shown {
            features: features.map(str::to_string),
            witness:  test,
        })
    }
}

/// The builds of a run: a copy of a crate's test binaries for each of its mutants, of no use to
/// a later run and large, so they are gone after each crate and when the run ends. What a run
/// that was killed left is gone before the first.
struct Builds(PathBuf);

impl Builds {
    fn of(cfg: &Config) -> Builds {
        let builds = Builds(crate::build_dir::ensure_under_target(&cfg.mock_dir, &[
            "mockspace-mutants",
        ]));
        builds.clear();
        builds
    }

    fn clear(&self) {
        let _ = std::fs::remove_dir_all(&self.0);
        let _ = std::fs::create_dir_all(&self.0);
    }
}

impl Drop for Builds {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The members' generated cargo configuration, with no crate given symbols: nothing here is
/// traced, and the test binaries of each mutant are kept until its crate is done.
fn config_text(cfg: &Config, inv: &Invocation, members: &[String]) -> Option<String> {
    let mut ask = inv.debug.clone();
    ask.off = true;
    let symbols = debug::decide(&cfg.test, &debug::Basis {
        ask:      &ask,
        packages: &inv.packages,
        members:  Some(members),
        running:  None,
        failed:   &Default::default(),
    });
    super::cargo_config::render(
        &cfg.test,
        &nextest::build_profile(&inv.passed),
        Some(members),
        Some(&symbols),
    )
}

#[cfg(test)]
#[path = "mutants_tests.rs"]
mod tests;
