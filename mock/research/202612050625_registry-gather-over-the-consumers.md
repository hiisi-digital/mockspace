# The gather over every consumer's registry

The registry of each repository that declares kinds on its trunk, read through the carrier of table files, typed in the gather and closed, by `tests/foreign_registry_loads.rs` (`a_foreign_registry_is_gathered_and_every_finding_listed`, run with `--ignored`) with `MOCKSPACE_FOREIGN_REGISTRY` naming the tree's `mock/`. Each tree is the repository's `origin/dev` at the commit named, exported whole with `git archive` from the clone in the workspace, so no working tree was read. The same trees were read by today's loader (the opt-in test as it stood before the switch) for comparison.

## Read

| Repository | Commit | Kinds (with the shipped two) | Rows typed | Refused | Withheld | Cycles | Row references | Citations | Unknown config keys |
|---|---|---|---|---|---|---|---|---|---|
| arvo | `2bc50923a5ee9ed8329c52a31b965d608895bb90` | 12 | 808 | 0 | 0 | 0 | 0 | 0 | 0 |
| hilavitkutin | `bb31d7f91b82a5d6a3653dbf087699749fdf7b7e` | 24 | 1038 | 0 | 0 | 0 | 0 | 0 | 0 |
| muisti | `fee33c0d49e0524b8fcd7e5eb58cbae4907a5f14` | 13 | 420 | 0 | 0 | 0 | 0 | 16 | 0 |

Today's loader read the same row counts from the same trees: 808, 1038 and 420. No declaration of any of the three is refused, no key of a declaration is unknown, and none redeclares `vocab` or `reference`, so the fold onto the shipped kinds changes nothing for them.

The 16 findings of muisti are all `unresolvable-provenance`: citations into `mock::design_rounds::t202609081036::...`, `mock::research::what_op_has_said_muisti_gen_is_for::...`, `mock::research::what_muistis_canon_consists_of_...`, `mock::research::what_a_canon_for_muisti_would_hold_...`, `mock::crates::muisti_gen::design::...` and `mock::research::sketches::t202609081300_the_generation_loop::...` that name no file of the tree. Today's loader reports the same 16 over the same tree; they are muisti's citations, not the reader's, and are fixed on muisti's own branch.

## Unread

- kaski: no clone of it is in this container, so its config and registry were not read. Its run stays owed, by a seat that can read kaski; what it meets is known only from the comment in `validate.rs` of its `prefix` key, which is now reported as `unknown-config-key` by the read of its declaration layer and refuses nothing.

## Declaring no kind

Read on `origin/dev` of each clone in the workspace, `[[registry.namespace]]` in `mockspace.toml` or `mock/mockspace.toml`: git-shook (`008033e`), homma (`c6b6bea`), kolli (`ca3347f`), mockspace-extra-lints (`9947166`), notko (`1e00b61`), renki (`327176a`), tomlfuse (`9600f25`), nutshell (`4883a35`) and the-whole-shebang (`45e6cbe`) declare none; claude-shook, which has no `origin/dev`, declares none at its checked-out commit. The voice corpus has no clone here and was not read.

## Appended: kaski, and every file read or refused

Kaski was cloned into the workspace after the run above, and its registry was read the same way, from `origin/dev` at `37c555979af0d6c37bc3ba65e126c21f2b841b8e` (3 December), exported with `git archive` as `mockspace.toml` and `mock/registry` alone (an empty `mock/crates` made beside them, since its config names that source directory).

| Repository | Commit | Kinds (with the shipped two) | Rows typed | Refused | Withheld | Cycles | Row references | Unknown config keys |
|---|---|---|---|---|---|---|---|---|
| kaski | `37c555979af0d6c37bc3ba65e126c21f2b841b8e` | 33 | 24737 | 0 | 0 | 0 | 0 | 0 |

Kaski declares `ikiuni-renderer`, and its rows written `[[ikiuni-renderer]]` are read under the kind `ikiuni_renderer` with nothing refused. Its 1249 `unresolvable-provenance` findings are citations into files this export left out, and say nothing of the reader; read over its whole tree they are owed by a run that exports it whole. The comment in `validate.rs` on a `prefix` key on twelve kinds no longer holds of kaski's config: no key of a declaration is unknown.

The run now also holds that every registry file holding a header gave a row or a refusal naming it, the drop the loader before the gather made in silence; it held for arvo, hilavitkutin, muisti and kaski, read again from their registries alone with the same row counts as above (808, 1038, 420).
