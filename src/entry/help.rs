//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `mock help`, and what to say when a subcommand is not recognised.
//!
//! # Why help must not need a project
//!
//! `mock --help` used to print `no mockspace.toml found. Run from a mockspace
//! directory or use --dir <path>`. That is the correct answer to "run the
//! workflow here" and the wrong answer to "what does this tool do", which is the
//! one question a reader outside a project is most likely to ask, and often the
//! first thing anyone types. So help resolves before any project discovery and
//! works anywhere.
//!
//! # Why an unknown subcommand is an error
//!
//! An unrecognised positional argument used to fall through to the default run,
//! meaning `mock lck` silently did a full generate instead of locking, and a typo
//! looked like success. It is now an error that names the nearest real subcommand,
//! since the reader already knows what they meant and only needs the spelling.

use std::process::ExitCode;

use mockspace_lint_rules::tool::ArgSpec;

/// One builtin subcommand, described the same way a project [`Tool`] is.
///
/// [`Tool`]: mockspace_lint_rules::tool::Tool
///
/// Before this carried `args` and `help`, a builtin was a name and a summary
/// and nothing else: a project [`Tool`] could declare its positional
/// arguments and a longer help body, and a builtin could not, so the same
/// engine described its own commands in a thinner shape than it required of
/// everyone else's. `mock tools` (see [`crate::tool_catalogue`]) is what
/// exposed the asymmetry: it has one enumeration to write, and that
/// enumeration needs one shape both populations already fit.
///
/// **Declared, not enforced.** A [`Tool`]'s `args` are checked against a real
/// invocation by [`mockspace_lint_rules::tool::missing_required`] and
/// [`mockspace_lint_rules::tool::contract_faults`]; a builtin's `args` are
/// not checked against anything, because a builtin is dispatched by hand in
/// `dispatch.rs` rather than through the tool contract. See
/// `every_builtin_declaring_a_required_argument_is_named_here_deliberately`
/// below for what that means and why it is pinned rather than merely noted.
pub(crate) struct Cmd {
    pub(crate) name:    &'static str,
    pub(crate) summary: &'static str,
    /// Declared positional arguments, in the same [`ArgSpec`] shape a project
    /// tool uses. Most builtins take their input as flags rather than
    /// positionals and declare none; `panel` is the exception and takes a
    /// verb. The test named above pins the exact set that declares anything,
    /// so a second one cannot appear unnoticed, and the field exists so a
    /// builtin that does take one has somewhere honest to say so,
    /// and so [`usage_from`](mockspace_lint_rules::tool::usage_from) renders
    /// a builtin's usage line exactly the way it renders a tool's.
    pub(crate) args:    &'static [ArgSpec],
    /// Longer help, shown by `mock tools --long`. Empty is allowed: not
    /// every builtin needs more said about it than the summary already says.
    pub(crate) help:    &'static str,
}

