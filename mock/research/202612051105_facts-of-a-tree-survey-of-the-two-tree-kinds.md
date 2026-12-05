# The facts of a tree: a survey of the two tree kinds as they stand today

Job `rw-22a`. Read by hand with `awk` and `ls` over the working trees of the clones named below on 5 December 2026, before any design. Holds for: the working trees as found, each at its own checked-out head, read-only; the counts are of text lines and headers and carry no claim about what a loader makes of them.

## Kind one: a mockspace registry directory of a member

Where: `<mock>/registry/` of arvo, hilavitkutin, muisti and kaski. Files read: 15, 107, 7 and 3647.

Shape of a file: a TOML file of arrays of tables, `[[<namespace>]]`, one table a row. A namespace is a header name, and it may hold a hyphen (`[[ikiuni-renderer]]`, 9864 rows in kaski). A directory may hold one namespace in many files (kaski `tenet/`, `bevy/`, `ticket/items/`), or one file may hold several namespaces. The file a row sits in is never part of what it is.

Header counts, largest per member: arvo `retirement` 196, `proposal` 176, `probe` 120, `question` 112, `ruling` 110; hilavitkutin `tenet` 858, `question` 62, `ticket_move` 42, `ticket` 39; muisti `query` 404, `ruling` 9; kaski `ikiuni-renderer` 9864, `ticket_move` about 5800 over three files of that name, `ticket` about 3300, `intake` 1234, `tenet` 930, `bevy` 824.

Identity: the field `id` on every row of every namespace read: the counts of `id =` lines against `[[` headers looked short for `ticket_move` (fields `ticket`, `to`, `by`, `at`), `intake_verdict` and some `[[bevy]]` rows, which the first hand count read as rows with no name. The runs below show it was a miscount: the facts of arvo, hilavitkutin, muisti, kaski and of the lane files and closed rows give one `id` fact for every `row` fact (808, 1038, 420, 24737 and 6980 of each), and no row of today's trees is keyed by a digest. A row with no `id` is a possible row all the same (a table file may hold one), so the format has a key for it, and a test holds it.

Values that are references, by the first segment of a written `a::b` string over all rows:

