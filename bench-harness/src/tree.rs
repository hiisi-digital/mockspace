//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Benchspace loading: declared members, never inferred ones.
//!
//! The root `bench.toml` may declare a benchspace, the way a cargo
//! workspace declares members:
//!
//! ```toml
//! [benchspace]
//! members = ["**"]        # the default when [benchspace] is absent
//! exclude = []
//! ```
//!
//! The rules, each preserving something real:
//!
//! - **No `[benchspace]` means the default glob applies.** Any
//!   subdirectory at any depth carrying its own `bench.toml` is a
//!   member. Membership is never inferred from a directory *looking*
//!   bench-shaped; the only signal is the file plus the pattern.
//! - **A member may be either shape.** Its own `[bench.<name>]`
//!   sections (the same syntax as a root file), or the composed form:
//!   top-level fields with `[sweep.<name>]` tables, no wrapper table,
//!   because the directory already carries the bench's name. The
//!   loader dispatches on what the member's file declares (a `bench`
//!   key means sections), not on where it sits.
//! - **The root may carry `[bench.*]` sections and members at once.**
//!   That is a real consumer's tree today.
//! - **An unlisted subdirectory is ignored without error**, so the
//!   convention is adoptable one bench at a time.
//! - **An explicitly listed member that is missing or has no
//!   `bench.toml` is an error** naming the member and the path:
//!   declared-and-absent is a typo, undeclared-and-present a choice.
//! - A member declaring its own `[benchspace]` is refused; nothing
//!   real nests, and lifting that later is additive.
//! - Member composition honours the member's own `[timing]`: a
//!   section's override wins, then the member's, then the root's.
//!
//! Member cells compose into the one manifest the driver already
//! consumes, keyed `<member>` (a composed member's single default
//! sweep) or `<member>/<sweep-or-section>`. A collision between a
//! root section and a member key is refused naming both locations.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::config::{
    BenchManifest,
    BenchSection,
    BenchspaceSection,
    SizeSection,
    TimingOverride,
    de_seed_opt,
    de_sizes,
};
use crate::error::BenchError;
use crate::quiet::QuietOverride;

/// One discovered arm: a directory under `<member>/arms/` of a
/// composed-form member.
#[derive(Clone, Debug)]
pub struct ArmSource {
    /// The bench the arm belongs to (member path, `/`-separated).
    pub bench:        String,
    /// The arm name (directory name). Also the crate and lib name,
    /// sanitized.
    pub arm:          String,
    /// The arm's source directory.
    pub dir:          PathBuf,
    /// Whether the arm carries a `Cargo.toml` of its own.
    /// Without one the tool generates the manifest.
    pub has_manifest: bool,
}

/// One discovered support crate: a directory under `support/` at the
/// root or inside a composed-form member.
#[derive(Clone, Debug)]
pub struct SupportSource {
    /// Owning bench, or `None` for a root-level support crate.
    pub bench: Option<String>,
    /// The support crate's directory name.
    pub name:  String,
    /// The support crate's directory.
    pub dir:   PathBuf,
}

/// A loaded bench tree: the composed manifest plus the source
/// inventory the tool builds from.
#[derive(Debug, Default)]
pub struct TreeManifest {
    /// The composed manifest. `nested` maps member cell keys to
    /// `(bench, sweep)` so [`BenchManifest::for_size`] carries them
    /// apart; root sections are not in it and keep flat semantics.
    pub manifest:     BenchManifest,
    /// Every discovered arm of every composed-form member.
    pub arms:         Vec<ArmSource>,
    /// Every discovered support crate.
    pub support:      Vec<SupportSource>,
    /// Sections-form members (relative paths). Their variants build
    /// the legacy way, rooted at the member directory.
    pub flat_members: Vec<String>,
}

/// The composed member form: top-level fields, no wrapper table. The
/// directory carries the bench's name, so the file does not repeat
/// it.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ComposedBench {
    title:       String,
    #[serde(default = "default_workload")]
    workload:    String,
    #[serde(default, deserialize_with = "de_seed_opt")]
    master_seed: Option<u64>,
    #[serde(default, alias = "variants")]
    arms:        Vec<String>,
    #[serde(default, deserialize_with = "de_sizes", alias = "sizes")]
    points:      Vec<SizeSection>,
    #[serde(default)]
    may_differ:  bool,
    #[serde(default)]
    required:    bool,
    #[serde(default)]
    threaded:    bool,
    #[serde(default)]
    timed:       Option<bool>,
    #[serde(default)]
    seeds:       Option<std::num::NonZeroUsize>,
    #[serde(default)]
    baseline:    Option<String>,
    #[serde(default)]
    floor:       Option<String>,
    #[serde(default)]
    delta:       Option<String>,
    #[serde(default)]
    timing:      Option<TimingOverride>,
    #[serde(default)]
    quiet:       Option<QuietOverride>,
    #[serde(default)]
    sweep:       HashMap<String, SweepSection>,
}

fn default_workload() -> String {
    "default".to_string()
}

/// One `[sweep.<name>]` section: everything optional except the
/// points, inheriting the top-level value where absent.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct SweepSection {
    #[serde(default, deserialize_with = "de_sizes", alias = "sizes")]
    points:      Vec<SizeSection>,
    #[serde(default, alias = "variants")]
    arms:        Vec<String>,
    #[serde(default)]
    title:       Option<String>,
    #[serde(default)]
    workload:    Option<String>,
    #[serde(default, deserialize_with = "de_seed_opt")]
    master_seed: Option<u64>,
    #[serde(default)]
    may_differ:  Option<bool>,
    #[serde(default)]
    required:    Option<bool>,
    #[serde(default)]
    threaded:    Option<bool>,
    #[serde(default)]
    timed:       Option<bool>,
    #[serde(default)]
    seeds:       Option<std::num::NonZeroUsize>,
    #[serde(default)]
    baseline:    Option<String>,
    #[serde(default)]
    floor:       Option<String>,
    #[serde(default)]
    delta:       Option<String>,
    #[serde(default)]
    timing:      Option<TimingOverride>,
    #[serde(default)]
    quiet:       Option<QuietOverride>,
}

/// Load a bench tree: the root manifest plus every declared or
/// defaulted member, composed into one manifest.
pub fn load(benches_dir: &Path) -> Result<TreeManifest, BenchError> {
    let root_path = benches_dir.join("bench.toml");
    let mut manifest = BenchManifest::load(&root_path)?;
    let space = manifest.benchspace.clone().unwrap_or_default();

    let mut tree = TreeManifest::default();
    tree.support.extend(support_in(benches_dir, None));

    for member in resolve_members(benches_dir, &space)? {
        compose_member(benches_dir, &member, &mut manifest, &mut tree)?;
    }

    manifest.nested_mode = !manifest.nested.is_empty();
    manifest.validate_roles()?;
    check_names(&manifest)?;
    // A tree that resolves to nothing is a misconfiguration, not an empty
    // valid state: either the root declares no sections and no member
    // matched, or every pattern missed. Loading it successfully means the
    // run reports "0 benches" and exits 0, which reads as a pass.
    if manifest.bench.is_empty() {
        return Err(BenchError::InvalidConfig {
            reason: format!(
                "{} resolves to zero benches. Declare `[bench.<name>]` sections in \
                 it, or point `[benchspace] members` at directories that carry \
                 their own bench.toml.",
                root_path.display()
            ),
        });
    }
    tree.manifest = manifest;
    Ok(tree)
}

/// Names the results layout keeps for itself, under `results/` or at the
/// bench tree root, which no bench may take.
const RESERVED_NAMES: [&str; 4] = [
    mockspace_bench_layout::VOID_DIR,
    mockspace_bench_layout::INDEX_FILE,
    mockspace_bench_layout::RESULTS_DIR,
    "history",
];

/// Whether `name` may name a bench or a sweep: one path component the layout
/// can parse back ([`mockspace_bench_layout::is_name`]) and none it reserves.
#[must_use]
pub fn name_ok(name: &str) -> bool {
    mockspace_bench_layout::is_name(name) && !RESERVED_NAMES.contains(&name)
}