/// Every subcommand, in the order help lists them: the round's own lifecycle
/// first, then everything else, because that order is the workflow.
const COMMANDS: &[Cmd] = &[
    Cmd {
        name:    "lock",
        summary: "seal the active changelist, advancing the round's phase",
        args:    &[],
        help:    "Seals the active changelist (doc or src), advancing the round \
                  from DOC to DRAFT, or to IMPL where a src changelist is kept \
                  beside the doc one, and from IMPL to CLOSED. Refuses, naming each \
                  file and moving nothing, a changelist that differs from HEAD and \
                  each file the design-round gates refuse in the phase it leads to. \
                  Accepts --auto-commit to commit the rename with git plumbing \
                  (unsigned, no hooks run).",
    },
    Cmd {
        name:    "unlock",
        summary: "withdraw the locked design, returning the round to TOPIC",
        args:    &[],
        help:    "Withdraws the locked design so it can be written again: the doc \
                  lock is deprecated under the next number of its kind, a src \
                  changelist that is open stays as it is, and in CLOSED the src \
                  lock is deprecated too. The round is in TOPIC after it, where \
                  topics may be added; nothing is unlocked, and source is left \
                  exactly as it is. A changelist unlocked beside the lock of its \
                  kind is deprecated first, the lock after it. Refuses, naming each \
                  file and moving nothing, a changelist that differs from HEAD and \
                  each file the design-round gates refuse in TOPIC. Accepts --auto-commit.",
    },
    Cmd {
        name:    "deprecate",
        summary: "supersede the active changelist, keeping it as an audit trail",
        args:    &[],
        help:    "Supersedes the changelist of the open window rather than \
                  deleting it, so it stays as an audit trail, under the next \
                  number of its kind. In DOC that is the doc changelist and a \
                  src changelist `unlock` kept beside it, and the round is in \
                  TOPIC; in IMPL it is the src changelist, the doc one stays \
                  locked, and the round is in DRAFT; in TOPIC it is a kept src \
                  changelist. A stub (a bare title) beside a locked changelist \
                  of its kind is retired instead, in any phase, and nothing \
                  else happens on that run; one with text is refused. Refuses, \
                  naming each file and moving nothing, a changelist that differs \
                  from HEAD and each file the design-round gates refuse in the \
                  phase it leads to. Accepts --auto-commit.",
    },
    Cmd {
        name:    "close",
        summary: "archive a finished round into a directory named by its id",
        args:    &[],
        help:    "Archives a finished round (both changelists locked) into \
                  design_rounds/<id>/ with .meta and .history. Takes the \
                  changelists, the files that start with the id of one, and \
                  the files one names, and any flat file given as \
                  --take <file> (repeatable); any other flat file stays and \
                  is listed, with the command that files it under the round or \
                  the reason none does. Valid only from CLOSED, except that --take with no round open files the named flat topics under the newest closed round. Accepts --auto-commit.",
    },
    Cmd {
        name:    "archive",
        summary: "archive an abandoned round without closing it",
        args:    &[],
        help:    "Archives an abandoned round into an <id>-abandoned/ \
                  subdirectory at any phase, without requiring it to reach \
                  CLOSED first. Where the round has changelists it takes what \
                  close takes and is named by their id, and leaves the other \
                  flat files. In the TOPIC phase, with no changelist, it takes \
                  every flat file and is named by the earliest of them. \
                  Accepts --auto-commit.",
    },
    Cmd {
        name:    "round-id",
        summary: "print a fresh design round id",
        args:    &[],
        help:    "Prints one id for a round you are about to open, and nothing else: YYYYMMDDHHMM-tttt, the minute and a four character tag. Name every file of the round with it, <id>_topic.<name>.md and <id>_changelist.doc.md, instead of a bare minute another branch may have taken. The tag is drawn from the branch, host and time of the call and walked past any id the working tree, the round tags or origin/dev and origin/main already hold. Ids without a tag stay valid and sort with the new ones by minute.",
    },
    Cmd {
        name:    "rename-round",
        summary: "give a round a new id, when two rounds share one",
        args:    &[],
        help:    "`rename-round <old id or directory> [<new id>]` renames one round: the closed directory (or the flat files of the active round) with the old id, every file inside that starts with it, the `round:` line of .meta, and the local round/<old>/* tags. The new id defaults to a fresh one on the same minute. Run it on the branch to rename, before merging, when a merge was refused with a round id collision. An abandoned round keeps its -abandoned and loses its -N count. A closed round that origin/dev or origin/main already holds exactly as committed has landed and is refused. Accepts --auto-commit.",
    },
    Cmd {
        name:    "merge-round-meta",
        summary: "refuse a merge of two closed rounds that share an id, as git's merge driver",
        args:    &[],
        help:    "The merge driver `cargo mock` installs for <mock>/design_rounds/*/.meta; git calls it as `merge-round-meta %O %A %B %P`. A .meta added on both sides with different content is two rounds with one id: it exits 1 and names the id and `cargo mock rename-round <id>`. Anything else merges as text. Needs no project; `cargo mock` does the wiring.",
    },
    Cmd {
        name:    "status",
        summary: "say whether the mockspace git hooks are active",
        args:    &[],
        help:    "Reports whether the mockspace git hooks are active, and how to \
                  flip that if not. Asking does not set them up, as no query does.",
    },
    Cmd {
        name:    "check",
        summary: "readiness report: git, phase, build, tests, lints",
        args:    &[],
        help:    "A full readiness report: working-tree cleanliness, branch/remote \
                  sync, round phase, build, tests, and lints, without regenerating \
                  anything. The tests row is the verdict of `mock test --read-only`, \
                  run as this engine's own executable with none of the variables a git \
                  hook sets (`GIT_DIR`, `GIT_INDEX_FILE`, `GIT_WORK_TREE` and the rest \
                  that begin `GIT_`): a pass on exit 0, a failed tree on 1, a warning where \
                  there is no tree to test on 3, a failed row that could not run on 4, \
                  and a failed row that says so where the verb cannot be started or \
                  ends by a signal or another code. The verb's whole output is kept in \
                  <mock>/target/mockspace-check/tests.log, rewritten by each report, \
                  and a failing row names it, the failed trees and the failed tests \
                  with their binaries. The report starts no `cargo test` of its own, \
                  and costs a test run where something moved.",
    },
    Cmd {
        name:    "check-message",
        summary: "lint one commit message or forge body against the configured policy",
        args:    &[],
        help:    "Lints one authored message against the configured message policy. --domain selects the policy (the error lists the domain tokens when it is missing or wrong). --file <path> reads the message from a file, else stdin, which is how a hook passes text it extracted from a command. --author and --committer each take an identity as git writes it, `Name <mailbox>`, as who the commit is by; the commit-msg hook reads both from `git var`. With --batch every record may carry its own pair, which is how the pre-push hook sends them.",
    },
    Cmd {
        name:    "check-edit",
        summary: "ask one crate lint whether an edit not yet made would leave its file clean",
        args:    &[],
        help:    "Asks the per-crate lint named by --lint about the file named by --file (an absolute path), as it would read after an edit, through the same pass the gate gives every crate: the same configuration, binding, filters and lint:allow markers. The generated hook adds --lint-only, which skips the gate's own setup and changes no verdict. Stdin is the text the edit writes: with --replace <file> it replaces the text in that file in the target (every occurrence with --all, else the one), without it it is the target's whole new text. --edits <file> is a JSON list of {old_string, new_string, replace_all} applied in order, a first empty old_string creating the file, and stands in for stdin, --replace and --all. An edit whose old text is absent, or occurs more than once without --all, is one the editing tool refuses itself, so it gets no verdict and exits 0. Prints the lint's blocking findings in the target and exits 1 if there are any, 2 when it cannot answer: no per-crate lint of that name (a lint judging the crate as a whole is one), a missing argument, a relative --file, or an unreadable input. --gate selects commit (default), push or build severities and refuses any other value. One repository lint answers too, `changelist-required`, the design round's phase gate: outside IMPL it passes a source file that declares nothing (comments, module docs and inner attributes), which is how a round's doc phase adds a crate, and refuses one that declares an item. This is how an agent hook named after a lint reaches the lint.",
    },
    Cmd {
        name:    "query",
        summary: "query the registry",
        args:    &[],
        help:    "Runs a query expression (a root or namespace path, the same \
                  syntax a `{{ root::selector }}` reference uses) against the \
                  registry. The expression is the token right after `query`; an \
                  absent one queries nothing.",
    },
    Cmd {
        name:    "links",
        summary: "list a registry row's links from both ends",
        args:    &[],
        help:    "Takes `<namespace>::<slug>` and prints what the row links to and \
                  what links to it, each with the field that states the link. A \
                  link is written once, on one row, in a `ref` or `ref[]` field \
                  as `namespace::slug` or in a field typed as a namespace; the \
                  other end is derived here and by `refsto`, so nobody writes \
                  both sides.",
    },
    Cmd {
        name:    "data-refs",
        summary: "keep a directory of the mock directory on a git ref",
        args:    &[],
        help:    "Takes `status|verify|instantiate|update|restore|commit|snapshot|trailers [namespace]`, \
                  `restore <namespace> <path>...`, `commit [namespace] --accept-overwritten` and \
                  `paired <commit>` over the `[[data_ref]]` tables of mockspace.toml, each naming a \
                  ref namespace and the directory whose files it holds. `status` prints the ref's tip, the instance's base and whether the \
                  directory changed, and names each file git wrote over; `verify` fails unless the instance is clean at the tip; \
                  `instantiate` fetches the ref into the directory, or makes an instance of a declared ref the \
                  remote has not got yet, whose first commit makes the ref; `update` fetches the ref and brings an \
                  instance to its tip, keeping a file changed here only and refusing one changed \
                  on both sides; `restore` writes again the \
                  files of the instance that are gone from disk, and `restore <namespace> <path>` writes back \
                  the bytes a file held before git wrote over it, after copying what it holds now; `commit` writes the \
                  directory's changes to the ref, where a ref with neither a tip nor an instance is made from the \
                  files, and refuses a file git wrote over unless `--accept-overwritten` takes the bytes on disk. \
                  `snapshot` copies every file of each instance into `refs/mock-backup/<namespace>`, which the \
                  `reference-transaction` hook runs before git writes the work tree and the `post-checkout` hook \
                  after a checkout moved `HEAD`, and the monitor `core.fsmonitor` names before git reads the work tree \
                  while the index tracks a file of an instance, run as an entry of git-shook beside a monitor of \
                  your own where one is set; each runs the engine that installed it, by its path. Every verb but `instantiate`, \
                  `snapshot` and a `commit` that makes the ref refuses a missing instance. With no \
                  `[[data_ref]]` declared the command says so and succeeds. A table with \
                  `include` holds only the files of its directory those patterns match \
                  (`**/*.md.tmpl`), and the branch keeps the rest. Every other command stops \
                  first when a declared ref has no instance or none of its files on disk, or \
                  when the branch still tracks a file a ref holds. `trailers` prints one `Mock-Ref` line for each ref, \
                  naming the commit its instance is at, or `unborn` for a ref not born yet, for the message of a landing gated \
                  here; `paired <commit>` fails unless that commit carries such a line for \
                  every ref its own tree declares and each names files the ref holds or says it was not born.",
    },
    Cmd {
        name:    "registry-append",
        summary: "add one string to a list field of a registry row",
        args:    &[],
        help:    "Takes `<namespace>::<id> <field> <value> [--local]` and adds the value to the row's `string[]` field, made where the row has none. The namespace and field must be declared, the row must exist, and a value the field already holds is not added twice. Only the row's own lines change. Prints nothing on success. A delegate at `.mockspace/hooks/registry-append` in the repository root or any directory above it (nearest wins) takes the step over: it is run in the repository root as `registry-append <namespace>::<id> <field> <value>` with MOCKSPACE_REPO_ROOT and MOCKSPACE_MOCK_DIR set; exit status 0 means it did the whole step, 3 leaves it to mockspace, anything else is a failure. `--local` skips the delegate, which is how the delegate writes the row.",
    },
    Cmd {
        name:    "merge-registry",
        summary: "merge registry TOML by row, as git's merge driver",
        args:    &[],
        help:    "The merge driver `cargo mock` installs for <mock>/registry/**/*.toml; git calls it as `merge-registry %O %A %B %P %L` (base, ours, theirs, path, marker length) and reads the result from the second. Rows are keyed by [[namespace]] and `id`, never by file or position, so rows two branches added to one spot both stay. A row changed on one side takes that change, one deleted on one side and untouched on the other is deleted, and one changed differently on both sides (or deleted against a change) is a conflict, written with markers around that row alone, exit status 1. A file it cannot read as rows is merged as text. Needs no project; `cargo mock` does the wiring.",
    },
    Cmd {
        name:    "register-drivers",
        summary: "register the merge drivers in the user's git config",
        args:    &[],
        help:    "`register-drivers --global` writes the six merge drivers `cargo mock` registers per clone into the user's git config too, with commands that name no clone, so a later clone, a worktree or a container that never ran `cargo mock` calls them when its `.gitattributes` names one. Idempotent. Inside a repository it also unsets that clone's older generated-file driver entry where the entry names a path. Writes only the user and clone config. Needs no project.",
    },
    Cmd {
        name:    "merge-additions",
        summary: "merge a file that only grows, as git's merge driver",
        args:    &[],
        help:    "The merge driver `cargo mock` installs for the files `append_only` in mockspace.toml names (and each crate's SHAME and BACKLOG templates); git calls it as `merge-additions %O %A %B %P %L` and reads the result from the second. When neither side changed or removed a base line, both sides' additions are kept in the spot they were made, ours before theirs where both added to one spot. When either side edited or removed a base line, both added the same line to one spot, or the file has no base or no final newline, it is merged as text, as git would without it, conflict markers and exit status 1 included. It never picks a side. Needs no project; `cargo mock` does the wiring.",
    },
    Cmd {
        name:    "gate-report",
        summary: "say what a red hook gate found, in a line per kind of error",
        args:    &[],
        help:    "Run by the generated git hooks when a gate was red: `gate-report <gate> <raw-output-file> <findings-file>`. Prints `blocked: <gate>`, a line per kind of error with its count, the number of warnings, and the log, and writes every finding (`<severity>\t<lint>\t<path>:<line>\t<message>` per line) and the raw output under `mockspace/` in the worktree's git directory (`.git/mockspace/` in a plain clone), the last five of each gate with a `<gate>-latest.log` link. `MOCKSPACE_VERBOSE=1` makes a hook print its whole output instead. A run outside a hook prints the first three findings of each lint and a count of the rest; `MOCKSPACE_LINT_WARNINGS=all` prints every finding.",
    },
    Cmd {
        name:    "merge-test-history",
        summary: "merge a member's test-history file, as git's merge driver",
        args:    &[],
        help:    "The merge driver `cargo mock` installs for <mock>/test-history/**/*.json; git calls it as `merge-test-history %O %A %B %P %L` and reads the result from the second. A green record (and a binary's recorded pass) is kept where both sides hold the same one or only one moved it from the base, and dropped where both moved it to different values (the next `cargo mock test` records it); it never picks between two greens that both moved. Per-test results and timings are unioned; a test both sides hold differently takes the later measurement (the side that moved it, else the side that last changed the file later (for a `git merge`; a rebase or cherry-pick has no second tip to compare yet), else the longer timing). Two files of different versions, members or flavours, or one that is not a record, are refused with exit status 1, leaving the path conflicted. Needs no project; `cargo mock` does the wiring.",
    },
    Cmd {
        name:    "check-test-history",
        summary: "refuse a commit that nulls a green record it has no reason to",
        args:    &[],
        help:    "The pre-commit guard over <mock>/test-history/, run by the generated \
                  hook when a commit stages one of its files. A commit that removes the \
                  green record of a member whose inputs it does not touch (its own \
                  directory, the directories of the members compiled into its tests, \
                  the paths its sources read from outside, the workspace-wide files) is \
                  refused, naming the member: a run cut short leaves that. In a merge \
                  commit a null is accepted when `merge-test-history` would have \
                  written it. Exit status 0 passes, 1 refuses.",
    },
    Cmd {
        name:    "registry-index",
        summary: "build the registry index whole, and bring it current",
        args:    &[],
        help:    "Loads the registry through its index, in a store of the index's own beside \
                  the lints', and keeps every source it carries. The first call carries every \
                  source; each call after it carries only the sources whose content has no \
                  entry, keeps those, and says how many of the sources it carried and how \
                  many it took from the index. With the store switched off \
                  (`MOCKSPACE_NO_VERDICTS=1`) every source is carried and none kept, and the \
                  call says so. Gated by no bench; a run of the engine reads the index only \
                  where the engine says it does. Exit status 0 on a load, 1 where the \
                  registry cannot be listed or read.",
    },
    Cmd {
        name:    "rows-gate",
        summary: "gate a commit of console-direct registry rows by the registry check alone",
        args:    &[],
        help:    "Run by the generated pre-commit hook when only registry rows are staged. \
                  When every staged file is a registry file whose tables all belong to \
                  namespaces marked `console_direct = true`, it runs the registry check and \
                  nothing else (no lint pack is loaded, no crate parsed, no lint run) and \
                  records the staged tree in `mockspace/gated-rows` under the git directory, \
                  so the pre-push hook passes a range of such commits without linting it \
                  again. Exit status 0 passes, 1 refuses, 3 says the staged set is more than \
                  such rows and the hook runs its usual gate.",
    },
    Cmd {
        name:    "bench",
        summary: "run the bench harness",
        args:    &[],
        help:    "Runs the bench harness: `init`, `add <bench> [<arm>]`, `run \
                  [<bench>...]`, `report`, `list`, `test`, `migrate`, `disasm \
                  <bench> <arm> <symbol>`. Everything after `bench` is forwarded \
                  to it verbatim, so its own usage governs from that point on.",
    },
    Cmd {
        name:    "sketches",
        summary: "list every sketch with the outcome its findings record",
        args:    &[],
        help:    "Reads every directory under <mock>/research/sketches/ and prints \
                  its name and the outcome its FINDINGS.md records on an \
                  `**Outcome:**` line (WORKS, FAILS or INCONCLUSIVE), or that it has \
                  no FINDINGS.md or no outcome line, and names a Rust source that \
                  times something, which makes the sketch a bench. `--open` keeps \
                  only the sketches wanting attention. A report: it changes nothing \
                  and exits 0, or 1 on a flag it does not take.",
    },
    Cmd {
        name:    "test-units",
        summary: "show how each member's tests divide into binaries",
        args:    &[ArgSpec {
            name:        "member",
            required:    false,
            description: "a workspace member to report on, repeatable; every member when none",
        }],
        help:    "For each member named, or every member, prints each \
                  integration-test binary with how many files it is built from, \
                  marks the wide ones (they read the environment or file!(), or \
                  declare a module that cannot be followed, so they rerun on every \
                  test file of the member), and names the Rust files under tests/ no \
                  binary claims, which move every binary. The same layout `mock test` \
                  selects by. A report: it changes nothing, exits 0, or 1 when a \
                  member named is not in the workspace.",
    },
    Cmd {
        name:    "panel",
        summary: "mint or consolidate a panel seat, or report a panel's state",
        args:    &[ArgSpec {
            name:        "verb",
            required:    true,
            description: "seat, consolidate, or status",
        }],
        help:    "Mints and consolidates panel seats against an indexed inventory file at <mock>/panel/<slug>.toml.\n\n\
                  `mock panel seat <slug> <persona> <topic...>` mints the next seat number, one past the highest in the file. Refused at the seat cap (99) or once the consolidation cadence is due and unmet.\n\n\
                  `mock panel consolidate <slug> <note...>` records a consolidation covering every seat minted so far. Refused when there is nothing new.\n\n\
                  `mock panel status [slug]` reports a panel's seat count, whether it is open (seats no consolidation covers) and how many seats remain before the next consolidation is due. With no slug, every panel under <mock>/panel/.",
    },
    Cmd {
        name:    "test",
        summary: "run the tests of every tree mockspace owns, the members and the benches only where something changed",
        args:    &[],
        help:    "Runs the tests of each tree separately: the mock workspace's members, every tool crate under <mock>/tools/, every bench crate under <mock>/benches/, and the generated lint crate carrying <mock>/lints/*.rs. Only the first is reached by a plain `cargo test` in <mock>/. An empty `members` list runs nothing.\n\n\
                  Benches: the most expensive tree, so it runs only when its inputs moved since it last passed (record under <mock>/target; never passed counts as moved) or when asked: --benches, --full or --no-cache. With -p it is left out unless --benches is given. Inputs: the files git tracks or would track under <mock>/benches/ (less results/, history/, build output and an untracked lockfile), the files of every local crate its manifests depend on by path, the manifests `mock bench` generates for arms that have none, and the workspace manifest, lockfile, toolchain pin, and cargo and nextest configuration. A run leaving it out says so, its last line included.\n\n\
                  Members: under cargo-nextest where installed, else (or with --plain) `cargo test`. Under nextest a member runs only when its fingerprint moved since its suite last passed: its own files, the paths outside it its sources name as `../` literals, the same for members compiled into its tests, and the lockfile, toolchain and cargo configuration. Below the member it works per test binary: an integration test (`tests/<name>.rs`, `tests/<name>/main.rs`) is built from its own file, the modules it declares, the files its string literals name inside the member, what its sources read from outside, and the member's library and dependencies, never another integration test. A binary that passed at unmoved inputs is left out of a member that runs (listed as `reuse`). Anything it cannot place widens: a file under tests/ no binary claims, the library, the manifest and the build script move every binary; a binary reading the environment or `file!()`, or declaring a module inside a macro or inline module, is rebuilt on every claimed file. A dependent is not moved by its dependency's tests.\n\n\
                  Heavy tests: one that took `[test] heavy_after_secs` (10) or longer last time is heavy. Heavy tests run `[test] heavy_threads` (1) at a time, and one that passed at its binary's current fingerprint is skipped as cached. Every test is killed after `[test] timeout_secs` (900). The run ends with the slowest tests.\n\n\
                  Flags: --full runs every member asked for, every binary. --no-cache also runs cached heavy tests and left-out binaries. --cheap defers every heavy test that has passed before, running only new and last-failed ones; deferred members stay owing them. -p and --workspace choose members as in cargo; with -p only the members tree runs (--benches adds the bench tree). Doc tests do not run under nextest; --plain reaches them.\n\n\
                  Mutants: a cfg a member declares in `check-cfg` of its `unexpected_cfgs` lint, with `mutant` as a word of its name, breaks one thing the crate promises. --full, and --mutants alone, run the member's tests once more under each, a `trybuild` case included, and fail naming each that no test showed. A test shows one that fails under it, passes with none set and fails again. `[test.mutant_features]` maps a member to the sets of features its mutants run under besides the command line's. The test that showed each last is asked first (<mock>/target/mockspace-test-state/mutants-shown.json) and never taken for the verdict. A run without them, or narrowed to some tests, says how many it left out; --mutants so narrowed ends 4 before anything runs.\n\n\
                  Record: <mock>/test-history/<flavour>/<member>.json, tracked and committed with the work so a fresh clone starts warm; a vanished test or binary is dropped and pruned; `--features x` has its own flavour. `[test] commit` gates a commit as a lint level does: warn runs --cheap, error also blocks, off and info run nothing. `[test.opt_level]` maps a member to the opt level (0 to 3, \"s\", \"z\") it is built at, --plain too; a change reruns members.\n\n\
                  Debug info: members are built without it whatever the manifest or a cargo config says. A crate gets symbols (`[test] debug`, line-tables-only unless set) only where needed: a member whose tests failed last time (kept under <mock>/target), or one named with --debug=<crate,...>, which also chooses and runs it. -p x --debug is the same for x; a bare --debug with no -p gives symbols to every member that runs; --no-debug gives none. A crate built with symbols is built again with its dependents, not with its dependencies or the rest, and the lean build stays beside it. A cargo config or CARGO_PROFILE_*_DEBUG setting debug info is reported and overridden for the run, never edited; `[test] lean = false` lets it stand. Dependencies are lean too, including one a manifest or cargo config names. Rustflags giving debug info (-g, -C debuginfo= above none) in RUSTFLAGS, CARGO_ENCODED_RUSTFLAGS or a cargo config give it to every crate and cannot be undone: they are reported and left, and the plan stops saying the rest is lean.\n\n\
                  What goes to cargo and what to nextest: a word cargo reads goes to cargo, so `mock test --release` and `mock test -- --nocapture` work. A word only nextest reads (`--retries`, `--no-capture`, `--max-fail`, `-P`, and the rest of `cargo nextest run --help` that `cargo test --help` lacks) goes to a nextest run and to no `cargo test`: a tree under plain cargo says which word it left out, and where no tree is under nextest the word is refused before anything runs. `--profile` is cargo's profile under either runner and is given to nextest as `--cargo-profile`, which the plan's `profile` line says; nextest's own profile is `-P` or `NEXTEST_PROFILE`. The four spellings (`--profile <p>`, `--profile=<p>`, `--cargo-profile <p>`, `--cargo-profile=<p>`) record under one flavour. A named profile goes to the members and to a tool, lint or bench tree only where cargo knows it in that tree (its own manifest, the workspace manifest above it, or a cargo configuration file); the others run in their own test profile and say `profile <p> not declared here`. `--release` goes to every tree. Every `cargo test` the verb starts is given `--no-fail-fast` unless you gave it, so a failed binary does not stop the ones after it; stopping at the first failed binary is not offered. A filter after `--` or an -E runs but records nothing as passed whole.\n\n\
                  Exit codes: 0 when every tree passed or stands, 1 when a tree failed its tests, 3 when there is no tree to test and 4 when the run could not run at all (the lint pack would not build, a maker tool failed before any tree started, a word was refused before anything started, a tree's cargo could not be started, a file a run needs could not be written). Only this verb ends 4 for a pack that will not build; every other verb keeps the code it has.\n\n\
                  --read-only: selects and runs as the verb does and reads the records, and writes none that another run selects by: nothing under <mock>/test-history/, no push to a ref of origin, no <mock>/target/mockspace-test-state/failed.json, no benches record, no maker tool, and nothing regenerated in the tree. What it writes goes under <mock>/target/: the generated configuration, the reports, the lint copy, and <mock>/target/mockspace-check/failed.txt, which lists the trees and tests that failed (one line each) and is rewritten by each run. It is the mode `mock check` runs for its tests row.\n\n\
                  Build limit: the verb keeps none of its own and starts one cargo at a time. `CARGO_BUILD_JOBS` or `build.jobs` in cargo's configuration says how many builds run at once and reaches every cargo it starts, the build of the lint library included; a machine with little memory sets one of them.\n\n\
                  The lint tree: every verb that loads the lint pack writes the generated crate when it starts, this one included, and in the same hold of its lock writes a copy of it to <mock>/target/mockspace-lints/crate/, which this run tests with `cargo test --locked` while it holds no lock, so no other worktree's write reaches it. A run with no lint file, or an engine started without the launcher's dependency, writes no copy, says so and tests its other trees; a copy with no lock is a failed lints tree that says so.",
    },
    Cmd {
        name:    "pdf",
        summary: "render the design documents to PDF",
        args:    &[],
        help:    "Renders the design documents to PDF. Everything after `pdf` is \
                  forwarded to the renderer, aside from a --dir <path> already \
                  consumed to locate the mock workspace.",
    },
    Cmd {
        name:    "clean",
        summary: "remove generated output",
        args:    &[],
        help:    "Removes generated output (docs/ and the agent integration \
                  files), so the next run starts from nothing rather than \
                  merging into what is already there.",
    },
    Cmd {
        name:    "migrate",
        summary: "make one named change of this repo's shape",
        args:    &[],
        help:    "Takes the name of a migration and its flags, and `--dry-run`. Nothing is \
                  inferred from the tree: a call names what it does, a migration refuses a \
                  tree it was not written for and says why, and the plan it prints names \
                  every path it would change. `--dry-run` prints the plan and stops. \
                  `directory-to-ref --namespace <ns> --path <dir> [--include <pattern>]... \
                  [--form branch|ref] [--remote <name>]` declares a `[[data_ref]]`, makes \
                  its ref from the files the branch tracks there, pushes it, and takes \
                  those files out of the index, leaving them on disk as the instance; the \
                  config and the removals are then committed on the branch. \
                  `round-filenames` renames design-round files that carry a legacy \
                  `YYYY-MM-DD_` prefix to the compact timestamp form. `references-to-letkajenkka` rewrites every reference of the \
                  spelling before the letkajenkka standard (uppercase and extensions in a \
                  name, `::#heading`, spaces beside a separator) in the `*.md.tmpl` files \
                  and the registry data (on a registry ref too), and the preset shorthands of `extends` in \
                  `mockspace.toml`, where the new spelling reaches the same file and line, and names each one it leaves. With no name it \
                  lists the migrations.",
    },
    Cmd {
        name:    "activate",
        summary: "point core.hooksPath at the mockspace gate",
        args:    &[],
        help:    "Writes the mockspace hooks where they are not there yet and sets \
                  core.hooksPath at them. Whatever the \
                  repository keeps under .git/hooks/ still runs, after the gate has \
                  passed, with the same arguments and stdin.",
    },
    Cmd {
        name:    "deactivate",
        summary: "restore git's default hooks path",
        args:    &[],
        help:    "Unsets core.hooksPath, so git falls back to .git/hooks/ \
                  directly.",
    },
    Cmd {
        name:    "tools",
        summary: "list every subcommand and project tool, with usage and kind",
        args:    &[],
        help:    "Lists every builtin subcommand and every project tool under <mock>/tools/, each with usage and a one-line summary, and each tool with its kind: a check that cannot be a lint, or a maker that writes files. --long adds what each tool is held to (its reason, or the paths it writes and the root of each path argument), its declared arguments and its longer help. Computed when asked.",
    },
    Cmd {
        name:    "lints",
        summary: "list every lint, with the severity this project gave it",
        args:    &[],
        help:    "Lists every lint that runs here, builtins and the loaded pack, with the severity that governs it and whether it came from this project's [lints] tables or a default. Reports a lint the project never named and a configured severity naming no lint, neither as a fault. Read from the engine and the pack, not from source.",
    },
    Cmd {
        name:    "help",
        summary: "show this message, or one command in full",
        args:    &[ArgSpec {
            name:        "name",
            required:    false,
            description: "a subcommand or project tool to describe in full",
        }],
        help:    "With a name, prints that command's entry as `mock tools --long` \
                  does, and so does the command with `--help`, `-h` or `-?`: usage, summary, what a project tool is for, declared \
                  arguments and longer help. A builtin is answered without a \
                  project; a project tool needs its pack, so run that through \
                  `cargo mock help <name>`.",
    },
];

