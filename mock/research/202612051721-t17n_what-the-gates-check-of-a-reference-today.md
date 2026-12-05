# What the commit and push gates check of a reference today

Read on 5 December 2026 at `dev` `b4d40d4` of this repository, with the engine built from that tree. Written before round `202612051721-t17n` opens, for the work that makes a reference that does not resolve fail both gates. The first section is what each gate does, found by planting a fault and running the gate. The second is what "does not resolve" has to mean. The third is what a gate that reads every reference costs.

## 1. What the gates check, by place

The commit gate is `--lint-only --commit`, the push gate `--lint-only --strict`; the hooks the engine writes call exactly these (`src/bootstrap/hooks.rs`). Both go through `registry_gate` (`src/entry/dispatch.rs:2296`), which calls `registry::check` and then `registry_scope::report` (`src/entry/registry_scope.rs:137`). A finding blocks a run unless its `gate` says `WhenChanged(file)`, which blocks only the run that changes `file` (`registry_scope.rs:102`). The commit gate changes the staged files, the push gate the files of the commits no remote has.

The generation run (`cargo mock`, no `--lint-only`) is a different path. It resolves every placeholder while it writes the documents and then scans what it wrote for placeholders that stayed literal (`dispatch.rs:1693`, `registry_scope::dangling`, `registry_scope.rs:180`). The hooks never take this path.

Each fault below was planted in a scratch repository of three kinds (`slot`, `answer` with a field typed `slot`, `law` with a `ref[]` field and a string field), committed, then every file touched and staged, committed again, and the three runs made: plain, commit, push. "Red" is exit 1 with an `ERROR` line.

| Fault planted | Plain run | Commit gate | Push gate |
| --- | --- | --- | --- |
| field typed `slot` holding `nosuch` | warning `unknown-row-reference` | red, `unknown-row-reference` | red, same |
| `ref[]` field holding `slot::nosuch` | warning `unknown-row-reference` | red, same | red, same |
| `ref[]` field holding `nosuch::display` (a namespace nothing declares) | red, `malformed-provenance` | red, same | red, same |
| `{{ slot::nosuch }}` in a string field | exit 0, nothing printed | exit 0 | exit 0 |
| `{{ nosuch::display }}` in a string field | exit 0, nothing printed | exit 0 | exit 0 |
| `{{ slot::nosuch }}` in a template at the mock root | exit 0, nothing printed | exit 0 | exit 0 |
| `{{ nosuch::display }}` in a template | exit 0, nothing printed | exit 0 | exit 0 |
| either, in a note under `mock/research/` | exit 0 | exit 0 | exit 0 |
| either, in a file under `mock/design_rounds/` | exit 0 | exit 0 | exit 0 |
| either, in a page under `docs/` | exit 0 | exit 0 | exit 0 |
| `slot::nosuch` in backticks in a note | exit 0 | exit 0 | exit 0 |

The generation run, for the two template faults: `{{ slot::nosuch }}` prints `warning [dangling-reference]` and exits 0; `{{ nosuch::display }}` prints `ERROR [dangling-reference]` and exits 1. The same text in a note or in `docs/` prints nothing and exits 0.

So, by place:

- A field of a row typed as a kind, or a `ref` or `ref[]` link: gated, and gated alone to the commit that changes the row's file for a missing slug. These are `validate_row_references` and `dangling` (`mock/crates/mockspace-registry/src/rowref/mod.rs:41,115`) and `validate_links` (`rowref/link.rs:78`), each answering by `TextView::get`, the text view's own lookup, and none by the resolver. A `ref` item naming a namespace nothing declares is not a link, so `validate_provenance` (`validate_provenance.rs:51,54`) reads it as a citation, which the standard refuses for having two names, and reports `malformed-provenance`, whose message says the text "points nowhere while looking like a citation": it is red, and it does not say a namespace is unknown.
- A placeholder inside the text of a field: nothing reads it at the gates. `validate_provenance` selects fields by declared type, and no check selects a string field to read its placeholders.
- A template: nothing at the gates. Generation resolves it by `resolve_typed` (`resolve.rs:526`) and the output scan reports what stayed literal. A missing slug is `WhenChanged(template)`, an undeclared namespace `Always` (`registry_scope.rs:206`), and neither runs under `--lint-only`.
- A document body: nothing, anywhere. A page under `docs/` that the engine did not write is deliberately not read (`tests/a_hand_written_doc_is_not_read_for_references.rs`), since a page teaching the syntax carries references that resolve to nothing as its examples. The notes under `mock/research/` and the files of `mock/design_rounds/` are read by nothing at all that looks for references. No tool reads a backticked `namespace::slug` in prose as a reference, and the syntax's own rule is braces required.