/// Refuse a bench or a sweep whose name the results layout cannot carry: it
/// becomes one directory of every run's path, `results/<bench>/<sweep>_n<point>/`,
/// so a name with a slash, a space or a leading dot, or one the layout keeps
/// for itself, would write runs no reader finds.
fn check_names(manifest: &BenchManifest) -> Result<(), BenchError> {
    for key in manifest.bench_names() {
        let (bench, sweep) = manifest
            .nested
            .get(&key)
            .cloned()
            .unwrap_or_else(|| (key.clone(), key.clone()));
        for (what, name) in [("bench", &bench), ("sweep", &sweep)] {
            if !name_ok(name) {
                return Err(BenchError::InvalidConfig {
                    reason: format!(
                        "{what} `{name}` (of `{key}`) cannot name a directory of the results \
                         layout: a name is one path component of ASCII letters, digits, `-`, \
                         `_` and `.`, not starting with a dot, and not one of {RESERVED_NAMES:?}. \
                         Rename it."
                    ),
                });
            }
        }
    }
    Ok(())
}

/// The member directories the `[benchspace]` declaration selects,
/// as sorted relative paths.
///
/// A literal entry (no `*`) is explicit: it must exist and carry a
/// `bench.toml`. A pattern entry matches discovered directories that
/// carry one, matching nothing without error. A matched member's own
/// subtree is not searched further: the member owns its interior.
fn resolve_members(
    benches_dir: &Path,
    space: &BenchspaceSection,
) -> Result<Vec<String>, BenchError> {
    let excluded = |rel: &str| -> bool { space.exclude.iter().any(|p| glob_match(p, rel)) };

    let mut members: Vec<String> = Vec::new();
    let mut push = |rel: String| {
        if !members.contains(&rel) {
            members.push(rel);
        }
    };

    for entry in &space.members {
        if entry.contains('*') {
            for rel in discover(benches_dir, entry) {
                if !excluded(&rel) {
                    push(rel);
                }
            }
        } else {
            let rel = entry.trim_matches('/').to_string();
            // A literal member must name a directory inside the benches
            // tree. Without this, `../outside` is accepted and the tool
            // writes build output outside its own mock-arms directory,
            // with `..` embedded in every manifest key it produces.
            if rel.is_empty() || rel.split('/').any(|c| c == ".." || c == ".") {
                return Err(BenchError::InvalidConfig {
                    reason: format!(
                        "[benchspace] member `{rel}` leaves the benches tree. A member \
                         is a directory under benches/, named relative to it, with no \
                         `..` or `.` components."
                    ),
                });
            }
            // Listing a member and excluding it is a contradiction, and a
            // silent drop makes it read as a tree with no benches. A typo
            // in `members` is an error naming both sides, so this is too.
            if excluded(&rel) {
                return Err(BenchError::InvalidConfig {
                    reason: format!(
                        "[benchspace] lists member `{rel}` and also excludes it. \
                         Remove it from `members` or from `exclude`; as written the \
                         declaration cancels itself."
                    ),
                });
            }
            let dir = benches_dir.join(&rel);
            if !dir.join("bench.toml").is_file() {
                return Err(BenchError::InvalidConfig {
                    reason: format!(
                        "[benchspace] lists member `{rel}`, but {} does not exist. An \
                         explicitly listed member must be a directory with its own \
                         bench.toml; patterns (`*`) may match nothing.",
                        dir.join("bench.toml").display()
                    ),
                });
            }
            push(rel);
        }
    }
    members.sort();
    Ok(members)
}

/// Walk `benches_dir` for directories carrying a `bench.toml` whose
/// relative path matches `pattern`. A matched directory's subtree is
/// not descended into.
fn discover(benches_dir: &Path, pattern: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut stack: Vec<PathBuf> = vec![benches_dir.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let name = path.file_name().and_then(|f| f.to_str()).unwrap_or("");
            // never walk into build output or hidden trees
            if name.starts_with('.') || name == "target" {
                continue;
            }
            let rel = path
                .strip_prefix(benches_dir)
                .ok()
                .map(|r| r.to_string_lossy().replace('\\', "/"))
                .unwrap_or_default();
            if path.join("bench.toml").is_file() && glob_match(pattern, &rel) {
                found.push(rel);
                continue; // the member owns its interior
            }
            stack.push(path);
        }
    }
    found.sort();
    found
}

/// Match a `/`-separated glob against a relative path. A whole
/// component of `**` matches any number of components including
/// zero; within a component, `*` matches any run of characters
/// (`bench-*`, `*-probe`), never crossing a `/`.
pub fn glob_match(pattern: &str, path: &str) -> bool {
    fn component(pat: &str, text: &str) -> bool {
        match pat.split_once('*') {
            None => pat == text,
            Some((prefix, rest)) => {
                let Some(after) = text.strip_prefix(prefix) else {
                    return false;
                };
                (0 ..= after.len())
                    .filter(|i| after.is_char_boundary(*i))
                    .any(|i| component(rest, &after[i ..]))
            },
        }
    }
    fn rec(pat: &[&str], path: &[&str]) -> bool {
        match pat.split_first() {
            None => path.is_empty(),
            Some((&"**", rest)) => (0 ..= path.len()).any(|skip| rec(rest, &path[skip ..])),
            Some((comp, rest)) => {
                !path.is_empty() && component(comp, path[0]) && rec(rest, &path[1 ..])
            },
        }
    }
    let pat: Vec<&str> = pattern.split('/').filter(|c| !c.is_empty()).collect();
    let path: Vec<&str> = path.split('/').filter(|c| !c.is_empty()).collect();
    rec(&pat, &path)
}

/// Compose one member into the manifest, dispatching on the shape
/// its own file declares.
fn compose_member(
    benches_dir: &Path,
    member: &str,
    manifest: &mut BenchManifest,
    tree: &mut TreeManifest,
) -> Result<(), BenchError> {
    let dir = benches_dir.join(member);
    let file = dir.join("bench.toml");
    let text =
        std::fs::read_to_string(&file).map_err(|e| BenchError::io("reading bench.toml", e))?;
    let raw: toml::Value = text.parse().map_err(|e| {
        BenchError::InvalidConfig {
            reason: format!("{}: {e}", file.display()),
        }
    })?;
    if raw.get("benchspace").is_some() {
        return Err(BenchError::InvalidConfig {
            reason: format!(
                "member `{member}` declares its own [benchspace]. Benchspaces do not \
                 nest; move the inner members up to {}.",
                benches_dir.join("bench.toml").display()
            ),
        });
    }

    if raw.get("bench").is_some() {
        compose_sections_member(member, &file, &text, &raw, manifest, tree)
    } else {
        compose_composed_member(member, &dir, &file, &text, manifest, tree)
    }
}

/// A sections-form member: the same `[bench.<name>]` syntax as a
/// root file, composed under `<member>/<section>` keys. Its own
/// `[timing]`, when declared, overrides the root's for its sections.
fn compose_sections_member(
    member: &str,
    file: &Path,
    text: &str,
    raw: &toml::Value,
    manifest: &mut BenchManifest,
    tree: &mut TreeManifest,
) -> Result<(), BenchError> {
    let parsed: BenchManifest = toml::from_str(text).map_err(|e| {
        BenchError::InvalidConfig {
            reason: format!("{}: {e}", file.display()),
        }
    })?;
    parsed.validate_roles()?;
    // Read the member's [timing] off the raw document as an override, so
    // an absent knob stays None and falls through to the root's.
    //
    // Reading it off `parsed.timing` instead is wrong and silently so:
    // TimingSection's fields carry serde defaults, so every undeclared
    // knob arrives as Some(framework default) and overrides the root
    // rather than deferring to it. A member trimming one knob then got
    // the framework's budget for the other four, which for a member
    // declaring only `passes` meant 25x the runs the root asked for.
    let member_timing = raw
        .get("timing")
        .map(|v| v.clone().try_into::<TimingOverride>())
        .transpose()
        .map_err(|e| {
            BenchError::InvalidConfig {
                reason: format!("{}: [timing]: {e}", file.display()),
            }
        })?;

    let mut names: Vec<&String> = parsed.bench.keys().collect();
    names.sort();
    for name in names {
        let section = &parsed.bench[name];
        let key = format!("{member}/{name}");
        let mut composed = section.clone();
        composed.variants = section
            .variants
            .iter()
            .map(|e| member_relative_entry(member, e))
            .collect();
        composed.sizes = section
            .sizes
            .iter()
            .map(|sz| {
                SizeSection {
                    n:        sz.n,
                    variants: sz
                        .variants
                        .iter()
                        .map(|e| member_relative_entry(member, e))
                        .collect(),
                }
            })
            .collect();
        composed.timing = merge_timing(section.timing.as_ref(), member_timing.as_ref());
        composed.quiet = merge_quiet(section.quiet.as_ref(), Some(&parsed.quiet));
        insert_composed(manifest, key, composed, member, name)?;
    }
    tree.flat_members.push(member.to_string());
    Ok(())
}

