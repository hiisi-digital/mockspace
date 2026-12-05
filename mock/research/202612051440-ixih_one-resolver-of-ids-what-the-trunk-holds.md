# One resolver of ids: what the trunk holds, before the round

Read on 5 December 2026 at `dev` `80ef137` of this repository, and letkajenkka at its `origin/dev` `ffe87ad` (24 November) beside the release this crate pins, `0.0.1-rc.1`. Written before round `202612051440-ixih` opens, for the job of the plan that asks for one resolver of every id (`rw-02a`). Each line of the job is taken in turn: what holds, where, and the test that fails if it stops holding, or what is missing.

## What the job asks, line by line

### An id is a letkajenkka namespace path

Holds in part. A row's key is a path of names joined `::` (`DESIGN.md.tmpl` of `mockspace-registry`, "Keys"; the locked round `202612050145-wbph`, topic `a-row-as-the-registry-holds-it`, "Keys"). The check of a key is `is_key` in `src/typed/typing.rs`: it splits on `::` and asks `is_valid_slug` of each part. That is a hand reader beside the standard, not letkajenkka's parse: it agrees with the standard on the character set today, and nothing ties the two. Test that fails if the key form changes: `tests/registry_identity_is_the_key_path.rs` at the root and `the_prefix_rule_finds_a_branch_past_a_key_that_sorts_between` in `src/typed/registry_tests.rs`. Missing: an id as a type. `RowId` holds `kind: String` and `key: String` (`src/typed/row.rs:28`), and every reader of an id takes text.

A reference is read by the standard: `crate::names` in `src/refpath.rs:76` parses with `letkajenkka::Query` and reads a plain path through `mockspace_refnames::plain`, with a root in the host's naming folded (`root_in_host_naming`). Tests: `src/refpath_tests.rs`, `a_refusal_of_the_kind_the_standard_names_is_the_kind_the_error_carries` among them.

### What letkajenkka offers, and whether the crate can take it

`letkajenkka` is already a dependency of `mockspace-registry` and of `mockspace-refnames`, pinned `=0.0.1-rc.1` from crates.io (`Cargo.toml` of each). It is `no_std`, edition 2024, `rust-version = "1.85"`, with one optional dependency (`notko`). It offers `Query`, `Path<'a>`, `Step`, `Selector` (an ident, an ordinal, a range, a set, any, deep), the predicate `widens`, the reserved operation names `join` and `refsto` (`ident::RESERVED`), and `Arguments` for an operation's arguments. It offers no owned path type: a `Path` borrows the text it was parsed from. The trunk of letkajenkka is one commit past the release (`4ff8446`, the extension named as a shape), which this crate does not need. No git dependency is involved, so the repository's rule against an unpinned git dependency does not bear.

### Every repository has a row for itself

Missing. `Origin` (`src/typed/row.rs:18`) is `Own` or `Named(String)`, named by whoever gathers a source; nothing holds a space's own name, and no row stands for a space. The space's name exists in the config as `project_name` (`mockspace.toml:14` here), which the registry does not read (`Declared` in `src/env.rs:167` reads `registry` and `ref`). Consumers' names, read on their `origin/dev`: kaski, homma, muisti, renki, arvo, hilavitkutin, notko, lato, kolli, kirjo, riimu, each its repository's name; no consumer declares a root of the same name. kaski declares a kind `repo` (rows of the repositories its work writes in, fields `title` and `name`, both required), so a kind the crate ships under that name would fold into kaski's and require its fields.

### A reference into another repository carries that repository's prefix

Missing. No code reads a first name as a space. The locked round says so: "How a reference spells a repository's prefix is `rw-02a`'s" (topic `a-row-as-the-registry-holds-it`, "Identity"), and "a key folds against the keys of its own origin only; folding across repositories waits on how a reference spells a repository" (the same topic, "What a closed registry gives"). Test that would fail: none exists.

### A plain id written in the workspace's own tree means the workspace

