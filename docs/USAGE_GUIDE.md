# mockspace usage guide

This is the deep reference. Start with the [README](../README.md) for the conceptual overview; come here for subcommand surface, configuration, lint authoring, and template structure.

## Bootstrap

A mockspace lives in `mock/` at the repo root. The launcher is the sole entry, installed once per machine:

```bash
cargo install --git https://github.com/hiisi-digital/mockspace.git cargo-mock
```

Then run it from the repo root. On any normal invocation the engine:

1. Writes the generated validator under `mock/target/hooks/`.
2. Ensures the durable hooks in the user config home, which delegate to that validator; the repository's own `.git/hooks/*` run after it, on a pass.
3. Points `core.hooksPath` at them.

It is idempotent and cheap on the common path. There is no `build.rs` bootstrap, no cargo alias in `.cargo/config.toml`, and no generated proxy crate; a repo still calling `bootstrap_from_buildscript` from a build script gets a hard error naming the migration steps.

Activate the hooks once per clone:

```bash
cargo mock activate
```

This sets `git config core.hooksPath` to the generated hooks dir. The generated hooks always run the repository's own `.git/hooks/<name>` once their validation has passed, with the same arguments and the same stdin, so a hook another tool installed there keeps running and its refusal still counts; nothing runs past a refusal of mockspace's own. Deactivate with `cargo mock deactivate`; git then falls back to the repository's hooks unchanged.

## Directory layout

Everything outside `mock/` is yours. Mockspace owns:

```
<repo_root>/
├── mockspace.toml                            [authored: config]
├── docs/                                     [generated; regenerated every build]
│   ├── DESIGN.md, DESIGN-DEEP-DIVES.md
│   ├── STRUCTURE.md, STRUCTURE.GRAPH.{dot,png,svg}
│   └── <per-crate overviews>
└── mock/
    ├── Cargo.toml + Cargo.lock               [authored: mock workspace]
    ├── DESIGN.md.tmpl                        [authored: top-level design template]
    ├── PRINCIPLES.md.tmpl                    [optional authored invariants]
    ├── WORKFLOW.md.tmpl                      [optional authored workflow note]
    ├── crates/<name>/                        [authored: real code, plus per-crate
    │                                          DESIGN.md.tmpl, optional BACKLOG.md.tmpl,
    │                                          optional SHAME.md.tmpl]
    ├── design_rounds/                        [authored: round state machine]
    │   ├── <round-id>_topic.<name>.md
    │   ├── <round-id>_research.<name>.md
    │   ├── <round-id>_changelist.doc[.lock|.deprecated[.<n>]].md
    │   ├── <round-id>_changelist.src[.lock|.deprecated[.<n>]].md
    │   └── <archived-round>/                 [after `cargo mock close`]
    ├── research/                             [optional: round-independent material]
    ├── agent/                                [optional: agent template files]
    ├── lints/                                [optional: custom lint sources]
    └── target/                               [build artefact, gitignored]
```

The mock workspace is the workspace cargo names from `mock/`: the one `mock/Cargo.toml` declares, or one it is a member of, or, where `mock/` has no manifest, the one a manifest above it declares. A repository may keep its workspace manifest at its root instead, listing its crates under `mock/crates/` in `members`, by path or by glob and with `exclude`, and then `mock/` has no `Cargo.toml` of its own. The engine runs cargo with `mock/` as its working directory and cargo finds the workspace in the directories above it, so such a repository builds, checks and tests as the other shape does. The engine asks cargo the same question and reads no manifest text for it: `cargo locate-project --workspace` from `mock/` gives the manifest. A manifest outside the repository is not taken, and `mock test` says cargo named one there. Where cargo names no workspace there is none. A workspace above `mock/` is the mock's only when one of its members is at or under `mock/`, as the member list from `cargo metadata` says. A root workspace that lists a launcher beside `mock/` and nothing under it is not, and a repository with nothing else to test gets `no tree to test`.

## Doc layers per crate

A crate under `mock/crates/<name>/` carries up to four documentation layers. Only `DESIGN.md.tmpl` is required; the others are optional and serve specific purposes.

| File                 | Purpose                                                                                              |
|----------------------|------------------------------------------------------------------------------------------------------|
| `DESIGN.md.tmpl`     | Shipping claim. Every type, trait, macro, or signal named here is expected to exist in source.       |
| `BACKLOG.md.tmpl`    | Designed-but-deferred promissory notes. Items decided but deliberately out of the current shipping scope. Names here are *not* checked against source. Move entries into `DESIGN.md.tmpl` when they ship. |
| `SHAME.md.tmpl`      | Known gaps. Escape hatch for lints (`design-doc-source-mismatch`, `deprecation-comparison`, `undocumented-type`): a `## <key>` header with a 50+ word explanation silences the specific violation keyed by `<key>`. |
| `DEEPDIVE_*.md.tmpl` | Optional topic-specific deep dives. Rendered alongside DESIGN.md.                                    |

The split matters because `DESIGN.md.tmpl` is walked for type names by the `design-doc-source-mismatch` lint, and every backticked identifier is expected to correspond to a source item. Putting "designed, not yet shipped" material into DESIGN forces either a fake source stub or a SHAME entry per name. `BACKLOG.md.tmpl` is the clean home for those notes; promote a BACKLOG item into DESIGN in the same doc changelist that ships its source.

## Design-round state machine

Every round walks five phases. Each phase is detected from the presence and status-suffix of files in `mock/design_rounds/`.

| Phase       | Filename state                                                  |
|-------------|-----------------------------------------------------------------|
| `TOPIC`     | only `*_topic.*.md` or `*_research.*.md` files                  |
| `DOC`       | `*_changelist.doc.md` exists                                    |
| `DRAFT`     | `*_changelist.doc.lock.md` exists, no `*_changelist.src.md`     |
| `IMPL`      | `*_changelist.doc.lock.md` and `*_changelist.src.md` both exist |
| `CLOSED`    | `*_changelist.doc.lock.md` and `*_changelist.src.lock.md`       |

Deprecated changelists do not count towards the phase. A src changelist that `unlock` kept active while the design is written again does not either: with no doc changelist the phase is `TOPIC`, and with an active doc changelist it is `DOC`.

Filenames start with the round id:

```
<id>_{topic|research|changelist}.{name|doc|src}[.lock|.deprecated[.<n>]].md
```

The first deprecated changelist of a kind in a round has no number, and the n-th, from the second on, carries `n`: `.deprecated.md`, then `.deprecated.2.md` (see "Reopening a round" below).

An id is `YYYYMMDDHHMM-tttt`, the minute and a four character tag (a lowercase letter, then letters or digits). `cargo mock round-id` prints a fresh one and is how a round is opened: the tag is drawn from the branch, host and time, and the id is checked against the working tree, the `round/*` tags and `origin/dev` and `origin/main`, so two sessions that open a round in the same minute on separate branches do not meet in a collision when both close. A bare `YYYYMMDDHHMM` from an older round is still an id; the minute stays first, so ids sort by time across old and new. Two closed rounds that still share one id fail the merge of their `.meta` with `round id collision`, and `cargo mock rename-round <id>` renames one side (directory, files, the `round:` field, the local tags) on its own branch before the merge is tried again. An abandoned round keeps `-abandoned` through the rename and loses its `-N` count. A round already on `origin/dev` or `origin/main` exactly as it is committed has landed and is not renamed.

Transitions are subcommands, not manual renames:

| Command                   | Effect                                                            | Valid phases            |
|---------------------------|-------------------------------------------------------------------|-------------------------|
| `cargo mock lock`         | Lock the active changelist (`DOC -> DRAFT`, or `DOC -> IMPL` where a src CL is already active; `IMPL -> CLOSED`) | `DOC`, `IMPL`           |
| `cargo mock unlock`       | Withdraw the locked design so it can be written again (`-> TOPIC`): deprecate the doc lock; in `IMPL` keep the src CL active and owing nothing; in `CLOSED` deprecate the src lock too; deprecate first a changelist unlocked beside a lock of its kind. Prints the comparison each replacement owes the `deprecation-comparison` lint | `DRAFT`, `IMPL`, `CLOSED` |
| `cargo mock deprecate`    | Withdraw the active CL of the open window (`DOC -> TOPIC`, with a src CL kept beside the doc CL withdrawn too; `IMPL -> DRAFT` with the doc CL still locked; in `TOPIC`, a src CL `unlock` kept); a stub changelist (bare title) beside a locked one of its kind is deprecated instead, in any phase, and the phase stays; prints the comparison the replacement owes the `deprecation-comparison` lint: the `## Comparison to deprecated changelist` section with a `###` subheader for each `##` header, and the names it must mention | `DOC`, `IMPL`, `TOPIC` with a kept src CL, or any with a stub |
| `cargo mock close`        | Archive the round into a `<round-id>/` subdir with `.meta` + `.history`; takes the changelists, the files carrying the id of one, the files one names, any flat file given as `--take <file>`, and lists the flat files it leaves, each with the command that files it under this round or the reason none does; `--take` with no round open files the named flat topics under the newest closed round, and refuses a name no round id leads and a topic stamped after the minute the round closed | `CLOSED`, or `--take` with no round open |
| `cargo mock archive`      | Archive an abandoned round into a `<round-id>-abandoned/` subdir; with changelists it takes what `close` takes (without `--take`), is named by their id and lists the flat files it leaves, which stay for a later round, and in the TOPIC phase, with none, it takes every flat file and is named by the earliest | any                     |
| `cargo mock migrate <name>` | Make one named change of the repo's shape (see below)          | any                     |
| `cargo mock round-id`     | Print a fresh round id, `YYYYMMDDHHMM-tttt`                       | any                     |
| `cargo mock rename-round <old> [<new>]` | Give a round a new id: directory, files, `.meta`, local tags | any                     |

All transition subcommands accept `--auto-commit`, which commits only the renamed files. A temporary `GIT_INDEX_FILE` is used, so whatever is staged stays staged and is not swept into the commit.

**That commit is written with git plumbing, so no hook runs and it is not signed.** `commit-tree` plus `update-ref` is what builds it, which means `core.hooksPath`, `pre-commit`, `commit-msg` and `commit.gpgsign` are all bypassed. If a repository relies on any of those, do the commit by hand: without the flag the subcommand prints the exact command to run.

The "## Comparison to deprecated changelist" section of the active CL plus `BACKLOG.md.tmpl` together are the repository's memory of decisions not yet implemented.

### Reopening a round

A round's design can be withdrawn and written again as often as it needs, and the round keeps every changelist it set aside, frozen. A locked changelist is never unlocked: a design that must change is deprecated, as any changelist that must change is, and the corrected design is a new changelist.

Every changelist a round deprecates keeps a name of its own. The first deprecated changelist of a kind is `<id>_changelist.<kind>.deprecated.md` and the n-th, from the second on, `<id>_changelist.<kind>.deprecated.<n>.md`, where `n` is one past the highest number of that kind among the round's changelists, whatever their ids. `deprecated.1` is not a name, so the first has one spelling only. The deprecated changelists of a kind are read in the order of their numbers, and two with the same number, which only a round renamed by hand has, in the order of their ids.

No transition writes over a file. A transition plans every rename it makes, checks that no target exists and no two renames share one, and moves nothing at all when the check fails, naming the file in the way. Each rename is then one call the system refuses where the target exists, so a file that appears after the check is refused and not replaced. Where a rename fails part way, the renames already made are moved back in reverse order and nothing is committed; where moving one back fails as well, the command stops and names every file and where its text now is. No text is lost on any of these paths, since no rename replaces a file. On a filesystem without such a call the rename is a hard link and a removal, and a process killed between the two leaves the text under both names, which the next transition refuses, since a changelist of the round then differs from `HEAD`.

A deprecated changelist that says more than a bare title is answered once a changelist of its kind that comes after it, a later deprecated one or the live one, holds a `## Comparison to deprecated changelist` section that passes the comparison against it. The live changelist of a kind, its active one or else its locked one, answers every deprecated changelist of its kind that nothing after it answered: one section, with a `###` subheader for every `##` header of each, and every backticked name of each. Whether one is answered is read from frozen texts alone, so it holds whatever ran or skipped a hook when each was made.

`deprecate` withdraws the changelist of the open window. In `DOC` that is the doc changelist, together with a src changelist that `unlock` kept beside it, since that plan rests on the design withdrawn; the round goes back to `TOPIC`. In `IMPL` it is the src changelist; the design stays locked, the round goes back to `DRAFT`, and a new src changelist opens `IMPL` again. In `TOPIC` it is a src changelist that `unlock` kept, for a plan that will not survive the correction. In any phase, a changelist that is a bare title beside a lock of its kind is deprecated instead and the phase stays.

A topic of the round that no changelist names and whose id is not a changelist's is left flat by `close`, since nothing says whose it is. It is carried before the branch lands, with the command `close` printed beside it: a flat topic that lands opens a round on the trunk. Where `close` printed a reason and no command, the next round's changelist names the topic. A topic of a later round stays flat for that round's changelist to name. Topics nothing will answer go with `cargo mock archive`, which takes every flat file while there is no changelist.

`unlock` withdraws the locked design so it can be written again, and the round goes back to `TOPIC`, where topics may be added. It deprecates the doc lock in every phase it runs from. In `IMPL` it keeps the src changelist active: the plan stands, frozen while the design is written again, and owes nothing. In `CLOSED` it deprecates the src lock too, since that lock says the source matches the design withdrawn. A changelist unlocked beside a lock of its kind is deprecated first and the lock after it. The corrected design is a new doc changelist, which owes its comparison to the deprecated one. `lock` of that changelist goes to `IMPL` where a src changelist was kept, and to `DRAFT` where none was. So a correction made from the source window is: `unlock`, write the corrected doc changelist, edit the templates, `lock`, and the round is in `IMPL` with the plan it had.

Every verb that renames a changelist, `lock`, `unlock` and `deprecate`, refuses before anything moves, naming each file, in two cases. The first is a changelist of the round that differs from `HEAD`, staged or not, since a changelist renamed with an edit in it is one the next commit refuses: commit the edit first. The second is a file the design-round gates of the phase the verb leads to would refuse at the next commit: the verb asks `changelist-required`, `changelist-doc-gate` and `changelist-lock` for their findings over the tree, with the phase set to the one it leads to, so the files are exactly the ones those gates would name. What to do with them depends on whose work they are. Source of a plan that continues, as in `IMPL` before `unlock`, is committed while `IMPL` still takes it, or set aside. Template edits of a design being withdrawn, as in `DOC` before `deprecate`, are not committed, since that would put the withdrawn design into `HEAD`: they are set aside, or written again in the next doc window if the new design keeps them. Template edits left where the design stands and the doc window is closed, as in `IMPL` before `lock` or `deprecate`, can be committed in no window: they are set aside. The one lock that ends the doc window, `lock` in `DOC`, is told to commit them first. A changelist unlocked beside the lock of its kind that is not committed cannot be committed first, since the seal lint refuses every commit while the two sit together: copy its text aside and remove the file, run the verb again, and write the text into the changelist of its kind that is opened next. Template edits already committed under a withdrawn doc changelist stay in `HEAD`, and the doc changelist that replaces it either claims them or takes them back out in its own window; its comparison says which.

The phase is read in two places, the engine and the write guard that stops an edit made in the wrong phase, and the two read it by one table and read the name of a changelist by one grammar, the round id, the kind, the status and the bound of a deprecated number included, so no name is a changelist to the one and none to the other. They read different input: the guard reads the tracked changelists and the engine reads the directory, so over an untracked or a deleted changelist the two can still give different phases.

Changing a design takes the code under it down first, and a correction is a change of a design. The code under what the correction gave up is taken down in `IMPL`, where the gates take source changes, and written again from the corrected design; the rest stays. Taking it down before writing again, and never adapting it, are the author's to keep, and no check holds them. What does hold is `undocumented-type`, which at the build and the push refuses a type defined in a crate that the crate's own design documents do not name: a type the correction gave up and left standing in the crate's root source file, `src/lib.rs`, is refused, whichever verb or hand made the change. It reads that one file of a crate, so a type defined in another module file is refused by nothing. It reads structs, enums and traits and nothing else, so a function, a constant, a macro or a method that a correction gave up and left standing is refused by nothing. It also asks the crate's `README.md.tmpl`, `DESIGN.md.tmpl` and `DEEPDIVE_*.md.tmpl` as one set, so a type taken out of the design document and still named in another document of the same crate passes. What a sentence of prose gave up is the comparison's to say, and the comparison the corrected doc changelist owes speaks to every backticked name of the design it replaces.

`close` and `archive` take every deprecated changelist with the round, numbered or not.

A round opened under the earlier names reads as it stands, with no step to run: its one deprecated changelist of a kind has the unnumbered name, which is the first. A round that gave each replacement an id of its own, so that it holds several unnumbered deprecated changelists of a kind, reads them as the first, in the order of their ids, and its next deprecation is the second. A clone on an earlier engine reads a numbered name as another file of the round: its phase is the same and its `close` takes the file by the round's id, but it guards the file against no edit, and its comparison lint can ask for a comparison this engine counts answered. Its `unlock` still renames a doc lock back to active, which this engine refuses at the next commit, edited or not. Each ends when the clone runs this engine.

### Merging inside a round

The phase gates judge what somebody wrote, so a merge commit is judged by what it adds beyond its parents. A file the merge took whole from one parent, a file git combined from both, and a conflict settled by keeping lines of both sides add nothing, and they pass in every phase, designs and source together. A file with a line neither parent carries, or without a line every parent carries, was written or cut by hand and stays gated as an edit. The test is on lines, counted and in sequence: every staged line is a line some parent has, no line appears more often than the merge base has it plus what each parent added to it (so two sides that each add a blank separator both stand, and a second copy of a line both parents carry once does not), every line all the parents have is still there as often as the parent with the fewest, and each parent's own order holds. The order test runs for every file whatever its size; the time is capped per comparison (a file can need several: one per parent for each ordering tried), and a file where one comparison passes the cap is reported with a message naming it and gated as an authored change. A merge whose parents have no merge base (unrelated histories, or a shallow clone that cut it off) cannot bound repeats, so its files are not excused by the line test either, with a message saying so, and are gated as authored; a file taken whole from one parent or reproduced by git's own merge still passes. The panel-canon gate takes the same merge filter as the phase gates: canon staged by a merge is judged by what it adds beyond its parents, and only the canon paths are tested. Putting the two sides' sections one after the other, in either order, is not an edit; typing a new line, repeating one, or trading two lines of one parent is.