/// The composed member form: top-level fields plus `[sweep.*]`.
fn compose_composed_member(
    member: &str,
    dir: &Path,
    file: &Path,
    text: &str,
    manifest: &mut BenchManifest,
    tree: &mut TreeManifest,
) -> Result<(), BenchError> {
    let parsed: ComposedBench = toml::from_str(text).map_err(|e| {
        BenchError::InvalidConfig {
            reason: format!("{}: {e}", file.display()),
        }
    })?;
    let arms = discover_arms(member, dir);
    tree.support.extend(support_in(dir, Some(member)));

    if !parsed.points.is_empty() && !parsed.sweep.is_empty() {
        return Err(BenchError::InvalidConfig {
            reason: format!(
                "bench `{member}` declares top-level points and [sweep.*] sections. \
                 With sweeps present, every point list lives in its sweep; move the \
                 top-level points into one."
            ),
        });
    }
    if parsed.points.is_empty() && parsed.sweep.is_empty() {
        return Err(BenchError::InvalidConfig {
            reason: format!(
                "bench `{member}` declares no points and no sweeps, so there is \
                 nothing to run. Add `points = [...]` or a [sweep.<name>] section."
            ),
        });
    }

    let mut sweeps: Vec<(String, SweepSection)> = if parsed.sweep.is_empty() {
        vec![(member.to_string(), SweepSection {
            points:      parsed.points.clone(),
            arms:        Vec::new(),
            title:       None,
            workload:    None,
            master_seed: None,
            may_differ:  None,
            required:    None,
            threaded:    None,
            timed:       None,
            seeds:       None,
            baseline:    None,
            floor:       None,
            delta:       None,
            timing:      None,
            quiet:       None,
        })]
    } else {
        parsed.sweep.clone().into_iter().collect()
    };
    sweeps.sort_by(|a, b| a.0.cmp(&b.0));

    for (sweep_name, sweep) in sweeps {
        if sweep.points.is_empty() {
            return Err(BenchError::InvalidConfig {
                reason: format!(
                    "bench `{member}` sweep `{sweep_name}` has no points; add \
                     `points = [...]`"
                ),
            });
        }
        let entries = if sweep.arms.is_empty() { &parsed.arms } else { &sweep.arms };
        if entries.is_empty() {
            return Err(BenchError::InvalidConfig {
                reason: format!(
                    "bench `{member}` sweep `{sweep_name}` lists no arms (neither the \
                     sweep nor the top-level `arms` name any)"
                ),
            });
        }
        let resolved: Vec<String> = entries
            .iter()
            .map(|e| resolve_arm_entry(member, e, &arms))
            .collect::<Result<_, _>>()?;
        let points = sweep
            .points
            .iter()
            .map(|p| {
                Ok(SizeSection {
                    n:        p.n,
                    variants: p
                        .variants
                        .iter()
                        .map(|e| resolve_arm_entry(member, e, &arms))
                        .collect::<Result<_, BenchError>>()?,
                })
            })
            .collect::<Result<Vec<_>, BenchError>>()?;

        let key = if sweep_name == member {
            member.to_string()
        } else {
            format!("{member}/{sweep_name}")
        };
        let section = BenchSection {
            title:       sweep.title.clone().unwrap_or_else(|| parsed.title.clone()),
            workload:    sweep
                .workload
                .clone()
                .unwrap_or_else(|| parsed.workload.clone()),
            master_seed: sweep.master_seed.or(parsed.master_seed).unwrap_or_default(),
            variants:    resolved,
            sizes:       points,
            may_differ:  sweep.may_differ.unwrap_or(parsed.may_differ),
            required:    sweep.required.unwrap_or(parsed.required),
            threaded:    sweep.threaded.unwrap_or(parsed.threaded),
            timed:       sweep.timed.or(parsed.timed).unwrap_or(true),
            seeds:       sweep.seeds.or(parsed.seeds),
            baseline:    sweep.baseline.clone().or_else(|| parsed.baseline.clone()),
            floor:       sweep.floor.clone().or_else(|| parsed.floor.clone()),
            delta:       sweep.delta.clone().or_else(|| parsed.delta.clone()),
            timing:      merge_timing(sweep.timing.as_ref(), parsed.timing.as_ref()),
            quiet:       merge_quiet(sweep.quiet.as_ref(), parsed.quiet.as_ref()),
            normalise:   None,
        };
        insert_composed(manifest, key, section, member, &sweep_name)?;
    }

    tree.arms.extend(arms);
    Ok(())
}

/// Insert one composed cell key, refusing a collision with anything
/// already present (a root section, in practice) by naming both
/// locations.
fn insert_composed(
    manifest: &mut BenchManifest,
    key: String,
    section: BenchSection,
    member: &str,
    sweep: &str,
) -> Result<(), BenchError> {
    if manifest.bench.contains_key(&key) {
        // Name the incumbent for what it actually is. `nested` carries the
        // origin of every composed key, so a key absent from it came from a
        // root section. Hardcoding the root case reported a section that does
        // not exist whenever both sides were members, which is exactly the
        // case a reader needs the message to disambiguate.
        let incumbent = match manifest.nested.get(&key) {
            Some((prev_member, prev_sweep)) => {
                format!("by member directory `{prev_member}/` as sweep `{prev_sweep}`")
            },
            None => format!("as a [bench.{key}] section in the root bench.toml"),
        };
        return Err(BenchError::InvalidConfig {
            reason: format!(
                "bench key `{key}` is declared twice: {incumbent}, and by member \
                 directory `{member}/` as sweep `{sweep}`. Rename one; which of two \
                 same-named benches runs must never depend on load order."
            ),
        });
    }
    manifest
        .nested
        .insert(key.clone(), (member.to_string(), sweep.to_string()));
    manifest.bench.insert(key, section);
    Ok(())
}

/// Field-wise merge: `first` wins where declared, else `second`.
fn merge_timing(
    first: Option<&TimingOverride>,
    second: Option<&TimingOverride>,
) -> Option<TimingOverride> {
    match (first, second) {
        (None, None) => None,
        (Some(t), None) | (None, Some(t)) => Some(t.clone()),
        (Some(a), Some(b)) => {
            Some(TimingOverride {
                passes:                  a.passes.or(b.passes),
                runs_per_pass:           a.runs_per_pass.or(b.runs_per_pass),
                batch_size:              a.batch_size.or(b.batch_size),
                harness_runs:            a.harness_runs.or(b.harness_runs),
                cooldowns_ms:            a.cooldowns_ms.clone().or_else(|| b.cooldowns_ms.clone()),
                validation_seeds:        a.validation_seeds.or(b.validation_seeds),
                determinism_check_seeds: a.determinism_check_seeds.or(b.determinism_check_seeds),
            })
        },
    }
}

/// Key-by-key merge of `quiet`: `first` wins for each key it names, `second`
/// supplies the rest. The list of names is one key and `first` replaces it whole.
fn merge_quiet(
    first: Option<&QuietOverride>,
    second: Option<&QuietOverride>,
) -> Option<QuietOverride> {
    match (first, second) {
        (None, None) => None,
        (Some(q), None) | (None, Some(q)) => Some(q.clone()),
        (Some(a), Some(b)) => Some(a.over(b)),
    }
}

/// A sections-form member's entries resolve against the member
/// directory: a short name becomes the member's own `variants/`
/// path, a path entry is prefixed with the member directory.
fn member_relative_entry(member: &str, entry: &str) -> String {
    let is_short = !entry.contains('/') && !entry.contains(std::path::MAIN_SEPARATOR);
    if is_short {
        format!(
            "{member}/variants/{entry}/target/release/{}{entry}{}",
            std::env::consts::DLL_PREFIX,
            std::env::consts::DLL_SUFFIX
        )
    } else {
        format!("{member}/{entry}")
    }
}