Holds only as far as one registry is one space: `Registry<Closed>::row` reads under `Origin::Own` (`src/typed/registry.rs:226`). No resolver takes the origin a reference is written in, so a plain id written in a member's row and read into a workspace has no rule at all.

### One resolver answers every id

Missing. Every place that resolves an id, a reference or a backlink today, each by its own means:

1. `resolve_typed` and `resolve_expr` in `src/resolve.rs` (from line 499): a `{{ }}` placeholder of a template or a field, over a `TextView`, kind addressed bare or behind `reg::`, a field by a fourth name, `pathof` and `refsto` as operations. Text only.
2. `validate_row_references` and `dangling` in `src/rowref/mod.rs:41,115`: a kind-typed field's keys against the rows, over a `TextView`.
3. `link_target`, `validate_links`, `links_report`, `links_of` in `src/rowref/link.rs`: a two-name item of a `ref` field as a link.
4. `for_each_edge_by_field`, `referrers`, `reverse_edges` in `src/rowref/mod.rs:205,253,276`: the backlinks, handed to the lint view as `RegistryView::new(rows, reverse_edges(..))` (`src/registry/mod.rs:139` of the engine) and read by lints through `lint-rules/src/registry_view.rs:107`.
5. `find_registry_refs` and `dangling_references` in `src/refs.rs:55,100`: placeholders in a document's text against the rows.
6. `FileRef::read`, `locate`, `heading_in`, `resolve_anchor` in `src/refpath.rs`: a citation by path under a root.
7. `src/legacy_refs.rs`: the reader of the spelling before the standard, for the migration.
8. `validate_provenance` in `src/validate_provenance.rs`: every citation a row holds, against the roots.
9. The engine's `src/document.rs:240`, `src/render_agent/content.rs:343`, `src/registry/mod.rs:313,398,690` call `resolve_all` and `src/entry/dispatch.rs:1640` calls `resolve_data`: these reach (1) and add no resolution of their own.
10. `mockspace-facts`, `src/resolve.rs` (`Index::plain`, `Index::has`, `Index::space`): its own index of ids across the spaces of a run, a plain id resolved across every space with "ambiguous" answered by the first by place (round `202612051106`, topic `what-counts-as-a-reference-a-citation-and-a-stamp`, decision 1).

Several resolvers, then, over text. None reads the typed rows of a closed registry, none knows an origin.

### One relation field typed as a reference, backlinks by a selector

Holds over text. The design says a kind relates rows through one `ref[]` field and the other end is derived (`docs/REFERENCE-SYNTAX.md`, as the rule `reference-syntax` gives it; `src/rowref/link.rs` module text). `refsto` is the selector (letkajenkka reserves the name). Tests: `refsto_names_what_answers_a_row`, `refsto_on_a_row_that_does_not_exist_does_not_resolve` (`src/rowref/render_tests.rs:94,114`), `referrers_finds_the_rows_that_point_at_one` (`src/rowref/tests.rs:287`), `a_link_is_listed_from_both_ends_with_its_field` (`src/rowref/link_tests.rs:306`). Missing: the same over typed rows and origins; "one relation field on every kind" as a rule is not built: a kind may declare any number of `ref` and kind-typed fields, and every one of them is an edge.

### A citation of bytes carries a locator that survives an edit above it

