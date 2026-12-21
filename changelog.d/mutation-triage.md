### Changed
- README status line says 0.4.x and states that the retired contradiction lens still runs and is listed as analysed in the output headers (no accuracy is claimed for it).
- Mutation record: run 4, the 120 s timeout rerun, dispositions of the surviving mutants; `docs/README-TRIAL.md`.

### Added
- Tests for surviving mutants in `identity.rs`, `en.rs`, `ledger.rs` and `pack.rs`, and property tests (proptest, dev-dependency) for identity.
