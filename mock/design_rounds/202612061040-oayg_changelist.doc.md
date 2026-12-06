# Doc changelist: the engine hands no keeper

**Date:** 2026-12-06
**Source topics:** `202612061040-oayg_topic.the-engine-hands-no-keeper.md`, `202612061040-oayg_topic.a-header-after-a-byte-order-mark-and-the-record-of-kinds.md`, `202612061040-oayg_topic.the-red-runs-the-law-file-and-the-bench-inputs.md`
**Research:** `mock/research/202612060714_the-registry-index-what-the-trunk-holds.md`, `mock/research/202612061040_the-registry-index-each-test-held-red-without-its-fix.md`
**Corrects:** rounds `202612060718-juj9` and `202612060839-t2i7`, by the sentences the first topic lists in section 5.

No run of the engine hands the registry index a keeper: a run, a query and a run that only generates load the registry from nothing, once a run, since the committed bench shows the check through a warm index costing more than the check from nothing at every measured point. The index stays in the registry crate with no caller in the engine, and the design says what a run must be shown before it hands one. The count of a run's loads is said only when timings are asked for. A header after a byte order mark is read as the carrier reads it.

No template names a design round, a branch, a person, workspace jargon, or how a decision was made.

## CHANGE: `crates/mockspace-registry/DESIGN.md.tmpl`

- "The registry index", the list of what stales an entry: the last item says the code that made the entry, by the keeper's own salt, and no longer what the engine salts with.
- "The registry index", a paragraph added after the law: the engine hands no keeper, and a run, a query and a run that only generates each load from nothing, once; the reason, the bench `registry-cold`, run `20261206T093205Z-a13030d`, with its four medians; what a run of a bench must show before a run of the engine hands a keeper (the warm arm at or below the check from nothing at every measured point, and arms for a warm load with the store already open, a cold load through the index with its confirmation, and the lints' own open of the store with the index's entries in it).
- "The registry index", the law: a file whose first header follows a byte order mark is among the spellings the partial load is held over.
- "Reading part of a registry": a header is a line whose first characters past its indent are `[[`, on the first line past a byte order mark too, as the carrier reads it.

Verification: every backticked name exists in source at the source lock (`design-doc-source-mismatch`); no `undocumented-type` for `mockspace-registry`; the leakage greps find no round, job, branch, person or workspace term; "the engine salts" is in no template.

## CHANGE: `crates/mockspace-registry/BACKLOG.md.tmpl`

"The index" gains: the engine's runs loading the registry through the index, once a bench shows it costs no more than the load from nothing.

Verification: the item is described in `DESIGN.md.tmpl` as not done.

## CHANGE: `docs/USAGE_GUIDE.md`

The verdict store's paragraph: a run opens the store at most once and the lints and the lint of one edit read that one store; no run keeps an entry of the registry index in it; two engines used in turn judge every lint unit after a switch; a run that only generates opens no store. The sentence on `MOCKSPACE_TIMINGS=1` names the count of the registry loads the run made among what it prints.

Verification: "the registry's load and a query", "kept in it under the identity" and "loads the registry through its index" are not in the guide.

## CHANGE: `mock/research/202612060714_the-registry-index-what-the-trunk-holds.md`

One closing paragraph: what the bench decided for the work the note describes.

## UNCHANGED: `crates/mockspace-registry/README.md.tmpl`, `crates/mockspace-registry/Cargo.toml`

What the crate depends on is unchanged: it keeps the seam its index is kept through.

## UNCHANGED: "What the crate does not do: Say which files hold which kind."

It stands, on live text alone, as the second topic's section 2 says.

## The flat topics this round inherits

None stand flat in `mock/design_rounds/` on this branch but this round's three, and `dev` holds none. The four closed rounds on a branch this one cannot see (`202612051721-t17n`, `202612052003-njo6`, `202612052303-mpyd`, `202612060126-ym1v`) change how references are read and resolved and the carrier's lines; this round changes none of their sections.

## What the source changelist will owe

Taken down first, in a commit of its own that builds: `registry::keeper` and `registry::load_for_run`; the keeper argument of `cmd_query` and `load_registry_for_expr_from`; the dispatch's keeper for the query and its one load through the index, with the line it printed; the root test whose only subject is that line. The run's one load then calls `registry::load_registry_for`, once, before the lints.

Then: a test of the header after a byte order mark, committed and red before `Headers::of` reads past the mark, in the spelling test and the law's generator; the count of loads printed only where `MOCKSPACE_TIMINGS` asks, the root test asking for it; a root test that a run that only generates opens no verdict store; the rustdoc of `DiskVerdicts::for_run`; the bench's words on what reruns its tree.