Merge drivers cut conflicts off before they reach that point: the generated documents, the registry rows and the test history each have one, and so do the files that only ever grow. Of those, the files that only grow, a list of `mod` lines, a table of strings, a log, a package's `SHAME.md.tmpl` and `BACKLOG.md.tmpl`, go to the `mockspace-append` driver (`cargo mock merge-additions`). When neither side changed or removed a line of the base, both sides' additions stay, each where it was made and ours before theirs where both added at one spot. When either side edited a base line, or both added the same line at one spot, the file is merged as text, with conflict markers labelled `ours` and `theirs`: the driver never selects a side. A project names its own files in `mockspace.toml`:

```toml
append_only = ["content/strings/en.toml", "mock/crates/*/src/tests/mod.rs"]
```

Each entry is a `.gitattributes` pattern relative to the repository root, kept as narrow as the file it names. `cargo mock` writes the lines and registers the driver in the clone's git config (and, with `cargo mock register-drivers --global`, in the user's).

### The rest of the surface

Those are the transitions. The subcommands that are not transitions:

| Command | Effect |
|---|---|
| `cargo mock status` | Whether the mockspace git hooks are active; asking does not set them up |
| `cargo mock check` | Readiness report: git state, phase, build, tests, lints |
| `cargo mock check-message` | Lint one commit message, pull request body or comment against the configured policy, and for a commit with its author and committer (`--author`, `--committer`) |
| `cargo mock check-edit` | Ask one per-crate lint (`--lint`) whether a Rust file (`--file`) would be clean once an edit is made: stdin is the new text, or with `--replace <file>` the text that replaces the one in that file. Takes `--edits <file>`, a JSON list of replacements, for a multi-edit tool. Exits 0 clean, 1 with the lint's blocking findings, 2 when the request cannot be answered (an unknown lint or gate, a lint judging the whole crate, a relative `--file`). The generated `forbidden-imports` hook calls it |
| `cargo mock query` | Query the registry |
| `cargo mock links <namespace>::<slug>` | The rows a row links to and the rows linking to it, with the `ref` field each link is written in |
| `cargo mock bench` | Run the bench harness: `init`, `add <bench> [<arm>]`, `run [<bench>...]`, `report`, `list`, `test`, `migrate`, `disasm <bench> <arm> <symbol>` (one exported function's disassembly, written under `results/<bench>/disasm/`) |
| `cargo mock registry-index` | Build the registry index whole, in a store of its own, and bring it current: the first call carries every source, each call after it only the sources whose content has no entry, and it says how many it carried and took from the index |
| `cargo mock sketches` | Every sketch under `<mock>/research/sketches/` with the outcome its `FINDINGS.md` records; `--open` keeps those with none, or with a source that times something |
| `cargo mock test-units` | How each member's tests divide into binaries, which are wide, and the files under `tests/` no binary claims |
| `cargo mock test` | Run the tests of every tree mockspace owns, the members and the benches only where something they depend on changed, or the benches when `--benches`, `--full` or `--no-cache` asks (`[test]` below), and with `--full` or `--mutants` the members' once more under each mutant they declare |
| `cargo mock panel` | Mint or consolidate a panel seat, or report a panel's state |
| `cargo mock pdf` | Render the design documents to PDF |
| `cargo mock clean` | Remove generated output |
| `cargo mock activate` / `deactivate` | Point `core.hooksPath` at the gate, or hand it back |
| `cargo mock tools` | Every subcommand and project tool, with usage, and each tool's kind: a check that cannot be a lint, or a maker that writes files |
| `cargo mock help <name>`, `cargo mock <name> --help` | One subcommand or tool in full (`-h` and `-?` ask the same), including what a tool is held to: a check's reason, or the paths a maker writes with the root each argument a path starts with must fall under |
| `cargo mock lints` | Every lint that runs here, builtin and pack alike, the severity this project gave it, and where the two sides disagree |

**`cargo mock tools` and `cargo mock lints` are the lists that cannot go stale**, since they read what the binary actually ships and what the engine and the loaded pack actually register between them, none of which this table can know about. Prefer them over this table wherever the two might disagree.

## `cargo mock` pipeline

Running `cargo mock` with no subcommand:

1. Runs the bootstrap health-check and regenerates anything stale.
2. Runs `cargo check` inside `mock/`.
3. Parses every crate under the directories `src_dirs` declares (`mock/crates/` when it declares none) via tree-sitter.
4. Runs the lint pipeline with per-gate severity for the current mode.
5. Runs dylib ABI checks for crates listed under `module_crates`.
6. Regenerates everything in `docs/` from templates and parsed crate data.
7. Regenerates agent integration files if `mock/agent/` is populated.

Common flags:

| Flag                | Effect                                                       |
|---------------------|--------------------------------------------------------------|
| `--lint-only`       | Run lints only; skip generation and dylib checks             |
| `--doc-only`        | Skip source lints; run only doc-related checks               |
| `--scope <csv>`     | Restrict the per-crate lints to named crates (comma-separated, by directory name under any `src_dirs` entry); the lints that compare crates read every crate |
| `--scope infra`     | Infrastructure-only mode (no crate check, no crate lints)    |
| `--deps-unchanged=<from>..<to>,...` | Says no dependency input changes in these ranges of commit ids (the dependency gate section names the inputs). The engine takes the diff of each itself, and with `--strict` the dependency gate stands down only where that is so |
| `--commit`          | Lint mode: `Commit` (typically most permissive gate)         |
| `--strict`          | Lint mode: `Push` (strictest gate)                           |
| `--nuke`            | Take the source down, leaving the designs. Names every file, then asks. |
| `--nuke=docs`       | Take the designs and the source under them, which is the order the chain wants. |
| `--y`               | Answer a `--nuke` in advance, for a second run and for a script. |
| `--dir <path>`      | Override auto-discovered mock dir                            |

The generated hooks lint as follows:

- `pre-commit` runs `cargo mock --lint-only --commit`, scoped to the staged crates. `pre-push` runs `cargo mock --lint-only --strict`, scoped to the crates the push changed. A crate is the directory directly under any `src_dirs` entry.
- The scope narrows the per-crate lints only. Every workspace lint, built-in or from a pack, reads every crate, so a clash between a touched and an untouched crate is found at the commit that makes it, and a standing finding stops the next commit as it stops the next push. Take a standing finding off the gate through the lint's `crates` binding under `[lints.<name>]`, never through the scope.
- A shared input staged or pushed is never bounded to the crates beside it: the hook passes no `--scope`, and every crate and repo lint runs. Shared inputs are a file under `<mock>/lints/`, a file under the directory of a `[lint-crates]` pack declared by `path` (not scoped as a crate even under a source directory), and a `mockspace.toml` at the repo root or in the mock directory.
- A shared input can still carry `--doc-only`. Pre-commit adds it only when nothing staged is source: no `.rs`, no crate `Cargo.toml` or `Cargo.lock` under a source directory, no workspace manifest or lockfile, no file of a project lint or a path pack. The engine checks the claim against the same layout. Pre-push passes `--strict` without `--doc-only` whenever a shared input is pushed.
- A file under `<mock>/registry/` is not a shared input. Registry rows staged beside a crate scope the commit to that crate. A commit or push of registry rows alone runs `--scope infra` (repo lints, no crate's) and the push adds `--deps-unchanged` with the pushed ranges. The commit adds `--doc-only` there, checked against the staged index. The push never carries it, because the engine checks it against what is staged at push time and not against the pushed commits, and the repo lints that read the registry are skipped by it.
- The pre-commit `cargo clippy --fix` runs only in the packages that own a staged `.rs` file.
- A crate's own `Cargo.toml` and `Cargo.lock` are its source: they scope the commit to it with the source lints on. A staged or pushed `Cargo.toml` or `Cargo.lock` reaches only the crates of its own workspace: the nearest directory at or above a source directory, up to the mock directory, whose `Cargo.toml` has a `[workspace]` table (the mock directory when none does). A nested workspace under the mock directory, such as a console with its own lockfile, is scoped by its own manifest and lockfile.
- A push of only deleted refs prints `scope: none` and runs no lint; the repository's own hook still runs after it, and its refusal is the push's. A deletion beside a publishing ref leaves the scope to that ref. A push git feeds no ref line for (already up to date) takes the full scope and gives `no ref given` as the reason. The scope and its reason are printed under `MOCKSPACE_VERBOSE=1`.
- A pushed ref whose every new commit the rows gate passed at commit, on the very tree it carries and with no merge among them, runs no lint again. That holds for a fast-forward only. A ref whose remote end is not behind its local one is read as any other, since the two may differ in what no new commit changed.
- A push is refused while the record of generated files kept from one side of a merge stands, since it would publish them. A push of only deleted refs publishes nothing and is let by; one with no ref line is refused, since the hook cannot tell what it is. Where the generated hook is missing and cannot be built, the durable gate that stands in for it reads the record the same way; its refusal of a clone that is not initialised is another one, and holds for a push of deletions too. The record is removed only where git says that the merge it is about is gone. Where git does not say, it stands.
- The nuked-workspace shortcut on push applies only when every crate under the source directories carries the configured nuke marker, as the engine decides it.
- A green hook prints nothing. A red one prints `blocked: <gate>`, a line per lint or check with its count of errors, the number of warnings (counted, never listed), and the log path.
- The log is `<gate>-latest.log` under `mockspace/` in the git directory of the worktree the hook ran in (`.git/mockspace/` in a plain clone, `<common git dir>/worktrees/<name>/mockspace/` in a linked worktree), one finding per line as `<severity>\t<lint>\t<path>:<line>\t<message>`. The whole output is beside it as `<gate>-latest.raw`. The last five runs of each gate are kept.
- `MOCKSPACE_VERBOSE=1` prints the whole run on the terminal. Outside a hook a run prints the first three findings of each lint and one line counting the rest; `MOCKSPACE_LINT_WARNINGS=all` prints every finding.
- Hooks are regenerated by the next `cargo mock` run without `--lint-only`, which is when `src_dirs` changes reach them. A commit that adds a source directory with source under it meets the old hook, and the engine refuses its `--scope infra` as omitting staged crates until `cargo mock` has run once.

This table (and the one above it) is not the exhaustive command reference; run `mock tools` for that, or `mock tools --long` for full usage and declared arguments per command. It never goes stale the way a hand-written list does, because it is computed from the same declarations the engine dispatches against.

## Panels

`mock panel {seat,consolidate,status}` mints panel seats against a formalised inventory at `<mock>/panel/<slug>.toml`, capped at 99 seats with an enforced consolidation cadence (`panel_consolidate_every` below, default 10). `mock check` refuses a change touching a configured `canon_paths` glob while any panel is open. See `mock tools --long` for the full contract (usage, declared arguments, and the longer help body), and `mock/agent/config.toml`'s `agent_panel_discipline` to ship the generated rule describing the discipline to an agent.

## Configuration: `mockspace.toml`

Placed at `mockspace.toml` in the repository root. A copy inside the mock directory also resolves, and the root is the one to write. Common fields:

```toml
project_name = "<your-project>"
crate_prefix = "<your-project>"       # defaults to project_name
abi_version = 1
proc_macro_crates = ["<name>-derive"]
module_crates = []                    # dylib-loaded modules get dylib checks
unprefixed_crates = ["core"]          # crates that don't use the prefix
primary_domain_macro = "<macro>"      # tracked per-crate in STRUCTURE.md
primary_domain_label = "<Label>"
layers = ["Layer0", "Layer1", ...]    # labels by depth index for the graph
append_only = ["<path-or-pattern>"]   # files that only grow, merged by keeping both sides' additions
lockfiles = ["<path/Cargo.lock>"]     # Cargo locks settled from the merged manifests (the mock directory's is always included)

install_git_hooks = "replace"
install_cargo_config = "merge-append"
install_agent_files = "replace"

auto_fmt = true                       # rustfmt the staged files pre-commit
auto_clippy_fix = true                # cargo clippy --fix staged workspace roots pre-commit
deny_check = true                     # cargo deny check on push (needs a deny.toml)

canon_paths = ["mock/canon/**"]       # what `mock check` protects from an open panel
panel_consolidate_every = 10          # seats a panel mints before a consolidation is due
```

Install modes (applied when generated content overwrites existing files):

- `replace`: always overwrite.
- `merge-append` / `merge-prepend`: preserve other sections.
- `skip` / `skip-if-exists`: never overwrite an existing file.

### Pre-commit auto-fix

Before a commit is linted, mockspace can run the repo's own formatter and clippy
fixer, re-staging the results so the commit lands already-fixed:

- `auto_fmt` (default `true`): runs `rustfmt` over the staged `.rs` files, each file
  on its own text, so a file it declares with `mod` is neither read nor written and a
  staged `mod.rs` or `lib.rs` does not rewrap its children. Uses the
  repo's own `rustfmt.toml` (rustfmt resolves it by walking the directory tree
  upward from the file's directory, so one config at the repo root also governs a
  nested `mock/` workspace),
  and the edition each file's own package declares. That last part is passed
  rather than left to rustfmt: it reads the edition from a `rustfmt.toml` in scope
  and assumes 2015 where none up the tree declares one, which refuses anything
  newer. A config declaring only `style_edition` is one of those. Passing the
  edition overrides the config, so the answer is the same either way.
- `auto_clippy_fix` (default `true`): runs `cargo clippy --fix` in the same packages,
  respecting the clippy lints the entrypoint crates declare.

The fixers are scoped to the packages a commit actually touches (each staged `.rs` file's
nearest `Cargo.toml`), not the whole workspace, so the cost stays proportional to the
change: `cargo clippy --fix` only compiles the changed packages.

Both keys are the project's and every clone reads them. A single clone can turn
either fixer off for itself, on a machine that should not compile the project at
commit time, and that setting stays in the clone's own git config rather than in
the repository:

```bash
git config mockspace.autoClippyFix false
git config mockspace.autoFmt false
```

Where the clone and `mockspace.toml` both say something, the clone wins. Only the
clone's own config is read, so the same key in `~/.gitconfig` or the system file
does nothing, and a worktree reads the clone it hangs off. A value git cannot read
as a boolean is refused at load rather than ignored.

Both are best-effort: a fixer that fails (unparseable source, code that does not yet
compile) is skipped and never blocks the commit. Files staged partially (`git add -p`)
are left untouched so a re-stage never sweeps in withheld edits. `cargo clippy --fix` may
rewrite other files within a changed package (it operates per package, not per file); a
file it rewrote that the commit does not carry, and that held no edit of its own, is put
back, and only the staged files are re-staged, so the commit records just those. The
formatter rewrites no file but the staged ones. Set either key to `false` to opt out
per-repo.

### Dependency gate (cargo-deny)

On push, `deny_check` (default `true`) runs `cargo deny check` against a `deny.toml` at
the repo root, in every workspace root the repo contains (each pointed at the one config
via `--config`, so a nested `mock/` workspace and its transitive graph are covered too).
It gates advisories (RustSec), license compatibility across the whole transitive
dependency graph, dependency bans, and source registries, and blocks the push on a
violation.

It is skipped (never blocking) in five cases: there is no `deny.toml`; cargo-deny is
not installed (`cargo install cargo-deny`); a workspace root's path carries a whole
`research` path component, since that is a spike tree such as a panel's probe or a
feasibility sketch, and nothing it depends on reaches a consumer; a workspace
root's `cargo metadata` resolves to no packages at all, the shape a repository has
when every crate carries its own `[workspace]`; or the push carries a
`--deps-unchanged` that is so, described below. A non-spike root whose package graph
cannot be read at all is the one case that still blocks rather than skips, since a
broken manifest says nothing about whether it is clean. Set `deny_check = false` to
opt out.

A passing run prints one line per workspace root and nothing of what cargo-deny itself
printed, which is every duplicate and unused allowance it found. cargo-deny is run with
`--color never`, so the output reads the same whatever `CARGO_TERM_COLOR` is. A failing
run shows the error diagnostics, the summary line cargo-deny writes to stdout, and its
exit status, or the last forty lines of its error output when it failed without an error
diagnostic.

`cargo deny check` writes a `Cargo.lock` beside a manifest that has none. The gate removes
a lockfile its check of a root created, one that was not there before the check and is
there after it, so a push leaves no untracked file behind. A lockfile that stood before is
left as cargo left it, so a root whose lockfile is tracked is not touched. A repository
that wants a lockfile for a root commits one.

The dependency inputs are `Cargo.toml`, `Cargo.lock`, `deny.toml`, `deny.exceptions.toml`
(with or without a leading dot), `LICENSE*`, `COPYING*` and `.cargo/config*`, anywhere in
the repository. They are the files that settle what its checks find in the ordinary case,
and not all that can change it. A licence text a manifest names under another name, the
file a manifest that is a link points at, what a submodule holds, a file a crate builds
with where `[bans.build]` asks after those, and a toolchain file are not among them. What
cargo-deny reads from outside the repository, the advisory database and the yank state of
a crate, changes with no push at all.

`--deps-unchanged=<from>..<to>,...` says no dependency input changes in these ranges of
commit ids. The engine takes the diff of each itself, whoever sent the flag, and the
dependency gate stands down only where that is so. Where a range changes one the gate runs,
and the run names the range and the file. The gate runs as well where there is nothing to
check: a flag with no range, an end that is not the whole id of a commit, or an id git does
not have here. The engine checks the ranges it is given and cannot tell whether they are
the ones being pushed.

The generated pre-push hook sends the flag with the repo-lints scope (`--scope infra`) for
a push that changes only registry rows, with the range of every ref it pushes. A push that
touches a dependency input, under the mock directory or not, gets the full scope instead,
without the flag, so the gate runs for it. The hook and the engine read a range against the
same list. `--scope infra` on its own never stands the gate down. A hook generated before
the flag took ranges sends it alone, so the gate runs until the next `cargo mock` writes
the hook again.

### Tests: `[test]`

`cargo mock test` runs the workspace members under cargo-nextest where it is installed, and selects which to run rather than running them all.

The members tree is the members of the workspace found as described under the directory layout, at or under `mock/`, whichever manifest holds them. Where the manifest is above `mock/` and is also a package, the root package is not among them: a bare run names the members with `-p`, and selection takes the same members, so a failing member is never passed over for a root package that has no tests. A run whose `--exclude` names every one of those members runs no members tree: it says on standard error that every member was excluded and nothing of the members was run, and the root package is not run in their place. The other trees of the run are as before, and where none is left the run ends `no tree to test`. A workspace whose members cannot be read is still run, and cargo says why it fails. Tests run with `mock/` as cargo's working directory. The history of a run under cargo-nextest is `mock/test-history/`, as for the other shape, and nothing is written at the repository's root; the run under plain `cargo test` keeps no history. A crate under `mock/tools/` is reported as unreachable only where cargo itself refuses it where it sits, with its message that the package believes it is in a workspace when it is not. A crate the workspace lists by path or glob, one it excludes, and one that declares its own `[workspace]` are run as trees. Cargo is asked from the crate's directory; no manifest text is read. A repository with no members tree, no tool or lint crate and no bench tree to run still ends `mock test` with `no tree to test`.

Selection:

- The bench tree runs when its inputs moved, or when asked. Compiling every arm is the most expensive thing the command does, so the tree is left out when its inputs match the tree as it stood when the benches last passed (recorded under `<mock>/target/`; a tree that never passed counts as moved). The inputs are the files git tracks or would track under `<mock>/benches/` (less every bench output, the run directories under `results/` that `mock bench run` writes and the files an older layout left, build output, and an untracked lockfile; a committed lockfile is an input because it picks the framework commit the arms are built at), the files of every local crate a bench manifest depends on by `path` (support crates included), the text of the arm manifests and the driver `mock bench` generates, and the workspace manifest, lockfile, toolchain pin, and cargo and nextest configuration. `--benches` asks for it and holds whatever else does; `--full` and `--no-cache` run every member whatever its record says, so `--full --no-cache` is the whole suite. `-p` names crates and leaves the tree out unless `--benches` is given too. A run that leaves it out says so on its last line, a failed run included.
- A member runs when its fingerprint moved since its suite last passed. The fingerprint is its own files (what git tracks or would track under its directory, shaders and fixtures included), every path outside it that its sources name as a `../` string literal (an `include_str!` of a content file, a directory joined to `CARGO_MANIFEST_DIR`), the shared inputs of every member compiled into its tests (their libraries, never their `tests/`), the lockfile entries the member reaches through its dependencies (so a bump of one edge reruns that edge's dependents only), the workspace's manifest, toolchain pin and cargo and nextest configuration, and the cargo config `mock test` generates from `[test.opt_level]`. A change to a member's library reaches that member and its dependents only; a change to a workspace input, that table included, reruns every member. A lockfile that does not parse moves every member, and a member the lock does not hold moves with the whole file. Cargo features that one member's dependency turns on for another are seen only through the manifests.
- Within a member that runs, an integration-test binary runs when its own inputs moved. `tests/<name>.rs` and `tests/<name>/main.rs` are each a binary, built from their own files (the modules they declare, the files their string literals name inside the member, a directory named whole, a `trybuild` glob cut at its first wildcard), what their sources read from outside, the member's library and its dependencies. A binary that passed at unmoved inputs is left out and listed as `reuse`, so a change confined to one `tests/<name>.rs` runs that binary, and a member that failed in one binary reruns only that one. A binary that ran whole and failed in some tests is kept with their names and the listing it had; the next run at the same inputs and listing runs those tests alone, listed as `rerun`, and the rest stand. Whole is judged against `nextest list`, never the exit code: a run that stopped at its first failure, or left a listed test out for any other reason, settles no binary and no member it did not cover, and without a listing a failed run settles nothing. A run with a filter that started no test while the plan left tests out ends in failure and counts what it left out; without a filter, or when the plan left nothing out, it does not. The library's own tests, the binaries and the examples move with the member's shared files. What cannot be placed widens: a file under `tests/` no binary claims, the manifest, the build script and the library move every binary; a binary that reads the environment or `file!()`, declares a module inside a macro or an inline module, or does not parse, is rebuilt on every file any binary claims; a manifest naming a test outside `tests/` narrows nothing. Environment variable values are in no fingerprint, a path built at run time from pieces none of which names it is not seen, and `--full` and `--no-cache` run every binary.
- A run builds the tests and not the examples. Without a target flag of its own (`--lib`, `--bins`, `--examples`, `--all-targets` and the rest), `mock test` passes `--tests` to nextest and to its listing, so an example is neither built nor linked to run none of its tests; an example declared with `test = true` is still a test. Checking that the examples build is a step of its own.
- The partitions of one run share a history flavour. `--partition count:n/m` does not change what is compiled, so it is not part of the flavour, and a partition settles no member, binary or failure, as any narrowed run does. A word of the command line that is no flag and no flag's value is a test name filter, as in both runners. It is no part of the flavour either, so a run with names records under the flavour of the run without them and leaves no directory named for them, and it narrows the run as a filter after `--` or an `-E` does. The generated nextest config names the heavy tests in several overrides, one binary and a bounded run of its tests each, since nextest refuses one expression naming hundreds.
- A test is heavy when its last run took `heavy_after_secs` or more. Heavy tests run `heavy_threads` at a time in nextest's `@tool:mockspace:heavy` group, and a heavy test that passed at its binary's current fingerprint is skipped as cached.
- Every test is killed after `timeout_secs`, and each run ends with its slowest tests.

Debug info. Members are built without it, and a crate gets symbols only where one is needed to trace a problem:

- A member needs symbols when its tests failed the last time they ran, when the run names it with `--debug=<crate,...>` (which also chooses the crate, as `-p` does, and runs it whether or not it passed) or `-p x --debug`. A bare `--debug` with no `-p` gives symbols to every member the run builds; `--no-debug` gives none, a failed one included.
- A crate that needs symbols gets `[test] debug` (`line-tables-only` by default, enough for a backtrace to name lines; `"full"` or `2` for a debugger). Every other crate, registry dependencies included, gets none. The plan prints a `debug` line saying which crates got symbols and why.
- The record of what failed is `<mock>/target/mockspace-test-state/failed.json`, per flavour, and is not part of the tracked `test-history/`: a failure belongs to one working copy. A gone target directory costs one run without symbols for a crate that fails again. A `--plain` run reads it, and writes only to take off the members it passed whole.
- It reaches cargo as the same generated `--config` file the opt levels use, and no manifest or cargo config is edited: a profile-wide `debug = 0` under `dev` and `test`; the same for `"*"` (every dependency; a `"*"` in a manifest or cargo config beats a profile-wide setting, and this one beats theirs); a `debug` entry for each member and each package outside the workspace that the workspace's manifest, the one cargo names, or a cargo config names for itself (a name beats both a profile-wide setting and a `"*"`), lean for the ones that need nothing; and the level for the members that need symbols. A `--config` on the command line beats the file, and a `--release` or `--profile` run is the profile you chose, so only the crates that need symbols are touched there. The environment has no spelling for one package (`CARGO_PROFILE_<P>_PACKAGE_<NAME>_DEBUG` is read as nothing), which is why a file is used.
- A cargo config file (`.cargo/config.toml` up the tree, or `$CARGO_HOME/config.toml`) or a `CARGO_PROFILE_DEV_DEBUG` that sets debug info for every build is reported by name, once per file, and overridden for the run, because cargo gives a `--config` file precedence over a config file, the environment and the manifest. `[test] lean = false` lets the manifest and those settings stand and gives symbols only to the crates named.
- Rustflags are not reached by any profile setting: `-g` or `-C debuginfo=` above none in `RUSTFLAGS`, `CARGO_ENCODED_RUSTFLAGS`, `CARGO_BUILD_RUSTFLAGS` or a `rustflags` of `[build]` or `[target.*]` in a cargo config (cargo takes one of those sources, and the configs are read only where no variable is set) give every crate debug info. They are reported by name, never overridden, and the plan line stops saying every other crate is built without debug info.
- Building a crate with symbols compiles that crate and its dependents once, since a dependency's profile is part of a dependent's fingerprint; its dependencies and unrelated crates are not compiled again, and the lean build stays in the target directory, so going back compiles nothing. A run restricted to the crates that failed builds no dependents. None of this is a fingerprint input: what passed under one setting stands under the other. The first lean run after a manifest that asked for debug info compiles the members once more, and a `cargo build` over the same target directory keeps its own, so the directory holds both.

Flags. `--full` runs every member asked for, every binary of it. `--no-cache` runs the cached heavy tests and the binaries it would leave out too. `--cheap` defers every heavy test that has passed before (a new one, or one that failed last time, still runs). `--full --no-cache` is the whole suite, for the end of a piece of work and after merging the trunk. `--plain` is `cargo test`, with the opt levels of `[test.opt_level]` and the debug info above applied the same way. Doc tests do not run under nextest, a known gap; `--plain` reaches them.

Mutants. A mutant is a cfg that breaks one thing a crate promises, kept in its source so that a test can be seen to fail when the promise is broken. `mock test --full`, or `mock test --mutants`, runs the tests of each member once more under each mutant it declares, and fails naming every mutant that no test turned red for.

- The declaration is the one the compiler asks for: an entry of `check-cfg` in `unexpected_cfgs` whose cfg has the word `mutant` among the words its underscores divide it into. Each value the entry gives is a mutant, and a cfg without values is one; `values()` and `values(any())` name none and are refused. A cfg of another name, `loom` for one, is not run. A member that takes the workspace's lints has the workspace's mutants whose cfg its sources name, and one no member names fails a run that asks about every member. A package in a directory below a member's has its own. A cfg a build script declares with `rustc-check-cfg` is not read.
- A mutant is shown by a test that fails under it, passes with no mutant set, and fails under it again. The line of the mutant names the test, or its binary alone where the binary has no harness and lists no test. Where what failed says nothing of the mutant, the rest of the tests are run and any other of them may show it; the line then names the first only where none does. A test that passes the second time is unsteady, and one that does not pass with no mutant set says nothing, because it fails there as well or because it is not there at all, and each fails the run. So does a mutant every test passes under, and one the crate or its tests do not build with: a test that does not build has turned nothing red. A test that ran past `timeout_secs` is not run a second time.
- The ui cases of `trybuild` are built with the cfg too, those of a proc macro among them. A script written for the run adds the cfg to each call of the compiler for the one package, its build script included. It is the `RUSTC_WORKSPACE_WRAPPER` of the crate's own build, so nothing outside the workspace is built again there, and the `RUSTC_WRAPPER` of any cargo a test starts. A compiler wrapper the caller has in `RUSTC_WORKSPACE_WRAPPER` is called by it. One in `RUSTC_WRAPPER`, a compiler cache for one, is off in these builds, and one that only a configuration names is not called. `TRYBUILD` is taken out of the environment, so no case rewrites its expected text, and `insta` and `proptest` are told to keep no snapshot and no failing case. Another tool that writes what it saw into the sources does so with a mutant set as well.
- A mutant in code that a feature turns on is compiled only where the feature is on. `[test.mutant_features]` names, for a member, the sets of features its mutants are run under besides those of the command line, each as `--features` takes it. A mutant is shown where one of them shows it.
- What showed each mutant is kept in `<mock>/target/mockspace-test-state/mutants-shown.json`, and is asked first the next time: its test binary alone is built and the one test run. Where it does not turn red the whole of the crate's tests are run. The record says where to look and never what the verdict is.
- The first run of a crate builds all its test binaries once for each mutant. The builds are in `<mock>/target/mockspace-mutants/` and are removed after each crate, whatever `--target-dir` the line gives the members. A cargo that a test starts under a mutant builds there too, whatever `[env]` a configuration or the line forces for where builds go. One that is told a directory by the test itself, by a `--target-dir` of its own for one, builds in that and leaves the mutant in it. Two runs over one tree do not run mutants at once: the second waits. The output of each run is kept under `<mock>/target/mockspace-test-state/mutants/<crate>/`, which a line that says a mutant is not shown names. Under nextest the trials run in a profile of their own, as the one the line names but for the report, so the repository's reports hold the members' run alone.
- A run without `--full` or `--mutants` says how many it left out. So does one whose members failed, and a `--full` narrowed to some tests or some targets, since a part of a member's tests cannot say that no test shows a mutant; `--mutants` so narrowed is refused before anything runs. `-p` and `--exclude` choose the members as for the tests.
- The tests run under the same runner as the members. `cargo test`, where nextest is not installed or with `--plain`, has no limit of time, and a mutant that never ends hangs there. Doc tests are not run under a mutant. A mutant that only another member's tests see is not shown. The tool crates, the lint crate and the benches have none run.

```toml
[lints.rust]
unexpected_cfgs = { level = "warn", check-cfg = [
    'cfg(mutant_no_carry)',
    'cfg(parser_mutant, values("no_escape", "no_limit"))',
] }
```

The readiness report. The tests row of `cargo mock check` is the verdict of `mock test --read-only`, started as the running engine's own executable with the arguments that name the mock directory and the lint-rules dependency it was started with, never through the launcher, so the row speaks for the engine that runs the report and not for the one the pin names. `--read-only` is the mode of the verb the report asks for: it selects and runs as the verb does and reads the records, and it writes no record to `<mock>/test-history/`, pushes none to a ref of `origin`, starts no maker tool and regenerates nothing in the tree, so the report leaves the tree as its git row found it. What it writes goes under `<mock>/target/`, the lint crate and its copy among it, and the next `mock test` runs again what moved and records it. The row tells its three outcomes apart by the exit code of the verb and by nothing a message says: `mock test` ends 0 when every tree passed or stands, 1 when a tree failed its tests, 3 when there is no tree to test and 4 when it could not run at all (the lint pack would not build, the record stops nextest). The row passes on 0, fails on 1, is a warning on 3 and fails on 4, saying it could not run. A verb that cannot be started, or ends by a signal or with another code, is a failed row that says so and gives the error or the code. The verb's environment has none of the variables a git hook sets (`GIT_DIR`, `GIT_INDEX_FILE`, `GIT_WORK_TREE` and the rest that begin `GIT_`), so a report started inside a commit or push gate tests as one started by hand. The whole output of the verb is kept in `<mock>/target/mockspace-check/tests.log`, rewritten by each report. A failing row names that file, each tree the verb reported as failed and, for a member, the tests the record holds as failed, each with its binary. The report starts no `cargo test` of its own and keeps no second reading of what stands. It costs a test run where something moved, which is more than the build row beside it (`cargo check`) costs: it builds and runs every test binary that moved, the tool and lint trees every time, since they have no selection, and the bench arms when the bench inputs moved. It does not run the doc tests that a bare `cargo test` did, and neither does the verb under nextest. Both verbs start one cargo at a time and keep no limit on builds of their own. How many compile at once is what `CARGO_BUILD_JOBS` or `build.jobs` in cargo's configuration say, which reach every cargo the verbs start, the build of the lint library included, and a machine with little memory sets one of them.

What goes to cargo and what to nextest. A word after `test` that cargo reads goes to cargo, in the sense cargo gives it. A word only nextest reads (`--no-capture`, `--retries` and the like) goes to a nextest run and to no `cargo test`: a tree that runs under plain `cargo test` (the tool and lint trees always, the members under `--plain` or where nextest is not installed) never gets it and its line says which word it left out, and where no tree of the run is under nextest the word is refused before anything runs. `--profile` is read by both and means different things. It is cargo's profile under either runner, as the debug-info paragraph above has it, where a `--release` or `--profile` run is the profile you chose: under nextest it is given as `--cargo-profile`, and the plan's `profile` line says so and names `-P`, with the environment variable `NEXTEST_PROFILE`, as nextest's own profile, which the verb leaves alone. A caller who gave a nextest profile as `--profile ci` meets the cargo profile `ci` where the manifest declares one and cargo's own refusal where it does not. The flavour a run is recorded under is the profile that was built and not the words that asked for it: `--profile dev-nda`, `--profile=dev-nda`, `--cargo-profile dev-nda` and `--cargo-profile=dev-nda` record in one directory, and a record kept under another spelling's directory is not read for that profile and costs one rerun. A named profile is a profile of the workspace's manifest. It goes to the members tree, and to a tool, lint or bench tree only where that tree's own manifest declares it; the other trees are built in their own test profile and say `profile <name> not declared here` on their line. `--release` goes to every tree. Every `cargo test` a test verb starts, the plain path of `mock test`, the tool and lint trees and each crate of `mock bench test` among them, is given `--no-fail-fast` unless the caller gave it, since cargo and nextest each refuse the flag given twice, so a binary that fails or aborts does not stop the binaries after it. Stopping at the first failed binary is not offered.

`cargo mock bench test [<name>...]` runs `cargo test` in each crate of the bench tree that a name selects, or in every crate where none is given, one after the other, and prints a line for each crate and a summary. A flag that takes a value takes the next word as it, wherever it stands, so `--test <t>` or `--features <f>` never selects crates by the word. What both verbs share is one table of the flags of `cargo test` and `cargo nextest run`, each with whether it takes a value. `mock test` reads from it the flags that `nextest list` also accepts, which choose what is built or listed, and leaves out those that only shape a run (`--jobs`, `--message-format`, `--retries`, for instance), which make that listing refuse; `mock bench test` reads the whole table. A test compares the table with what `cargo test --help` and `cargo nextest run --help` of the installed tools list. The verb reads cargo's standard output and standard error as one stream in the order they were written, and splits it at each `Running <target>` and `Doc-tests <crate>` line. A section that ends in its `test result:` line is counted from that line. A section that announced `running <n> tests` and has no `test result:` line is one failed binary, whatever cargo's exit status says: the tests it printed a result for are counted by their results, the rest of the announced tests are counted as aborted (announced less reported), its crate counts as carrying tests, and the line of its crate names the target and how it ended, from cargo's `process didn't exit successfully` line (a signal or an exit status), or as ended with no result line where cargo says nothing because the binary exited with code 0 itself. A target without a test harness (`harness = false`) prints no count and no result line, so it carries no tests, and it is a failed binary only where cargo says its process did not exit successfully; it is named the same way. The summary carries the aborted count as `<n> aborted`. A crate fails where a binary of it failed, and where cargo fails in a way no section shows, a build that does not compile for one, which its line says with cargo's status.

The record is tracked: `<mock>/test-history/<flavour>/<member>.json`, committed with the work that produced it, so a fresh clone or container starts from the last green run. The fingerprints are digests of contents and repository-relative paths, so a pass recorded on one machine stands on another. Only tests near or over the heavy threshold are kept, with each test binary that passed and the fingerprint it passed at, and a file is rewritten only when what it says changed. A test or binary that no longer exists is dropped from the generated nextest config and pruned from the record on the next run that runs something, found by asking nextest what it lists (the build flags you passed, and none that only shape a run). Where that listing cannot be had, a failing build for one, the run says so and drops nothing, and a record naming a deleted binary can still stop nextest until the build is mended. A `--features` run keeps its own flavour directory. A run writes and removes only the files of the members it ran, in the flavour it ran in, plus those of members the workspace no longer has, so a run for one member leaves every other file as it was.

Merging. `.gitattributes` sends `<mock>/test-history/**/*.json` to the `mockspace-test-history` merge driver (`cargo mock merge-test-history`), which `cargo mock` registers in the clone's git config (and, with `cargo mock register-drivers --global`, in the user's) beside the registry's, so two branches that both moved a member's file merge without a conflict.

- A member's green record, and a test binary's recorded pass, stays where both sides hold the same one or only one side moved it from the base, and is dropped where both moved it to different values, because neither fingerprint is the merged tree's; the next run records it. The driver never picks between two greens that both moved.
- Per-test results and timings are unioned; where both sides timed a test the later measurement is kept: the side that moved it, else the side that last changed the file later, else the longer timing.
- Two files of different versions, members or flavours, or one that is not a record, are refused with a message and the path stays conflicted.

The pre-commit hook runs `cargo mock check-test-history` for a commit that stages one of these files. A commit that nulls a member's green record while touching none of its inputs (its directory, the directories of the members compiled into its tests, the paths its sources read from outside, the workspace-wide files) is refused, naming the member; a run cut short by a container restart or a full disk leaves that. A merge commit whose nulled green is one the driver's rule drops is not refused.

The record can instead be kept on a git ref, out of the tree and every commit. `[test.history]` declares it; the empty table keeps it on `refs/heads/mock/test-history` of `origin`, and `remote`, `namespace` and `form` (`"branch"` or `"ref"`) change where. A run reads the ref once at its start and writes its records back as one commit at its end; when another writer got there first it merges the files with the driver's rule above. A ref that cannot be fetched is an error said aloud: the run goes on with every member running and records nothing, and never takes the failure for an empty history. The write names only the members the run covered and those the workspace no longer has. The commit hook does not see a ref, so the writer asks what `check-test-history` asks of a commit: it refuses a write that removes a member's green record while the member's fingerprint is still the one the record was made at (a run cut short or a flaky test leaves that), and asks again of the winner's state when another run pushed first. `check-test-history` itself covers a record kept in the tree only. Without the table the record stays in `<mock>/test-history`.

```toml
[test]
heavy_after_secs = 10    # a test this slow or slower is heavy
heavy_threads = 1        # how many heavy tests run at once
timeout_secs = 900       # a test still running after this long fails
commit = "off"           # a lint level: warn runs `mock test --cheap` on commit, error also blocks
lean = true              # build every crate without debug info unless it needs symbols; false leaves the profile alone
debug = "line-tables-only"  # what a crate that needs symbols gets: 1, 2, "limited", "full", "line-tables-only" or "line-directives-only"
work_marker = "MOCK-WORK"  # first word of the stderr line a test prints to report its work, `MOCK-WORK <unit> <n>`

[test.opt_level]         # optional: the opt level a member is built at under `mock test`,
                         # nextest or `--plain`; a name that is no member is ignored
sim-core = 3             # 0 to 3, "s" or "z"; members not named keep their manifest's

[test.mutant_features]   # optional: the sets of features a member's mutants run under
parser = ["strict", "strict,unicode"]

[test.history]          # optional: keep the record on a git ref instead of in the tree
remote = "origin"       # the git remote it lives on
namespace = "test-history"  # its name under refs/heads/mock/
form = "branch"         # "branch" (refs/heads/mock/<namespace>) or "ref" (refs/mock/<namespace>)
```

Every nextest run of `mock test` (not `--plain`, which hands the run to `cargo test` and writes no report) writes one row per test (name, binary, seconds, outcome, machine class, profile, test threads, load before and after, and a work count where the test reported one) as a shard under `<mock>/target/mockspace-test-state/timings-spool/samples/<yyyy-mm>/<machine-class>/`. A test reports work by printing `MOCK-WORK <unit> <n>` on stderr, `ticks 1200` for instance; `work_marker` renames the first word. Nextest is told to keep a passing test's stderr for this.

### Bench runs: the record of the machine and the interval of a row

Each cell a bench run measures has a directory of its own under `results/`, and its `meta.json` is the cell's record. It is written once, after the samples and before the report and the `after_cell` hook, so the hook reads it. The keys it has always had keep their meanings and their values as numbers and strings, though the text of a number may change, `2` and `2.0` being one number: `cpu`, `os`, `rustc`, `git_commit`, `timestamp`, an integer, `counter_freq`, `framework`, `machine_class`, `run`, `cpus_online`, `load_1m`, and `build_profile` where the tool passed one; `load_1m` and `timestamp` are taken at the end of the cell, after its last timed pass. Beside them a record holds two groups of keys, each whole or not at all: `analysis`, each arm's numbers; and `observed`, the readings of the machine, with `config.quiet`, the bounds the bench declared, and `execution.quiet`, the verdict. Within a group every key is present, and a value not read is `null`; zero is a value. A record without `analysis` sits beside a row of the older kind described below, and a record without `observed` was written by a harness that took no reading.

`observed.start` is read right before the cell's first timed worker process starts, after validation, the builds and the throwaway spawn, and `observed.end` right after its last timed worker process returns; `observed.window_s` is the seconds between them, from a monotonic clock, so the window is the timed passes and nothing else. Each reading holds `cpu_pressure_total_us`, the `some` total of `/proc/pressure/cpu`; `load_1m`; and `processes`, the count, among the processes `/proc` lists to the driver, of those whose name is on the bench's `processes` list, other than the driver, its ancestors and its descendants, found from the parent of each process in the same reading. A process's name and parent come from `/proc/<pid>/stat`, read from its last `)` since a name can hold spaces and parentheses, and a name on the list longer than fifteen bytes is compared on its first fifteen bytes, which is all the kernel keeps of a name. Which processes `/proc` leaves out of its list, in a container or where it hides other users' processes, has not been measured; the count is of those it lists. The pressure and the processes are read on Linux only, and the load where it was read before, `/proc/loadavg` or `sysctl` on macOS. A value not read is `null`, and so is one from a file that is missing, that fails to read, or that holds no total. `observed.window_cpu_pressure` is the growth of the total over the window as a percent of the window, and `null` where either total is `null`, where the window is zero, or where the end total is below the start's. Nothing separates out what the bench's own processes add to the total, so a `threaded` bench's own processes may raise it. The total grows in steps whose size has not been measured, and two reads microseconds apart have read the same total, so the mean over a window far shorter than a second may read zero on a busy machine: such a window's mean says little.

A bench says what it needs of the machine in `[quiet]` of the root `bench.toml`. A `quiet` table overrides it for one bench where `timing` is overridden, in a `[bench.<name>]` section or in the bench's own `bench.toml` in the nested form; a sections-form member's own `[quiet]` overrides the root's for its sections, as its `[timing]` does; and a `quiet` in `[sweep.<name>]` overrides it for one sweep. The levels merge key by key, as `timing` does: a key a level leaves out is the one above it. The list `processes` is one key and is replaced whole, and where no level names it, it is `cargo` and `rustc`. No bound ships by default, and a bound left out is not compared.

```toml
[quiet]
cpu_pressure_max = 10.0                # percent, over the window
processes_max    = 0                   # at the start and at the end
processes        = ["cargo", "rustc"]  # the default list
```

`cpu_pressure_max` is compared with `observed.window_cpu_pressure`, and `processes_max` with the `processes` of the start and of the end. The load average is written and bounds nothing: it is a one-minute average, so at the start of a cell it still holds the minute before it. An unknown key, and a negative or non-finite bound, are refused when the configuration is read.

The bounds as resolved for the cell, and the list, are `config.quiet`. `execution.quiet` holds the `verdict` and `checks`, one entry for each comparison: the bound, the reading it was compared with (`window`, `start` or `end`), the limit, and the value, `null` where the machine gave none. The verdict is `undeclared` where the bench declares no bound, `unmet` where some value is over its limit, `met` where none is over and at least one check has a value, and `unknown` where bounds are declared and no check has a value. A value equal to its limit is within it. A check with no value takes no part in the verdict and stays in the list, so a reader sees what a `met` rests on and can work the verdict out again from `checks` alone. The driver names, once a run, each declared bound it reads nothing for, and names each cell that is `unmet`; a bench that declares only a pressure bound is `unknown` anywhere but on Linux.

A cell that is `met` or `undeclared` writes its row to `summary.tsv` as before, and so, for now, does one that is `unknown`. A cell that is `unmet` writes no row, as a cell whose `after_cell` hook fails writes none: the regression check reads nothing of it, the index counts it among the cell's runs and links its report but takes its table of the latest run from the newest run with a row, and the generated bench documents read no row of it. Its record keeps the readings, the verdict and each arm's numbers. The verdict does not change the exit status; an `after_cell` hook can read it from the staged `meta.json` and fail the cell where a bench wants that. A cell is never refused: the window's check is known only after the measuring.

Each arm's numbers are at `analysis.<arm>.warm`, under the name the arm exports and the mode its row carries: `median_ns`, `ci_lo_ns`, `ci_hi_ns`, `workers`, `workers_short` and `coverage`. `median_ns` is the median of every warm batch, the one median the harness has, which its highlights and its report print as well. The width of the interval comes from the worker processes: the warm batches of one arm in one worker process, told apart by harness run, pass and cooldown, which is why a value listed twice in `cooldowns_ms` is refused. Each worker process's median is the median of its warm batches. From two to five worker processes, `ci_lo_ns` is the least worker median and `ci_hi_ns` the greatest, and `median_ns` always lies between them, since the median of all the batches never lies outside the least and the greatest median of the worker processes they come from. From six, the worker medians are bootstrapped once with the cell's seed, and `ci_lo_ns` is `median_ns` less the distance from the worker medians' median down to the bootstrap's 2.5th percentile, `ci_hi_ns` `median_ns` plus the distance up to its 97.5th. `coverage` is the coverage the interval is built for, of the median of a worker median: from two to five, 1 - 2^(1 - n), exact where the worker medians are alike and independent, which is 0.5, 0.75, 0.875 and 0.9375; from six, 0.95, the bootstrap's and nominal. `workers` counts the worker processes with at least one warm batch, and `workers_short` those among them that stopped before their last batch at `max_call_us`, which count with the batches they finished. One worker process gives its median as both bounds and a `coverage` of `null`: no interval. In simulations where every worker process carried a shift of its own as large as the batch noise, these bounds held the true median in 0.73 of the draws at three worker processes and 0.93 at five, and the bounds from six in 0.92 at ten and 0.96 at thirty, each figure to within about 0.02 to 0.04; they have not been shown with skewed shifts, larger ones, or a shift per harness run or per cooldown on top of the worker's. Where the batches of one worker process share a shift, an interval over batches is narrower than what a rerun shows, which is why the width is taken from the worker processes.

A row's median and bounds are its arm's entry, written in the shortest form that reads back as the same number. `summary.tsv` keeps its header and its nine columns (`timestamp`, `git_commit`, `benchmark`, `variant`, `n`, `mode`, `median_ns`, `ci_lo_ns`, `ci_hi_ns`), and a row's `workers` and `workers_short` are read from the `meta.json` in the same run directory. The table the driver prints takes its medians from the same entries. The report's comparison table prints each arm's median and interval from the same computation, and its heading and column name the interval over worker processes; its differences with the baseline, their 95% interval, their tests and the correction for testing many pairs stay over paired batches, as its heading says, and whether a shift of each worker process makes that interval narrower than a rerun shows has not been measured. A report regenerated from a run's files runs the same computation over the samples file with the configuration it reads, so it matches the record where that configuration has not changed. A number quoted from a run is quoted with its verdict, its `workers` and its `coverage`.

The regression check flags where an arm's current lower bound lies above the median of the upper bounds of its last five rows. With bounds of this kind on both sides and two to five worker processes, that is the current least worker median lying above the median of the past greatest ones: every worker median of the run above where the past ones typically reached. For example, worker medians of 100, 101 and 103 ns give a lower bound of 100 and an upper bound of 103, and a later run with the same spread is flagged once its least worker median passes 103, that is, once its median passes 104. From six worker processes, it is a median that has risen by more than the current lower distance and the past upper distance together. A row from one worker process has its median as both bounds, so the check flags it at any rise of its median above the median of the past upper bounds, and as a past row it lowers what the rows after it are compared with: a bench whose history the check is to read runs two worker processes or more. Before this the lower bound was the median, so the check flagged a median that rose past the median of the past upper bounds over batches, a far smaller move wherever batches share a shift. A row written before this has the median of every warm batch, as now, and an upper bound over batches. Its `ci_lo_ns` is its median wherever a per-bench driver wrote it, in a run's summary or in a ledger, and a lower bound below its median in a ledger written before that driver; a migrated row holds what its ledger held, and the row does not say which. Over a window that still holds such rows, the check compares the current lower bound with upper bounds over batches.

What a caller does before it starts the driver, such as waiting for the machine on terms of its own, and which runs an analysis takes in, are not the harness's. The harness holds the readings, the bounds a bench declared and the verdict.

### Bench runs: measures beside or instead of time

A measure is a named quantity a run records of an arm: a name, a unit, what its value depends on and which way is better. The time of a call is one, and so are the instructions and cycles the hardware counters give where they are armed; those three are the harness's own and are read as before. An arm declares more of its own and reports one value of each per seed: the error of an approximation against a reference, a count, the memory it peaked at, recall, a settle time in simulated seconds. A bench may time its arms and record their measures, or record measures alone, which makes it an experiment.

An arm declares its measures as a `static` list of `Measure` values in `mockspace-bench-core`'s `measure` module and exports them with `export_measures!`, giving the list and a function `fn(seed: u64, input: &[u8], n: usize) -> [f64; K]` that returns one value per declared measure, in the list's order. The input is the bytes the bench's routine built from the seed, as a timed call gets them, and `n` is the point. Every check that can be made before the arm runs is made by the compiler: a name that is not lowercase `snake_case` of at most 48 bytes, a unit with a space, comma, quote or backslash or of more than 16 bytes, a name declared twice, one of the harness's own three, and a function returning another count than the list holds, each fail the build of the arm. What the harness reads from the arm it checks again on load, since a hand-written export passes no compiler of ours.

A measure is declared to depend on the seed alone (`Depends::Seed`) or on the machine (`Depends::Machine`). One that depends on the seed alone has the same value at a seed on every machine, so runs taken on several machines at one commit add seeds to one pool instead of repeating each other; the harness holds it to that by measuring each of the first `determinism_check_seeds` seeds of a run twice and refusing the arm where a value moves. One that depends on the machine is read as a time is, within one machine class. Two arms of a cell that declare one name declare one quantity, so a cell where they disagree on its unit, its dependence or its direction is refused whole before it is timed or measured, naming both arms and the measure, and the run fails whether or not the bench is `required`. The declarations are read from every arm that exports them after validation and before the timed run, so an arm whose declarations do not read refuses its cell the same way.

The seeds are a sequence the cell's master seed opens: the seed at index `i` is SplitMix64 over the master advanced by `i`, so every index has its own seed and two runs measuring an index measure the same seed. A bench measures `seeds` indices per run, 16 where it names none, and zero does not parse. A run takes the first block of that many indices no earlier run of the cell at the same commit and master seed measured and wrote a measure summary of, on any machine class, as the cell's results hold them, so the block of a run its hook failed is measured again; `cargo mock bench run --seed-block <k>` takes block `k` instead, which is how several machines running at once each take their own seeds; a block whose indices run past the last `u64` is refused before anything runs. A block measured twice adds nothing to a pool and costs only the time.

Each arm that exports measures is measured in a worker process of its own: after the timed passes in a timed bench, and as the whole run in an experiment, `timed = false` in its `bench.toml`. An experiment's arms export `bench_name`, `bench_abi_hash` and their measures, and no timed entry; their outputs are not compared byte for byte, since each answers with its measures, and the machine is read around the measure pass in place of the timed passes. A value that is not finite refuses its arm. An arm the measure pass refuses fails the run in an experiment, as an arm refused before it runs does, and in a timed bench is a validation drop, failing the run where the bench is `required`.

A run directory gains two files where an arm declares measures. `measures.csv` holds every value, `variant,measure,seed_index,seed,value`, each value in the shortest form that reads back as the same number. `measures.tsv` holds one row per arm and measure under the header `# measures_v1`: the timestamp, the commit, the cell, the arm, the point, the measure, its unit, `seed` or `machine`, `lower`, `higher` or `neither`, the count of seeds, the median with the bounds of its 95% bootstrap interval over the seeds, and the mean, least and greatest value. It sits beside `summary.tsv` and changes nothing of it. An experiment writes no `samples.csv` and no `summary.tsv`. The record, `meta.json`, gains the group `measures`: `timed`; `harness`, the measures the harness read itself (`time`, and the counters where a sample carries them); `catalogue`, every declared measure by name and each arm's list; `seeds`, the master, the first index and the count; `analysis`, each arm's entry of each measure (seeds, median, `lo`, `hi`, mean, min, max and the means of the lowest and highest fifth) with each arm's difference from the baseline; and `dropped`, the arms the pass refused with why. The report closes on a section per measure with each arm's distribution, and each arm's difference from the baseline paired by seed: the median of the per-seed differences, its 95% interval where three or more seeds pair, and whether it is better, worse or not shown, by the measure's direction.

A cell whose `after_cell` hook failed it writes no `measures.tsv`. A cell whose machine was not quiet enough writes the rows of measures of the seed alone and withholds those of measures of the machine, since how busy the machine was moves a time and never a value the seed fixes. The history check reads a row against the last five rows of the same arm, measure and point: for a measure of the machine those of the same machine class, for one of the seed those of other commits on every class, since a run of the same commit measured other seeds of the same quantity. A row is printed as a regression where its interval lies wholly past the median of the past bounds on the worse side, its lower bound above the median of the past upper bounds where lower is better, its upper bound below the median of the past lower bounds where higher is better; a measure that ranks neither way is never one.

Pooling is a reading across runs, never a file: a run is written once. Only what a run's history took in pools, the values of an arm and measure its `measures.tsv` holds a row of, so a run its hook failed adds nothing and a run on a busy machine adds its measures of the seed and none of the machine. A run with a measure summary whose record, summary or values do not read is named as the error, never left out. `results/INDEX.md` holds, per cell, its measures at the commit of its newest run, each arm's measure of the seed pooled over every run of that commit on every machine class with one value per seed, and each measure of the machine pooled per class with every value kept, with the seeds, runs and classes behind each and the count of conflicts, seeds two runs measured differently under a declaration that they cannot differ, the earlier run's value standing in the pool. A number quoted from a pool is quoted with its commit, its seeds and its classes.

### Registry on a git ref

The registry is the `*.toml` files under `<mock>/registry/`, and by default it is that directory in the tree. A directory of it can instead be kept on a git ref, so its rows move without a commit in the work tree:

```toml
[[registry.store]]
dir = "ticket"           # the directory under <mock>/registry/ the ref holds
namespace = "registry/ticket"  # optional: the ref is refs/heads/mock/<namespace>; this is the default for dir = "ticket"
remote = "origin"        # optional
form = "branch"          # optional: "branch" (refs/heads/mock/...) or "ref" (refs/mock/...)
```

A key the declaration does not read refuses the config, as it does in `[test.history]`, and `dir` is required here and refused there. The tree's copy of a mounted directory is ignored, and a row says it was declared where it would sit in the tree. Every `cargo mock` fetches a ref it reads and fails, rather than reading an empty registry, when it cannot. A write to a ref goes through one writer, which reads what it writes back through the carrier of table files and the gather, as the loader would read it, and refuses any refusal or finding of the registry checks that it would raise more often than before the write: a file that is not TOML and a row without an `id` among them. When another writer moved the ref first, the registry merge driver settles it row by row, the checks run again on the result, and a row changed two ways on both sides is not merged. `cargo mock registry-append` writes through the same writer, and does not ask a delegate hook about a row kept on a ref, since a hook edits the tree. The writer reads rows and not documents, so a write that removes a row a generated document names is let through. The next generation run (`cargo mock`) reports the dangling reference; a commit concluding a merge and the post-merge and post-rewrite hooks run generation and report it too, a plain lint-only commit or push does not, and a write to a ref makes no commit.

### The registry index

The registry index is what is derived from the registry's sources: for each source one entry, the rows its carrier read of it, encoded by postcard. An entry is found again only under the content the source has. A source on a directory is keyed by a digest of the bytes the load read, and one on a mounted ref by the blob id the ref's tree names, listed once at one tip and read at that tip. A source whose entry is found is not carried, and on a ref is not read; any other is carried, typed and kept, once its carrier refused nothing. A record that does not decode is no entry. Typing, the close and the check run over the rows on every load, whether they were carried or taken from an entry.

`cargo mock registry-index` builds the index whole: it loads the registry through it and keeps every source it carries. The first call carries every source, and each call after it carries only the sources whose content has no entry, keeps those, and says so on one line: `registry index: carried C of L sources, K from the index`. The verb is gated by no bench, since building the index is not reading it.

The index has a store of its own, the code of the store of saved verdicts opened beside the lints' store, in a directory named like it with `-registry-index` after it. A run of the lints opens no record of the index, and a record of the index is bytes of any byte, which the store keeps whole. `MOCKSPACE_NO_VERDICTS=1` turns the index's store off with the lints', and the verb then says it carried every source and kept none. A rebuilt engine is a new salt, so it finds nothing kept until the verb has built the index again.

A run of the engine, a query, the rows gate and a tool read through the index only where a constant of the engine, `KEEPER_RUN`, names a run of the bench `registry-cold`. Every load of the engine takes its keeper from `registry::keeper_for_run`, which answers none unless the constant names a run, and for a project that mounts a ref only where that run also holds `ref_check` and `ref_index_warm` and they passed. Where it answers none, a load carries every source and neither reads nor writes the index, so the index is as current as the last call of the verb, and the next call that reads it carries what changed and says so.

The gate is a test of the engine, `the_constant_names_a_run_where_and_only_where_the_committed_runs_pass_the_gate`, and the constant names a run only where it passes. It holds every run of `registry-cold` made from the code the tree holds: a run marked `-dirty` never counts, and one counts only where none of the bench's build inputs differs between its commit and the tree. Those are the inputs of that one bench, the files its arms compile in by `#[path]` among them, with the manifests generated for its arms and the lock entries of the packages its own crates resolve to in place of the locks whole, so another bench or a bump of a crate it does not build is no change. A run made again does not replace one that failed: every run that counts must pass. At every point the bench declares a run passes where:

- every cell is `met` under a declared `cpu_pressure_max` of at most 10 and `processes_max` of at most 2;
- the upper bound of the 95 per cent interval of `registry_index_warm`, `index_warm_churned` and `index_warm_rollover`, each, is at or below the median of `registry_check`;
- a first run, `index_cold`, costs over the check from nothing at most ten warm runs' saving, the bound being the gate's own and no key of a bench's config.

Where the constant names a run and the tree changed an input of that bench since, the test is red, names the inputs that changed, and says the two ways on: run `registry-cold` again and commit the run, or name no run. Nothing else reports it, and a run of the engine says nothing of it.

The constant names none. A run that counts and has a cell `unmet` for the machine's load is refused by the gate; the comparisons of that point are kept as results and say nothing of the index.

### Directories on a git ref

A directory of the mock directory other than the registry can be kept on a git ref too, so its files move without a commit on any branch. Each is a `[[data_ref]]` table in `mockspace.toml`:

```toml
[[data_ref]]
namespace = "research"   # the ref is refs/heads/mock/research
path = "research"        # the directory under <mock> the ref holds; one ref holds one directory
instance = "research"    # optional: where it is placed in the tree, default the same as path
remote = "origin"        # optional
form = "branch"          # optional: "branch" or "ref"
```

A key the table does not read refuses the config, and so does a namespace declared twice or shared with a registry store or the test history, a `path` or `instance` that is, or lies inside or around, another's, and a `path` under `registry` or `test-history`, which have stores of their own. `design_rounds` is taken only by patterns, as below. A namespace is `/`-separated parts of lowercase letters, digits, `-`, `_` and `.`. `cargo mock data-refs status|verify|instantiate|update|restore|commit|snapshot|trailers [namespace]` works the refs: `status` and `verify` read the ref as this clone last saw it and do not fetch, so run `instantiate` first to see a remote move; `instantiate` fetches a ref into its directory, and `commit` writes the directory's changes back after the repository lints pass over the tree, and commits nothing where they refuse. A ref the remote does not have yet is not born: `instantiate` makes an instance of it that holds no commit, and its first `commit` makes the ref. Where a ref has neither a tip nor an instance here, `commit` makes the ref from the directory's files; every other verb but `instantiate` and `snapshot` refuses a directory with no instance. `restore` writes again the files of an instance that are gone from disk, from the commit the instance was at, and leaves a file that is there as it is.

A table with `include` holds only some files of its directory, and the branch keeps the others. The patterns are relative to `path`, `*` stands for any run of characters inside one name and `**` for any number of whole directories, and nothing else is special:

```toml
[[data_ref]]
namespace = "templates"
path = "crates"
include = ["**/*.md.tmpl"]   # the templates leave the tree, the sources beside them stay

[[data_ref]]
namespace = "rounds"
path = "design_rounds"
include = ["*/**"]           # the closed rounds; a flat file is an open round's and stays on its branch
```

Such a table takes no `instance`, since its files lie among the branch's own. `design_rounds` is taken only this way, by patterns that reach into a directory. `cargo mock close` and `archive` then commit the flat files off the branch, leave the closed round to the ref and name the `data-refs commit` that saves it. A ref whose tip holds a file no pattern matches is refused before anything is written, and so is a write below a symlink, and an update that a file of the branch stands in the way of. A table may take the mock directory itself, `path = "."`, with patterns that each name the directory they reach into (`research/**`, `crates/**/*.md.tmpl`); a pattern that could match the config, a file of the registry or the test history, or a flat file of `design_rounds` is refused, and no other `[[data_ref]]` is declared beside such a table, since it lies around every one.

Every command but `data-refs` and the recovery ones (`clean`, `activate`, `deactivate`, `status`, `migrate`, `registry-append`) stops before it reads the mock directory when a declared ref has no instance in this clone, when an instance has none of its files on disk, and when the branch still tracks a file a ref holds. The first is answered by `cargo mock data-refs instantiate`, the second by `cargo mock data-refs restore`, the third by `git rm --cached --sparse` on the files it names.

The files of a ref are judged by the phase gates as tracked files are: the gates are told which files the refs hold and which of them differ from the commit their instance is at. The generated pre-push hook gates branches. The engine pushes a data ref with `MOCKSPACE_DATA_REF` naming it, and the hook stands down for a push of that ref alone.

A clone follows a ref with `cargo mock data-refs update`, which fetches it and brings the instance to its tip. A file changed in the clone only is kept and is still part of the next commit, and a file changed on both sides is refused, with nothing written. `status` says which state an instance is in: clean or changed, at the tip or behind it, never fetched, or left with none of its files, which happens to a worktree removed and made again at the same path.

Git treats the files of an instance as ignored and would overwrite them when a checkout reaches a commit that still tracks the same paths. `instantiate`, the first `commit` and the migration therefore write a managed block of exclusions into the worktree's sparse-checkout file, turn the sparse checkout on and set `sparse.expectFilesOutsideOfPatterns`, and `verify` fails where any of it is missing. The switch goes into the clone's common config, never per-worktree config, so a bare clone's `core.bare` stays where its linked worktrees read it, and a linked worktree can check out, fetch into and move the bare repository's `HEAD` branch as before; where per-worktree config is on already, the settings go there. Each worktree keeps its own sparse-checkout file: one with none reads every path, and one an earlier sparse checkout left behind while the switch was off is made to read every path first, since the switch would otherwise hide the branch's files it leaves out. With the block, `checkout`, `switch`, `checkout -f` and `reset --hard` to a commit from before the migration leave an edited instance file in place, and the setting keeps git from taking it for a changed tracked file there, so the forced ways back (`checkout -f dev`, `reset --hard dev`) leave it on disk too. A plain `checkout` or `switch` back is not refused either, and it takes away every file of the instance the old commit tracks, the edited one among them: the `post-checkout` hook the same three commands install copied them on the way there, so the next command says what git took, a plain `restore` writes the unchanged files again and `restore <namespace> <path>` writes the edit back. An edit made at the old commit, after the way there, is kept too: the same commands point `core.fsmonitor` at a monitor of the engine's beside the hooks, which git runs before it reads the work tree, and while the index of the worktree tracks a file of an instance it runs `data-refs snapshot` first, so the plain way back deletes nothing the copy does not hold. The monitor always answers git that any file may have changed, by the protocol version git asks for, which is what git reads with no monitor, so it changes nothing git sees; at any other commit it costs a git command one `git rev-parse`. git runs one program at `core.fsmonitor`, so a monitor of your own runs beside the engine's through [git-shook](https://github.com/orgrinrt/git-shook): where `core.fsmonitor` names a command of yours, a watchman hook or any other, `instantiate` registers it with git-shook as the entry that answers git and the engine's monitor as an entry that does not, installs git-shook's dispatch for the clone where it is not there yet, and points `core.fsmonitor` at the dispatcher; where it names git-shook's dispatcher already, or git-shook holds the hooks, the monitor is registered beside what is there. `core.fsmonitor=true`, git's own daemon, answers no program a dispatcher could run, so the dispatcher, or the monitor where git-shook does not hold the hooks, answers in its place, and `instantiate` says so. Where a command of yours is set and `git shook` does not run, `instantiate` and the migration refuse and change nothing, and `verify` names the setting; the config file is kept in the cache before any of it changes. The hooks and the monitor run the engine that installed them by its path, never the launcher on the `PATH`, which at a commit from before the migration reads that commit's pin; where that engine is gone, as after a clean of the cache, they copy the directories of the instances as they stand into the cache, never stop the git command, say so, and `verify` names them until `instantiate` writes them for the engine there is now. Where this setup refuses, `instantiate`, `commit` and the migration refuse before they write anything. A rebase of a branch cut before the migration goes the same way: its conflict on a path the migration took off the branch leaves the branch's bytes in the tree, and the copy holds the edit. A `merge` of such a branch is not covered by the block either: where the branch edited a path the migration took off the branch, git reports a modify/delete conflict and writes the branch's bytes into the tree whatever the patterns say, over an edit that was not committed. So the same commands install a `reference-transaction` hook beside the `post-checkout` one, and `verify` fails where either is missing or where a hook of your own stands in its place. A hook of your own found there, git-lfs's `post-checkout` among them, is never overwritten: the same commands chain it, moving it beside the engine's as `<event>.chained`, and the engine's hook runs it first with the same arguments and input and exits with its status, then makes its copy; it names it on a `# chains:` line, for a tool that keeps a hook of its own to write there instead. Only where that place holds another hook too do they refuse, naming both. Where `core.hooksPath` points at the gate's directory, the gate's hooks of the same names hand over to them, and `verify` fails where the directory `core.hooksPath` names would not reach them. Git moves `ORIG_HEAD` before it writes the tree in a merge, and the hook then runs `data-refs snapshot`, which keeps every file of each instance as it is in the local ref `refs/mock-backup/<namespace>`, one commit for each distinct state, under a directory named by the instance's record, which `git show refs/mock-backup/<namespace>:<record>/<set>/<path>` reads. A reset and a rebase move `ORIG_HEAD` after they write, so for those the copy that counts is the one taken before them. Under the reftable backend the ref is locked while the hook runs, so the copy is made as objects and named in a file beside the instance's record, and the next command folds it into the ref. Every `data-refs` command and every run that reads the refs copies the edited files too, and the ref is never pushed.

Before the engine writes over, changes or removes a file it did not make in the same command (a file of an instance, the sparse-checkout and exclude files, a hook, the git config, a file a migration rewrites or renames), it copies it into `$XDG_CACHE_HOME/mockspace/kept/` (or `~/.cache/mockspace/kept/`), one directory per run named by its start time and process, under the file's absolute path. Each run takes out the directories older than a day. A copy that cannot be made stops the write, and the command names the file. This is a last way back from a case nobody foresaw; the copy of an edit is the backup ref above.

The next command after git wrote over a file of an instance says so in `status`, with the two ways on, until the file holds the bytes from before again. A file git wrote is one that is gone, one that holds bytes a commit holds, as they are or as git stores them through the filters its attributes name, and one that held an edit and was edited again while the branch's index still holds it as git left it in a merge. `cargo mock data-refs restore <namespace> <path>` writes the bytes from before back, after the bytes on disk are copied as an edit, and writes nothing where that copy cannot be made. `commit` does not push the bytes on disk until it is given `--accept-overwritten`, which takes them and ends the warning. An edit made after the git command and before the next engine command is new bytes and is not taken for git's, unless the index shows git wrote that path over an edit. A copy kept beside the instance's record, under the reftable backend or where the ref would not take it, is lost to a `git gc --prune=now` run before the next engine command; every look then says so, and `commit` fails, given `--accept-overwritten` or not, naming the file beside the record that named the copy (`<record>.guard` under `.git/mock-instances/`). Which files the pruned copy held cannot be known any more, and neither can what git wrote over them.

What remains is a write git makes with no move of `ORIG_HEAD`, no checkout of a commit and no engine command since the edit: `git cherry-pick` of a commit from before the migration, and a command that names the path (`git checkout <rev> -- <path>`, `git restore --source`). The edit in that window has no copy, and git has no hook or setting that refuses it; run any `data-refs` command first. At a commit from before the migration, which declares none of the refs, a `data-refs` command still keeps a copy of every file of the instances this worktree last set up, so an edit carried there is said and brought back by `restore` after `git checkout -f` or `git reset --hard` takes it on the way back. An edit git wrote over in a merge, which you then took off the index with `git rm --cached` and edited again before any engine command, is not said, and the bytes from before are only in the history of the backup ref. Because of the block, `git add` and `git rm` on an instance path need `--sparse`. Where the sparse checkout was off, the block is written into a file that starts from `/*`, and lines an earlier sparse checkout left there are dropped, after the file is copied into the cache; where it was in cone mode, it is switched to full patterns, and the command says so.

An instance holds the regular files of its directory that its patterns match, less what a `.gitignore` of the work tree keeps out, as the branch would. A file a `.gitignore` matches is never read into an edit, never committed, and never removed or written by the engine, and `status` names each one inside an instance on a line of its own (`ignored, not held: <path>`, a directory ignored whole as one line with a trailing `/`). The rules are git's own, so a `.gitignore` above the instance counts as one inside it does. The repository's `info/exclude` and `core.excludesFile` are not read. A file the ref already holds stays held when a `.gitignore` matches it later. A cache directory, one that carries a `CACHEDIR.TAG` with the standard signature (cargo writes one into every `target`), is not read either and not named, unless the ref already holds a file under it. Where `core.fileMode` is off, the executable bit of a file is the one the ref holds for it and a new file is not executable, so a filesystem that reports every file executable reads no file as changed. `instantiate` fills a directory that already holds files a `.gitignore` matches, or a cache directory, and leaves them as they are; it refuses, naming it, anything that stands where the ref has a file or where the ref needs a directory, and a fill that fails takes back only what it wrote. A file whose name is not UTF-8 is refused by name where the instance would read it, since a ref names its files as text, and one a `.gitignore` matches is left alone.

A landing is gated against the data as one clone held it, and the commit says which. `cargo mock data-refs trailers` prints a `Mock-Ref: <namespace> <hash> <author time> <digest>` line for each declared ref, naming the commit its instance is at, or `Mock-Ref: <namespace> unborn` for a ref not born yet, and refuses over an instance with changes the ref does not hold. The landing's message carries those lines. `cargo mock data-refs paired <commit>` fetches each ref and reads them back: it fails unless the commit has a line for every ref its own tree declares, and each names a commit of the ref, by hash or, where the hash is gone after a rehouse, by the one commit within a day of the recorded time whose files give the recorded digest, or says the ref was not born yet.

### Migrations

`cargo mock migrate <name> [flags] [--dry-run]` makes one named change of a repository's shape. A call names the migration and gives it everything as flags, and nothing is read off the tree to decide what to do. A migration checks that the tree is the one it was written for and refuses with the reason when it is not. The plan is printed first and names every path that would change, and `--dry-run` stops there.

| Migration | Flags | What it does |
|---|---|---|
| `directory-to-ref` | `--namespace <ns> --path <dir> [--include <pattern>]... [--form branch\|ref] [--remote <name>]` | Makes the ref from the files the branch tracks under the directory (or the ones the patterns match) and pushes it, appends the `[[data_ref]]` table to `mockspace.toml`, then takes those files out of the index. They stay on disk as the instance. |
| `round-filenames` | none | Renames design-round files that carry a legacy `YYYY-MM-DD_` prefix to the compact timestamp form. |
| `references-to-letkajenkka` | none | Rewrites every reference written in the spelling before the letkajenkka reference syntax (uppercase and file extensions in a name, `::#heading`, spaces beside a separator) in the templates, the registry data and the preset shorthands, each where the new spelling reaches the same file and line the old one did. What it reads and refuses is below. |

`directory-to-ref` refuses a directory the branch tracks no such file in, a held file that is changed or untracked, another declaration of the same namespace or path, a migration already made (the table is there and the branch tracks none of its files), and a ref whose commits do not hold what the branch tracks, which was made elsewhere and is instantiated and not made again. A run that was stopped part way is finished by the same call in the clone it ran in: it makes the steps that are missing and no other, and refuses where the directory was changed since the ref was made. A clone the seed step did not run in took no part in a run, whatever record of an instance it holds, so a fresh clone of a repository migrated elsewhere is refused as already made, even after `cargo mock data-refs instantiate` made its instance there, and `instantiate` is its way on. After it the config and the removals are one commit on the branch:

```bash
cargo mock migrate directory-to-ref --namespace research --path research --dry-run
cargo mock migrate directory-to-ref --namespace research --path research
git add mock/mockspace.toml && git commit -m 'chore: move `research` to its ref'
```

`references-to-letkajenkka` reads the `*.md.tmpl` files git lists (tracked, and not yet added and not ignored) and the ones the declared data refs hold, the registry as the loader reads it, whether kept in the tree or on a registry ref (written back to the ref), and the `extends` of every `[lints.<name>]` table in `lints.toml`, `mock/lints.toml`, `mockspace.toml` and the config the run loaded, an array item by item (`stack-lints::no-heap` becomes `stack_lints::no_heap`). Each rewrite is made at the bytes that write the reference and nowhere else, so an example inside a code fence stays as written, and a reference written with an escape is left. Each rewrite is printed, and each reference it cannot rewrite unambiguously is left as written and named. A declared data ref with no instance in the clone is refused, with `cargo mock data-refs instantiate` as the way out. Where a file of an instance was rewritten, the run says to commit it with `cargo mock data-refs commit`, since committing the branch does not carry it. A tree with nothing left to rewrite is refused as already migrated, naming what it could not rewrite, and a run stopped part way is finished by the same call. A registry file or a template that is not UTF-8, or whose name is not, is refused by name before anything is written, since a rewrite would write other bytes than it holds or miss the file.

### Lints

Per-lint severity per gate:

```toml
[lints.no-todo]
commit = "off"
build = "warn"
push = "error"
```

Which files a lint sees, on the same table:

```toml
[lints.no-todo]
include = ["src/**"]
exclude = ["**/generated/**", "*.pb.rs"]
```

Paths are the ones a lint would report, so crate-relative (`src/lib.rs`) rather than repo-relative. `?` matches one character inside a segment, `*` a run of them without crossing a `/`, and `**` any number of whole segments including none; a pattern with no `/` in it matches the basename at any depth, as gitignore does. Character classes, brace expansion and negation are not implemented. Naming a lint here is enough to ask for it, so a lint that is off by default runs if the only thing said about it is a path filter.

`include` and `exclude` apply to per-package and cross-package lints. **They are read and then ignored for repository lints**, whose dispatch has no file list to filter.

A `[lints]` section that cannot be read stops the load with a message naming the file, and the lint and the field at fault; a `lints` value that is not a table names only `lints`, since no lint is reached. It never loads partly. That covers a string where `exclude` wants an array, a param, `rule` or `rules` value of a type it does not take (the message names the key and the types it takes), a `rules` entry without `scope`, `forbidden` or `reason`, a severity or gate value that is not a name the engine knows (`file-size = "eror"`, `severity = "eror"`, `commit = "eror"`, a value under `findings`), a `lints` key that is not a table, and `[[lints.<name>]]`. The message for a misspelt value lists the accepted names. A severity takes `off`, `error`, `hard-error`, `hard_error`, `build-gate`, `build_gate`, `push-gate`, `push_gate`, `advisory`, `warn`, `warning`, `info`, `info-only` or `info_only`; a gate key takes `pass`, `off`, `info`, `warn`, `warning` or `error`. Case and surrounding space do not matter. Skipping one would run that lint on its defaults, or switch it off, and report success over a configuration nobody applied.

Which crates a lint binds, on the same table again:

```toml
[lints.no-std]
crates = ["{prefix}-dirs", "{prefix}-config"]
exempt_crates = ["{prefix}"]
```

Globs over the crate name, with the same syntax as the path patterns and `{prefix}` standing for the project's crate prefix. `crates` admits, `exempt_crates` removes and wins, and a lint naming neither binds every crate. A path filter cannot do this job, since a package lint's paths are relative to its crate and every crate has a `src/lib.rs`; this is what lets a workspace hold a `no_std` crate beside a `std` one and bind the no-std lints to the first alone. As with the path keys, naming a lint here is enough to ask for it.

The two keys reach per-package lints, which are skipped for a crate they do not bind, and cross-package lints, which are handed only the crates they bind and are skipped when that is none. **They are read and then ignored for repository lints**, the same carve-out as the path keys, and for the same reason.

One line at a time, `// lint:allow(<name>) reason: <why>` keeps a finding of that lint from that line, with `<name>` the name the lint is configured under. The runner honours it for every per-package and cross-package lint, whether or not the lint knows markers exist: on the line itself; on the plain `//` comment lines directly above the item the line belongs to, where a line inside a bracket a line above opened, such as a parameter of a wrapped signature, belongs to the item that opened it; or, where the line opens a block, on the plain comment lines directly below it, which is where rustfmt puts a marker written after a signature's `{`. A line with balanced brackets above it is its own item, so a marker over one struct field, match arm or chained call does not reach the next, and a blank line, an attribute, a doc comment or a finished statement ends the reach. The comma form `lint:allow(a, b)` names several lints at once.

Two things a marker does not reach. A finding about the crate as a whole, such as `file-size` naming a file in its message, has no line a marker could sit on and stands; the way to change that is the lint's own configuration. And a lint that reads the marker itself as an input, such as `no-self-define`, which demands an explanation of a certain length beside it, decides on its own terms: a bare marker there is a finding, not an allow.

Levels: `off`, `info`, `warn`, `error`. The five built-in design-round lints (`changelist-required`, `changelist-doc-gate`, `changelist-lock`, `changelist-immutability`, `changelist-seal`) are on at `error` by default, and a project turns one down only by saying so in its own config. `changelist-seal` refuses, in the active round, a locked changelist holding nothing but a bare title and an unlocked changelist beside a locked one of its kind; in a closed round directory, any unlocked changelist and any bare-title lock not yet committed at that path. Files a closed round already committed are not read. `lock` refuses to lock a bare title and `close` refuses a round the lint would, since `--auto-commit` commits without running a hook.

The v2 source-level directive vocabulary (`lint:allow`, `lint:scope-add`, `lint:defer`, `lint:file-disable`, `lint:prop`) and the `[primitive-introductions]` retirement are covered in [`MIGRATION-v1-to-v2-lints.md`](MIGRATION-v1-to-v2-lints.md). Consumers picking up the v2 engine should read it once per repo.

Forbidden-imports scope rules:

```toml
[lints.forbidden-imports]
commit = "warn"
build = "error"
push = "error"
rules = [
    { scope = "my-core", forbidden = "std::*, alloc::*", reason = "no_std, zero deps" },
    { scope = "*",       forbidden = "f32, f64",         reason = "use fixed-point" },
]
```

The `{prefix}` placeholder in `scope` / `forbidden` / `reason` expands to `crate_prefix`.

The body of a `#[macro_export]` macro (also one exported through `#[cfg_attr(.., macro_export)]`) is left out of the module-path check, such as `std::*`: its tokens expand in the consumer's crate, where the path resolves, and not in the crate that defines the macro. A macro that is not exported expands in its own crate and is checked as before, and so are the `dyn` and type-name patterns.

### Tools

A project tool, or a tool a `[lint-crates]` pack ships, takes its configuration from a table named as the tool is:

```toml
[tools.tackle]
about_the_work = ["workflow"]
```

A value is a string, integer, float or boolean, or an array of them, and `{prefix}` in a string stands for the project's crate prefix. A tool declares the keys it reads, and `mock help <tool>` lists them under `[tools.<name>]`. The tool is handed the values of those keys once, when the pack loads, and runs on its own default for a key left unset.

A table setting a key the tool does not declare stops that tool from running, with the keys it does read named, so a misspelt key never passes for a value that was applied. A `tools` entry that is not a table, or a value of any other type, stops the load the way a bad `[lints]` entry does. A table naming no tool the project has is listed as matching none in the generated `catalogues` rule.

### Graph styling

```toml
[crate_colors]
primitives = "#E8EEF7 | #3A6EA5"    # "bg | fg"

[macro_styles]
define_thing = "thing | ⚙ | #FFF | #000"
```

## Lint pipeline reference

Three sources contribute rules:

1. **Built-in lints** from `mockspace_lint_rules` (sibling crate under `lint-rules/`). Universal quality lints (`no-empty-crate`, `file-size`, `undocumented-type`, etc.) and design-round state-machine lints.
2. **Custom lints** in `mock/lints/<name>.rs`. A file defines any of four entry points, and may define more than one:

   | Function | Kind | Handed |
   |---|---|---|
   | `pub fn lint()` | per-package | one package's sources |
   | `pub fn cross_lint()` | cross-package | every package at once |
   | `pub fn repo_lint()` | repository | paths, and no packages |
   | `pub fn message_lint()` | message | an authored commit message or PR body |

   `repo_lint()` is the one to reach for in a repository that has no packages, since it is the only kind whose input does not come from the package list. The engine discovers whichever are present and compiles them into one cdylib alongside the built-in lints. A run of one project tool (`mock <tool>` where `<mock>/tools/<tool>` holds a `Cargo.toml`) compiles only that tool's crate: a tool is handed paths and arguments and no lint pack, so the lints and the other tools are not built for it. That library is keyed by the tool's name and never writes the copy `mock test` tests, so `mock test` still runs the lints of the whole build. The speedup rests on a shared cargo target directory (`CARGO_TARGET_DIR`): without one, each tool is its own key directory with its own release target, a cold dependency build for every tool run for the first time. A name that a `[lint-crates]` pack also registers is found by the whole runs, which record such names in `<mock>/target/mockspace-lints/duplicate-tools`; a run of the one tool reads that file and exits 2 when its name is in it. A worktree with no file of its own, such as one made for a single errand, reads the newest one a sibling worktree of the same clone left at the same mock directory, and takes one whole build only when no worktree has one. A clash only that worktree's own tools bring in is then found by its next whole run.

   The generated crate and its build are not under the worktree. They live in a store shared by every worktree of the repository: `$CARGO_TARGET_DIR/mockspace-lints/` when that variable is set (a relative value is read against the repository root), else `$XDG_CACHE_HOME/mockspace/lints/`, else `~/.cache/mockspace/lints/`. A machine where none of those can be named gets an error and not a shared temporary directory. One directory per key holds one crate, where the key is a hash of the origin url, the mock directory below the repository root, the engine's lint-rules dependency and each pack at its resolved revision and, for a run of one project tool, that tool's name. A pack is in the key as the spec cargo is handed, a branch replaced by the rev of its tip, so a pack given by `path` is in it as that path and nothing its own manifest pins is; a tool crate is not in the key at all, and is written into the crate as a path dependency of the worktree that runs. A new key directory starts from the consumer's `<mock>/Cargo.lock` where the consumer has one, which is put in again whenever that lock changes, and from no lock where it has none; cargo then keeps its own lock there. So a branch dependency stays where that lock put it for as long as the directory is used, at the consumer's pin where the consumer's lock holds the package and else where cargo first resolved it, and this is all that holds the branch dependencies of a path pack or a tool. A moved revision of the engine's lint-rules or of a pack is another key, and its directory starts the same way. Worktrees with the same key share the dependency build and take a lock for the write, the build and the load, so two runs at once never load each other's lints; a run rewrites the crate to its own lint sources, which recompiles that one crate. Every verb that loads the lint pack writes the crate when it starts, `mock test` and the test run of the readiness report among them: it takes the lock, writes the crate and seeds its lock, builds the library or finds a kept one by its identity, loads it, and in the same hold writes a copy of what it wrote. A run of one tool writes the crate of that tool alone and no copy, and the commands that read no generated crate write nothing. The copy is the manifest, `Cargo.lock` and `src/lib.rs`, in `<mock>/target/mockspace-lints/crate/` inside the worktree. Its lock is the one the crate holds at the end of the hold, which is the lock cargo resolved when it built the library or when it read the identity of a kept one, so it is the lock the loaded library stands on, whether or not a build ran; a run that cannot say which lock that is writes no copy. `cargo mock test` tests that copy with `cargo test --locked`: the copy never resolves a branch dependency afresh, and a copy that holds no lock is a failed lints tree that says so. The test run waits on the lock once, at its start, in the load every verb makes, for as long as the peers that hold it take in turn (each holds it for a write, a build and a load, and the wait has no limit of its own). It holds no lock while it tests, and no peer's write reaches the copy, so what it tests is the lints this worktree had when the run began, whoever runs lints meanwhile. The copy names the lint files the load found, so a lint file added during a run is tested by the next one. A run with no lint files, or an engine started without the launcher's lint-rules dependency, writes no copy; a test run says so and tests its other trees. A second copy costs a second root and a second lock. The dependencies of the copy are built once for the worktrees that share a target directory and resolve alike, a registry dependency, a git dependency on a branch where the copy carries the lock the first one was resolved with, and a path dependency each, and once for each worktree that has a target directory of its own, as the members' dependencies are; a copy that carried no lock would build a branch that moved again. The reaper reads the `.owner` and `.used` files of a key directory, and nothing else of the worktree's.

   Where the engine names its lint-rules by a git revision and cargo's checkout of that revision is found in cargo's home, fetched first where it is missing, the generated manifest carries a `[patch]` pointing every `mockspace-lint-rules` taken from the engine's repository, by its `https://` or its `ssh://git@` url, at that checkout: the crate's own, and any a pack names by branch. Where the checkout is still not found after the fetch, the manifest goes out with no patch and the engine raises no error; what shows is only cargo's own output of the fetch, where the fetch failed. A lint-rules dependency given by a git branch or tag gets no patch and no refusal either. In both cases nothing holds a pack's copy of lint-rules at the engine's revision. The library hands the engine its lints as values of that crate's types, trait objects whose layout both sides have to agree on, so both are built from the one copy at one revision. No other crate of the engine's repository is held so, because none of their values cross into the library: a lint is handed the registry as plain rows and not as the registry crate's types. A pack that takes the registry, manifest, refnames or store crate by branch builds it at the commit the key directory's lock or the branch tip gives, which need not be the engine's revision, and reads with that commit's code. Where the engine's lint-rules is given by a path there is no revision to hold a pack's copy at, and a run whose repository declares a `[lint-crates]` pack stops and says so.

   A lint build that fails stops the run with a message that begins `BLOCKED:` and says nothing was checked. It lists the causes worth checking and ends with what the build reported, which is the last lines cargo wrote, so a reader who keeps only the end of the output reads what failed (a pack repository cargo cannot read, a compile error) and not the list of causes. Two copies of `mockspace-lint-rules` in one graph is on the list only where cargo printed `E0308` between two `LintPack` types. It points at the `[patch]` above and at a url for the engine's repository in neither of the two forms the patch covers, and it does not offer running again as a fix, because the checkout is fetched before the build.

   `cargo mock clean` does not touch the store. Each run removes the directories whose recorded worktree no longer exists, and those unused for fourteen days; a directory a run holds the lock of is never removed. A directory a moved revision left behind goes by the same two rules, and until then a run that comes back to that revision uses it again. With a shared target directory, the library built in a key directory sits in that target directory, and removing the key directory leaves it there until the target directory is cleaned. To free one by hand, delete the key directory whose `.owner` file names the worktree's mock directory.

   The built library is kept apart from the crate, in `built/` of the same store, so that a worktree of the same content loads it without a build. Its key is made from the inputs known before a build: the lint sources as content, the generated manifest with the worktree's paths taken out, every package the crate resolves to (a registry or git package by version and source, a path package by its files and never by where they sit, which holds for what is compiled and not for the directory a tool's own code reads from the environment), the features of each, the toolchain, and the cargo config files met from the working directory upward and in cargo's home. The files the compiler opened are known only after the build, so they are read from cargo's dep-info, kept beside the library with a digest of each, and compared with the asking worktree's files before the library is loaded; an included file, or a module in a subdirectory, that differs from what was built makes a rebuild, wherever it sits in the worktree, and a file under none of the worktree, the lint directory, a path package and cargo's home leaves nothing kept. A source that changed within two seconds of the build, by its change time, which `cp -p` and `tar` do not set back, is not trusted, and the library is used for that run and not kept; where cargo reuses a unit from timestamps a tool set back, the changed source is touched and built for real. The build gets `PATH`, `HOME`, `USER`, `LANG`, `TMPDIR`, `CARGO_HOME`, `CARGO_TARGET_DIR`, the rustup and network variables and a few terminal ones such as `TERM` and `NO_COLOR`, and no other, with the release profile set on its command line; a lint, a tool or a dependency that reads one of those with `env!` or `option_env!` has its value recorded with the library and compared before it is loaded, and a library whose tool or path package has a build script, or a procedural macro that is not shown to reach nothing but its token input, or that reads the directory of its own manifest, is not kept, since the worktree leaks into what it writes (`file!()` and panic locations in the lints themselves are written as `/lints/...` and `/repo/...` by a path prefix mapping on the generated crate alone, so they read the same in every worktree); `RUSTFLAGS`, `CARGO_BUILD_RUSTFLAGS`, `CARGO_PROFILE_*` and `RUSTC_WRAPPER` in the environment do not reach it. Kept libraries not used for fourteen days are removed with the rest, and deleting the `built/` directory costs only builds. A procedural macro of a path package is shown to read no file, variable or process when its normal dependencies stay within `proc-macro2`, `quote`, `syn` and `unicode-ident`, and no source of it or of a path crate it uses names a `std`, `core` or `alloc` path outside the pure modules (collections, fmt, iter, str, string, vec and the like), a foreign block or assembly; an import of a refused module under an alias or a glob of the roots counts as naming it. Such a macro can still learn the path of the file it expands in, which the library may carry; that stays an open item with a tool's own `file!()`.
