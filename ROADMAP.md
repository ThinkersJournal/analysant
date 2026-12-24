# ROADMAP (updated 2026-12-21)

| Row | State | Blocker |
|---|---|---|
| Reference corpus cleanup (PR #13) | merged | none |
| Dependencies at latest, MSRV 1.88, coderipper pin 0.52.4, README, CHANGELOG, UPGRADING, metadata (PR #14) | merged (0.4.0) | none |
| Mutation runs over `analysant-core` (`docs/MUTATION-RECORD.md`) | runs 1 to 4 done and triaged; tests merged (0.4.4); `identity.rs:252:44` gap has a test on branch `step2-gap` (known-bad shown before the PR); verify runs for the run-3 tests (markdown, ledger_file) still to run | mutation slots (queue) |
| MSRV CI job (1.88) | merged (0.4.1) | none |
| Mutation runs over the other crates, one per run: epistemic, temporal, logical, deontic, discourse, ontological, structural, rust, analysant | not started (lexical, pragmatic, semantic done: `docs/MUTATION-RECORD.md` run 7) | mutation slots |
| Defect: pragmatic flagged a hyphenated noun phrase ("Add-on registry") as a fragment | fixed on branch (a preposition after the hyphen makes a compound noun); Gate A rows unchanged (`gate_v6_v7`, `gate_v8` pass) | PR |
| Limit: "Clean-up the cache" reads as a name: `clean` cannot join the imperatives list while the engine source holds the literal "clean" (the worktree state; the denylist test forbids it) | roll, back, hand, up, out, off were added (Gate A unchanged); `clean` waits for that literal to move | PR |
| Defect: the retired contradiction lens runs in every run and has no off switch (README: "a switch to turn it off is not built yet") | add a config switch, default off for a new `.analysant/project.toml`, and the header says `not run` instead of `analysed` when off; Gate A rows unchanged, checked | PR |
| Limit: a list item with a plain verb and a subject ("The scheduler stores jobs in memory.") is classed a directive and reported, not set aside as a description (seen by reader 6); the rule is the spike's, the effect of changing it on Gate A is unmeasured | not started: needs a rule and a Gate A measurement | PR |
| Findings output names each set-aside claim (`# set aside:` header lines; JSONL `set_aside`) | done on branch; tests `crates/analysant/tests/set_aside.rs` (red before, green after) | PR |
| Identity property tests (proptest) | merged (0.4.4); mutation check of the matching code done (`MUTATION-RECORD.md`) | none |
| Publish 0.3.5+ (crates.io has 0.3.4) | waiting | PM publishes (daily) |
| Ledger writer | not ours: EditAnt builds it (SPEC 1.9); analysant answers its questions | none: hold released, board 691 A (CireSnave 2026-12-17, relayed by the PM): "I read most of it and skimmed the questions and answers.  I agree with the ones you answered already." Read most, skimmed Q and A, agrees with the answered ones; not "read the spec". Stop: a ledger write outside the previewed bytes. |
| Gate B fresh round | blocked | PM ruling 2026-12-17: no fresh round, no spend; re-opens only if the PM or CireSnave names a provider and budget (`docs/GATE-B-DRIFT.md:107`) |
