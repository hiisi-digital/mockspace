# Doc changelist: what a gate reads, what it cannot read, and where a reference stands

**Date:** 2026-12-05
**Source topics:** `202612052303-mpyd_topic.what-a-gate-reads-and-what-it-cannot-read.md`, `202612052303-mpyd_topic.how-the-readers-place-a-reference-and-what-they-cost.md`
**Research:** `mock/research/202612052003-njo6_what-six-projects-see-when-every-reference-that-answers-nothing-blocks.md`

The design says which files the engine reads for references, from the index and the working tree, with the limit that follows; that a file it cannot read is a finding; that the files a data ref holds, the hand pages under `docs/` and the templates under `agent/` are read; that a field the renderer withholds is a miss of the resolver; where a key and an item are placed; what a document leaves unread and what an escape is; and that the fields the renderer computes have one owner. The design documents that change are the registry crate's and the names crate's; `docs/REGISTRY.md` and `docs/REFNAMES.md` follow by generation. The hand page `docs/REFERENCE-SYNTAX.md` says the same for a reader of the syntax, and is itself read now.

No template names a design round, a job of a plan, a branch, a person, workspace jargon, or how a decision was made.

## Sections of the topics this changelist rests on

- First topic, section 1, the index and the working tree: "References that answer nothing", the paragraph of the files read. It corrects section 1 of the second topic of `202612052003-njo6`.
- First topic, section 2, a file that cannot be read: the same paragraph and "Findings". It reverses the second paragraph of that section.
- First topic, section 3, the files of a data ref: the same paragraph.
- First topic, section 4, `docs/` and `agent/`: the same paragraph and the hand page. It reverses section 2 of `202612051721-t17n`.
- First topic, section 5, a withheld field: "The resolver" on its misses, and "References that answer nothing", where the gap sentence goes. It reverses section 5 of `202612051721-t17n` in that part.
- Second topic, section 1, the fields the renderer computes: "References that answer nothing".
- Second topic, section 2, the line of a key and an item: "References that answer nothing", on `References::in_rows`.
- Second topic, section 3, what a document leaves unread: "References that answer nothing", the names crate's `Fences` row, and the hand page.
- Second topic, section 4, cost: source, with `Lines` named in "The raw form and the carrier".
- Second topic, section 5, what the closed rounds say wrongly: said in the topic; closed rounds are not edited, so nothing else changes for it.
- Second topic, section 6, small things: the hand page, and source owed by the source changelist.

No other topic stands flat in `mock/design_rounds/`.

## CHANGE: `crates/mockspace-registry/DESIGN.md.tmpl`

- "The raw form and the carrier": a table file's rows are placed by `Lines`, an index of the line starts of the bytes, built once per file read.
- "The resolver": a field declared internal answers `Miss::FieldWithheld`, as a row a rule withheld answers `Miss::Withheld`.
- "References that answer nothing":
  - `References::in_rows`: a key of a field typed as a kind and an item of a `ref` field are named at the line the value stands on, an item of a list over several lines at its own line, as a placeholder in a field is.
  - `References::in_text`: a fenced block inside a blockquote or a list item is left alone, a code span in a document may run over the lines of a paragraph, and an escape is a backslash no other backslash escapes, in documents only, with the reason.
  - The fields the renderer computes are named by `Computed` and answered by `Computed::of`, which the resolver's `Miss::is_computed_field` and the renderer both ask.
  - The paragraph of the files: the files are those git tracks, listed from the index of the run, and those the data refs hold; their text and the rows are read from the working tree, so a commit whose staged text differs from the working tree, and a push whose tip differs from it, are judged by the working tree, a limit of every gate of the engine. Every template and markdown document under the mock directory that the engine did not write, `agent/` included, and every page under `docs/` that it did not write, is read. A file the listing names that cannot be read, missing from the working tree, left out by a sparse checkout, with a path or a text that is not UTF-8, is `references-not-read`, and so is a tree in no git repository. A held file the instance removed is not read.
  - The example paragraph: a fence anywhere a container puts it, a code span, an escape.
  - The generation scan paragraph: the sentence that a withheld row or field is a gap goes; a withheld row and a withheld field are misses reported from their source, and the renderer writes nothing in place of a withheld field.
- "Findings": `references-not-read` names the file and why it was not read, and blocks every run.

## CHANGE: `crates/mockspace-refnames/DESIGN.md.tmpl`

- The `Fences` row: a fence inside a blockquote or a list item counts, the markers of the containers before it taken off.

## CHANGE: `docs/REFERENCE-SYNTAX.md`

- The paragraph on links and scope: the files read are the tracked ones and those the data refs hold, the hand pages under `docs/` among them; a file that cannot be read is `references-not-read`; an example is written in a fenced block or a code span, and in a document an escaped opening brace; the sentence on the spelling before the standard says what each place does with one.
- Every example of the syntax on the page stands in a code span or a fenced block, and no line is over a hundred characters.

## What the source changelist will owe

- `mockspace-registry`: `Miss::FieldWithheld`; `Computed` and `Computed::of`, read by the resolver and the renderer; the renderer writing nothing for a withheld field; the line of a key and an item; the fence in a container, the code span over lines and the escape; `Lines` in the carrier and the reader of rows; `nearest` asked once per kind and key over keys gathered once.
- `mockspace-refnames`: `Fences` takes the markers of a container off.
- The engine: the listing with the held files, `docs/` and `agent/`; `references-not-read` for each file that cannot be read; the stale comment; the shared test helpers; the licence header; the skill's neutral example.
- Tests that fail before each piece; the repository's own pages put right.

## Tests run before the source lock

`cargo test -p mockspace-registry --features test-support --no-fail-fast`, `cargo test -p mockspace-refnames`, the engine's `--lib registry:: entry::`, the root test targets touched, `cargo mock --lint-only --commit`, `cargo mock --lint-only --strict`, `cargo mock`.
