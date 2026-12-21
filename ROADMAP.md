# ROADMAP (updated 2026-12-21)

| Row | State | Blocker |
|---|---|---|
| Reference corpus cleanup (PR #13) | merged | none |
| Dependencies at latest, MSRV 1.88, coderipper pin 0.52.4, README, CHANGELOG, UPGRADING, metadata (PR #14) | merged (0.4.0) | none |
| Mutation runs over `analysant-core` (`docs/MUTATION-RECORD.md`) | runs 1 to 4 done and triaged; tests merged (0.4.4); `identity.rs:252:44` gap has a test on branch `step2-gap` (known-bad shown before the PR); verify runs for the run-3 tests (markdown, ledger_file) still to run | mutation slots (queue) |
| MSRV CI job (1.88) | merged (0.4.1) | none |
| Mutation runs over the other 12 crates, one file per run | not started | after the core verify runs; mutation slots |
| Defect: pragmatic flags a hyphenated noun phrase ("Add-on registry") as a fragment | open | expected `Name` (`default: a short phrase is a name`), got `Description` (`fragment: verb opening`); the rule (`is_verb_opening`, a hyphenated imperative with no participle segment) is the reference spike's and the Gate A rows reproduce it, so a fix may change Gate A rows: needs the PM's say before the rule changes; pinned by `a_hyphenated_noun_phrase_add_on_registry_is_currently_flagged_as_a_verb_fragment` |
| Findings output does not say which claims were set aside (the header counts them only) | open | seen in cold trial 3 (`docs/README-TRIAL.md`): the reader cannot tell which claim "set aside 1" is | decide whether to list them |
| Identity property tests (proptest) | merged (0.4.4); mutation check of the matching code done (`MUTATION-RECORD.md`) | none |
| Publish 0.3.5+ (crates.io has 0.3.4) | waiting | PM publishes (daily) |
| Ledger writer | not ours: EditAnt builds it (SPEC 1.9); analysant answers its questions | none: hold released, board 691 A (CireSnave 2026-12-17, relayed by the PM): "I read most of it and skimmed the questions and answers.  I agree with the ones you answered already." Read most, skimmed Q and A, agrees with the answered ones; not "read the spec". Stop: a ledger write outside the previewed bytes. |
| Gate B fresh round | blocked | PM ruling 2026-12-17: no fresh round, no spend; re-opens only if the PM or CireSnave names a provider and budget (`docs/GATE-B-DRIFT.md:107`) |
