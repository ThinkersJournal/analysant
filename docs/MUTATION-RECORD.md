# Mutation record

**No systematic mutation run exists for this repository** (no `cargo-mutants` or equivalent has been run over any crate; 2026-12-17).
What exists is the hand-made mutations recorded in each slice's result paragraph in `docs/SPEC-STEP1.md` (search "mutation"): each names the
mutation, and that a test caught it. Examples: the row sort removed and a header leaking the revision (CLI, 2 caught); `>=` to `>` on the clears test and
`UNJUDGEABLE` no longer counted false (judging, 2 caught). Those prove the named tests can fail; they are not a coverage figure.

Next step (ROADMAP): run `cargo mutants` on `analysant-core` and report caught, missed and unviable by name.
