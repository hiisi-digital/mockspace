# What six projects see when held files, hand pages and unreadable files are read

Written after round `202612052303-mpyd`, as observations and not as the ground of a choice. No timing is given.

## How it was taken

The engine before the round, a debug build of the branch as it stood before the round, and the engine after it, a debug build of the round's source, were run over a copy of each of six projects' trees: the working files without the build directories and the scenes, with the markdown files of the scenes kept, and a git directory of its own whose objects are the project's, read through an alternate, so nothing in a tree was changed. The file system monitor is unset in each copy. The project whose mock directory is held by a data ref had the held files taken out of the copy and its ref instantiated in the copy from a bare repository beside it, whose objects are the project's, read through an alternate.

Each run is the commit gate over nothing staged, `--lint-only --commit --scope infra --dir mock`, from the root of the copy. The trees are numbered as in the note of round `202612052003-njo6`.

## What each tree gave

| Tree | Rows, namespaces | Exit before | Exit after | Unresolved before | Unresolved after | Not read after |
|---|---|---|---|---|---|---|
| 1 | 24737, 20 | 1 | 1 | 2812 | 2815 | 0 |
| 2 | 420, 5 | 0 | 0 | 0 | 0 | 0 |
| 3 | 0, 0 | 0 | 0 | 0 | 0 | 0 |
| 4 | 0, 0 | 0 | 0 | 0 | 0 | 0 |
| 5 | 0, 0 | 0 | 0 | 0 | 0 | 0 |
| 6 | no config | 1 | 1 | 0 | 0 | 0 |

A tree with no row has no registry for the gate to read against, and the gate reads no file for references there, before and after. Tree 6 is a repository with no commit, and the engine says it finds no config and stops.

Tree 1, by place and by what the resolver said, after the round:

| Place | A row that is not there | A first name that is no space and no kind |
|---|---|---|
| A field typed as a kind | 0 | 0 |
| An item of a `ref` field | 0 | 0 |
| A placeholder in a string field | 712 | 1012 |
| A template, the agent templates among them | 0 | 0 |
| A document under the mock directory | 64 | 1027 |
| A hand page under the docs directory | 0 | 0 |

No file in any tree was reported as not read: none is missing from its working tree, none has a path or a text that is not UTF-8.

## What moved

Tree 1 has three more findings, each in a document under its research directory that copies another project's design: a code span that opens on one line and closes on the next. Read a line at a time, the backtick that closed it paired with the next one on its line and hid the placeholder after it; read as a paragraph, the span ends where it ends and the placeholder after it is read. Each of the three names a namespace the project does not declare.

Tree 2 keeps its whole mock directory on a data ref: git tracks none of its 599 templates and documents, and the engine before the round read none of them. After the round the engine reads all 599 and finds nothing wrong in them. A placeholder naming an undeclared namespace, planted in one of its research notes in the copy, is reported at its file and line, which shows the held files are read.

No hand page under a docs directory and no agent template of any tree holds a reference that answers nothing.