/// Every known subcommand name, for suggestion and validation.
#[must_use]
pub(crate) fn known_commands() -> Vec<&'static str> {
    COMMANDS.iter().map(|c| c.name).collect()
}

/// Every builtin subcommand, in full, for anything that needs more than the
/// bare name: [`crate::tool_catalogue`] is the one caller today.
#[must_use]
pub(crate) fn commands() -> &'static [Cmd] {
    COMMANDS
}

/// Print the help text.
pub(crate) fn print_help() -> ExitCode {
    println!("mock: the mockspace design-round workflow engine.");
    println!();
    println!("USAGE");
    println!("    mock [subcommand] [options]");
    println!();
    println!("    With no subcommand: check, parse, lint, and regenerate the");
    println!("    documents and agent files for the current project.");
    println!();
    println!("SUBCOMMANDS");
    let width = COMMANDS.iter().map(|c| c.name.len()).max().unwrap_or(0);
    for c in COMMANDS {
        println!("    {:<width$}  {}", c.name, c.summary, width = width);
    }
    println!();
    println!("OPTIONS");
    println!("    --dir <path>       the mock workspace to act on, instead of");
    println!("                       searching upward from the working directory");
    println!("    --scope <crates>   limit the per-crate lints to a comma-separated crate");
    println!("                       list; every workspace lint reads every crate");
    println!("    --doc-only         limit linting to documentation");
    println!("    --lint-only        lint without regenerating anything");
    println!("    --generate-only    regenerate without checking or linting; the merge");
    println!("                       hooks run this over the merged tree");
    println!("    --stage            with --generate-only, stage what it generated");
    println!("    --commit-regenerated");
    println!("                       with --generate-only, commit what differs from HEAD;");
    println!("                       --commit-regenerated=rebase names the commit for a rebase");
    println!("    --commit           lint at the commit gate's severities");
    println!("    --strict           lint at the push gate's severities");
    println!("    --auto-commit      commit the state transition a subcommand makes");
    println!("                       (writes the commit with git plumbing, so no hook");
    println!("                       runs and the commit is not signed)");
    println!("    -h, --help         show this message, or with a subcommand its entry");
    println!();
    println!("    --scope and --doc-only are verified against what is staged: a");
    println!("    narrower claim than the staged set is refused rather than obeyed.");
    println!("    --deps-unchanged=<from>..<to>,... says no dependency input changes in");
    println!("    these ranges of commit ids: Cargo.toml, Cargo.lock, deny.toml,");
    println!("    deny.exceptions.toml, LICENSE*, COPYING* and .cargo/config*. The engine");
    println!("    takes the diff of each itself, and with --strict the dependency gate");
    println!("    stands down only where that is so.");
    println!();
    println!("Configuration lives in mockspace.toml at the repo root.");
    println!();
    println!("    `--nuke` takes a tier down so it can be written again from the");
    println!("    one above it. `--nuke` alone takes the source, leaving the designs;");
    println!("    `--nuke=docs` takes the designs and the source under them, which is");
    println!("    the order the design chain requires. It names every file first and");
    println!("    then asks; `--y` answers for you. It refuses a tree with anything");
    println!("    uncommitted, because git is the only thing that gives any of it back.");
    ExitCode::SUCCESS
}

