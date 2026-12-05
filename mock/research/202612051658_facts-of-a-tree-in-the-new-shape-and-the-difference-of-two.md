# The facts of a tree in the new shape, and the difference of two fact sets

Holds for: `mockspace-facts` and `mockspace-registry` as they stand on the trunk at `b4d40d4`, read by hand and by running the built binary over a working tree read-only, on 5 December 2026. The counts are of lines the binary printed; nothing here claims what a loader makes of a file that no run read.

## What the new shape is, as the registry's locked design has it

The registry crate's design is the only locked statement of the new shape, so the new shape is read off it, and where the design is silent this note says so.

- A row is a space, a kind and a key. Its file is no part of what it is. A key is a path of names joined `::`, written whole in the field `id`.
- A kind is declared as `[[registry.namespace]]` with `[[registry.namespace.field]]` in a config layer, above the kinds the crate ships. Schema files under the registry directory read as layers are in the crate's BACKLOG, not in its code: no function of the crate opens a `*.schema.toml`. A tree in the new shape therefore declares its kinds in the text of a config for now, and the facts crate hands that text over as one layer; when the registry reads schema files too, the layers grow and nothing here changes.
- A field has a type: `string`, `integer`, `boolean`, `date`, `time`, `datetime`, `span`, `ref`, the name of a declared kind (the key of a row of it), or a list of one. There is no float. A row that writes a field its kind does not declare, writes one twice, writes `id` as a field, or has no `id`, is refused and gives no row.
- A kind may name `path` fields. The leading names of a key fold into them in order, they are never written, and a key that folds in no single way is refused. A field a row never wrote is therefore a field of the row all the same.
- A key that is the proper prefix of another key of its kind, and a second copy of one id, are refused, and every copy of the id is withheld.
- A table file is read by the `Table` carrier: every top-level key is an array of tables named for its kind; a top-level key that is no array of tables is refused as `not-rows`. A header is folded, so `[[ikiuni-renderer]]` is the kind `ikiuni_renderer`.
- Spaces: the registry is of one space, named by its config; another space is gathered under a name its caller gives and may be read into it. A reference whose first name is a space reads the rest in that space; a first name that is a kind is a plain id read in the space it is written in; a first name that is neither is `NothingNamed`. A plain id has one meaning, so there is no ambiguity between spaces to report.
- One resolver answers every id: `Resolver::resolve(from, text)` gives a row, a row and a field, a space, or a `Miss` (`NothingNamed`, `NoRow`, `Withheld`, `NoField`, `CrossesSpaces`, `NotAnId`).

What of today's shape differs, as the facts crate reads today's trees (the lane files, the closed rows and the registry directories of a member):

| | today | new |
| --- | --- | --- |
| a row's kind | the header as written | the header folded |
| a row's key | the first of the identity fields a row has, else a digest of its fields | the `id`, always a path of names; a row with none is refused |
| fields | whatever a table holds, in order written, floats included | the fields its kind declares, typed, in key order, with the `path` fields filled from the key |
| a top-level key that is no table | a `loose` fact | a refusal |
| a file that is one row | read by the file-row reader | no carrier yet (BACKLOG of the registry) |
| which strings are references | a string of two names or more by shape; a plain name in a configured field or after a configured marker | a string of two names or more by shape; a field typed as a kind or as `ref` by its declaration |
| where a reference lands | the facts crate's own index of the rows it read | the registry's resolver |
| a plain name that two spaces both hold | `ambiguous` | cannot occur |
| where kinds are said | nowhere; the header is the kind | the config layer |

## For each kind of fact, what it is in the new shape and which reader gives it

The format has eight kinds (`row`, `id`, `file`, `field`, `reference`, `citation`, `stamp`, `loose`); the facts design lists no other.

- `row`, `id`, `file`: the registry's gather gives the row, its key and the file of its place (the path handed to the gather, so the path from the root, as today's `file` fact is). A row's number of fields counts the `id` field, as it does today. The facts crate's own function turns each into the fact.
- `field`: the registry gives the typed value; the facts crate writes it by the one function it already has. A `date`, `time` or `datetime` is a moment, a `span`, a `ref` and the key of a row are strings, a list is an array, a number and a boolean are themselves; each is the same text and the same `type=` a TOML value of that shape prints today, so a tree moved with its values untouched prints equal `field` facts.
- `reference`: the resolver gives where it lands and whether. A field typed as a kind or as `ref` is a reference by its declaration, which today only a config's list of field names says; a string of two names or more is a candidate by shape, as today, and the resolver says what it is. The states are `resolved`, `dead`, `foreign`; `ambiguous` has no counterpart.
- `citation`: a path under the root and a rooted reference (`root::dir::file`) are not rows. The registry's `refpath` reads them to render them, with its own walk; the facts crate keeps its own reader of them in both shapes, since a citation is a fact about files and not about rows and one reader of it in both is what makes the two shapes comparable. The config's roots and prefixes are the same keys in both shapes.
- `stamp`: a name of a value or of an id opening on a stamp form is text, so the facts crate's own function reads it in both shapes. The registry has no counterpart yet (the alias of an old name is a later job of the registry).
- `loose`: none in the new shape; the same key is a refusal of the carrier, and the run says so and exits non-zero.