3. **Config-driven rules** under `[lints.forbidden-imports]` and friends in `mockspace.toml`.

Each lint has a `commit` / `build` / `push` level. Violations at `error` fail the pipeline; `warn` prints without failing; `info` is purely informational.

### One reading, views and saved units

A run reads the repository once. Every lint in it, built-in or from a pack, is judged through a `View` of one shared `Reading` (both in `mockspace_lint_rules`), and every file, listing, parse, git command and program run is answered at most once for the whole run however many lints ask for it. Nothing is read before something asks. The view is reached from the contexts as `LintContext::view(&self) -> &'a View<'a>` and `RepoContext::view(&self) -> &'a View<'a>`, and the other context methods (`source()`, `tree()`, `all_sources()`, `design_doc()`, `doc_templates()`, `shame_doc()`, `deps()`, `all_crates()`, `workspace_root()`, `invocation()`, `canon_paths()`, `registry()` and the rest) read through it. The public fields left on the contexts are the four of `LintContext` (`crate_name`, `short_name`, `crate_prefix`, `lint_proc_macro_source`) and the two of `RepoContext` (`mock_dir`, `repo_root`), which are part of the unit's key. What the view answers, with paths taken against the repository root where they are relative:

```rust
impl<'r> View<'r> {
    pub fn root(&self) -> &'r Path;
    pub fn list(&self, dir: impl AsRef<Path>) -> Option<&'r Listing>;
    pub fn walk(&self, dir: impl AsRef<Path>, skip: impl Fn(&Path, &Entry) -> bool) -> Vec<PathBuf>;
    pub fn glob(&self, patterns: &[&str]) -> Vec<PathBuf>;
    pub fn exists(&self, path: impl AsRef<Path>) -> bool;
    pub fn is_file(&self, path: impl AsRef<Path>) -> bool;
    pub fn is_dir(&self, path: impl AsRef<Path>) -> bool;
    pub fn bytes(&self, path: impl AsRef<Path>) -> Option<&'r [u8]>;
    pub fn text(&self, path: impl AsRef<Path>) -> Option<&'r str>;
    pub fn rust(&self, path: impl AsRef<Path>) -> Option<&'r tree_sitter::Tree>;
    pub fn toml(&self, path: impl AsRef<Path>) -> Option<Result<&'r toml::Table, &'r str>>;
    pub fn parse(&self, text: &str) -> tree_sitter::Tree;
    pub fn git(&self, args: &[&str]) -> &'r Answer;
    pub fn git_in(&self, dir: impl AsRef<Path>, args: &[&str]) -> &'r Answer;
    pub fn run(&self, program: &str, args: &[&str], cwd: impl AsRef<Path>, inputs: &[&Path]) -> &'r Answer;
    pub fn run_with_input(&self, program: &str, args: &[&str], cwd: impl AsRef<Path>, stdin: &[u8], inputs: &[&Path]) -> &'r Answer;
    pub fn untraced(&self, reason: &str);
    pub fn trace(&self) -> Trace;
    pub fn each<T, F>(&self, items: &[T], judge: F) -> Vec<Vec<LintError>>
    where
        T: Item + Sync,
        F: Fn(&View<'r>, &T) -> Vec<LintError> + Sync;
}
```

