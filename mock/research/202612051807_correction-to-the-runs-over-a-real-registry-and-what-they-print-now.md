# A correction to the runs over a real registry, and what they print now

The note `202612051658_facts-of-a-tree-in-the-new-shape-and-the-difference-of-two.md` says in its section on the runs that the 13 `new` lines of the difference are all of a field named `topic`. Twelve are. One is of the field `ratifies`: `new	reference	ruling::the_guarantee_namespace_is_promoted::ratifies	a_guarantee_names_what_enforces_it	to=proposal::a_guarantee_names_what_enforces_it	state=resolved`. The rest of that note stands as it was written.

## What the runs print after the fix round

Holds for: the release binary built from the head of the branch of the fix round, read-only over the working tree of the same registry directory (420 rows in 7 files, no `loose` fact, every row with an `id`), on 5 December 2026.

With the two configs of the earlier runs (the first shape with its list of reference fields and no root; the declared shape with its kinds and no root):

- First shape: 5439 lines (3960 `field`, 420 each of `row`, `id` and `file`, 26 `reference`, 193 `stamp`), exit 0, nothing on stderr.
- Declared shape: 5452 lines (the same, and 39 `reference`), exit 0, nothing on stderr.
- Two runs of each print equal bytes. The difference of the two is 13 lines, all `new` and all `reference`: 12 of `topic` and 1 of `ratifies`, each `state=resolved`. The counts are those of the earlier note: the fix round changes none of them for this registry.

With each config also naming the roots and the citation prefixes the registry cites by:

- First shape: 5572 lines (149 `citation`, 10 `reference`, the rest as above). Declared shape: 5585 lines (149 `citation`, 23 `reference`). Two runs of each print equal bytes; the difference is the same 13 `new` lines of `topic` and `ratifies`.

## What the fix round changed in what a declared tree prints

- A field typed `ref` or a list of either is a reference by its declaration, so a value that is no path of two names, which the scan of strings never found, is a `reference` now. This registry holds none.
- A value written once is one `reference`: a field typed as a kind whose value is a path no longer prints a second, `foreign`, from the scan of its string.
- The field that gave a row's key is never read as a reference, in either shape, so a row whose key is a path prints no `reference` at its own `id`.