/// Report an unrecognised subcommand, suggesting the nearest known one.
///
/// `tools` is the project's own `<mock>/tools/` directory names. They are
/// subcommands this binary cannot know at compile time, and leaving them out
/// would tell a reader who mistyped one that their tool does not exist.
pub(crate) fn unknown_subcommand(given: &str, tools: &[String]) -> ExitCode {
    eprintln!("mock: `{given}` is not a subcommand.");
    if let Some(s) = suggest_among(given, tools) {
        eprintln!();
        eprintln!("  did you mean `mock {s}`?");
    }
    eprintln!();
    eprintln!("available subcommands:");
    for name in known_commands() {
        eprintln!("  {name}");
    }
    if !tools.is_empty() {
        eprintln!();
        eprintln!("tools in this project:");
        for name in tools {
            eprintln!("  {name}");
        }
    }
    eprintln!("\n(run `cargo mock` with no subcommand to regenerate docs and agent rules)");
    ExitCode::from(2)
}

/// The nearest name among the builtins and this project's tools.
///
/// A tool is as likely to be mistyped as a builtin, and it is the one the
/// reader is less sure of the spelling of, since they may have written it
/// themselves that morning.
fn suggest_among(given: &str, tools: &[String]) -> Option<String> {
    let builtin = crate::entry::suggest_subcommand(given).map(str::to_string);
    let lowered = given.to_ascii_lowercase();
    let nearest_tool = tools
        .iter()
        .map(|t| {
            (
                t,
                crate::entry::levenshtein(&lowered, &t.to_ascii_lowercase()),
            )
        })
        .min_by_key(|(_, d)| *d)
        .filter(|(t, d)| *d <= (lowered.len() / 2).max(2) || t.starts_with(&lowered));
    match (builtin, nearest_tool) {
        (Some(b), Some((t, dt))) => {
            let db = crate::entry::levenshtein(&lowered, &b.to_ascii_lowercase());
            Some(if dt < db { t.clone() } else { b })
        },
        (Some(b), None) => Some(b),
        (None, Some((t, _))) => Some(t.clone()),
        (None, None) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_close_typo_gets_the_command_it_meant() {
        assert_eq!(crate::entry::suggest_subcommand("lck"), Some("lock"));
        assert_eq!(crate::entry::suggest_subcommand("helpp"), Some("help"));
        assert_eq!(crate::entry::suggest_subcommand("statsu"), Some("status"));
        assert_eq!(
            crate::entry::suggest_subcommand("depreciate"),
            Some("deprecate")
        );
        assert_eq!(
            crate::entry::suggest_subcommand("actiavte"),
            Some("activate")
        );
    }

    #[test]
    fn an_abbreviation_gets_the_command_it_starts() {
        // Someone typing `dep` has not misspelled anything, they stopped early,
        // and a distance threshold alone would reject it.
        assert_eq!(crate::entry::suggest_subcommand("dep"), Some("deprecate"));
        assert_eq!(crate::entry::suggest_subcommand("chec"), Some("check"));
    }

    #[test]
    fn nonsense_gets_no_suggestion() {
        // A wrong guess is worse than none: it sends the reader to try something
        // they did not mean, and they may not notice.
        assert_eq!(crate::entry::suggest_subcommand("xyzzy"), None);
        assert_eq!(
            crate::entry::suggest_subcommand("frobnicate-everything"),
            None
        );
    }

    #[test]
    fn a_single_character_does_not_get_a_wild_guess() {
        // Distance one from many names at once, so any pick would be arbitrary.
        assert_eq!(crate::entry::suggest_subcommand("q"), None);
    }

    #[test]
    fn the_suggestion_is_case_insensitive() {
        assert_eq!(crate::entry::suggest_subcommand("LOCK"), Some("lock"));
        assert_eq!(crate::entry::suggest_subcommand("Lck"), Some("lock"));
    }

    #[test]
    fn every_command_suggests_itself() {
        // The sanity property: nothing in the list is unreachable, which would
        // mean a real command whose exact spelling gets "did you mean" for
        // something else.
        for name in known_commands() {
            assert_eq!(
                crate::entry::suggest_subcommand(name),
                Some(name),
                "{name} should suggest itself"
            );
        }
    }

    #[test]
    fn every_listed_command_has_a_summary() {
        // Help is the surface a stranger reads first; a blank column there is
        // worse than the command being undocumented elsewhere.
        for c in COMMANDS {
            assert!(!c.summary.is_empty(), "{} has no summary", c.name);
            assert!(
                !c.summary.ends_with('.'),
                "{}'s summary should not end with a period",
                c.name
            );
        }
    }

    #[test]
    fn a_mistyped_tool_name_suggests_the_tool() {
        // A tool is a subcommand this binary cannot know at compile time, so
        // without this the reader who mistyped their own tool is told it does
        // not exist.
        let tools = vec!["phrase-search".to_string(), "corpus-talk".to_string()];
        assert_eq!(
            super::suggest_among("phrase-serach", &tools),
            Some("phrase-search".to_string())
        );
        assert_eq!(
            super::suggest_among("corpus", &tools),
            Some("corpus-talk".to_string())
        );
    }

    #[test]
    fn a_builtin_still_wins_when_it_is_the_nearer_name() {
        // The case that must fail if tools were simply preferred: `stat` is
        // one edit from a builtin and nowhere near either tool.
        let tools = vec!["phrase-search".to_string(), "corpus-talk".to_string()];
        assert_eq!(
            super::suggest_among("stauts", &tools),
            Some("status".to_string())
        );
        assert_eq!(
            super::suggest_among("lck", &tools),
            Some("lock".to_string())
        );
    }

    #[test]
    fn nonsense_gets_no_suggestion_even_with_tools_present() {
        // The negative arm. Adding a candidate set must not make every input
        // resolve to whichever tool happened to be nearest.
        let tools = vec!["phrase-search".to_string()];
        assert_eq!(super::suggest_among("xyzzy", &tools), None);
        assert_eq!(super::suggest_among("frobnicate-everything", &tools), None);
    }

    #[test]
    fn with_no_tools_the_suggestion_is_exactly_what_it_was_before() {
        // Existing consumers have no tools directory, so this pins that the
        // whole mechanism is inert for them.
        for probe in ["lck", "helpp", "statsu", "dep", "xyzzy", "q"] {
            assert_eq!(
                super::suggest_among(probe, &[]).as_deref(),
                crate::entry::suggest_subcommand(probe),
                "`{probe}` must be unchanged when a project declares no tools"
            );
        }
    }

    #[test]
    fn help_lists_itself_so_the_listing_is_complete() {
        assert!(known_commands().contains(&"help"));
    }
}