- Two segments: `tenet::x` (kaski 4046, hilavitkutin 588), `ikiuni-renderer::x` (kaski 6349), `ikiuni::x`, `subject::x`, `question::x`, `ruling::x`, `law::x`. The first segment is a namespace of the same tree or of another repository's tree. `ikiuni::x` is in kaski and in no namespace of hilavitkutin.
- Three segments and more with a first segment that is a root and no namespace: `seed::<dir>::<file>` (kaski 6823), `panel::<dir>::<file>::<heading>` (arvo 306), `mock::research::<dir>::<file>` (hilavitkutin 642 at five segments), `research::<dir>::<file>::<heading>` (kaski 1244). Their names are folded: a stamped directory opens on the letter `t` (`research::t202609281300_scope::canon_seed::which_part_is_the_intent_named_apart`).
- A plain id with no `::`, in a field that names a row by its id and nothing else: `cites`, `superseded_by`, `supersedes`, `answers` in part, `unblocks`, `replacement`. Which field does is read off the rows by hand; no schema file exists (the declarations are `[[registry.namespace.field]]` tables of the member's `mockspace.toml`, typed `ref` or `ref[]`).

Citations by path: a written path with a stamp ahead of it in one field (`answers = ["2026-11-04T10:00:00Z: mock/research/202611040900_canon-review/ANSWERS.md"]`), a document with a line (`doc = "000_FUNDAMENTALS_INDEX.md:19"`, 11309 rows of kaski, the document in another repository), and paths inside free text (`note`, `because`, `quote`, `what`).

Stamped names: the folded `t<12 digits>_<name>` segments of references; the written `<12 digits>_<name>` and `<12 digits>-<4 letters>` names in paths; and the dates of a stamp in `answers`.

## Kind two: the lane files and the closed rows of a workspace content repository

Where: `scripts/life/*.toml` (64 files, 6191 `[[action]]` rows) and `tickets/closed/` (788 files) under the content repository's `.shared`.

Lane file: `[[action]]` rows. Fields: `key` (the identity, on every row), `what`, `owner`, `lane`, `note` (6096), `done_when` (5403), `part_of` (2961, always one string), `needs` (558 rows, always a list, 420 in the counted files), `source` (1074, 601 in the counted files), `manual` (788). A few files also carry `title`, `[tool]` and `[[status.inject]]`, which are no rows: a root key that is no array of tables.

References: `part_of` and `needs` name another row's `key`; a `needs` element can be written `kaski::<key>`, the key in another repository's tickets (1 of the lists counted). A key can also name a closed row, the file of that name under `tickets/closed/`.

Citations by path: `done_when` is the predicate `file.<path>` in 5309 of the 5403 counted rows (5356 of them `file..shared/tickets/closed/<key>`: the row is done when that file exists), and `.data/...`, a member's path, a sibling's. `source` is a path in 99 + 44 + 44 of the counted rows, but also free text (`clause-dev coord/kaski answers-from-op.md op 07:10`), a bare word (`include_proc_macro`) and `kaski@<sha>:<path>`, a path in another repository at a revision (392). `note` carries paths into `.shared/research/` and `.shared/state/` (a census of 3 December counts 1300 and 508 literal citations in the content repository).

Closed row: a file with no extension, its name the key, its content one line or more, each `<state> <timestamp> <who>: <text>`, the state `done` (634) or `dropped` (154) in the first line of every file. The text names a key after `for: ` in the dropped ones, a commit, a pull request (`clause-dev #2792`) or a path. A closed row is no TOML.

Stamped names: `.shared/research/<12 digits>_<name>/...` in notes and in `done_when`.

## What the survey leaves to the design

- A namespace may be written with a hyphen, which a reference folds to an underscore.
- Rows with no identity exist in neither kind of tree today, and the format keys one by a digest of its fields where one appears.
- The two kinds differ in how a row is carried (a TOML table, or a whole file) and in nothing the fact format has to carry: each is rows with fields.
- Which field holds a plain reference, which a path, and which paths are written inside prose are facts about a tree, and no field name is the same in both kinds.
- Paths in a tree resolve against a root that is not the directory the rows sit in: `mock/research/...` against the member's root, `.shared/research/...` against the checkout the content repository sits in.

## Runs over the real trees

Built `mockspace-facts` in release (`CARGO_TARGET_DIR=/home/user/target cargo build --release -p mockspace-facts`), run on 5 December 2026 over the working trees named in the survey, read-only. Each tree was run twice and the two outputs compared with `cmp`: equal in all five. The output is not committed.

Two configs were used and are written here whole, since the crate names none of these paths. The root is the checkout directory the tree sits in, which is what lets a path citation resolve.

A member's registry directory (root: the member's checkout):

```toml
reference_fields = ["cites", "superseded_by", "supersedes", "unblocks", "replacement"]
citation_prefixes = ["mock/research/", "mock/design_rounds/", "mock/registry/", "mock/canon/"]

[[source]]
under = "mock/registry"
readers = ["table-file"]
extension = "toml"

[[root]]
name = "mock"
under = "mock"

[[root]]
name = "research"
under = "mock/research"
```

The lane files and closed rows of the workspace content repository (root: the checkout the content repository sits in):

```toml
reference_fields = ["part_of", "needs"]
reference_markers = ["for: "]
citation_prefixes = [".shared/research/", ".shared/state/", ".shared/tickets/closed/"]

[[source]]
under = ".shared/scripts/life"
readers = ["table-file"]
extension = "toml"

[[source]]
under = ".shared/tickets/closed"
readers = ["file-row"]
extension = ""
space = "closed"
```

| tree | lines | exit | stderr | rows | stamps | citations exists / missing | references resolved / dead / foreign / ambiguous |
| --- | --- | --- | --- | --- | --- | --- | --- |
| arvo `mock/registry` | 12612 | 0 | 0 | 808 | 1555 | 76 / 7 | 17 / 0 / 1250 / 0 |
| hilavitkutin `mock/registry` | 24788 | 0 | 0 | 1038 | 5683 | 3131 / 3 | 649 / 0 / 43 / 0 |
| muisti `mock/registry` | 5572 | 0 | 0 | 420 | 193 | 149 / 0 | 0 / 0 / 10 / 0 |
| kaski `mock/registry` | 317025 | 0 | 0 | 24737 | 9323 | 1963 / 5201 | 14565 / 0 / 4270 / 0 |
| lane files and closed rows | 77040 | 0 | 0 | 6980 (6192 `action`, 788 `closed`) | 2780 | 1402 / 4529 | 3935 / 25 / 3 / 200 |

