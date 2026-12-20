# ROADMAP (updated 2026-12-17)

| Row | State | Blocker |
|---|---|---|
| Reference corpus cleanup (PR #13) | merged | none |
| Dependencies at latest, MSRV 1.88, coderipper pin 0.52.4, README, CHANGELOG, UPGRADING, metadata (PR #14) | merged (0.4.0) | none |
| Mutation runs over `analysant-core` (`docs/MUTATION-RECORD.md`) | runs 2,3 done (identity, markdown, ledger_file: 27 missed); re-run the other six files, then triage | none |
| MSRV CI job (1.88) | in PR | none |
| Publish 0.3.5+ (crates.io has 0.3.4) | waiting | PM publishes (daily) |
| Ledger writer | not ours: EditAnt builds it (SPEC 1.9); analysant answers its questions | none: hold released, board 691 A (CireSnave 2026-12-17, relayed by the PM): "I read most of it and skimmed the questions and answers.  I agree with the ones you answered already." Read most, skimmed Q and A, agrees with the answered ones; not "read the spec". Stop: a ledger write outside the previewed bytes. |
| Gate B fresh round | blocked | PM ruling 2026-12-17: no fresh round, no spend; re-opens only if the PM or CireSnave names a provider and budget (`docs/GATE-B-DRIFT.md:107`) |