/// The tool-owned build location of one arm's release artifacts,
/// relative to the benches root. Per-arm target directories cannot
/// collide however the arms are named across benches.
pub fn arm_target_dir(bench: &str, arm: &str) -> PathBuf {
    PathBuf::from("target")
        .join("mock-arms")
        .join(bench)
        .join(arm)
}

/// The dylib file name an arm builds to. The crate name is the arm
/// directory name with dashes as underscores, so the file name
/// follows from it.
pub fn arm_dylib_name(arm: &str) -> String {
    format!(
        "{}{}{}",
        std::env::consts::DLL_PREFIX,
        arm.replace('-', "_"),
        std::env::consts::DLL_SUFFIX
    )
}

/// Resolve one composed-member sweep entry. A short name must be a
/// discovered arm of this bench and resolves into the tool-owned
/// target tree; a path entry is made relative to the benches root by
/// prefixing the member directory.
fn resolve_arm_entry(member: &str, entry: &str, arms: &[ArmSource]) -> Result<String, BenchError> {
    let is_short = !entry.contains('/') && !entry.contains(std::path::MAIN_SEPARATOR);
    if !is_short {
        return Ok(format!("{member}/{entry}"));
    }
    if !arms.iter().any(|a| a.arm == entry) {
        let available: Vec<&str> = arms.iter().map(|a| a.arm.as_str()).collect();
        return Err(BenchError::InvalidConfig {
            reason: format!(
                "bench `{member}` names arm `{entry}`, but {member}/arms/{entry}/ does \
                 not exist. Discovered arms: [{}]. An arm outside arms/ is referenced \
                 by path.",
                available.join(", ")
            ),
        });
    }
    Ok(arm_target_dir(member, entry)
        .join("release")
        .join(arm_dylib_name(entry))
        .to_string_lossy()
        .into_owned())
}

fn discover_arms(bench: &str, bench_dir: &Path) -> Vec<ArmSource> {
    let arms_dir = bench_dir.join("arms");
    let Ok(entries) = std::fs::read_dir(&arms_dir) else {
        return Vec::new();
    };
    let mut arms: Vec<ArmSource> = entries
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .filter_map(|p| {
            let arm = p.file_name()?.to_str()?.to_string();
            Some(ArmSource {
                bench: bench.to_string(),
                arm,
                has_manifest: p.join("Cargo.toml").is_file(),
                dir: p,
            })
        })
        .collect();
    arms.sort_by(|a, b| a.arm.cmp(&b.arm));
    arms
}

