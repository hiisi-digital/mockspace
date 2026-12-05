# Doc changelist: one meaning of a plain id, what the check reports, and the resolver's edges

**Date:** 2026-12-05
**Source topics:** `202612051536-pqcv_topic.one-meaning-of-a-plain-id-and-what-the-check-reports.md`, `202612051536-pqcv_topic.the-resolver-s-edges-and-the-tests-it-owes.md`
**Research:** `mock/research/202612051440-ixih_one-resolver-of-ids-what-the-trunk-holds.md`

A plain id means the space it is written in, and nothing declares it: the setting that chose between two readings goes, with the second reading. The design says what the walk of the rows citing a row reads and rules nothing on how many reference fields a kind declares. The check reports the refusals of the spaces and not the refusals of an answer, which no check asks for yet, and nothing resolves an expression when a registry is loaded. `refsto` of what is no row is a miss of its own, a heading is read by the rule of CommonMark, and a citation's anchor resolves through its passage.

No template names a design round, a job of a plan, a branch, a person, workspace jargon, or how a decision was made.

## CHANGE: `crates/mockspace-registry/DESIGN.md.tmpl`

- "Keys": `RowId::path` reads the row's kind and key through `IdPath::parse`.
- "The resolver": `Resolver` is made over a closed registry, the space's own name and the roots; a plain id, a reference whose first name is a kind's, is read in the space it is written in, chosen in one place, and nothing declares another reading; `PlainIds`, `ResolveDecl`, `[registry.resolve]` and `RegistryEnv::plain_ids` go; `Resolver::for_env` takes the name and the roots; `Miss::NotARow`, `refsto` of an argument that answers a space or a field.
- "Answers": nothing resolves an expression when a registry is loaded; `Resolver::answer` gives the answers when asked, and its refusals are given to the caller and reported by nothing.
- "The rows citing a row": the walk reads every field a kind declares as a reference, a field typed as a kind or as `ref`; nothing about how many a kind may declare.
- "A citation's anchor": a heading is a line CommonMark reads as an ATX heading, read by one function used by every reader of a heading; `resolve_anchor` gives the line an anchor's passage starts at.
- "Refusals": the refusals of a declaration, a source, a row, the whole set and the spaces report as findings of their kinds, gating every run; the refusals of an answer are named apart and are no finding kinds until the check reads answers.
- "The resolver suite": the fixture takes no rule; law 3 is that a plain id means the space it is written in; law 5 runs over texts generated from the rows of three spaces; law 6 names the space of each refusal; law 10 answers into every scalar type and holds bounds; each planted resolver is run against every law.
- "What the crate does not do": resolve an expression when a registry is loaded.

Verification: every backticked type exists in source at the source lock (`design-doc-source-mismatch`); `PlainIds`, `ResolveDecl`, `where-read` and `plain_ids` are not in the file; the leakage greps find no round, job, branch, person or workspace term.

## CHANGE: `crates/mockspace-registry/BACKLOG.md.tmpl`

Under Values, added: a text field written as one whole expression that answers no string is refused by the design; whether it is answered with text instead is settled when the check reads answers. Added: the check reporting the refusals of an answer as findings.

Verification: none of its items is described in `DESIGN.md.tmpl` as shipped.

## CHANGE: `docs/REFERENCE-SYNTAX.md`, "Spaces"

The examples name a neutral space, `other`; a plain id means the space it is written in, with no setting, so a space's references mean the same read alone or read by another; the `[registry.resolve]` block goes.

Verification: the file names no real project, and `plain_id`, `where-read` and `[registry.resolve]` are not in it.

## CHANGE: `docs/REFERENCE-SYNTAX.md`, "What the syntax leaves to mockspace"

`refsto(<id>)` answers through every field a namespace declares as a reference.

## CHANGE: `docs/REFERENCE-SYNTAX.md`, "What is checked"

The space refusals are findings; the refusals of an answer are given by the resolver to whoever asks for a row's answers, and no check reports them yet.

## The flat topics this round inherits

The two topics of this round, `202612051536-pqcv_topic.one-meaning-of-a-plain-id-and-what-the-check-reports.md` and `202612051536-pqcv_topic.the-resolver-s-edges-and-the-tests-it-owes.md`, each taken whole above or by the source changelist. No other topic stands flat in `mock/design_rounds/` on this branch.

## What the source changelist will owe

Gone from `mockspace-registry`: `PlainIds`, `ResolveDecl`, `RegistryDecl`'s `resolve`, `Env`'s `resolve`, `RegistryEnv::plain_ids`, the check of `[registry.resolve]`'s keys, `resolve` in `[registry]`'s keys, and the three answer kinds in `FINDING_KINDS`. In the engine: `Config`'s `registry_resolve` and its `plain_ids`. New: `Miss::NotARow`; one reader of an ATX heading line in the citation reader; `RowId::path` through `IdPath::parse`; `resolve_anchor` through `Anchor::passage`; the suite split into files, its fixture with no rule, its laws as above.

Tests owed, each seen red before its fix or said to guard what already held: law 5 over generated texts; law 6 naming the space of each refusal; law 10 over every scalar and on bounds; every planted resolver against every law; `refsto` through each kind of edge alone; `expression-cycle` naming its row and fields; the rows citing a row seen from a space read by another, in a world where the reading space cites the same row; `refsto` of a space and of a field; each heading case; a span that starts at zero or ends before it starts; the four space refusals through the check; the three answer kinds out of `FINDING_KINDS`; `[registry.resolve]` reported as an unknown key.
