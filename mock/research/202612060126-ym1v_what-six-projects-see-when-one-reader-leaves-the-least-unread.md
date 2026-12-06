# What six projects see when one reader leaves the least unread

Written after round `202612060126-ym1v`, as observations and not as the ground of a choice. No timing is given.

## How it was taken

The engine of the trunk, a debug build, and the engine of this round, a debug build of its source, were run over a copy of each of six projects' trees, made by the method of the note of round `202612052003-njo6`: the working files without the build directories and the scenes, and a git directory of its own whose objects are the project's, read through an alternate, so nothing in a tree was changed. The file system monitor is unset in each copy. The project whose mock directory is held by a data ref had the held files taken out of the copy and its ref instantiated in the copy.

The copies are the ones the note of round `202612052003-njo6` was taken over, refreshed in place to each project's tree as it stood on 6 December, at the heads `37c555979` (tree 1), `7a1b1cc` (tree 2), and `760753d`, `ca3347f` and `cd81c69` (trees 3 to 5); tree 6 has no commit and was copied as it stands.

Each run is the commit gate over nothing staged, `--lint-only --commit --scope infra`, with `--dir mock` where the tree has one, from the root of the copy. The trees are numbered as in the note of round `202612052003-njo6`.

## What each tree gave

| Tree | Rows, namespaces | Exit before | Exit after | Unresolved after | Not read after |
|---|---|---|---|---|---|
| 1 | 24737, 20 | 0 | 1 | 2908 | 7 |
| 2 | 420, 5 | 0 | 0 | 0 | 0 |
| 3 | 0, 0 | 0 | 0 | 0 | 0 |
| 4 | 0, 0 | 0 | 0 | 0 | 0 |
| 5 | 0, 0 | 0 | 0 | 0 | 0 |
| 6 | no config | 1 | 1 | 0 | 0 |

Before is the trunk, which reads no template and no document for references and gives no finding of either kind. Tree 6 is a repository with no commit and no file, so both engines say they find no config and stop.

The seven files of tree 1 not read are markdown files of its scenes, which the copy leaves out with the scenes and git still lists: they stand in the project's own tree, and are an artefact of the copy.

Tree 1, by place and by what the resolver said:

| Place | A row that is not there | A first name that is no space and no kind | A text the standard refuses |
|---|---|---|---|
| A field typed as a kind | 0 | 0 | 0 |
| An item of a `ref` field | 0 | 0 | 0 |
| A placeholder in a string field | 712 | 1010 | 10 |
| A template | 0 | 0 | 0 |
| A document | 64 | 1027 | 85 |

The engine of the branch before this round, over the same copy, gave 2815: the same findings but for the 95 texts the standard refuses, which it did not read, and two placeholders standing in a code span on one line of a string field, which it read because it read a string field as a template is rendered and which the one reader leaves unread.

A first build of this round's engine paired the backticks of each line on that line alone, and left unread four placeholders that the engine before it read, three in documents and one in a string field: a code span opened on one line and closed on the next made the closing backtick pair with a later one. A line after one that leaves a run of backticks open, up to the next blank line, now has no code span, and the four are read again.

## What the table does not hold

Tree 2 keeps its mock directory on a data ref, and its held templates and documents are read; none holds a reference that answers nothing. No tree of the six holds a template whose placeholder stands in a code span to be substituted, so leaving a one-line code span unread in a template changes no page of theirs.
