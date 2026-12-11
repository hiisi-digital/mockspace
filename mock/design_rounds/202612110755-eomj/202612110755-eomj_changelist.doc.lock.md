# Doc changelist: a round's design is withdrawn and written again any number of times, and every changelist it set aside stays frozen in it

**Date:** 2026-12-11
**Replaces:** `202612110755-eomj_changelist.doc.deprecated.md`, the design locked first, withdrawn from the source window to correct where part 4's compile-fail tests run. The comparison is the last section.
**Source topics**, each this round's and each read whole:
- `202612110755-eomj_topic.what-a-round-does-today-when-it-is-reopened.md`: the faults, the readers of a name, the gates, the tests there are. Changes nothing by itself; the others answer it.
- `202612110755-eomj_topic.names-that-are-never-written-over.md`: the numbered names, the renames that cannot replace, the comparison.
- `202612110755-eomj_topic.what-the-verbs-do-to-a-round.md`: the verbs per phase, the refusals of every renaming verb, the one phase table, the phase's type, and where the compile-fail tests run, the section the correction added.
- `202612110755-eomj_topic.the-source-and-the-code-under-a-reopened-design.md`: the round's uncommitted source, and the code under a corrected design.
- `202612110755-eomj_topic.what-a-repository-meets-when-it-takes-the-engine.md`: rounds and clones of other repositories, the narrower `undocumented-type`, the guides.

**Earlier texts read:** `mock/research/202605181400_mockspace-v2-spec.md`, sections 14 and 15; `mock/crates/mockspace-core/src/round.rs` and `typestate.rs`. Neither binds the v1 engine; what is taken from each is in the topics.

**Sketches**, under `mock/research/sketches/`:
- `202612110637_what-a-second-deprecation-and-an-unlock-leave-in-a-round`: the overwrites, and a round no commit can move after an unlock over uncommitted source.
- `202612110725_what-the-commit-gate-says-after-a-transition-writes-over-or-freezes-a-changelist`: the commit gate refusing an overwritten deprecated changelist, the overwrite of a doc changelist beside the doc lock, a changelist renamed with an uncommitted edit refused at the next commit.
- `202612110720_a-rename-that-refuses-an-existing-target`: `renameat2` with `RENAME_NOREPLACE` and a hard link refuse an existing target and keep both texts; `std::fs::rename` replaces it; a link with no removal after it leaves one text under two names.
- `202612110645_source-set-aside-as-a-binary-patch-comes-back-whole`: not used. The parking it was for is not taken (the topic on the source).

The design is one feature. A locked design that must change is deprecated like any changelist and kept frozen under a name of its own, as many times as the round needs. No transition writes over a file, and none leads a round into a phase whose gates refuse what the tree holds. Every deprecated text is answered by a comparison nothing can step round. A correction made from the source window keeps the plan it had. The code under what a correction gave up is taken down and written again, and a type left standing is refused by `undocumented-type` at its owner.

**Provisional**: how much code a correction takes down. The repository's rule takes down the code under a changed design and does not say how much; this round decides on the code under what the correction gave up, and on all of a design document's code where the correction removes the document.

## CHANGE: `docs/USAGE_GUIDE.md`, "Directory layout", the two changelist lines of the tree

Both carry the numbered form, `[.lock|.deprecated[.<n>]]`.

Verification: `grep -c "deprecated\[\.<n>\]\]\.md" docs/USAGE_GUIDE.md` returns 3, the two lines and the name grammar.

## CHANGE: `docs/USAGE_GUIDE.md`, "Design-round state machine", after the phase table, the name grammar and the transitions table

- After the phase table: deprecated changelists do not count, nor a src changelist `unlock` kept, which reads TOPIC with no doc changelist and DOC with an active one.
- The grammar gains the number; one sentence: the first deprecated changelist of a kind has none, the n-th from the second on carries `n`.
- The rows: `lock` goes `DOC -> IMPL` where a src changelist is active; `unlock` withdraws the locked design to TOPIC, deprecating the doc lock, keeping an active src changelist in IMPL, deprecating the src lock in CLOSED, and a stray before its lock; `deprecate` withdraws the open window's changelist, a kept src changelist beside the doc in DOC with it, a kept src changelist in TOPIC, and a stub in any phase with the phase kept.

Verification: the `unlock` row holds `-> TOPIC`, `IMPL` and `CLOSED`; the `deprecate` row holds `IMPL -> DRAFT` and `TOPIC`; the `lock` row holds `DOC -> IMPL`.

## CHANGE: `docs/USAGE_GUIDE.md`, "Design-round state machine", a section "Reopening a round" after the paragraph on the comparison section and before "Merging inside a round"

