# Doc changelist: the registry beside a newer candidate of the merge rule

**Date:** 2026-12-14
**Source topics:**
- `202612141739-ywla_topic.the-registry-beside-a-newer-candidate-of-the-merge-rule.md`

The crate's design names the merge rule it takes and says nothing of the requirement it takes it at. The topic records that a consumer's workspace on the newer candidate of that crate cannot resolve beside the registry crate's exact requirement, the ways seen, and the one built: a requirement bounded at both ends by candidates the crate has been built against.

## CHANGE: `mock/crates/mockspace-registry/DESIGN.md.tmpl`, "The fold"

A paragraph is added after the one that says which rule is this crate's and which the merge rule's. It says:

- The crate takes the merge rule at every candidate it has been built against, and only at those: its requirement is a range from the oldest such candidate to the newest, both included.
- So a workspace that takes the registry crate and a newer candidate of the merge rule's crate for its own use resolves with one version of that crate, and a candidate the crate has not been built against is refused by the resolver rather than met in a build.
- The newest bound moves only with a test that builds the crate against that candidate.

## Consumers of the changed sentences

No other document of the repository states how the registry crate's requirement on the merge rule is written. The crate's `Cargo.toml` and a test are the source changelist's.

## Open

- How the requirements on the stack's other crates (`letkajenkka`, `tomlfuse-parse`, `notko`) are written is not said by any design and is left as it stands.
