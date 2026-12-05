# The facts of a tree: a survey of the two tree kinds as they stand today

Job `rw-22a`. Read by hand with `awk` and `ls` over the working trees of the clones named below on 5 December 2026, before any design. Holds for: the working trees as found, each at its own checked-out head, read-only; the counts are of text lines and headers and carry no claim about what a loader makes of them.

## Kind one: a mockspace registry directory of a member

Where: `<mock>/registry/` of arvo, hilavitkutin, muisti and kaski. Files read: 15, 107, 7 and 3647.

Shape of a file: a TOML file of arrays of tables, `[[<namespace>]]`, one table a row. A namespace is a header name, and it may hold a hyphen (`[[ikiuni-renderer]]`, 9864 rows in kaski). A directory may hold one namespace in many files (kaski `tenet/`, `bevy/`, `ticket/items/`), or one file may hold several namespaces. The file a row sits in is never part of what it is.

Header counts, largest per member: arvo `retirement` 196, `proposal` 176, `probe` 120, `question` 112, `ruling` 110; hilavitkutin `tenet` 858, `question` 62, `ticket_move` 42, `ticket` 39; muisti `query` 404, `ruling` 9; kaski `ikiuni-renderer` 9864, `ticket_move` about 5800 over three files of that name, `ticket` about 3300, `intake` 1234, `tenet` 930, `bevy` 824.

Identity: the field `id` on almost every row (kaski 18756 and 4228 in two reads of the count, arvo 808). Rows with none: `ticket_move` (fields `ticket`, `to`, `by`, `at`, a row of what happened to a ticket), `ticket_kind` and its like in some files, `intake_verdict` (field `intake`), `[[bevy]]` rows keyed by `name` in a few files. A row with no `id` is a row that has no name in the file; nothing else names it.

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
- Rows with no identity exist in both kinds of file (`ticket_move`; none in the lane files).
- The two kinds differ in how a row is carried (a TOML table, or a whole file) and in nothing the fact format has to carry: each is rows with fields.
- Which field holds a plain reference, which a path, and which paths are written inside prose are facts about a tree, and no field name is the same in both kinds.
- Paths in a tree resolve against a root that is not the directory the rows sit in: `mock/research/...` against the member's root, `.shared/research/...` against the checkout the content repository sits in.
