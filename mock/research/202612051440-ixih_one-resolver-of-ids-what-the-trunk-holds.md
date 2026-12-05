# One resolver of ids: what the trunk holds, before the round

Read on 5 December 2026 at `dev` `80ef137` of this repository, and letkajenkka at its `origin/dev` `ffe87ad` (24 November) beside the release this crate pins, `0.0.1-rc.1`. Written before round `202612051440-ixih` opens, for the work that gives every id one resolver. Each thing the work asks is taken in turn: what holds, where, and the test that fails if it stops holding, or what is missing.

## What the work asks, one thing at a time

### An id is a letkajenkka namespace path

Holds in part. A row's key is a path of names joined `::` (`DESIGN.md.tmpl` of `mockspace-registry`, "Keys"; the locked round `202612050145-wbph`, topic `a-row-as-the-registry-holds-it`, "Keys"). The check of a key is `is_key` in `src/typed/typing.rs`: it splits on `::` and asks `is_valid_slug` of each part. That is a hand reader beside the standard, not letkajenkka's parse: it agrees with the standard on the character set today, and nothing ties the two. Test that fails if the key form changes: `tests/registry_identity_is_the_key_path.rs` at the root and `the_prefix_rule_finds_a_branch_past_a_key_that_sorts_between` in `src/typed/registry_tests.rs`. Missing: an id as a type. `RowId` holds `kind: String` and `key: String` (`src/typed/row.rs:28`), and every reader of an id takes text.

A reference is read by the standard: `crate::names` in `src/refpath.rs:76` parses with `letkajenkka::Query` and reads a plain path through `mockspace_refnames::plain`, with a root in the host's naming folded (`root_in_host_naming`). Tests: `src/refpath_tests.rs`, `a_refusal_of_the_kind_the_standard_names_is_the_kind_the_error_carries` among them.

### What letkajenkka offers, and whether the crate can take it

`letkajenkka` is already a dependency of `mockspace-registry` and of `mockspace-refnames`, pinned `=0.0.1-rc.1` from crates.io (`Cargo.toml` of each). It is `no_std`, edition 2024, `rust-version = "1.85"`, with one optional dependency (`notko`). It offers `Query`, `Path<'a>`, `Step`, `Selector` (an ident, an ordinal, a range, a set, any, deep), the predicate `widens`, the reserved operation names `join` and `refsto` (`ident::RESERVED`), and `Arguments` for an operation's arguments. It offers no owned path type: a `Path` borrows the text it was parsed from. The trunk of letkajenkka is one commit past the release (`4ff8446`, the extension named as a shape), which this crate does not need. No git dependency is involved, so the repository's rule against an unpinned git dependency does not bear.

### Every space has a row for itself

Missing. `Origin` (`src/typed/row.rs:18`) is `Own` or `Named(String)`, named by whoever gathers a source; nothing holds a space's own name, and no row stands for a space. The space's name exists in the config as `project_name` (`mockspace.toml:14` here), which the registry does not read (`Declared` in `src/env.rs:167` reads `registry` and `ref`). The projects that read this crate, read on their trunks, each go by their repository's name, and none declares a root of the same name. One of them declares a kind `repo` (rows of the repositories its work writes in, fields `title` and `name`, both required), so a kind the crate ships under that name would fold into that project's and require its fields.

### A reference into another space carries that space's prefix

Missing. No code reads a first name as a space. The locked round leaves how a reference spells a space's prefix to this work (topic `a-row-as-the-registry-holds-it`, "Identity"), and keeps a key folding against the keys of its own origin only until a reference can spell a space (the same topic, "What a closed registry gives"). Test that would fail: none exists.

### A plain id written in a space's own tree means that space

Holds only as far as one registry is one space: `Registry<Closed>::row` reads under `Origin::Own` (`src/typed/registry.rs:226`). No resolver takes the origin a reference is written in, so a plain id written in a row of a space read by another has no rule at all.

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
11. `TextView::get` in `src/typed/text.rs`: the row of a `kind::key` text, the kind folded there, the lookup by text that the readers of the text view use.
12. `RegistryView::row` and `RegistryView::field` in `lint-rules/src/registry_view.rs:95,99`: a lint's row and field by their qualified text, over the rows the engine hands the view.
13. `file_of` in `src/append/mod.rs:63`: the row an append names, looked up as `ns::id` text through `TextView::get`, for the file that holds it.
14. `load_registry_for_expr_from` in `src/load.rs:90`: which kinds an expression names, read by splitting its text on every character that is not a name's, and the kinds those reach through their kind-typed fields, to load only those.
15. `Registry<Closed>::row` and `Registry<Closed>::row_of` in `src/typed/registry.rs:226`: a row by its kind and key under one origin, the first under the space's own. The second is the lookup the resolver itself is built on; the first is a caller's way to a row past the resolver.

Several resolvers, then, over text. None reads the typed rows of a closed registry, none knows an origin.

### One relation field typed as a reference, backlinks by a selector

