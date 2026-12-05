# What six projects see when a reference that answers nothing blocks every run

Written after round `202612052003-njo6`, as observations and not as the ground of a choice. The timings are ad hoc and are not from the bench harness.

## How it was taken

The engine before the round and after it, each a debug build at the profile the projects are built with, was run over a copy of each of six projects' trees: the working files without the build directory and the scenes, and a git directory of its own whose objects are the project's, read through an alternate, so nothing in a tree was changed. A project whose mock directory is held by a data ref had the held files taken out of the copy, and the ref was instantiated in the copy. A copy of a clone can hang the engine through the file system monitor its worktree configuration names, so it is unset in the copy.

Each run is the commit gate over nothing staged, `--lint-only --commit --scope infra --dir mock`, so every template and document under the mock directory is read by the engine after the round and none by the engine before it. Each tree is first warmed by one run of the engine after, then each engine runs twice. The count is the first run of the engine after.

## What each tree gave

| Tree | Rows, namespaces | Exit before | Exit after | Seconds before | Seconds after | Unresolved references |
|---|---|---|---|---|---|---|
| 1 | 24737, 20 | 0 | 1 | 19.8, 23.1 | 22.8, 21.9 | 2812 |
| 2 | 420, 5 | 0 | 0 | 1.3, 1.1 | 1.3, 1.2 | 0 |
| 3 | 0, 0 | 0 | 0 | 0.8, 0.8 | 0.8, 0.9 | 0 |
| 4 | 0, 0 | 0 | 0 | 1.9, 1.2 | 0.8, 0.9 | 0 |
| 5 | 0, 0 | 0 | 0 | 0.8, 1.0 | 1.0, 0.9 | 0 |
| 6 | no config | 1 | 1 | 0.0, 0.0 | 0.0, 0.0 | 0 |

Tree 6 is a repository with no commit and no file, so the engine says it finds no config and stops, before and after.

Tree 1, by place and by what the resolver said:

| Place | A row that is not there | A first name that is no space and no kind |
|---|---|---|
| A field typed as a kind | 0 | 0 |
| An item of a `ref` field | 0 | 0 |
| A placeholder in a string field | 712 | 1012 |
| A template | 0 | 0 |
| A document | 64 | 1024 |

1724 stand in the fields of rows, 1704 of them in one field that quotes text written in another project, and 1088 in documents under the research directory that write another project's references. No template holds one. The 1724 in rows were warnings before the round, and the commit gate was green; the 1088 in documents were read by a plain run only, and said as warnings.

## What the table does not hold

Tree 2 keeps its whole mock directory on a data ref, so git tracks none of its 599 templates and documents and the engine after the round reads none of them. The engine before the round read them from the disk, and found nothing wrong in them. A listing of the files that adds what the declared data refs hold is a separate choice from the one the round made.

The first measurement of tree 1 after the round took 78 s a run against 20 s before, because the line of each placeholder in a field was found by reading the table file again for each of 1724 findings. The file is now read once for all of them, and the table is of the engine after that change.

Tree 1 is 24737 rows and 11481 templates and documents, and the references the round reads in them cost no more than the spread of the runs: the lints are most of the time.