fn support_in(dir: &Path, bench: Option<&str>) -> Vec<SupportSource> {
    let support_dir = dir.join("support");
    let Ok(entries) = std::fs::read_dir(&support_dir) else {
        return Vec::new();
    };
    let mut found: Vec<SupportSource> = entries
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .filter_map(|p| {
            let name = p.file_name()?.to_str()?.to_string();
            Some(SupportSource {
                bench: bench.map(str::to_string),
                name,
                dir: p,
            })
        })
        .collect();
    found.sort_by(|a, b| a.name.cmp(&b.name));
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) struct Tree {
        pub(super) root: PathBuf,
    }

    impl Tree {
        pub(super) fn new(_name: &str) -> Tree {
            let root = mockspace_manifest::scratch::held();
            std::fs::remove_dir_all(&root).ok();
            std::fs::create_dir_all(&root).unwrap();
            Tree {
                root,
            }
        }

        pub(super) fn write(&self, rel: &str, contents: &str) -> &Self {
            let p = self.root.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, contents).unwrap();
            self
        }

        pub(super) fn mkdir(&self, rel: &str) -> &Self {
            std::fs::create_dir_all(self.root.join(rel)).unwrap();
            self
        }
    }

    impl Drop for Tree {
        fn drop(&mut self) {
            std::fs::remove_dir_all(&self.root).ok();
        }
    }

    /// The composed form: top-level fields, no wrapper table.
    pub(super) const HASH_BENCH: &str = r#"
        title = "Hash mixers"
        workload = "realistic"
        arms = ["fnv", "xx"]
        points = [64, 256]
    "#;

    pub(super) const EMPTY_ROOT: &str = "[timing]\npasses = 4\n";

    #[test]
    fn the_default_glob_makes_any_subdir_with_a_bench_toml_a_member() {
        let t = Tree::new("default-glob");
        t.write("bench.toml", EMPTY_ROOT);
        t.write("hash/bench.toml", HASH_BENCH);
        t.mkdir("hash/arms/fnv/src").mkdir("hash/arms/xx/src");
        let tree = load(&t.root).unwrap();
        assert_eq!(tree.manifest.bench_names(), vec!["hash"]);
        let c = tree.manifest.for_size("hash", 1, &t.root).unwrap();
        assert_eq!(
            (c.bench.as_str(), c.sweep.as_str(), c.n),
            ("hash", "hash", 256)
        );
        let p = c.variant_paths[0].display().to_string();
        assert!(p.contains("target/mock-arms/hash/fnv/release/"), "{p}");
    }

    /// `timed` and `seeds` are read at the top of a composed bench and in a
    /// sweep, the sweep's own winning where it says one.
    #[test]
    fn a_sweep_inherits_timed_and_seeds_or_says_its_own() {
        let t = Tree::new("measures");
        t.write("bench.toml", EMPTY_ROOT);
        t.write(
            "sim/bench.toml",
            r#"
            title = "Settling"
            arms = ["a"]
            timed = false
            seeds = 5

            [sweep.coarse]
            points = [1]

            [sweep.fine]
            points = [2]
            timed = true
            seeds = 9
            "#,
        );
        t.mkdir("sim/arms/a/src");
        let tree = load(&t.root).unwrap();
        let coarse = tree.manifest.for_size("sim/coarse", 0, &t.root).unwrap();
        assert_eq!((coarse.timed, coarse.measure_seeds.get()), (false, 5));
        let fine = tree.manifest.for_size("sim/fine", 0, &t.root).unwrap();
        assert_eq!((fine.timed, fine.measure_seeds.get()), (true, 9));
    }

    #[test]
    fn the_regression_shape_an_undeclared_subdir_is_ignored_without_error() {
        // The exact shape the heuristic broke on: a self-contained
        // bench directory with its own bench.toml, NOT listed by an
        // explicit member list. It must be ignored, and the root's
        // own sections must load untouched.
        let t = Tree::new("regression");
        t.write(
            "bench.toml",
            r#"
            [benchspace]
            members = ["declared"]

            [bench.rootbench]
            title = "Root"
            workload = "default"
            variants = ["variants/v/target/release/libv.dylib"]
            sizes = [64]
        "#,
        );
        t.write("declared/bench.toml", HASH_BENCH);
        t.mkdir("declared/arms/fnv/src")
            .mkdir("declared/arms/xx/src");
        // the self-contained stranger, complete with its own driver crate
        t.write(
            "resource_storage/bench.toml",
            "[timing]\npasses = 5\n[bench.rsb_clean]\ntitle = 'R'\nworkload = 'w'\nvariants = ['../target/release/v0']\nsizes = [16]\n",
        );
        t.write("resource_storage/Cargo.toml", "[package]\nname = \"rs\"\n");
        let tree = load(&t.root).expect("the stranger must not break the load");
        assert_eq!(tree.manifest.bench_names(), vec!["declared", "rootbench"]);
        assert!(
            !tree.manifest.bench.keys().any(|k| k.contains("rsb")),
            "the undeclared directory contributes nothing"
        );
    }

    #[test]
    fn a_sections_member_composes_with_prefixed_keys_and_its_own_timing() {
        // resource_storage's real shape: [timing] + [bench.*], own
        // deliberately trimmed budget, entries relative to itself.
        let t = Tree::new("sections-member");
        // Every root knob is deliberately NOT the framework default, so a
        // member knob that silently arrives as a default is distinguishable
        // from one that correctly inherited the root's. With the root set to
        // the defaults (passes = 10, runs_per_pass = 50000) this test agrees
        // with the bug it exists to catch.
        t.write(
            "bench.toml",
            "[timing]\npasses = 8\nruns_per_pass = 2000\nbatch_size = 100\n\
             harness_runs = 1\ncooldowns_ms = [0]\n",
        );
        t.write(
            "storage/bench.toml",
            r#"
            [timing]
            passes = 5

            [bench.rsb_clean]
            title = "Clean"
            workload = "rsb_clean"
            variants = ["rsb_v0", "../target/release/rsb_v1"]
            sizes = [16]

            [bench.rsb_heavy]
            title = "Heavy"
            workload = "rsb_heavy"
            variants = ["rsb_v0"]
            sizes = [16]

            [bench.rsb_heavy.timing]
            passes = 2
        "#,
        );
        let tree = load(&t.root).unwrap();
        assert_eq!(tree.manifest.bench_names(), vec![
            "storage/rsb_clean",
            "storage/rsb_heavy"
        ]);
        assert_eq!(tree.flat_members, vec!["storage"]);

        let clean = tree
            .manifest
            .for_size("storage/rsb_clean", 0, &t.root)
            .unwrap();
        assert_eq!(
            (clean.bench.as_str(), clean.sweep.as_str()),
            ("storage", "rsb_clean")
        );
        // The member declared `passes` and nothing else, so that one knob
        // wins and every other falls through to the root. An undeclared knob
        // arriving as the framework default instead is the defect this pins:
        // runs_per_pass would read 50000 rather than the root's 2000.
        assert_eq!(clean.passes, 5, "the member's declared knob wins");
        assert_eq!(
            clean.runs_per_pass, 2000,
            "undeclared: inherits the root, not the default"
        );
        assert_eq!(
            clean.batch_size, 100,
            "undeclared: inherits the root, not the default"
        );
        assert_eq!(
            clean.harness_runs, 1,
            "undeclared: inherits the root, not the default"
        );
        assert_eq!(
            clean.cooldowns_ms,
            vec![0],
            "undeclared: inherits the root, not the default"
        );
        // a short name resolves against the member's own variants/
        let short = clean.variant_paths[0].display().to_string();
        assert!(
            short.contains("storage/variants/rsb_v0/target/release/"),
            "{short}"
        );
        // a path entry is joined through the member directory; the
        // bare stem gets the platform affixes exactly as it does in
        // the member's own flat tree today
        let path = clean.variant_paths[1].display().to_string();
        assert!(path.contains("storage/../target/release/"), "{path}");
        assert!(
            path.ends_with(&format!(
                "{}rsb_v1{}",
                std::env::consts::DLL_PREFIX,
                std::env::consts::DLL_SUFFIX
            )),
            "{path}"
        );

        // section override wins over member timing
        let heavy = tree
            .manifest
            .for_size("storage/rsb_heavy", 0, &t.root)
            .unwrap();
        assert_eq!(heavy.passes, 2);
        assert_eq!(
            heavy.runs_per_pass, 2000,
            "unset fields still inherit the member"
        );
    }

    #[test]
    fn root_sections_and_members_coexist() {
        // A real tree's shape: 29 root sections plus one member.
        let t = Tree::new("mixed");
        t.write(
            "bench.toml",
            r#"
            [bench.ema_axis_h]
            title = "EMA"
            workload = "realistic"
            variants = ["variants/neon/target/release/libneon.dylib"]
            sizes = [64]
        "#,
        );
        t.write("hash/bench.toml", HASH_BENCH);
        t.mkdir("hash/arms/fnv/src").mkdir("hash/arms/xx/src");
        let tree = load(&t.root).unwrap();
        assert_eq!(tree.manifest.bench_names(), vec!["ema_axis_h", "hash"]);
        let root_cell = tree.manifest.for_size("ema_axis_h", 0, &t.root).unwrap();
        assert_eq!(
            (root_cell.bench.as_str(), root_cell.sweep.as_str()),
            ("ema_axis_h", "ema_axis_h")
        );
        let member_cell = tree.manifest.for_size("hash", 0, &t.root).unwrap();
        assert_eq!(
            (member_cell.bench.as_str(), member_cell.sweep.as_str()),
            ("hash", "hash")
        );
    }

    /// A bench or sweep name the results layout cannot carry, or one it keeps
    /// for itself, is refused when the manifest loads, naming it; the control
    /// is the same tree under a plain name, which loads.
    #[test]
    fn a_name_the_layout_cannot_carry_is_refused_at_load() {
        for (dir, sweep) in [
            ("void", None),
            ("history", None),
            ("hash", Some("bad name")),
            ("group/hash", None),
        ] {
            let t = Tree::new("bad-name");
            t.write("bench.toml", EMPTY_ROOT);
            let body = match sweep {
                Some(s) => {
                    format!(
                        "title = \"t\"\nworkload = \"realistic\"\narms = [\"fnv\", \"xx\"]\n[sweep.\"{s}\"]\npoints = [64]\n"
                    )
                },
                None => HASH_BENCH.to_string(),
            };
            t.write(&format!("{dir}/bench.toml"), &body);
            t.mkdir(&format!("{dir}/arms/fnv/src"))
                .mkdir(&format!("{dir}/arms/xx/src"));
            let err = load(&t.root).expect_err(dir).to_string();
            let named = sweep.unwrap_or(dir);
            assert!(
                err.contains("cannot name a directory of the results layout")
                    && err.contains(named),
                "{dir}: {err}"
            );
        }
        let t = Tree::new("good-name");
        t.write("bench.toml", EMPTY_ROOT);
        t.write("hash/bench.toml", HASH_BENCH);
        t.mkdir("hash/arms/fnv/src").mkdir("hash/arms/xx/src");
        assert!(load(&t.root).is_ok());
    }

    /// Every name the manifest accepts gives a cell the layout parses back to
    /// itself, over every string of up to four characters drawn from the
    /// characters that are hard on the parse (`_n` and digits) and the ones a
    /// name may or may not carry.
    #[test]
    fn every_accepted_name_round_trips_through_its_cell() {
        let alphabet = ['a', 'n', '_', '1', '-', '.', '/', ' '];
        let mut names: Vec<String> = vec![String::new()];
        let mut all: Vec<String> = Vec::new();
        for _ in 0 .. 4 {
            names = names
                .iter()
                .flat_map(|p| alphabet.iter().map(move |c| format!("{p}{c}")))
                .collect();
            all.extend(names.iter().cloned());
        }
        let accepted: Vec<&String> = all.iter().filter(|n| name_ok(n)).collect();
        assert!(
            accepted.len() > 1000,
            "the sample is not trivial: {}",
            accepted.len()
        );
        assert!(
            !name_ok("a/b") && !name_ok(".a") && !name_ok("void") && !name_ok(""),
            "the refusals"
        );
        for name in accepted {
            for n in [0u64, 1, 64, 80_003, u64::MAX] {
                let c = mockspace_bench_layout::Cell {
                    sweep: name.clone(),
                    n,
                };
                assert_eq!(
                    mockspace_bench_layout::Cell::parse(&c.name()),
                    Some(c.clone()),
                    "`{name}` n={n}"
                );
            }
        }
    }

    #[test]
    fn an_explicitly_listed_member_that_is_missing_is_an_error_naming_it() {
        let t = Tree::new("missing-member");
        t.write("bench.toml", "[benchspace]\nmembers = [\"ghost\"]\n");
        let err = load(&t.root).unwrap_err();
        let msg = format!("{err}");
        assert!(msg.contains("`ghost`"), "{msg}");
        assert!(msg.contains("ghost/bench.toml"), "names the path: {msg}");
    }

    #[test]
    fn a_narrowed_pattern_ignores_a_non_matching_dir_that_carries_a_bench_toml() {
        // The discovery half of the regression shape: under a
        // wildcard narrower than "**", a directory carrying a
        // bench.toml that does not match the pattern is not a
        // member. Membership-by-contents sneaking back into the walk
        // turns this red.
        let t = Tree::new("narrowed-pattern");
        t.write("bench.toml", "[benchspace]\nmembers = [\"bench-*\"]\n");
        t.write("bench-hash/bench.toml", HASH_BENCH);
        t.mkdir("bench-hash/arms/fnv/src")
            .mkdir("bench-hash/arms/xx/src");
        t.write("stranger/bench.toml", HASH_BENCH);
        let tree = load(&t.root).unwrap();
        assert_eq!(tree.manifest.bench_names(), vec!["bench-hash"]);
    }

    #[test]
    fn exclude_removes_a_directory_the_glob_would_take() {
        let t = Tree::new("exclude");
        t.write(
            "bench.toml",
            "[benchspace]\nmembers = [\"**\"]\nexclude = [\"scratch\"]\n",
        );
        t.write("hash/bench.toml", HASH_BENCH);
        t.mkdir("hash/arms/fnv/src").mkdir("hash/arms/xx/src");
        t.write("scratch/bench.toml", HASH_BENCH);
        let tree = load(&t.root).unwrap();
        assert_eq!(tree.manifest.bench_names(), vec!["hash"]);
    }

    #[test]
    fn a_member_declaring_its_own_benchspace_is_refused() {
        let t = Tree::new("nesting");
        t.write("bench.toml", EMPTY_ROOT);
        t.write(
            "outer/bench.toml",
            &format!("[benchspace]\nmembers = [\"inner\"]\n{HASH_BENCH}"),
        );
        let err = load(&t.root).unwrap_err();
        assert!(format!("{err}").contains("do not nest"), "{err}");
    }

    #[test]
    fn a_root_section_colliding_with_a_member_name_is_refused_naming_both() {
        let t = Tree::new("collision");
        t.write(
            "bench.toml",
            r#"
            [bench.hash]
            title = "Root hash"
            workload = "default"
            variants = ["variants/v/target/release/libv.dylib"]
            sizes = [64]
        "#,
        );
        t.write("hash/bench.toml", HASH_BENCH);
        t.mkdir("hash/arms/fnv/src").mkdir("hash/arms/xx/src");
        let err = load(&t.root).unwrap_err();
        let msg = format!("{err}");
        assert!(msg.contains("declared twice"), "{msg}");
        assert!(msg.contains("[bench.hash]"), "{msg}");
        assert!(msg.contains("hash/"), "{msg}");
    }

    #[test]
    fn named_sweeps_compose_and_inherit_the_top_level_fields() {
        let t = Tree::new("sweeps");
        t.write("bench.toml", EMPTY_ROOT);
        t.write(
            "warm/bench.toml",
            r#"
            title = "Warm container"
            workload = "realistic"
            master_seed = 7
            arms = ["kernel", "native"]
            baseline = "native"

            [sweep.width-l1]
            points = [80003, 130003]

            [sweep.density-w13]
            points = [130001]
            arms = ["kernel"]
            baseline = "kernel"
            required = true
        "#,
        );
        t.mkdir("warm/arms/kernel/src")
            .mkdir("warm/arms/native/src");
        let tree = load(&t.root).unwrap();
        assert_eq!(tree.manifest.bench_names(), vec![
            "warm/density-w13",
            "warm/width-l1"
        ]);
        let c = tree.manifest.for_size("warm/width-l1", 0, &t.root).unwrap();
        assert_eq!((c.bench.as_str(), c.sweep.as_str()), ("warm", "width-l1"));
        assert_eq!(c.master_seed, 7);
        assert_eq!(c.normalise_baseline.as_deref(), Some("native"));
        let d = tree
            .manifest
            .for_size("warm/density-w13", 0, &t.root)
            .unwrap();
        assert_eq!(d.variant_paths.len(), 1);
        assert!(d.required && !c.required);
        // A sweep that narrows its arms declares its own baseline, because an
        // inherited one naming an excluded arm is refused. See the test below.
        assert_eq!(d.normalise_baseline.as_deref(), Some("kernel"));
    }

    #[test]
    fn a_sweep_that_narrows_its_arms_may_not_inherit_a_baseline_it_excluded() {
        // The bench declares two arms and a baseline; the sweep keeps one arm
        // and inherits the baseline naming the other. At runtime that baseline
        // resolves to nothing and the report renders as though no baseline was
        // declared, which is the silence op settled as a refusal at load.
        let t = Tree::new("narrowed-baseline");
        t.write("bench.toml", EMPTY_ROOT);
        t.write(
            "warm/bench.toml",
            r#"
            title = "Warm container"
            workload = "realistic"
            arms = ["kernel", "native"]
            baseline = "native"

            [sweep.narrowed]
            points = [1]
            arms = ["kernel"]
        "#,
        );
        t.mkdir("warm/arms/kernel/src")
            .mkdir("warm/arms/native/src");
        let err = load(&t.root).unwrap_err().to_string();
        assert!(err.contains("baseline = \"native\""), "{err}");
        assert!(err.contains("not an arm it runs"), "{err}");
        assert!(
            err.contains("Arms: kernel"),
            "names what is available: {err}"
        );
    }

    #[test]
    fn naming_an_arm_that_does_not_exist_is_refused_listing_what_does() {
        let t = Tree::new("missing-arm");
        t.write("bench.toml", EMPTY_ROOT);
        t.write("hash/bench.toml", HASH_BENCH);
        t.mkdir("hash/arms/fnv/src");
        let err = load(&t.root).unwrap_err();
        let msg = format!("{err}");
        assert!(msg.contains("`xx`"), "{msg}");
        assert!(msg.contains("fnv"), "{msg}");
    }

    #[test]
    fn a_wrapper_bench_table_in_a_member_is_not_the_composed_form() {
        // the rejected wrapper spelling must not silently parse as a
        // bench of that name; it reads as the sections form and its
        // scalar values fail loudly as malformed sections
        let t = Tree::new("wrapper");
        t.write("bench.toml", EMPTY_ROOT);
        t.write(
            "hash/bench.toml",
            "[bench]\ntitle = \"Hash\"\narms = [\"fnv\"]\npoints = [64]\n",
        );
        let err = format!("{}", load(&t.root).unwrap_err());
        assert!(err.contains("hash/bench.toml"), "names the file: {err}");
        // Naming the file alone is satisfied by any parse error, including
        // an unrelated syntax slip. Pin the reason so the test fails when
        // the wrapper starts parsing rather than merely when something does.
        assert!(
            err.contains("expected struct BenchSection"),
            "names why the wrapper is not the composed form: {err}"
        );
    }

    #[test]
    fn arms_and_support_are_discovered_and_glob_match_holds_its_grammar() {
        let t = Tree::new("inventory");
        t.write("bench.toml", EMPTY_ROOT);
        t.write("hash/bench.toml", HASH_BENCH);
        t.mkdir("hash/arms/fnv/src").mkdir("hash/arms/xx/src");
        t.write("hash/arms/fnv/Cargo.toml", "[package]\nname='fnv'\n");
        t.mkdir("hash/support/hash-kit/src");
        t.mkdir("support/carrier/src");
        let tree = load(&t.root).unwrap();
        let arm_names: Vec<&str> = tree.arms.iter().map(|a| a.arm.as_str()).collect();
        assert_eq!(arm_names, vec!["fnv", "xx"]);
        assert!(tree.arms[0].has_manifest && !tree.arms[1].has_manifest);
        let support: Vec<(Option<&str>, &str)> = tree
            .support
            .iter()
            .map(|s| (s.bench.as_deref(), s.name.as_str()))
            .collect();
        assert_eq!(support, vec![(None, "carrier"), (Some("hash"), "hash-kit")]);

        // the glob grammar, at its edges
        assert!(glob_match("**", "a"));
        assert!(glob_match("**", "a/b/c"));
        assert!(glob_match("*", "a"));
        assert!(!glob_match("*", "a/b"));
        assert!(glob_match("a/*", "a/b"));
        assert!(!glob_match("a/*", "a/b/c"));
        assert!(glob_match("a/**", "a/b/c"));
        assert!(!glob_match("a/**", "b/c"));
        assert!(glob_match("a", "a"));
        assert!(!glob_match("a", "b"));
        // in-component wildcards, the shape cargo users write
        assert!(glob_match("bench-*", "bench-hash"));
        assert!(!glob_match("bench-*", "stranger"));
        assert!(
            !glob_match("bench-*", "bench-a/b"),
            "a component * never crosses /"
        );
        assert!(glob_match("*-probe", "disasm-probe"));
        assert!(glob_match("a*c", "abc"));
        assert!(!glob_match("a*c", "abd"));
    }
}