Holds over text. The reference syntax says a kind relates rows through one `ref[]` field and the other end is derived (`docs/REFERENCE-SYNTAX.md`, "One field for a relation"; `src/rowref/link.rs` module text). `refsto` is the selector (letkajenkka reserves the name). Tests: `refsto_names_what_answers_a_row`, `refsto_on_a_row_that_does_not_exist_does_not_resolve` (`src/rowref/render_tests.rs:94,114`), `referrers_finds_the_rows_that_point_at_one` (`src/rowref/tests.rs:287`), `a_link_is_listed_from_both_ends_with_its_field` (`src/rowref/link_tests.rs:306`). Missing: the same over typed rows and origins. A kind may declare any number of `ref` and kind-typed fields, and every one of them is read as an edge.

### A citation of bytes carries a locator that survives an edit above it

Holds in part. A citation is anchored on a heading (`Anchor::Heading`, `src/refpath.rs:196`), which survives an edit above it; a line or a span (`Anchor::Lines`) does not. A row's line citation into a root not declared `frozen` is the finding `fragile-line-citation` (`src/validate_provenance.rs:141`), gating; no test names that finding, so nothing fails if the check is dropped. A template's line citation is resolved with no such check (`src/resolve.rs:764`). No type keeps a line locator out of a root that moves; no verb re-cites a moved passage; a source cited only by a commit sha is outside this repository.

## What shows the work finished

- An id resolves to exactly one row: within a space a second row of one id is refused, two equal plain ids of one space are refused, and a plain id never resolves into another space. The first part holds: `one_id_read_twice_is_refused_naming_every_place_across_files_and_gives_no_row` (`src/typed/registry_tests.rs:62`). The rest needs the resolver.
- Every space has a row for itself, and a reference into another space carries its prefix. Missing.
- References point down, never up or across from a space read by another. Missing.
- A field written as an expression answers a value of its field's type, and a reference field naming a missing row is a finding. The second half holds over text (`a_slug_naming_no_row_is_reported`, `src/rowref/tests.rs:89`). The first is left to this work by the locked round, which makes the resolved registry this work's (topic `a-row-as-the-registry-holds-it`, "Expressions"; `202612050145-wbph_answers-to-the-reviews.md:18`). `Value<Resolved>` exists and holds no expression (`src/typed/value.rs:256`); nothing makes one. Nothing resolves an expression when a registry is loaded, and this work does not change that: the check and the renderers read the registry as text, and the answers are made on request, by the resolver.
- Ids do not change when a round closes: every id resolves the same before and after. The key never holds the file (`the_same_rows_in_one_file_in_many_and_in_nested_directories_are_one_registry`, `renaming_or_moving_a_file_changes_nothing` in the root's `tests/registry_identity_is_the_key_path.rs`). Through a resolver: missing.
- A plain reference means the space it is written in; a first name equal to a space's name is a reference into that space; space names and kind names are disjoint; every space has a row for itself. Missing.
- Nothing a space read by another writes refers upward. Missing.
- The resolver's contract suite, red on a planted second row of one id. Missing.

## Where the work as asked and the locked design differ

- The work as asked names `mockspace-refnames` among the crates it lands in. The fold of a name there is what the resolver needs as it is; nothing of the work belongs in that crate, whose concern is the host's half of the standard.
- The work as asked does not name the resolved registry; the locked round hands it to this work (above). It also hands this work wildcards, sets and the walker of a reference (topic `a-row-as-the-registry-holds-it`, "Keys", the selector) and a key folding across spaces ("What a closed registry gives"). The predicates any, all and not inside an expression are not this work's.
- A row for every space: the locked round has an origin handed to the gather with each source, never written on a row and never a carrier's to know, what it stands for being the caller's (the same topic, "Identity" and its appended "Identity, as the public reference says it"). A self row written by each space in its sources would be a carrier's to know; a self row the resolver derives from the name the caller gives an origin keeps the locked shape.

## What a plain id means

A plain id written inside a space read by another. Two readings were open: the plain id means the space it is written in, or the space reading it. Only the first lets a space's own plain ids keep pointing into that space once another reads it; under the second every plain id of such a space would point upward, into the space reading it, and nothing a space writes may reach up or across. A plain id therefore means the space it is written in, and there is no second reading to declare.

## What moves in the round, and what is left to the work that moves it

The round builds the resolver over a closed registry, and the places above that resolve by their own means stay, each moved by the later work that owns it:

- (1), (5), (9) and (11), the template and document resolution over text and the text view's lookup: the one parser of every reference form, which replaces `src/refpath.rs` and `src/legacy_refs.rs`, and the renderers reading the resolved registry after it.
- (2), (3) and (4), the row references, the links and the backlinks over text, with the lint view's backlinks: the work that makes a reference that does not resolve fail the gates.
- (12), the lint view's rows and fields: the census of the tools and lints that read rows by their own means, which moves each onto the typed registry.
- (6) and (8), the citations by path and the provenance check, and (7), the reader of the old spelling: the one parser of every reference form.
- (13), the append's lookup of its row: the same census.
- (14), the partial load of the kinds an expression names: the check reading the answers, which reads an expression through the resolver and loads what its answer reaches.
- (15), the typed registry's lookups by kind and key: `row_of` stays, as what the resolver is built on; a caller of `row` holding an id's text moves onto the resolver with the renderers reading the resolved registry.
- (10), the facts crate's own index: the census of the tools that read rows by their own means.