## Whether the crate's own reader of table files can be replaced by the registry's

The facts design chose its own reader so that the facts before and after a migration would not be read by the code a migration changes, and wrote down what would let it take the registry's: a reader standing apart from the registry's row type. That has landed: `Carrier` is a trait handing back `RawRow`s of the form's own types, `Table` implements it, and the facts crate's differential test already compares the two readers' rows.

It cannot be replaced, for three reasons that a run shows and not for the one the design gave:

- The registry refuses what today's trees hold. A row with no `id`, a field its kind does not declare, a top-level key that is no table and a file that is one row are refusals there and facts here; the lane files and closed rows of a workspace content repository are such trees, and a reader that refuses them gives no facts of the tree it was meant to prove moved.
- The registry types rows against kinds, so reading a tree needs the kinds first. Today's tree has none declared; the facts of it are needed exactly to compare it with its declared form.
- The proof compares two readings. If both were the registry's, a change of the registry would change both and the difference would stay empty; the reader that stays is the one read of today's shape the registry cannot move.

So the crate's reader stays for today's shape, and the new shape is read through the registry's carrier, kinds and resolver, which is the reader of the new shape and nothing else. The registry becomes a normal dependency of the crate and no longer only a dev-dependency; the crate touches no file of the registry. The cost the design named (the store, `regex` and `renki-config` pulled into a crate meant to be small) is paid; the registry crate's manifest is read and its dependencies are all already in the workspace's lock.

## What a difference of two fact sets must tell apart

Two fact sets are two sorted lists of lines, equal lines kept. The difference is of multisets of lines, and sorting by bytes makes its order depend on nothing of the disk. Each line that is in one set and not the other falls in one of these, and the difference says which:

- only the first has it, or only the second: a fact gone, a fact new.
- both have the fact's subject (a `row`, `id`, `file`, `field` or `loose` of a place, or a `reference`, `citation`, `stamp` of a place and a value) and differ in its value or an attribute: changed, with each differing part before and after, so a field's value and its `type=` changing together is one line.
- a `file` fact whose value alone differs: the row, or the loose key, moved. The line names the place and the two paths and nothing else. A migration that changes paths and nothing else shows only these.
- a `reference` of one place that is written differently and lands on the same row in the same state: respelled. The line names the place, the two spellings and what they land on. This is the id written another way that resolves to the same row; where it lands on another row or another state, the reference is changed, not respelled.

Everything else is gone and new. The exit code is 0 for no difference, 1 for a difference, 2 for a fault (a file that cannot be read, a line that is no fact).

## What the plan's section says that this note does not carry

- "Needs `rw-01a`, `rw-02a`": both are on the trunk, and the second is what gives references their resolver.
- "A tree in the new shape" is read here as table files plus a declared kinds table; schema files and files that are one row are not there to read yet.
- Another space gathered under a name: the registry reads it, the facts of a tree read one space, so a reference naming another space is `foreign` in both shapes as it is today.

## What the runs over a real registry directory showed

Holds for: the release binary built from the branch head, read-only over the working tree of one member repository's registry directory (420 rows in 22 files, no file that is no row, no row without an `id`), on 5 December 2026.

- Read as the header of each table says, with the member's own list of reference fields: 5439 lines (3960 `field`, 420 each of `row`, `id` and `file`, 26 `reference`, 193 `stamp`), exit 0, nothing on stderr. Two runs print equal bytes, and the binary's own difference of the two outputs is empty with exit 0. The 5439 lines are the lines the binary printed before the change that folds the place's space.
- Read as a declared tree, with the member's own `[[registry.namespace]]` declarations as the config's kinds: 5452 lines, exit 0, nothing on stderr, so the registry types and closes all 420 rows without a refusal.
- The difference of the two is 13 lines, all `new`, all `reference` facts, all of a field named `topic`. The member's list of reference fields did not name that field; its kind declares it as the key of a row of another kind, so the declared shape finds a reference there by its declaration, and each lands `resolved`. No row moved, no value changed, no `file` fact differs, since both read the same directory.
- What the run says of the plan: the references of a tree that a hand-kept list of field names finds are fewer than the references its kinds declare, and the difference shows it as a count of facts and not as a belief. A migration that reads a tree by its list of names and then by its declarations will show that count as `new` lines, which are the references the list never had and not a change of the tree.