The section says, in this order:

1. A locked changelist is never unlocked; a design that must change is deprecated and the corrected one is new.
2. The names: the next number, one past the highest of the kind whatever the ids; the order by number, then id; the first keeps today's name.
3. No transition writes over a file: the plan and its check; one refusing call per rename; a failure part way moved back in reverse, nothing committed, and where moving back fails, every file named with where its text is; the fallback by a link and a removal, and the text under two names a killed process leaves, refused by the next transition.
4. What answers a deprecated changelist, what the live changelist answers, one section for several, read from frozen texts.
5. `deprecate` per phase, TOPIC with a kept plan and the stub included.
6. `unlock` per phase, TOPIC as the place for topics, the stray before its lock, the new doc changelist and its comparison, where `lock` then goes, and the correction from the source window step by step.
7. The refusals of every renaming verb before anything moves: a changelist differing from `HEAD`; the files the gates of the phase led to would refuse, as theirs; what to do, per whose work the files are; template edits committed under a withdrawn doc changelist.
8. The two readers of the phase: the engine and the write guard read it by one table, and over different input, the guard the tracked changelists and the engine the directory, so an untracked or a deleted changelist can still give two phases.
9. The code under a corrected design: what is taken down and what stays; that taking down first and never adapting are the author's; `undocumented-type` holding a type left standing, and what it holds and does not (it reads structs, enums and traits, so a function, a constant, a macro or a method left standing is refused by nothing, and a type taken out of one design document and still named in another document of the same crate passes); prose answered in the comparison.
10. `close` and `archive` with numbered names.
11. A round open under the earlier names, and a clone on an earlier engine.

Verification: `grep -c "^### Reopening a round" docs/USAGE_GUIDE.md` returns 1, after the line beginning "The \"## Comparison to deprecated changelist\" section" and before `### Merging inside a round`. With the section printed by `sed -n '/^### Reopening a round/,/^### Merging inside a round/p' docs/USAGE_GUIDE.md`, each of `never unlocked`, `deprecated.<n>`, `in reverse order`, `hard link`, `answered`, `frozen texts`, `bare title`, `In \`TOPIC\``, `topics may be added`, `\`lock\`, \`unlock\` and \`deprecate\``, `differs from \`HEAD\``, `changelist-required`, `changelist-doc-gate`, `changelist-lock`, `set aside`, `undocumented-type`, `author's to keep`, `earlier engine`, `edited or not`, `the write guard`, `an untracked or a deleted changelist`, `structs, enums and traits`, `refused by nothing`, `as one set` appears; none of `park`, `patch` does.

## Owed by the source, outside the guide

Rust source, changed in the source phase, each held to the guide:

- `ChangelistName` in `lint-rules/src/changelist_helpers.rs`, asked by every reader of the census in the topic on today, and the phase rule declared there as one table.
- The write guard's phase table and its changelist pattern written from that table and grammar by the generator (`src/render_agent/builtins.rs`). The guard's input stays what it is, the tracked changelists (`git ls-files`), where the engine reads the directory.
- `undocumented-type` asking the crate's own design documents, as one set of `README.md.tmpl`, `DESIGN.md.tmpl` and `DEEPDIVE_*.md.tmpl`, over the structs, enums and traits it reads today (`lint-rules/src/undocumented_type.rs`). Reading other items, or one document at a time, is not part of this design.
- The gates taking the phase as an argument, so a verb can ask them for the phase it leads to (`changelist_required.rs`, `changelist_doc_gate.rs`, `changelist_lock.rs`).
- The texts that say what the verbs do: the skill (`src/render_agent/templates.rs`), the command help (`src/entry/help.rs`), the module documentation, `unlock`'s warning and `deprecate`'s refusal (`src/design_round/mod.rs`), the seal lint's messages (`lint-rules/src/changelist_seal.rs`), the commit subjects (`src/design_round/subjects.rs`).
- The immutability lint's table: without locked to active; with active or locked to any deprecated number.

## The source half, in parts, each landing green alone