Through the one resolver today: none of the above. `Resolver` is built once in `registry::check` (`check.rs:69`) and only its own refusals of the spaces are read from it. Of the fifteen places of the earlier note, the gate path holds (2), (3), (8) and (11); (1) is the generation path.

## 2. What "does not resolve inside its repository" means

The resolver's rule on spaces (`resolver/mod.rs`, `Resolver::resolve`) gives the three cases directly.

- A plain id: it means the space it is written in. A plain id written in the repository's own tree resolves against its own rows, and fails with `Miss::NoRow` when no row stands under it, or `Miss::NothingNamed` when its first name is no kind.
- A reference into another repository this one reads: the repository's registry holds that repository's rows as a space, and a reference carries the space's name first. It resolves in the space it names, and fails as the plain id does. A space read by another may name only itself (`Miss::CrossesSpaces`), so nothing a read repository writes reaches the one reading it.
- A reference into a repository it does not read: the first name is neither a space, a kind, nor a root. It is `Miss::NothingNamed`, which is the wrong namespace of the fault above, and a reference that cannot be written in this repository at all: what is named must be read first, or kept where it can be.

Left outside: a citation by path, `root::path::anchor`, which names a root of the project's config and is read by the citation reader (`refpath.rs`). A root that does not exist, a path under it that matches no file and an anchor that is no heading are already `unknown-provenance-root`, `unresolvable-provenance` and `unresolvable-heading` in a field. The same citation in a template or a body is a reference that stays outside the resolver here: its first name is a root, and the resolver answers rows. It is left to the work that gives every form of reference one parser.

A text in braces that is not a path of names (`{{abi_count}}`, an expression the standard refuses) is not a reference to a row. The generation scan already holds that line, by the separator: a placeholder with no `::` is a template placeholder that may resolve to nothing in a project with nothing to count.

## 3. What a gate that reads every reference costs

Today the commit gate reads every row of the registry on every commit, because the check is a function of the whole set, and nothing else. A reference check over the fields adds a walk of text already in memory.

The new cost is files. A template or a body is one file read and one scan of its lines. The change decides which have to be read: a finding of the new kind blocks only the run that changes its file, so on the commit and push gates the files to read are the changed ones, and the rest could only print a warning. A run that changes nothing (the plain run) reads every candidate and prints warnings, and is the one that scales with the tree.

Reading only what the commit changed is therefore both sufficient for the gate and bounded by the commit, whatever the size of the tree. A number does not decide it: the cost of the commit gate is bounded by the change on either arm, and the plain run is not a gate. A timing of the plain run over a real tree is taken after the work and reported as an observation beside it, not as the ground of a choice.

What a commit does not reread: unchanged files. What it still reads: the whole registry, as today. A row removed in a commit leaves references to it in unchanged files; those print as warnings until the file that holds one is changed, which is the existing rule for a reference to a row.

## What this leaves open

- A reference in a comment of source and a marker that cites an id are read by lints in another repository, not here.
- A backticked `namespace::slug` in prose is not a reference by the syntax's own rule, and no gate here reads it as one. Whether prose naming a row must be a reference is a second rule over the registry's titles and ids, and is not taken by this work.

## Observed after the work

Written after the round, as observations and not as the ground of a choice, as the third section said it would be. They are ad hoc timings and are not from the bench harness.

The engine before the work and after, each run twice over a copy of a real project's tree (24737 rows of 20 namespaces, its mock directory without the scenes), `--lint-only --scope infra`, a run that changes nothing, so every template and document under the mock directory is read: before 22.8 s and 21.6 s, after 21.7 s and 25.7 s. The difference is inside the spread of the runs; the lints are most of the time. The commit and push gates read only the files they change, so their cost on the references is bounded by the change.

What the new reading found there: no error, and 2812 warnings, each a reference that answers nothing in a file nobody changed. 1724 are in the fields of rows, 1704 of them in one field that quotes text written in another project: 1012 name a namespace nothing here declares and 712 a row that is not there. 1088 are in documents under the research directory that are copies of another project's, 1024 naming a namespace nothing here declares and 64 a row that is not there. The same run before the work was green. A second project's tree gave no finding: its registry was not instantiable in the copy, so only the documents under its mock directory were read.