Times in release, one run each: kaski 2.2 s (8.7 s in the debug build), the lane files and closed rows 0.3 s, the others under a second.

What the numbers say about the trees, which the facts only state:

- Every row of every tree has an identity: `id` facts equal `row` facts, no key is a digest, and no id is written twice in one space (`row` lines with a duplicate: 0 in all five).
- The 1250 foreign references of arvo are `panel::...` citations to a panel tree that is no root of this run, and the 4270 of kaski are `seed::...`, `ikiuni::...` and `cargo::...`: values with a first name that is neither a space of the tree nor a configured root. They are neither resolved nor dead; the run cannot say.
- The lane files' 4529 missing citations are mostly the predicate `file.<path>` of an open row, whose target is a closed row that does not exist yet: a missing citation there is an open row, not a defect. 25 references of the lane files are dead.
- The lane files' 200 ambiguous references are a `part_of` or `needs` key that is both an `action` row and a `closed` row: the one ticket in two spaces.
- kaski's 5201 missing citations are the paths in prose into directories of research that its tree does not hold at that path (the census of 3 December counts 19550 such citations).

Planted changes, on a copy of the lane files and the closed rows with one present note in `.shared/research/` (`/tmp` scratch copy, real data, the same binary and config): the base run 77040 lines, exit 0.

- Moving `tickets-ante.toml` one directory down: `diff` of the two outputs is one changed line, a `file` fact of one row, `.shared/scripts/life/tickets-ante.toml` against `.shared/scripts/life/sub/tickets-ante.toml`. Nothing else differs. Exit 0.
- Appending a row of 5 fields that cites a present path and a dead one in its `note`: 77052 lines, twelve more than the base: the row's `row`, `id`, `file` and five `field` facts, a `citation` fact `state=exists` for the present path and one `state=missing` for the dead path, and the two `stamp` facts of the two stamped directory names. Exit 0.

## What was not run

- The registry's loader of today (`load_registry_in_dir`) over the real trees. It needs the declared kinds of each member, which are in each member's `mockspace.toml` and belong to a run of the member's own engine. The differential in the crate's tests reads eight fixtures through `Table`, the registry's carrier, and through this crate's reader, and they agree on every row and refuse the same four texts.
- The reader of the agenda tool of the workspace over the lane files. That tool is a nutshell script of the content repository; no run of it was made. If it reads a row of the lane files differently from the facts, that is a second reader to name by this crate's `reader` attribute, and nothing here shows it does or does not.
- A tree of another shape (`rw-22b`).

## Each behaviour shown to fail when broken

Three runs over a source edited for the run: the first two with one edit each, the third with three edits at once (the sort, the refusal and the reader name). `cargo test -p mockspace-facts` was run each time (with `--no-fail-fast` for the last two) and the edit taken out again. Holds for: the source of this branch at the round's source lock.

- `Tree::path_state` made to answer `exists` for every path: `a_dead_path_citation_shows_as_missing` fails (the first failing binary stops a run without `--no-fail-fast`).
- A row's place made to carry its file (`<file>::<space>::<key>`): the two tests of a moved or split row file fail (`a_moved_row_file_changes_its_file_facts_and_nothing_else`, `a_row_file_split_in_two_changes_its_file_facts_and_nothing_else`), and so do the planted-citation tests, three of the readers tests and most of the tests of what a reference, a citation and a stamp are, because each names a place by space and key.
- The sort of the facts taken out (the third run): `the_lines_are_sorted_and_each_is_one_line` fails.
- A refusal of a reader dropped and the `reader=` attribute never set (the third run, the same edit as the sort): `a_reader_that_refuses_is_a_refusal_and_the_one_that_read_is_named`, `a_row_two_readers_read_differently_names_both_readers`, `a_run_over_a_tree_leaves_the_tree_as_it_found_it` and three of the tests of the empty-tree binary (a file that is not UTF-8, a file-row source with no space, a file that is no TOML) fail.

A stamp form shadowed another in the first run (a bare round name `202612050954-h2ot` matched the `NNNNNNNNNNNN-` form before a form of its own), which the test of the forms showed; the form of its own was taken out, as `rw-p7` has none.
