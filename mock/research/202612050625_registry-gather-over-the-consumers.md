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