0. The suite the design rests on, before any behaviour changes:
   - a harness driving each verb on a committed scratch repository;
   - `unlock_from_draft_impl_and_closed_lands_in_the_phase_it_lands_in_today` and `deprecate_in_doc_and_in_impl_lands_in_the_phase_it_lands_in_today`, pinning today's phases (DOC after each `unlock`, TOPIC after `deprecate` in DOC, DOC after `deprecate` in IMPL) and that no file is lost; part 4 rewrites them to the new phases;
   - `the_immutability_lint_refuses_each_edit_by_phase_and_status`, the whole table of `check_changelist_edit` over both kinds, three statuses and five phases;
   - `every_status_transition_is_classified_for_both_kinds`, the existing table widened to the src kind;
   - `every_kind_and_status_of_a_changelist_name_parses`, the six names;
   - each fault as a test asserting the outcome this design gives, seen red on the engine before it, landed with `#[ignore = "red until <part>: <fault>"]` naming the part that turns it green: `a_second_deprecate_in_doc_keeps_the_first_deprecated_text`, `a_second_unlock_keeps_the_first_deprecated_src_text`, `an_unlock_with_a_src_stray_beside_the_src_lock_keeps_both_texts`, `an_unlock_with_a_doc_stray_beside_the_doc_lock_keeps_both_texts`, `an_unlock_over_uncommitted_source_moves_nothing_and_names_the_files`, `an_unlock_over_an_untracked_source_file_moves_nothing`, `a_transition_over_an_uncommitted_changelist_edit_moves_nothing`, `an_unlock_in_impl_keeps_the_src_changelist_active`.
1. The name grammar and the phase table, read only; nothing yet written under a number. Tests: `a_changelist_name_reads_back_as_written_for_every_kind_status_and_number`, `a_bare_deprecated_name_is_the_first_and_a_numbered_one_starts_at_two` (with `deprecated.0`, `deprecated.1`, `deprecated.01` and `deprecated.x` refused), `the_phase_reading_ignores_every_deprecated_number`, `the_phase_table_and_the_generated_guard_table_agree_over_every_combination`, `close_takes_every_numbered_deprecated_changelist`, `rename_round_carries_numbered_deprecated_changelists`, `a_round_with_several_bare_deprecated_names_of_different_ids_orders_them_by_id`, `a_round_open_under_the_earlier_names_reads_the_same_phase_and_closes_as_before`, `the_write_guard_treats_a_numbered_deprecated_changelist_as_frozen`.
2. Renames that cannot replace: the plan, its check, the call per target and its fallback, the move back on failure, the renames made through one seam a test can make fail, and every deprecation taking the next number. Turns green: the overwrite tests of part 0. Tests: `no_transition_renames_onto_a_file_that_exists_and_nothing_moves_when_one_would`, `a_rename_refuses_a_target_made_after_the_plan_was_checked`, `a_rename_failing_part_way_moves_the_done_ones_back`, `a_move_back_that_fails_names_every_file_and_where_its_text_is`, `the_next_number_is_one_past_the_highest_of_its_kind_whatever_the_ids`.
3. The comparison: a deprecated text answered by a later passing comparison, the live changelist answering every unanswered one, in the lint and the owed note. Tests: `a_deprecated_changelist_answered_by_a_later_one_is_owed_nothing_more`, `the_live_changelist_answers_every_unanswered_deprecated_changelist_of_its_kind`, `a_stub_deprecated_beside_a_lock_is_no_way_round_the_comparison`, `the_live_changelist_of_a_kind_is_the_active_one_before_the_locked_one`.
4. The verbs and the phase's type: `unlock` to TOPIC per phase, a stray before its lock; `deprecate` in DOC with the kept plan, in IMPL to DRAFT, in TOPIC over a kept plan; `lock` DOC to IMPL; the immutability lint's table without locked to active; every text of the census that says what the verbs do; the phase marks, the plan and the checked tree, public. Rewrites part 0's two phase tests to the new phases. Turns green: the stray and IMPL tests of part 0. Tests: `an_unlock_in_draft_deprecates_the_doc_lock_and_goes_to_topic`, `an_unlock_in_impl_keeps_the_src_changelist_active_and_owes_nothing_for_it`, `an_unlock_from_closed_deprecates_both_locks`, `an_unlock_leaves_the_lock_renamed_whole`, `a_deprecate_in_impl_returns_to_draft_with_the_doc_still_locked`, `a_deprecate_in_doc_withdraws_a_kept_src_changelist_beside_it`, `a_deprecate_in_topic_withdraws_a_kept_src_changelist`, `a_doc_lock_beside_an_active_src_changelist_returns_to_impl`, `a_locked_changelist_renamed_to_active_is_refused`, `the_write_guard_lets_a_topic_be_written_after_unlock`; and the compile-fail documentation tests `an_unlock_of_a_round_read_in_doc_does_not_compile` (`E0599`), `a_plan_built_by_hand_does_not_compile` (`E0451`), `a_checked_tree_built_by_hand_does_not_compile` (`E0451`), `a_renaming_verb_without_a_checked_tree_does_not_compile` (`E0061`). They are documentation tests of the engine's library and run where every test of the engine runs, by `cargo test -p mockspace --doc` from the repository root. `cargo mock test` runs the members of the mock directory's workspace and none of the root workspace's, the engine's among them; this round does not change it, since reaching the root workspace is the design of the test verb and not of a round's verbs.
5. The refusals of every renaming verb: changelists equal to `HEAD`, and the three gates asked with the phase the verb leads to; `lock`'s own refusal over uncommitted templates moved into the doc gate's. Turns green: the uncommitted tests of part 0. Tests: `a_renaming_verb_refuses_a_staged_source_file_the_phase_it_leads_to_refuses`, `a_deprecate_from_doc_refuses_an_uncommitted_template_and_says_to_set_it_aside`, `a_lock_refuses_a_changelist_edit_not_committed`, `a_renaming_verb_lets_through_what_the_gates_of_the_phase_it_leads_to_take`, `a_refusal_names_each_file_and_moves_nothing`, `a_text_left_under_two_names_is_refused_by_the_next_transition`.
6. `undocumented-type` asking a crate's own design documents, at the lint; every crate of this repository that the narrowing finds is answered in the same part. Tests: `a_type_named_only_in_another_crates_design_is_reported`, `a_type_named_in_its_own_crates_design_passes`, `a_type_a_correction_gave_up_and_left_standing_is_reported`, `a_shame_entry_makes_the_finding_advisory`.