#[cfg(test)]
mod invariants {
    //! Invariants the design depends on that nothing else pins. Each
    //! was verified to go red under a mutation of the line it names.
    use super::tests::{EMPTY_ROOT, HASH_BENCH, Tree};
    use super::*;

    #[test]
    fn a_member_owns_its_interior_so_a_nested_bench_toml_is_not_a_second_member() {
        // The `continue` in `discover`. Without it the default `**`
        // turns a bench.toml nested inside a member into a member of
        // its own, which is the regression class that started this work.
        let t = Tree::new("owns-interior");
        t.write("bench.toml", EMPTY_ROOT);
        t.write("outer/bench.toml", HASH_BENCH);
        t.mkdir("outer/arms/fnv/src").mkdir("outer/arms/xx/src");
        t.write("outer/inner/bench.toml", HASH_BENCH);
        t.mkdir("outer/inner/arms/fnv/src")
            .mkdir("outer/inner/arms/xx/src");
        let tree = load(&t.root).unwrap();
        assert_eq!(
            tree.manifest.bench_names(),
            vec!["outer"],
            "the nested bench.toml belongs to `outer`, not to the benchspace"
        );
    }

    #[test]
    fn a_composed_member_inherits_every_knob_it_does_not_declare() {
        // The cross-knob isolation case, for the composed form. A matrix that
        // varies one knob at a time cannot find this: the member always
        // declares the knob being read, so a level that silently resets the
        // other four is invisible and the matrix passes on a broken tree.
        // Its sibling case for the sections form is
        // `a_sections_member_composes_with_prefixed_keys_and_its_own_timing`.
        let t = Tree::new("composed-cross-knob");
        t.write(
            "bench.toml",
            "[timing]\npasses = 8\nruns_per_pass = 2000\nbatch_size = 100\n\
             harness_runs = 1\ncooldowns_ms = [0]\n",
        );
        t.write(
            "m/bench.toml",
            "title = \"M\"\nworkload = \"realistic\"\narms = [\"fnv\"]\npoints = [1]\n\
             \n[timing]\npasses = 5\n",
        );
        t.mkdir("m/arms/fnv/src");
        let tree = load(&t.root).unwrap();
        let c = tree.manifest.for_size("m", 0, &t.root).unwrap();
        assert_eq!(c.passes, 5, "the declared knob wins");
        assert_eq!(
            c.runs_per_pass, 2000,
            "undeclared: root, not the framework default"
        );
        assert_eq!(
            c.batch_size, 100,
            "undeclared: root, not the framework default"
        );
        assert_eq!(
            c.harness_runs, 1,
            "undeclared: root, not the framework default"
        );
        assert_eq!(
            c.cooldowns_ms,
            vec![0],
            "undeclared: root, not the framework default"
        );
    }

