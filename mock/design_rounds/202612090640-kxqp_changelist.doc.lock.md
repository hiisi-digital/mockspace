# Doc changelist: a run leaves in the tree only what it is for

**Date:** 2026-12-09
**Source topics:**
- `202612090640-kxqp_topic.a-run-leaves-in-the-tree-only-what-it-is-for.md`

The guide says of the pre-commit fixers that one may still rewrite other files within a changed package, says nothing of what the dependency gate leaves on disk, and says that the partitions of one run share a history flavour without saying what else does. The topic records where the source writes what the design does not say, and the decisions that follow from the design's own sentences.

## CHANGE: `docs/USAGE_GUIDE.md`, "Pre-commit auto-fix"

The `auto_fmt` item and the closing paragraph of the section change as follows.

- `auto_fmt` formats each staged `.rs` file from its own text, one file at a time, with the `rustfmt.toml` found from the file's directory and the edition its package declares. A file the staged one declares with `mod` is neither read nor written, so a staged `mod.rs` or `lib.rs` does not rewrap its children.
- The last paragraph keeps its sentence that a fixer is best-effort and that partially staged files are left untouched. Its sentence that fmt and clippy operate per package is narrowed to clippy: `cargo clippy --fix` may rewrite other files within a changed package, and the files it rewrote that the commit does not carry are put back; the formatter rewrites none.

## CHANGE: `docs/USAGE_GUIDE.md`, "Dependency gate (cargo-deny)"

One paragraph is added after the one on what a passing and a failing run print: `cargo deny check` writes a `Cargo.lock` beside a manifest that has none, and the gate removes a lockfile its check of a root created, one that was not there before the check and is there after it. A lockfile that stood before is left as cargo left it, so a root whose lockfile is tracked is not touched. A repository that wants a lockfile for a root commits one.

## CHANGE: `docs/USAGE_GUIDE.md`, "Tests: `[test]`"

The bullet on the partitions of one run gains a second subject: a word of the command line that is no flag and no flag's value is a test name filter, as in both runners. It is not part of the history flavour, so a run with names records under the flavour of the run without them and leaves no directory named for them, and it narrows the run as a filter after `--` or an `-E` does: it settles no member, binary or failure as passed whole.

## CHANGE: `src/render_agent/skills/testing/SKILL.md`, "What reruns"

The bullet "A filter after `--` or an `-E` runs but records nothing as passed whole." names the test names as a third form of the filter: "A filter after `--`, a test name or an `-E` runs but records nothing as passed whole."

## Consumers of the changed sentences

No other document of the repository states the sentences replaced. The generated copy of the testing skill under `.claude/skills/` is written from the source above by `cargo mock`, and the help text of the verb in `src/entry/help.rs` says only what goes to cargo and what to nextest, which does not change.