Holds in part. A citation is anchored on a heading (`Anchor::Heading`, `src/refpath.rs:196`), which survives an edit above it; a line or a span (`Anchor::Lines`) does not. A row's line citation into a root not declared `frozen` is the finding `fragile-line-citation` (`src/validate_provenance.rs:141`), gating; no test names that finding, so nothing fails if the check is dropped. A template's line citation is resolved with no such check (`src/resolve.rs:764`). No type keeps a line locator out of a root that moves; no verb re-cites a moved passage; a source cited only by a commit sha is outside this repository (muisti's rows).

## What the job is shown finished by

- 31 law 9 (an id resolves to exactly one row; within a member a duplicate fails; at the instance two equal plain ids fail; a plain id never resolves into a member). The first half holds: `one_id_read_twice_is_refused_naming_every_place_across_files_and_gives_no_row` (`src/typed/registry_tests.rs:62`). The rest needs the resolver.
- 31 law 10 (every repository has a ref to itself; a cross-repository reference carries the prefix). Missing.
- 31 law 11 (references point down, never up from a mockspace). Missing.
- 32 law 5 (a field of expression type resolves to a value at load; a reference field to a missing row is a finding). The second half holds over text (`a_slug_naming_no_row_is_reported`, `src/rowref/tests.rs:89`). The first is owed here by the locked round: "Making the resolved registry is `rw-02a`'s" (topic `a-row-as-the-registry-holds-it`, "Expressions"), and the answers to its reviews name the expression resolution test as owed by this job (`202612050145-wbph_answers-to-the-reviews.md:18`). `Value<Resolved>` exists and holds no expression (`src/typed/value.rs:256`); nothing makes one.
- 32 law 13 (ids do not change at closing: resolve every id before and after). The key never holds the file (`the_same_rows_in_one_file_in_many_and_in_nested_directories_are_one_registry`, `renaming_or_moving_a_file_changes_nothing` in the root's `tests/registry_identity_is_the_key_path.rs`). Through a resolver: missing.
- 32 law 14 (a plain reference means the space it is written in; a first segment equal to a repository name is a repository reference; repository names and kind names are disjoint; every repository has a self row). Missing.
- 32 law 15 (nothing in a member refers upward). Missing.
- The resolver's contract suite, red on a planted second row of one id. Missing.

## Where the plan and the locked design differ

- The plan's line names `mockspace-refnames` among what this job lands in. The fold of a name there is what the resolver needs as it is; nothing of the job belongs in that crate, whose concern is the host's half of the standard.
- The plan's line does not name the resolved registry; the locked round hands it to this job (above). It also hands this job "wildcards, sets and the walker" (topic `a-row-as-the-registry-holds-it`, "Keys", the selector) and a key folding across repositories ("What a closed registry gives"). The predicates any, all and not are not this job's (the brief, entry 17).
- "Every repository has a row for itself": the locked round says an origin is "handed to the gather with each source, never written on a row and never a carrier's to know" and "what an origin stands for is the caller's" (the same topic, "Identity" and its appended "Identity, as the public reference says it"). A self row written by each repository in its sources would be a carrier's to know; a self row the resolver derives from the name the caller gives an origin keeps the locked shape.

## The point his words leave with two readings

A plain id written inside a member, read into a workspace. Searched first in the captured words (`homma search --in clause-dev/.data/op-responses`, "plain id without a repo ref pointing to the workspace itself" and "never upwards from mockspaces one way downwards"). Found, beside the two his file 29 and file 31 carry: on 25 November, "Problem with the downstream repo tickets having ref to a workspace instance row is that that is disallowed since it's outside the e repo" (`202611250725_fa460f1d_op-on-perhaps-the-modes-could-use-some-more-distinct.md:77`). The two readings: the plain id means the space it is written in, or the space reading it. Only the first lets a member's own plain ids keep pointing into the member once a workspace reads it, which his words of 4 December (file 31) and of 25 November both require; under the second every plain id of a member would point upward. The default is the first, derived, and his to strike.

## What moves in the round, and what is left to the jobs that move it

The round builds the resolver over a closed registry, and the places above that resolve by their own means stay, each moved by the job of the plan that owns it:

- (1), (5) and (9), the template and document resolution over text: `rw-02b`, one parser of every reference form, which replaces `src/refpath.rs` and `src/legacy_refs.rs`, and the resolved registry's renderers after it.
- (2), (3) and (4), the row references, the links and the backlinks over text, with the lint view's backlinks: `rw-02d`, the reference that does not resolve failing the gates, and `rw-01e` for the lints that read rows by their own means.
- (6) and (8), the citations by path and the provenance check: `rw-02b`.
- (7): `rw-02b`.
- (10), the facts crate's own index: not named by any job of the plan; the census of `rw-01e` is where a tool reading rows by its own means is named, and this note names it for that census.