    #[test]
    fn a_sweep_timing_override_wins_over_the_members_own() {
        // merge_timing's argument order at the composed-form call site.
        let t = Tree::new("sweep-over-member");
        t.write("bench.toml", "[timing]\npasses = 9\n");
        t.write(
            "m/bench.toml",
            "title = \"M\"\nworkload = \"realistic\"\narms = [\"fnv\"]\n\
             \n[timing]\npasses = 5\n\n[sweep.s]\npoints = [1]\n\n\
             [sweep.s.timing]\npasses = 2\n",
        );
        t.mkdir("m/arms/fnv/src");
        let tree = load(&t.root).unwrap();
        let cell = tree.manifest.for_size("m/s", 0, &t.root).unwrap();
        assert_eq!(cell.passes, 2, "the sweep's override outranks the member's");
    }

    #[test]
    fn seed_counts_compose_root_member_and_sweep_knob_by_knob() {
        let t = Tree::new("seed-counts");
        t.write(
            "bench.toml",
            "[timing]\nvalidation_seeds = 50\ndeterminism_check_seeds = 6\n",
        );
        t.write(
            "m/bench.toml",
            "title = \"M\"\nworkload = \"realistic\"\narms = [\"fnv\"]\n\
             \n[timing]\nvalidation_seeds = 20\n\n[sweep.s]\npoints = [1]\n\n\
             [sweep.s.timing]\ndeterminism_check_seeds = 2\n\n[sweep.u]\npoints = [1]\n",
        );
        t.mkdir("m/arms/fnv/src");
        let tree = load(&t.root).unwrap();
        let s = tree.manifest.for_size("m/s", 0, &t.root).unwrap().tuning;
        assert_eq!(
            s.validation_seeds, 20,
            "the member's, under a sweep that is silent on it"
        );
        assert_eq!(s.determinism_check_seeds, 2, "the sweep's own");
        let u = tree.manifest.for_size("m/u", 0, &t.root).unwrap().tuning;
        assert_eq!(u.validation_seeds, 20, "the member's");
        assert_eq!(u.determinism_check_seeds, 6, "undeclared below: the root's");
    }

    #[test]
    fn a_sweep_seed_count_wins_over_the_members_for_the_same_key() {
        // merge_timing's argument order, for the two seed keys: the member and
        // the sweep both declare each, so swapping the order moves both reads.
        let t = Tree::new("seed-counts-same-key");
        t.write("bench.toml", "[timing]\nvalidation_seeds = 90\n");
        t.write(
            "m/bench.toml",
            "title = \"M\"\nworkload = \"realistic\"\narms = [\"fnv\"]\n\
             \n[timing]\nvalidation_seeds = 20\ndeterminism_check_seeds = 5\n\n\
             [sweep.s]\npoints = [1]\n\n\
             [sweep.s.timing]\nvalidation_seeds = 3\ndeterminism_check_seeds = 2\n",
        );
        t.mkdir("m/arms/fnv/src");
        let tree = load(&t.root).unwrap();
        let s = tree.manifest.for_size("m/s", 0, &t.root).unwrap().tuning;
        assert_eq!(s.validation_seeds, 3, "the sweep's, over the member's 20");
        assert_eq!(
            s.determinism_check_seeds, 2,
            "the sweep's, over the member's 5"
        );
    }

    /// The levels a tree sets `cooldowns_ms` at that the flat manifest has not: a
    /// bench of the nested form, a sections-form member and a sweep. Each refuses
    /// a value listed twice when the tree is read, naming the key, and the same
    /// tree with the repeat taken out loads.
    ///
    /// Mutation that fails it: the refusal removed from the override a nested
    /// bench, a sections-form member or a sweep is read through.
    #[test]
    fn a_repeated_cooldown_is_refused_at_every_level() {
        const NESTED: &str = "title = \"M\"\nworkload = \"realistic\"\narms = [\"fnv\"]\n\
                              points = [1]\n\n[timing]\ncooldowns_ms = COOLDOWNS\n";
        const SWEEP: &str = "title = \"M\"\nworkload = \"realistic\"\narms = [\"fnv\"]\n\n\
                             [sweep.s]\npoints = [1]\n\n[sweep.s.timing]\ncooldowns_ms = COOLDOWNS\n";
        const SECTIONS: &str = "[timing]\ncooldowns_ms = COOLDOWNS\n\n[bench.x]\ntitle = \"X\"\n\
                                workload = \"rsb\"\nvariants = [\"v0\"]\nsizes = [16]\n";
        const ROOT: &str = "[timing]\ncooldowns_ms = COOLDOWNS\n";
        for (level, member_file, repeated, distinct) in [
            ("a nested bench", NESTED, "[0, 0]", "[0, 1]"),
            ("a sweep", SWEEP, "[7, 8, 7]", "[7, 8]"),
            ("a sections-form member", SECTIONS, "[3, 3]", "[3, 4]"),
        ] {
            for (cooldowns, loads) in [(repeated, false), (distinct, true)] {
                let t = Tree::new("repeated-cooldown");
                t.write("bench.toml", EMPTY_ROOT);
                t.write("m/bench.toml", &member_file.replace("COOLDOWNS", cooldowns));
                t.mkdir("m/arms/fnv/src");
                let got = load(&t.root);
                if loads {
                    assert!(got.is_ok(), "{level}: {cooldowns} loads: {:?}", got.err());
                } else {
                    let err = got
                        .err()
                        .unwrap_or_else(|| panic!("{level}: {cooldowns} must be refused"));
                    assert!(err.to_string().contains("cooldowns_ms"), "{level}: {err}");
                }
            }
        }
        // The root file of a tree is the same section the flat manifest reads.
        let t = Tree::new("repeated-cooldown-root");
        t.write("bench.toml", &ROOT.replace("COOLDOWNS", "[1, 1]"));
        t.write("m/bench.toml", HASH_BENCH);
        t.mkdir("m/arms/fnv/src").mkdir("m/arms/xx/src");
        let err = load(&t.root).expect_err("the root's repeat is refused");
        assert!(err.to_string().contains("cooldowns_ms"), "{err}");
    }

