# Mutation record

## Run 1: `analysant-core`, 2026-12-19 (main 824600a, version 0.4.0)

`cargo mutants -p analysant-core --no-shuffle -j 1 --timeout-multiplier 3`, run through `tools/build-slot.py`, **jobs = 1**, **target dir:
none shared** (`CARGO_TARGET_DIR` unset; cargo-mutants builds each mutant in its own copy of the tree), output dir outside the repository.
Unmutated baseline: passes (15 s build, 2 s test; mutant test timeout auto-set to 20 s).

**392 mutants tested in 44 min: 217 caught, 122 missed, 49 unviable, 4 timeouts.** Caught / (caught + missed) = 217 / 339 = 64.0% (unviable and
timeouts left out of both sides; the 4 timeouts count as detected by cargo-mutants convention, all four in the hash code, listed below).

Missed by file (full list with line numbers: `docs/mutation-missed-2026-12-19.txt`):

| File | Missed |
|---|---|
| `identity.rs` | 38 |
| `markdown.rs` | 22 |
| `ledger_file.rs` | 22 |
| `en.rs` | 14 |
| `pack.rs` | 13 |
| `corpus.rs` | 7 |
| `model.rs` | 2 |
| `ledger.rs` | 2 |
| `finding.rs` | 2 |

Timeouts: `finding.rs` `fnv1a` replaced by 0 or 1, `^=` to `&=` in `fnv1a`, and `|` to `&` in `ledger.rs` `content_id`.

**What this does not show.** A missed mutant is a place no test fails, not a bug. Nothing here has been triaged: no missed mutant is yet
classed as equivalent, untested behaviour, or a gap to close. `content_id` has a stability-vector test; its misses (if any) are in the list.
Only `analysant-core` was run; the other crates were not.

## Before run 1

Hand-made mutations recorded in each slice's result paragraph in `docs/SPEC-STEP1.md` (search "mutation"): each names the mutation and
that a test caught it (CLI: row sort removed, header leaking the revision; judging: `>=` to `>` on the clears test, `UNJUDGEABLE` no longer
counted false). They show the named tests can fail; they are not a coverage figure.

## Next
Triage the 122 missed, `identity.rs` and `markdown.rs` first; add tests that kill the real gaps; run the other crates one file per run.