Every answer is written into the view's trace: a file by its bytes, a directory by its entries, a path by whether it is a file or a directory, a git command by its output, and a program by its command line, its standard input, the repository root it is started under and the digests of the files named in `inputs`, which is the only thing that says what a program read. The files named in `inputs` are read before the program starts, so their digests are of what it was handed. A lint that depends on something a trace cannot hold, an environment variable or the clock, calls `untraced` and is judged on every run. `root()`, `walk()`, `glob()` and `LintContext::crate_dir()` hand the lint an absolute path, and each records the reading's root as an answer, so a unit that was handed one replays only under the same root, while a unit that only read files by their relative paths replays in any checkout of the same tree.

A unit is one lint over one thing: a per-file crate lint over one file, a crate lint over one crate, a workspace lint over the crates it binds, and a repo lint over the repository. A run saves each unit's findings with its trace, under a key made of the lint's name, whether it is built-in or from a pack, its configured parameters and path filter, and the unit itself (the crate's name, short name, prefix and proc-macro settings, the file, or the repository and mock directory). The store is salted with the engine by its bytes and every loaded pack by its inputs, so a rebuilt engine or a moved pack saves apart. The next run asks each saved trace again, question by question; where every answer has the digest it had, the findings are replayed and the lint is not run, and otherwise the unit is judged again. The last four traces of a unit are kept, so a branch switched back and forth replays both sides. A program's exit status is part of its answer: one that exited non-zero is saved with the unit and replayed until its inputs move, like one that exited zero, so a failure that is the repository's (`cargo tree -i` for a package nobody takes, `cargo metadata --locked` over a stale lockfile) costs nothing on the next run. A unit whose trace holds a program that could not be started or that a signal ended is not saved, since that answered nothing. A lint that reads a failed exit as the machine's, a network away or a toolchain not installed, calls `untraced` once it has seen it, and its unit is judged again on the next run. Severity is applied after the replay, so changing one reruns nothing. A `lint:allow` marker is applied after the replay too, and since it sits in the file text, adding or removing one changes that file's digest. A unit's trace is exact rather than declared: what the lint asked is what it is saved under, so a lint that reads around its view is replayed over a change it never wrote down, which is what the guard below refuses.

A lint whose work splits into separable items (a shader compiled, a file read against a table) calls `each` on its view with the items and a `judge`. Each item is saved under its own key, made of the unit's key, the place in the source the `each` call is made from (file, line and column, through `#[track_caller]`), how many calls the unit made from that place before it, and `Item::key`, implemented for `str`, `String`, `Path`, `PathBuf` and `&T`; a path that is not text is known by its bytes, here and in every trace, so two such paths never share a key. A call skipped on one run therefore hands its items to no other call. A helper that calls `each` for its callers is one place for all of them unless it is `#[track_caller]` itself, and a loop calling `each` from one place tells its turns apart only by their count, so either carries what tells its calls apart in the item key. The item's key has to carry everything `judge` takes from outside the view, a table or a setting it closes over, since only the questions put to the view are traced. Items are judged on the run's threads through their own views, and on the next run only the items whose traces moved are judged again; the findings come back per item in the order given. `judge` asks everything through the view it is handed, and a question put to the outer view while items are being judged, an `each` on it among them, saves none of them. A unit marked `untraced` hands the mark to the items of every `each` it asks after it, so none of them is replayed or saved, and a mark made while items are judged saves none of that call's items. The run has one budget of threads, shared by the units and by every `each` inside them: the items of an `each` are handed out to the unit's own thread, to any thread that is free, and to every thread that finishes its unit while some items are not yet started, and a thread whose own items are all done takes the work of others until every thread it started has ended, so the run never has more threads at work than it names and none sits idle while an item waits.

File digests are taken once per run and kept in a table keyed on path, size, modification time and, on unix, change time and inode, so an unchanged file is not read again to prove it unchanged, and a rewrite that keeps the size and puts the old modification time back is read again. A row is trusted only when it was taken at least two seconds after the file's modification time, the rule git uses for a racy index entry, so a file rewritten within the clock's granularity is read again.

`Reading::new(root: impl Into<PathBuf>) -> Reading` starts a reading, `Reading::with_threads(self, threads: usize) -> Reading` sets its threads, and `Reading::view(&self) -> View<'_>` hands out a view. `Reading::with_overlay(self, path: impl AsRef<Path>, text: impl Into<String>) -> Reading` answers one path with the given text in place of the disk, and gives back a reading that has read nothing yet, so no answer read before the overlay is handed out in its place. It is how `mock check-edit` judges an edit before it is written, over a reading rooted at the repository root as a run's is, so a unit the edit does not reach replays from what the last run saved; the overlaid run saves nothing. `MOCKSPACE_LINT_THREADS` sets how many threads a run uses, the machine's by default. The units still to judge run longest first by their last time, so the slowest does not start last, and `MOCKSPACE_LINT_THREADS=1` runs them in the order the serial runner always did. The findings come out in that serial order at every thread count, byte for byte.

A lint holds no other way to the disk. `lints-read-through-the-view`, a built-in repo lint at `hard-error`, refuses in the source under `<mock>/lints/`, outside test code, any use of `std::fs`, `std::process` or `std::env`, and a `use` that brings them in under another name (`use std::*`, `use std as s`); the crates `walkdir`, `ignore`, `glob`, `jwalk`, `git2` and `fs_err`; `read_dir`; a `Reading` of the lint's own, named through `mockspace_lint_rules`, `mockspace` or `reading`, or bare in a file that declares no `Reading` of its own; and the path methods that ask the disk with no argument (`exists()`, `try_exists()`, `metadata()`, `symlink_metadata()`, `canonicalize()`, `read_link()`, `is_file()`, `is_dir()`, `is_symlink()`), written as a method or as `Path::is_dir(p)`. All of it is found inside macro arguments too. `Entry` has `is_file` and `is_dir` methods as well, and without types the two cannot be told apart, so an entry is asked as `Entry::is_dir(entry)`. What a function reads after a statement that calls `untraced` and nothing else, at the top of its body, is not looked at, since that call always runs before the reads and keeps the unit from being saved; an `untraced` in a branch, a closure, a nested block or after the read exempts nothing. A read inside the closure of an `each` asked after the mark is not looked at either, since every item of that call carries it. Test code is a `#[cfg(test)]` module, a file under `#![cfg(test)]`, a file under a `tests` directory, and a file named `tests.rs` or ending in `_tests.rs`. A tool is not a lint and may build a reading of its own; the guard tells one by the directory it lives in, so a file under a directory named `tools` is not read, and `<mock>/tools/` is outside what the repo lint reads. A pack crate holds its own sources to the same rule from one of its tests:

```rust
#[test]
fn the_lints_read_through_the_view() {
    mockspace_lint_rules::assert_lints_read_through_the_view(concat!(env!("CARGO_MANIFEST_DIR"), "/src"));
}
```

`assert_lints_read_through_the_view(dir: impl AsRef<Path>)` panics naming each `path:line` that reaches around the view, and panics too when `dir` is not a directory, so a wrong path is not a pass. `bypasses(path: &Path, source: &str, tree: &Tree) -> Vec<Bypass>` is the check over one file.

The store is `$MOCKSPACE_VERDICTS_DIR`, else `$XDG_CACHE_HOME/mockspace/verdicts`, else `~/.cache/mockspace/verdicts`, one store for the machine with one packed file per repository, salt and generation of fourteen days (`<repository digest>/<salt digest>.<generation>.pack`). A run reads this generation's file and the one before, appends to this one, and carries what it replays from the one before into this one, so a verdict lasts at least fourteen days after it was last read or written and at most twenty-eight, and older generations of every salt are removed when a store opens. An open store holds a shared lock on its salt's mark `<salt>.live`, and opening a store removes at once every other salt of the repository no running store holds, so a rebuilt engine drops the verdicts of the one before on its first run while two engines running at once keep each other's. A run opens the store at most once, and the lints and the lint of one edit both read that one store. No run keeps an entry of the registry index in it: the index has a store of its own beside this one (see the registry index), and a run of the lints opens none of its records. Two engines used in turn on one worktree each remove the other's salt when they open, so the first run after each switch judges every lint unit, as a cold run does. A run that only generates opens no store. Each record carries its lengths and a checksum and is appended whole under the file's lock; a write that fails part way is cut back off, and a record cut short by a run that died is never replayed and hides none after it, so concurrent runs are safe. It is content addressed and never committed, and deleting it costs one full run. The older store of one file per verdict, which released engines still write, is walked once a day and loses an entry only once both its access and modification time are fourteen days old. Generations are read off the wall clock, so the store is for one machine: a store whose clock runs two generations ahead of another's removes that one's current file and its later writes are lost, and a store shared between machines is not supported. `MOCKSPACE_NO_VERDICTS=1` turns it off for a run, which is a full run and finds what a run over the store finds. The file digest table is one entry of the same store per repository root. `MOCKSPACE_TIMINGS=1` prints where a run spent its time: each lint's judging time under `lint:<name>`, how many of its units were replayed (`hit:<lint>`) or judged (`miss:<lint>`), and the totals `units:replayed` and `units:run`, and at the end of the run how many times it loaded the registry, `--- registry loads this run: N ---`. A run prints the first three findings of each warning or info lint and a line counting the rest; `MOCKSPACE_LINT_WARNINGS=all` prints every finding.

`single-source` is the cross-package lint for one concept defined in more than one package. It reads every source file of every package, following `mod` declarations from the package roots, so a definition in a module file, a nested or `#[path]` module or a `cfg`-gated module is found; test code is exempt. Only items that are plain `pub` are compared across packages; a private, `pub(crate)`, `pub(super)` or `pub(in ..)` item belongs to its own package. It reports two finding kinds, `type` (a struct, enum, trait or union of the same name and the same declaration in two packages, the declaration compared without comments, attributes, visibilities, the names of generic parameters and the order of members that have none) and `constant` (the same `const` or `static` name, type and value in two packages), and `[lints.single-source.findings]` can set their severities apart. A constant is compared only when its value is built from literals, so a value that names something is never reported. The module doc of `lint-rules/src/single_source.rs` lists what it cannot see. A tool that asks how close two types are reads them the same way through `declared_types`, which hands each type over as its generics, its members and its frame, and reads the files of a crate through `Reading::crate_sources(&self, crate_dir: &Path) -> &[CrateSourceFile<'_>]`, the list `LintContext::all_sources` hands the lint, so it counts what the lint counts.

## Generated documentation

Every `cargo mock` run regenerates:

- `docs/STRUCTURE.md` plus `docs/STRUCTURE.GRAPH.{dot,png,svg}`: per-crate item index and dependency graph. SVG / PNG rendering requires `dot` from graphviz; a warning is printed if it is not installed.
- `docs/DESIGN.md`: rendered from `mock/DESIGN.md.tmpl`.
- `docs/DESIGN-DEEP-DIVES.md`: aggregated per-crate deep-dive content.
- `docs/<crate>/overview.md` plus `docs/<crate>/deep-dive.md`: per-crate.
- Any other top-level `mock/*.md.tmpl` is rendered to `docs/` with a generation header.

## Git hooks

The gate is a set of hooks kept in a durable directory under the user's config home, keyed by the hook version, so a clean of `target/` does not remove it. Mockspace never touches `.git/hooks/`: every pass through the gate ends in the repository's own hook there, and a refusal never does. Every `cargo mock` run but a query or a call of a hook keeps the gate current. A run that finds the hooks current writes nothing and prints nothing. A query writes no hook and sets no key of a configuration, in the launcher as in the engine, so a clone in which nothing else has run is not gated yet, and one taken off the gate stays off it until a call that is no query. A query is a call for help or a report: `status`, `check`, `query`, `links`, `sketches`, `test-units`, `tools`, `lints`, `round-id`, `search`, `bench list`, `panel status`, `test --read-only`, `migrate --dry-run`, and `data-refs` with `status`, `verify`, `trailers` or `paired`. It leaves the files git tracks, the index and the round as they are, but that cargo may bring a stale lockfile up to date, that the launcher writes the lock of its pin where there is none, and that a file of a data ref not yet committed is copied to `refs/mock-backup/`. `MOCKSPACE_NO_AUTO_ACTIVATE` keeps a run from touching the clone's configuration, and `cargo mock activate` and `cargo mock deactivate` set the gate up and take it down by hand.

Where git-shook holds the clone's hooks path, the gate is one entry of its dispatcher and the path is left as it is. The entry is `0-mockspace`. The dispatcher runs its entries by name and stops at the first that refuses, and that name sorts before `00-existing`, the hook of the repository's own that git-shook adopted, so a refusal of the gate does not reach that hook here either. Elsewhere the gate takes the path and saves the one it found, and `cargo mock deactivate` puts that path back, or leaves none where there was none. A path counts as the gate's own only where it is the durable directory (a `mockspace` directory followed by a `hooks` one) or ends in `target/hooks`; a path that merely contains the word is somebody else's, and so is git-shook's own directory.

A repository cargo checked out for itself, under `git/checkouts` or `registry/src` of its home, is nobody's clone: cargo builds it, takes it for unchanged and writes over it. No call runs there but `cargo mock deactivate`, which takes the gate off one that has it; any other is refused with the words to run it in a clone.

A hook file is written over only where it carries the managed marker. A file that does not is left as it is, and the run says so. A refusing hook prints `blocked: <hook>` and the check that failed. Where a program the durable gate asks fails, over `mockspace.toml` or over what is staged, the gate refuses and says what it could not read. Where the repository holds another repository below its root, the gate's search for `mockspace.toml` stops at that directory.

## Agent template generation (optional)

> ## A note on coding agents
>
> We do not recommend using coding agents with mockspace-managed codebases. Mockspace exists because design discipline is hard to enforce mechanically, and that discipline does not transfer cleanly to a system that has been trained primarily on patterns where source is the authority and design is post-hoc. Models default to writing source first and treating docs as documentation; mockspace inverts that. Expect friction.
>
> If you still choose to use a coding agent:
>
> - Be aware of the environmental and social impact of large-scale model inference. Minimise agent use where it is not needed. Be responsible.
> - Only use an agent if you yourself understand the architecture. Do not use an agent because you do not understand; you will waste time and energy, both yours and the planet's.
> - The agent template surface this section describes lets you encode your project's actual rules in one place that emits to every supported assistant. It helps but does not eliminate the problem. You will still need to correct the agent frequently.
>
> The recommendation stands: do this work yourself unless you know what you are doing and why.

If `mock/agent/` is populated, `cargo mock` generates configuration for common AI coding-assistant integrations from the templates it contains.

Source templates:

```
mock/agent/
├── MAIN.md.tmpl                  [main instructions]
├── PREAMBLE.md.tmpl              [optional, opens the always-loaded `mockspace` rule]
├── POSTAMBLE.md.tmpl             [optional, closes the `mockspace` rule]
├── rules/<name>.md.tmpl          [scoped rules]
├── skills/<name>/SKILL.md.tmpl   [named skills]
├── agents/<name>.md.tmpl         [sub-agent personas, Claude only]
└── hooks/<name>.sh.tmpl          [pre-tool-use guards]
```

Personas under `agents/` render to `.claude/agents/<name>.md`. They are the one output with no cross-platform counterpart, because no other supported integration has an equivalent concept. Two properties are specific to them:

- **Their frontmatter passes through untouched.** Rules and skills declare mockspace's own field names and get their frontmatter rebuilt on the way out, which is what keeps one source emitting matching output to several platforms. A persona's frontmatter is already the target's own schema, and that schema is not mockspace's to define, so it is copied verbatim. A field mockspace has never heard of survives and works.
- **Bookends are not applied.** A persona is a character definition read whole; wrapping it in the project preamble and postamble would dilute it. Variable substitution still runs across the whole template, frontmatter included, so a persona can reference `{{project_name}}` like any other template. Pass-through means mockspace does not rename or drop fields, not that it refuses to expand variables inside them.

A template with no frontmatter is skipped with a message, since a persona needs at least `name:` and `description:` to be registered at all.

Each template may use `{{HOOK_HELPERS}}` to get platform-appropriate helper functions substituted in (so a single template produces semantically equivalent output for each supported integration). Hook templates may declare matcher frontmatter:

```bash
#!/usr/bin/env bash
# @matchers: Bash, Write, Edit
```

Six built-in hooks are always generated, to both `.claude/hooks/` and `.github/hooks/`: `check-message.sh` (submits authored messages, commit and pull request text among them, to the configured message lints), `mockspace-write-guard.sh` (gates writes under `mock/` by the phase of the design round), `mockspace-reminder.sh` (prints the rules reminder before a Bash command that touches mockspace paths, never blocking), `no-yagni-guard.sh` (flags YAGNI reasoning in commit messages), `mockspace-gate.sh` (blocks `git commit` and `git push` while the gate is broken) and `mockspace-guide.sh` (never blocking; the first time in an hour a session writes under the bench, sketch or test paths, or runs a bench, probe or test command, says once how mockspace does that one and which skill carries the rest). The write guard lets a Write or Edit through to a path git lists as unmerged while a merge is in progress, in any phase; the match is on the whole path, so a directory holding a conflict stays gated, and so does every Bash command that writes. The one Bash exception is a plain `rm` (or `rm -f`) with no shell syntax whose every path is an existing file git does not track and HEAD does not hold, which passes in any phase because it only returns the tree to its committed state; a relative path is read against the working directory the hook payload names. Outside IMPL a Write or Edit of a `.rs` file goes to `mock check-edit --lint changelist-required`, which passes it when the file as written would declare nothing and the committed file, where there is one, declared nothing either, so a round's doc phase can write a new crate's `lib.rs` holding the crate's documentation; one item in it, a file that held items cut down to a comment, or a Bash command writing the file, keeps the phase rule. A nuke passes only in its whole shape: the `lib.rs` stub carrying the marker and no other Rust file left in the crate. `no-empty-crate` passes that documentation alone while the round's doc changelist names the crate and the source changelist is not yet locked.

A hook judges the tree the call works in, not the one the shell stood in before it. The write guard reads the phase of the tree that holds the path, from the nearest directory above that path that exists, and it follows `cd`, `pushd`, `popd`, a group in parentheses, a variable set earlier in the command and `git -C`, so `cd <worktree> && rm mock/...` is judged by the worktree's round. Where a `cd` may not have moved the shell, both directories stay and a path is judged in each: after a branch, a loop, a function's body or a list of `&&` and `||` it stands in, and after one into a directory that is not there yet. Inside the branch and further along the same `&&` there is one, and so there is after `cd <dir> || exit 1`, after a branch that ends in `exit`, and for a missing directory under `set -e`. A variable set on one way only is read with each value it may have, and one that `read` or the environment sets is the shell's alone. The variable of a loop over one item has each value that item may have. One that grows, by `+=` or from itself, has one more that only the shell knows where it had several already or the body of a loop does it. What is set in a group in parentheses or in the background is over with it, and what a part of a pipeline sets may not have been set. `$PWD` is where the command stands when it is read, until the command sets it, and again after a move. A path whose directory only the shell can tell, `$(mktemp -d)/mock/...` for one, is judged in every working tree of the repository, and where their verdicts differ it is refused with the words to name the directory. A relative `cd` or `pushd` under a `CDPATH`, set in the command or in the environment, may lead to each directory of that list and to the plain one, and a path after it is judged in each; a target that is `.` or `..`, or begins with `/`, `./` or `../`, is not looked for in the list, and an empty `CDPATH` names nothing. A `CDPATH` that a startup file of the shell sets without exporting it, or that a file sourced in the command sets, is not seen. A path a file tool names is read without a doubled slash and without a `.` on its way, and one that steps back with `..` is judged twice, as it is spelled and with each step taken, and refused where either is.

A hook that decides refuses a call it cannot read, and says what could not be read. That holds for `mockspace-write-guard.sh`, `mockspace-gate.sh`, `check-message.sh` and `forbidden-imports.sh`: a program that is missing or fails, a file that cannot be written, a process the machine will not start and a `HEAD` git cannot read are none of them read as nothing found. `jq` says which call it is, so on a machine without it every call these hooks are asked about is refused until a person installs it, a call in another repository too; `check-message.sh` is asked about every tool. Without `awk` every command is refused, and a write by a file tool is judged as ever. Where the failure was temporary, run the call again. A hook that only advises refuses nothing. A hook that the host stops for taking too long, or that is killed outright, gives no answer, and the host decides what becomes of the call.

The guard judges every path under `mock/` that a command writes: what is given to `tee`, `sponge`, `mv`, `rm`, `touch`, `truncate`, `unlink` or `shred`, to `sed`, `perl` or `gawk` editing in place, however the option is written, or to a redirect; the destination of `cp`, `install`, `ln`, `rsync` and `dd`; what `find` deletes or hands to one of these, and what `xargs` or a `for` does; and what `git mv` and `git rm` name, or `git checkout` and `git restore` take from another commit. What those two put back from the index or from `HEAD` passes, since it is what the round already holds. A whole directory is judged as one path under it that is no document and no source file, so one that holds either is held where nothing under it may be written, and `mock/` itself, which holds the rounds, is never removed. A pattern over `mock/design_rounds/` that a command writes to is refused where it matches a committed file. One that is only named, by an `ls` whose output a loop reads or in a text handed to a shell, is judged by the phase alone, so in TOPIC it passes, though what the command then does with the files it matched may write them. No gate asks after a committed topic written that way. In the list of a `for`, beside one of the words below, it is judged as written. The source of a copy is not judged. A copy or a move into a directory is judged by the name it lands under, and by the directory as well unless it is a topic whose name is written out in full. A path is judged with every doubled slash, `.` and `..` in it resolved. `git rm --cached` leaves the file and takes it off the branch, so it passes where every file it names is one a data ref is declared to hold, and is judged as a removal otherwise, whatever an ignore rule says of the file. It is not asked whether the ref has the file yet, so `cargo mock data-refs commit` comes before the clone goes. A round or a directory that another step of the same command names too is judged as removed, whatever that step does with it, so an untracking stands alone or in front of its commit. Where `tee`, `mv`, `rm`, `cp`, `install`, `dd`, or `sed` or `perl` with `-i` as its first argument stands in the command as a word, the first path under `mock/` in its text is judged too, whatever is done with it there, and so is every path in the list of a `for`; where that first path is the source of a copy, the next one named is judged in its place. Where a program only prints from it and it would be refused, every other path the text names is judged in its place, and where it would not, nothing after it is. A program only prints from a file where it is one of these: `cat` and `nl`, `head` and `tail` given one file and no `-v`, `-f` or `-F`, and `sed` given one file, `-n`, `-E`, `-r`, `-s` or `-u`, and a script of line numbers, `$` or plain patterns with `p`, `d`, `q` or `=`, though not `$p`, `$d` or `$q` alone, which are as often a variable. Any other option or script of theirs is no such reading, nor is a file of `head`, `tail` or `sed` that is a pattern, and none is where the command gives one of these names to a function or an alias, sets `PATH` or reads `$_`. A path that is also written, or named again to another program, is judged for that. What the guard would have refused for the name of such a path alone it no longer does: a write it does not see, `cat mock/<path>; bash -c 'cd mock; rm <path>'` for one, is let by there as it is where no path is named. The message of a commit is not judged, in an argument or in a here-document of that commit. A script handed to a shell or an interpreter is not read: beside one of those words the first path in its text is judged, in an argument or in a here-document, from the directory of the command it is given to. A command that only stores a here-document, such as `cat > /tmp/notes.md <<'EOF'`, is let by with nothing in it judged where it is written in the plain form given below. Any other command is judged with the text in it, so a script written and run in one call is judged as one handed to a shell is, and so is a note stored under a relative path. A script alone, a formatter, `patch`, `git apply`, `git stash` and any program not named here are not seen, and the commit gate judges what they write.

The plain form of a command that only stores a here-document, all of which has to hold:

- Its programs are `cat`, `tee`, `mkdir`, `ls`, `wc` and `echo`, each by that bare name, joined by `&&`, `;`, `|` or the end of a line. No line ends in `&&` or `|`.
- Its words are letters, digits and `_ . / : @ % + , = -`, bare or in one pair of quotes, with blanks where quoted. No variable, pattern, escape, assignment or remark stands in it, and no redirect but `>`, `>>` and the here-document.
- `tee` is given `-a` or no option, and `mkdir` no option that takes a word of its own, such as `-m 755`.
- Each file given to `>`, `>>` or `tee`, and each path of `mkdir`, is a whole path with no `..`, outside `mock/` by its name and by where the links in it lead, and not under `/proc` or `/dev`. A file may be `/dev/null`.
- Such a file is no link, has no second name, cannot be run already, and is not named as one of the programs in any case of letters.
- A line holds one here-document at most. Its mark is a name (letters, digits and `_`), bare or in one pair of quotes, and it is closed. Under a bare mark its text holds no `$`, backtick or backslash.

Two things are not seen. Where `mock/` is a link or is mounted at a second place, or a link under it leads out of it, a file under `mock/` can be written by its other path, as the guard has it for every other command. And a function, an alias or a program put in the place of one of these before the call runs in its place.

`mockspace-gate.sh`, `check-message.sh` and `no-yagni-guard.sh` find a git command by its verb, whatever options and whatever directory stand before it. `mockspace-gate.sh`, `check-message.sh` and `forbidden-imports.sh` read the linked worktree that a commit is made in or a file lies in, where it is a worktree of the repository the hooks were generated for, and that repository's own clone otherwise, a directory that cannot be told included. A message file is read however its option is written, `-F m.txt`, `-aF m.txt`, `-Fm.txt` or `-F - < m.txt`, and one given by a relative path is read from the directory of the command it is given to, and from the hook's own where that cannot be told. A message another command writes into a pipe is not read here, and the `commit-msg` hook reads it.

A repository with `[lints.forbidden-imports]` rules also gets one `forbidden-imports.sh` hook beside them, registered under `Write`, `Edit` and `MultiEdit` in the generated Claude settings and under `create|edit` in `.github/hooks/hooks.json`. It hands the text a Write or Edit is about to put in a Rust source file to `mock check-edit`, which asks the `forbidden-imports` lint about the file as it would read afterwards and refuses when the lint would block it, so the verdict is the lint's, scope and all. A finding elsewhere in the crate is that crate's and not the edit's; the file itself is judged whole, as the commit gate judges it, so the same text gets the same answer at the editor and at the commit gate (the hook never passes `--gate`, so it answers by the commit severities). The comparison is with the unscoped `mock --lint-only --commit` run. The installed pre-commit hook narrows that run to the crates it finds staged, git stages the real path of a file kept in a linked directory, and a nuked workspace is linted as documentation only, so in those cases the pre-commit run can pass what the editor refused. On Copilot the hook reaches `create` and `edit` only: an `apply_patch` or `str_replace_editor` edit is not judged at the editor, and the commit gate still judges it. A crate the gate never reads gets no verdict from the hook either: the gate takes a real directory holding `src/lib.rs`, so a crate with only a binary root, or only `src/bin`, a directory with no root yet, and a crate directory that is a link are all passed, and the edit that writes the first `src/lib.rs` is judged on its text. A file reached by several crates through links is refused when any of them would block it, as the gate lints it in each. A hook named after a lint runs that lint; whatever else a hook judges is a hook under its own name.

### Agent config: `mock/agent/config.toml`

Optional. Configures agent-integration behaviour. Empty defaults when the file is absent.

```toml
# A guard of the project's own that `check-message.sh` runs first, on every tool
# call, read against the repository's root. Unset (default): the gate runs alone.
agent_message_guard = "../scripts/hooks/publish-guard.sh"

[attribution]
# Byline policy when ${PROJECT_UPPER}_AGENT_MODE is unset or "assistant".
# Empty (default): NO Co-Authored-By lines permitted; human is sole author.
# Non-empty glob pattern: bylines matching this pattern are accepted.
non_autonomous = ""

# Byline policy when ${PROJECT_UPPER}_AGENT_MODE=autonomous.
# Empty: autonomous mode errors with a configuration message at hook time.
# Non-empty glob pattern: commits must carry at least one matching byline.
autonomous = ""
```

`agent_message_guard` names a guard a project keeps for every repository it holds, its own policy for published text, so that a session opened inside one repository, which loads that repository's hooks alone, still runs it. The guard is a pre-tool-use hook: the call's JSON on stdin, a refusal as a `permissionDecision` of `deny` on stdout or as exit 2 with the reason on stderr. The gate carries a refusal through with its reason, and refuses where the guard exits with anything else or is not there, since a chain configured and silently missing is a gate that passes what it never read.

Glob patterns use bash `[[ == ]]` matching semantics: `*`, `?`, `[...]`. Patterns without wildcards are literal equality. Mockspace has no hardcoded defaults for agent names, emails, or byline formats; consumers configure what their workflow expects. Every value in `config.toml` applies equally to every supported agent platform.

The `commit-msg` and `pre-push` hooks hand a pack's message lints the commit's author and committer as well as its message, read from `git var` at the commit and from each pushed commit at the push. A lint that judges bylines can then judge an agent identity under the same pattern, so a mode that permits no byline permits no agent author or committer either. When git cannot name either, the `commit-msg` hook blocks with the reason, and the engine refuses a pushed record whose header does not parse, so neither half of the gate falls open alone. A pull request body has neither and is handed none. How a lint pack recognises an agent is its own. A review sweep that reads an author, a committer or a `Co-Authored-By` out of a repository names an agent by the same rules as the pack that judges the commit at the gate, and both are held to one table of people and agents, `lint-rules/data/agent_identity_conformance.tsv`, so an identity is an agent to both or to neither.

## What mockspace does not do

- It is not a project scaffolder. It assumes `mock/` already exists with a `mockspace.toml` and at least one crate.
- It does not touch `.git/hooks/`. User hooks are preserved in every mode.
- It does not push to remote or create commits, except opt-in via `--auto-commit` on transition subcommands, and even then only the renamed files, leaving the working index alone. That commit skips hooks and signing; see the note above the pipeline section.
- It does not impose content opinions. Crate layouts, naming, lint rules specific to a domain: all yours.
