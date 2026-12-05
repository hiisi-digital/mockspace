# Doc changelist: what the facts withhold, and what the design says of it

**Date:** 2026-12-05
**Source topics:** `202612051835-pydz_topic.what-the-facts-withhold-and-what-the-design-says-of-it.md`
**Research:** `mock/research/202612051658_facts-of-a-tree-in-the-new-shape-and-the-difference-of-two.md`

The design says exactly what the facts of a tree withhold and why, what the key of a row with no `id` is, what an expression that is no path comes to, what a plain name is in each shape, and that a `root` has a name. It stops saying the crate withholds two rows of one id.

No template names a design round, a job of a plan, a branch, a person, workspace jargon, or how a decision was made.

## CHANGE: `crates/mockspace-facts/DESIGN.md.tmpl`

- "What a run refuses": the sentence "The registry withholds two rows of one id, and so does this crate" goes. A key written twice under one header is two equal lines, which the tree holds, in one file or in two. Two headers that fold alike holding one key are one place made of two headers, which no line can say: those rows are withheld and one refusal names the key, the folded space and each header with its file. A row with no `id` is keyed by the digest of its fields without its header, so two such rows with equal fields under two headers that fold alike are withheld the same way, and the refusal names a key that begins `~`.
- "The shapes": an expression in a field typed as a kind or as `ref` that is no path, such as `refsto(<id>)`, lands nowhere and is `foreign`, its `to` the expression as written.
- "The fact": the key of a row with no `id` is said once, and the two ways a pair of rows of one key reads (equal lines, withheld) are told apart there by the headers.
- "What a reference, a citation and a stamp are": a plain name is a reference, in today's shape, only in a field the config lists or after a marker; in the declared shape a plain name in a field typed `ref` is a `foreign` reference and in a field typed as a kind is the key of a row of that kind. Said by shape.
- "The config": a `root` has a `name` that is not empty and an `under`; one with an empty `name` is refused naming `root.name`, in both shapes.

## The topics of this round, taken whole

`202612051835-pydz_topic.what-the-facts-withhold-and-what-the-design-says-of-it.md`, sections 1 to 6, is taken whole. It amends two sections of the closed round `202612051700` and names them:

- `202612051700_topic.the-facts-of-a-tree-in-the-new-shape.md`, section 5, last sentence: two rows of one key under headers that fold alike are withheld, no longer equal lines.
- The same topic, section 4, second paragraph, its sentence on a string of two names or more: a candidate by its shape only in a field the declaration did not answer, as `202612051752-bdu0_topic.a-declared-tree-says-each-reference-once.md`, section 2, settled.

The design below stands on those sections as amended. No other topic stands flat in `mock/design_rounds/`.

## What the source changelist will owe

- A test that pins the first half of section 1: one header written in two files with one key prints two lines of each fact, no refusal, exit 0.
- A test of two rows with no `id` and equal fields under `a-b` and `a_b`: withheld, the refusal naming a key that begins `~`.
- A test of an expression in a field typed as a kind and in a field typed `ref`, each scalar and in a list, that resolves, that names no row and that is a `refsto(...)`; each seen to fail with the arm of `declared.rs` that reads it removed.
- A negative test of a `root` with an empty `name`, seen to fail first, and the refusal in `config.rs`.

## Tests run before the source lock

`cargo test --no-fail-fast -p mockspace-facts`, `cargo mock --lint-only --commit`, `cargo mock`.