    /// `quiet` is read at every level `timing` is, and the levels merge key by
    /// key: the root, a nested bench's own file, a sections-form member's own
    /// table and its sections, and a sweep, each naming a key the others leave
    /// out so a level that reads none, or resets the rest, gives another cell.
    ///
    /// Mutation that fails it: a level whose `quiet` is not read, or read in the
    /// wrong order of precedence (a sweep under the member, the member under the
    /// root).
    #[test]
    fn the_quiet_keys_are_read_at_every_level() {
        let t = Tree::new("quiet-levels");
        t.write(
            "bench.toml",
            "[timing]\npasses = 4\n\n[quiet]\ncpu_pressure_max = 50.0\nprocesses_max = 9\n\
             processes = [\"root\"]\n",
        );
        // Nested: the member's own table and a sweep over it.
        t.write(
            "n/bench.toml",
            "title = \"N\"\nworkload = \"realistic\"\narms = [\"fnv\"]\n\n\
             [quiet]\nprocesses_max = 5\n\n[sweep.plain]\npoints = [1]\n\n\
             [sweep.loud]\npoints = [1]\n\n[sweep.loud.quiet]\ncpu_pressure_max = 1.0\n\
             processes = [\"sweep\"]\n",
        );
        t.mkdir("n/arms/fnv/src");
        // Sections form: the member's own [quiet], and one section's quiet over it.
        t.write(
            "s/bench.toml",
            "[quiet]\nprocesses_max = 3\n\n\
             [bench.one]\ntitle = \"One\"\nworkload = \"rsb\"\nvariants = [\"v0\"]\nsizes = [16]\n\n\
             [bench.two]\ntitle = \"Two\"\nworkload = \"rsb\"\nvariants = [\"v0\"]\nsizes = [16]\n\n\
             [bench.two.quiet]\nprocesses_max = 4\ncpu_pressure_max = 2.0\n",
        );
        let tree = load(&t.root).unwrap();
        let q = |key: &str| tree.manifest.for_size(key, 0, &t.root).unwrap().quiet;
        let got = |key: &str| {
            let q = q(key);
            (q.cpu_pressure_max, q.processes_max, q.processes.join(","))
        };
        // A nested bench: the member over the root, key by key.
        assert_eq!(
            got("n/plain"),
            (Some(50.0), Some(5), "root".to_string()),
            "the member's own"
        );
        // A sweep over the member over the root.
        assert_eq!(
            got("n/loud"),
            (Some(1.0), Some(5), "sweep".to_string()),
            "the sweep's"
        );
        // A sections-form member: its own [quiet] over the root's for its sections.
        assert_eq!(
            got("s/one"),
            (Some(50.0), Some(3), "root".to_string()),
            "the member's table"
        );
        // And a section over that.
        assert_eq!(
            got("s/two"),
            (Some(2.0), Some(4), "root".to_string()),
            "the section's"
        );
    }

    /// A tree whose root names no `[quiet]` and whose members name none declares
    /// no bound, and its list is the default; the refusals of an unknown key and
    /// a negative bound reach the member levels as the root's.
    ///
    /// Mutation that fails it: a bound shipped for a tree that declares none, or a
    /// member level that is read without its refusals.
    #[test]
    fn a_tree_that_declares_no_quiet_declares_no_bound_and_the_levels_refuse_alike() {
        let t = Tree::new("quiet-none");
        t.write("bench.toml", EMPTY_ROOT);
        t.write("m/bench.toml", HASH_BENCH);
        t.mkdir("m/arms/fnv/src").mkdir("m/arms/xx/src");
        let tree = load(&t.root).unwrap();
        let q = tree.manifest.for_size("m", 0, &t.root).unwrap().quiet;
        assert_eq!((q.cpu_pressure_max, q.processes_max), (None, None));
        assert_eq!(q.processes, ["cargo", "rustc"]);

        for (level, file, text) in [
            (
                "a nested bench",
                "m/bench.toml",
                format!("{HASH_BENCH}\n[quiet]\nBAD\n"),
            ),
            (
                "a sweep",
                "m/bench.toml",
                "title = \"M\"\nworkload = \"realistic\"\narms = [\"fnv\"]\n\n[sweep.s]\n\
                 points = [1]\n\n[sweep.s.quiet]\nBAD\n"
                    .to_string(),
            ),
            (
                "a sections-form member",
                "m/bench.toml",
                "[quiet]\nBAD\n\n[bench.x]\ntitle = \"X\"\nworkload = \"rsb\"\n\
                 variants = [\"v0\"]\nsizes = [16]\n"
                    .to_string(),
            ),
        ] {
            for bad in ["nope = 1", "cpu_pressure_max = -2.0"] {
                let t = Tree::new("quiet-refused");
                t.write("bench.toml", EMPTY_ROOT);
                t.write(file, &text.replace("BAD", bad));
                t.mkdir("m/arms/fnv/src").mkdir("m/arms/xx/src");
                let err = load(&t.root)
                    .err()
                    .unwrap_or_else(|| panic!("{level}: `{bad}` must be refused"));
                assert!(err.to_string().contains("m/bench.toml"), "{level}: {err}");
            }
        }
    }

    #[test]
    fn exclude_applies_to_a_literal_member_by_refusing_the_contradiction() {
        let t = Tree::new("exclude-literal");
        t.write(
            "bench.toml",
            "[benchspace]\nmembers = [\"m\"]\nexclude = [\"m\"]\n",
        );
        t.write("m/bench.toml", HASH_BENCH);
        t.mkdir("m/arms/fnv/src").mkdir("m/arms/xx/src");
        let err = load(&t.root).unwrap_err().to_string();
        assert!(
            err.contains("lists member `m` and also excludes it"),
            "{err}"
        );
    }

    #[test]
    fn the_walk_skips_target_and_dot_directories() {
        let t = Tree::new("walk-skips");
        t.write("bench.toml", EMPTY_ROOT);
        t.write("real/bench.toml", HASH_BENCH);
        t.mkdir("real/arms/fnv/src").mkdir("real/arms/xx/src");
        t.write("target/stale/bench.toml", HASH_BENCH);
        t.write(".hidden/bench.toml", HASH_BENCH);
        let tree = load(&t.root).unwrap();
        assert_eq!(
            tree.manifest.bench_names(),
            vec!["real"],
            "build output and dot trees are not benchspace members"
        );
    }

    #[test]
    fn a_literal_member_may_not_leave_the_benches_tree() {
        let t = Tree::new("escape");
        t.write("bench.toml", "[benchspace]\nmembers = [\"../outside\"]\n");
        let err = load(&t.root).unwrap_err().to_string();
        assert!(err.contains("leaves the benches tree"), "{err}");
    }

    #[test]
    fn a_tree_resolving_to_zero_benches_is_an_error() {
        let t = Tree::new("empty");
        t.write("bench.toml", "[benchspace]\nmembers = [\"nothing-*\"]\n");
        let err = load(&t.root).unwrap_err().to_string();
        assert!(err.contains("resolves to zero benches"), "{err}");
    }

    #[test]
    fn a_collision_between_two_members_names_both_members() {
        // Not "the root bench.toml", which is what a hardcoded message
        // reported for a root section that does not exist.
        let t = Tree::new("member-collision");
        t.write("bench.toml", "[benchspace]\nmembers = [\"a\", \"a/b\"]\n");
        t.write(
            "a/bench.toml",
            "title = \"A\"\nworkload = \"realistic\"\narms = [\"fnv\"]\n\
             \n[sweep.b]\npoints = [1]\n",
        );
        t.mkdir("a/arms/fnv/src");
        t.write(
            "a/b/bench.toml",
            "title = \"B\"\nworkload = \"realistic\"\narms = [\"fnv\"]\npoints = [1]\n",
        );
        t.mkdir("a/b/arms/fnv/src");
        let err = load(&t.root).unwrap_err().to_string();
        assert!(err.contains("member directory `a/`"), "{err}");
        assert!(
            !err.contains("root bench.toml"),
            "neither side is a root section: {err}"
        );
    }
}
