### Added
- The findings output names each claim it set aside: one `# set aside: file:line id kind=...: text` header line per claim (and a `set_aside` array in the JSONL header). `counts` still names nothing. A claim set aside was already counted; now the reader can see which.
- README "Reading the output": the plan format, the header counts, exact-word matching, the withheld rule and a worked example, checked by five cold readings (`docs/README-TRIAL.md`).
- Tests for `analysant-pragmatic` (every rule, the config switches, the missing-data errors) and `analysant-semantic` (parse errors, layers, statuses, resolve, relate, run_tests), and for surviving mutants in `markdown.rs` and `alias.rs`.

### Changed
- The pragmatic lens reads a hyphenated phrase with a particle after the hyphen ("Add-on registry", "Log-in screen") as a name, and keeps "Sign-off the release" and "Roll-out the new schema" as verb phrases. Lexicon: `roll`, `back`, `hand` (imperatives) and `up`, `out`, `off` (prepositions). Gate A rows are unchanged. "Clean-up the cache" still reads as a name (ROADMAP).
- Mutation record: runs 5 and 6, the verify4 triage, the lexical run with its 21 timeouts held as unconfirmed.

### Removed
- An unreachable "a concept needs an id" branch in `analysant-semantic`'s layer parser.