## Sentences no test holds

Every sentence of the guide's changed rows and section is held by a test of these parts except:

- that taking down before writing again, and never adapting, are the author's to keep: no check can tell a rewrite from an edit afterwards;
- what a sentence of prose gave up being answered in the comparison: the comparison's text is the author's;
- what the narrowed `undocumented-type` holds and does not: that a function, a constant, a macro or a method that a correction gave up and left standing is refused by nothing, and that a type taken out of one design document of a crate and still named in another of the same crate passes;
- the write guard and the engine reading different input: that over an untracked or a deleted changelist they can still give two phases; the test over the sixteen combinations holds the table and not the input;
- template edits already committed under a doc changelist that is then withdrawn: that the doc changelist which replaces it either claims them or takes them back out in its own window, and that its comparison says which;
- a clone on an earlier engine: this source cannot run that engine;
- the macOS and Windows calls refusing an existing target: the source half's tests run on the machine they run on, and each target's call is tested only there.

## Comparison to deprecated changelist

The deprecated text is the design as first locked. This one is that text with one sentence of part 4 replaced, a line naming what it replaces, and the topic line naming the section the correction added to the topic on the verbs. Nothing else of the design moves, so no code is under what the correction gave up and nothing is taken down. The guide's text committed for the deprecated design, its directory layout, its state machine rows and its section on reopening a round, stands, and this design claims it unchanged.

The names the deprecated text carries all stand as they were: `ChangelistName` in the lint crate's changelist helpers; the phases `TOPIC`, `IMPL` and `CLOSED` in the guide's rows; `HEAD` in the refusal of a changelist that differs from it; `RENAME_NOREPLACE` in the sketch of the rename that refuses an existing target; and the errors `E0599`, `E0451` and `E0061` the compile-fail tests are pinned to.

### CHANGE: `docs/USAGE_GUIDE.md`, "Directory layout", the two changelist lines of the tree

Unchanged; the guide's text for it stands as committed.

### CHANGE: `docs/USAGE_GUIDE.md`, "Design-round state machine", after the phase table, the name grammar and the transitions table

Unchanged; the guide's text for it stands as committed.

### CHANGE: `docs/USAGE_GUIDE.md`, "Design-round state machine", a section "Reopening a round" after the paragraph on the comparison section and before "Merging inside a round"

Unchanged; the guide's text for it stands as committed. The guide says nothing of where the compile-fail tests run, so the correction does not reach it.

### Owed by the source, outside the guide

Unchanged.

### The source half, in parts, each landing green alone

Part 4 only. The deprecated text ended it with: the part first finds whether `cargo mock test` runs the library's documentation tests, and makes it run them if not. It does not, and making it would design the test verb's reach into the root workspace, a unit, a fingerprint and a record there, which no topic of this round reads and which is not this round's feature. The sentence is replaced by where the four compile-fail tests run, `cargo test -p mockspace --doc` from the repository root, and by the statement that this round does not change the test verb. The tests, their names and their errors are the same. The reasoning is in the topic on the verbs, in its section on where the compile-fail tests run. Parts 0 to 3, 5 and 6 are unchanged.

### Sentences no test holds

Unchanged. Where the compile-fail tests run is held by the run that runs them, and the test verb's reach is no sentence of this design.
