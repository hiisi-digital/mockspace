# Source changelist: what the facts withhold, and what the design says of it

**Date:** 2026-12-05
**Doc changelist:** `202612051835-pydz_changelist.doc.lock.md`
**Source topics:** `202612051835-pydz_topic.what-the-facts-withhold-and-what-the-design-says-of-it.md`

The design already stands in the templates; the source gains the tests that pin what it says and one refusal. Each test is run against the source as it stands, and the one of the refusal is seen to fail first. No file of `mockspace-registry` is touched, and no behaviour of the crate moves but the refusal.

## CHANGE: `crates/mockspace-facts/src/config.rs`

- `root_of` refuses a `root` whose `name` is empty, naming `root.name`, as it refuses a `root` with no `name` or no `under`. Both shapes read their roots through it.

## CHANGE: `crates/mockspace-facts/tests/`

- `a_header_with_a_hyphen_has_its_place_folded_in_the_first_shape.rs`: a test of one header written in two files with one key, which prints two `row`, `id` and `field` lines and two `file` facts with each file, no refusal and exit 0 through the binary; a test of two rows with no `id` and equal fields under `a-b` and `a_b`, which are withheld with one refusal naming a key that begins `~`, the folded space and both headers.
- `an_expression_in_a_field_typed_as_a_kind_or_ref_is_a_reference.rs`, new: an expression that resolves, one that names no row and a `refsto(...)` expression, each in a scalar field typed as a kind, in one typed `ref`, and in a list of each, printing one `reference` fact of the written value with `resolved`, `dead` and `foreign`. Each is seen to fail with the arm of `declared.rs` that reads an expression in such a field removed.
- `the_config_is_read_with_defaults_and_refuses_what_it_does_not_know.rs`: a `root` with an empty `name` is refused naming `root.name`, in the first shape and in the declared one; a `root` with a name is still read. Seen to fail first.

## Tests run before the source lock

`cargo test --no-fail-fast -p mockspace-facts`, `cargo mock --lint-only --commit`, `cargo mock`; the release binary over a real registry in both shapes, the line counts and exit codes compared with those before.
