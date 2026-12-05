# Doc changelist: an id read by the standard, the spaces a registry reads, and the one resolver

**Date:** 2026-12-05
**Source topics:** `202612051440-ixih_topic.an-id-a-space-and-the-one-resolver.md`, `202612051440-ixih_topic.answers-backlinks-and-the-resolver-suite.md`
**Research:** `mock/research/202612051440-ixih_one-resolver-of-ids-what-the-trunk-holds.md`

An id is read by the standard's parse and held as a type made only by that read. Every space a registry reads has a name, and its own row is the pairing of that name and its origin, derived and never written. A reference's first name says a space, a kind or neither; a space read by another names only itself; a plain id means the space one declared rule names, with both readings built and the space it is written in the default. One resolver answers every id over a closed registry, answers the expressions of a row into resolved values typed against their fields, and answers `refsto` with the rows citing a row through one walk of the relation fields. A citation's anchor gives the bytes it stands for. Every resolver is held to one contract suite.

No template names a design round, a job of a plan, a branch, a person, workspace jargon, or how a decision was made.

## CHANGE: `crates/mockspace-registry/DESIGN.md.tmpl`

- "Keys": a key is read by the standard's parse, as every reference is, and `IdPath` is an id held as its names, made only by that read; `RowId::path` gives a row's id as a path.
- "The registry": `Registry<Closed>::origins` gives every origin a source was gathered under.
- A new section, "Spaces": `SpaceName`, a space's name folded as a name of the standard; `Spaces`, every space a registry read under its name, the space's own name taken from its environment, which is each space's row for itself; the refusals `unnamed-space`, `space-named-like-a-kind`, `space-named-like-a-root` and `space-named-twice`, and that a refused space has no prefix.
- A new section, "The resolver": `Resolver`, made over a closed registry, the space's own name, the rule and the roots, and `Resolver::for_env` taking them from a `RegistryEnv`; `PlainIds` with `where-written` and `where-read`, the rule held in one place, `where-written` the default; `ResolveDecl`, the table `[registry.resolve]`; what the first name of a reference says; that a space read by another names only itself; the key and at most one field after a kind; `Target` (`Space`, `Row`, `Field`, `Citing`) and `Miss` (`NotAnId`, `NothingNamed`, `CrossesSpaces`, `NoRow`, `Withheld`, `NoField`); `Citing`, a row citing another and the field it does it in.
- A new section, "Answers": `Resolver::answer`, a row's fields as `Value<Resolved>`; what each target answers in a field of each type; the refusals `answer-of-wrong-type`, `unresolved-expression`, `expression-cycle`, with `value-out-of-bounds` and `value-not-in-set` on an answer; that a refused row gives no resolved fields.
- A new section, "The rows citing a row": `refsto(<id>)` answered by the resolver; what an edge is; the one walk when the resolver is made; a space read by another sees only its own citing rows.
- "Refusals": the seven new kinds in their groups, the space refusals under their own heading.
- A new section, "The resolver suite": `Resolve`, `ResolverFixture`, `resolver::contract::suite`, its `Report` and `OneResolver`, the fixture of `Resolver`, behind `test-support`; the ten laws and the case each fails on.
- A new section, "A citation's anchor": `Anchor::passage`, the bytes a heading's section or a span of lines stands for, and why a heading survives an edit above it and a line does not.
- "What the crate does not do": "Resolve an expression to a typed value" goes; in its place, that the check of a registry and the renderers do not yet read the resolved row.

Verification: every backticked type exists in source at the source lock (`design-doc-source-mismatch`); no `undocumented-type` for `mockspace-registry`; the leakage greps find no round, job, branch, person or workspace term.

## CHANGE: `crates/mockspace-registry/BACKLOG.md.tmpl`

"The resolved registry of typed values" goes from Values; added: the check and the renderers reading the resolved row; wildcards, sets and the walker in a reference; a key folding across spaces; a line anchor into a root that moves refused by its type.

Verification: none of its items is described in `DESIGN.md.tmpl` as shipped.

## CHANGE: `docs/REFERENCE-SYNTAX.md`, a new section "Spaces" after "Identity"

A space's name, its row for itself, a reference into another space written with that space's name first, a space read by another naming only itself, the two readings of a plain id and `[registry.resolve] plain_id` choosing one, `where-written` by default.

Verification: the section names `plain_id`, `where-written`, `where-read`, and the word workspace is not in it.

## CHANGE: `docs/REFERENCE-SYNTAX.md`, "What the syntax leaves to mockspace"

`refsto(<id>)` answers the rows citing a row, through every field typed as a kind or as `ref`.

## CHANGE: `docs/REFERENCE-SYNTAX.md`, "What is checked"

The space refusals listed; the answers of an expression and their refusals named as what a resolved row is held to.

Verification: the section names `space-named-like-a-kind` and `answer-of-wrong-type`.

## The flat topics this round inherits

None stand flat in `mock/design_rounds/` on this branch, and no remote branch holds one this branch cannot see that a closed round has not taken.

## What the source changelist will owe

New in `mockspace-registry`: the module `resolver` with `IdPath`, `SpaceName`, `Spaces`, `PlainIds`, `ResolveDecl`, `Resolver`, `Target`, `Miss`, `Citing`, the trait `Resolve`, the fixture trait `ResolverFixture`, `OneResolver` and the module `resolver::contract` behind `test-support`; `Registry<Closed>::origins`; `RowId::path`; `Anchor::passage`; seven variants of `Refusal`; `is_key` through the standard. `RegistryDecl` gains `resolve`; `Env` gains the space's name and the rule, read from `project_name` and `[registry.resolve]`; `RegistryEnv` gains `space` and `plain_ids`; `[registry]` takes `resolve` among its keys and an unknown key under `[registry.resolve]` is `unknown-config-key`; the check reports the resolver's refusals of the spaces. In the engine: its config hands over the space's name and the rule.

Tests owed, each with its failing case: the suite instantiated by the resolver, each law with a planted resolver that breaks it, the second row of one id among them; compile-fail tests for an id made other than by the read and for spaces made other than by their check; the heading's passage after an edit above, and the line's; `fragile-line-citation` held; the configuration read and an unknown key under it reported.
