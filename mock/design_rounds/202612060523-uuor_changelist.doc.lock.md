# Doc changelist: what a key directory holds, and what it does not

**Date:** 2026-12-06
**Source topics:** `202612060523-uuor_topic.what-a-key-directory-holds-and-what-it-does-not.md`
**Sketches:** `202612060408_a-locked-branch-pin-outlives-a-moved-rev` (outcome WORKS: a lock kept beside a rewritten manifest holds a branch pin the manifest's new revision has moved past)

The guide's paragraphs on the lint store say what the store does today, and no more. The sentence of round `202612060407-k0sk` saying a moved revision builds with no lock from before goes; what replaces it names the consumer's lock that seeds a new directory, and which pins the key carries. The guide gets a paragraph on the `[patch]` the generated manifest carries, which it has never named, and one sentence on what the reaping of key directories leaves in a shared target directory. No crate design document changes: the store is the engine's, and the guide is where it is designed.

No text names a design round, a person, a branch or how a decision was made; each says what the store does.

## CHANGE: `docs/USAGE_GUIDE.md`, the paragraph on the store ("The generated crate and its build are not under the worktree")

The sentence "A key directory is written for one set of revisions, so the `Cargo.lock` cargo keeps in it is its resolution of those revisions, ... builds in a directory of its own with no lock from before." is replaced by three sentences:

- What the key carries of a pack: its spec with a branch replaced by the rev of its tip, so a pack given by `path` is in the key as that path and nothing its own manifest pins is; a tool crate is not in the key at all, and is written into the crate as a path dependency.
- How a new key directory starts: from the consumer's `<mock>/Cargo.lock` where the consumer has one, put in again whenever that lock changes, and from no lock where it has none; cargo then keeps its own lock there.
- What follows: a branch dependency stays where that lock put it for as long as the directory is used, the consumer's pin where the consumer's lock holds the package, which is how the branch dependencies of a path pack or a tool are held; a moved revision of the engine's lint-rules or of a pack is another key and another directory, which starts the same way.

Verification: the paragraph still lists the engine's lint-rules dependency and each pack at its resolved revision among what the key hashes; it names the consumer's `Cargo.lock` as what a new directory starts from; it says a path pack is in the key as its path and a tool crate is not in it; no sentence says a moved revision builds with no lock from before, or that every pin the manifest carries is in the key.

## CHANGE: `docs/USAGE_GUIDE.md`, a paragraph after the paragraph on the store

New paragraph, for a user of the engine, on the `[patch]`: where the engine names its lint-rules by a git revision, the generated manifest points every `mockspace-lint-rules` taken from the engine's repository, under its `https://` or its `ssh://git@` url, the crate's own and any a pack names by branch, at cargo's checkout of the engine's revision. The reason: the library hands the engine its lints as values of that crate's types, so both sides need the one copy at one revision. No other crate of the engine's repository is held so, because none of their values cross into the library: a lint is handed the registry as plain rows. A pack that takes the registry, manifest, refnames or store crate by branch builds it at the commit the key directory's lock or the branch tip gives, which need not be the engine's.

Verification: the paragraph names `mockspace-lint-rules` as the one crate held at the engine's revision, says why in terms of what crosses into the library, and says what decides the other crates; it names no option that is not built.

## CHANGE: `docs/USAGE_GUIDE.md`, the paragraph on removal ("`cargo mock clean` does not touch the store")

After the sentence on a directory a moved revision left behind, one sentence: with a shared target directory, the library built in a key directory sits in that target directory, and removing the key directory does not remove it.

Verification: the paragraph says the reaping removes key directories and that a library under a shared target directory stays.

## Not changed

- The paragraph on kept libraries (`built/`): what it says of a kept library, removed when unused for fourteen days, holds.
- What the key hashes beside the revision (the origin url, the mock directory, the scope's tool name): unchanged.

## The flat topics this round inherits

None: no flat topic stands in `mock/design_rounds/` on `dev`, and the flat topics older branches carry were consumed by rounds already closed on `dev`.
