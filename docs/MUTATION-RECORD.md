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

## Run 2: `identity.rs`, tested against both crates' tests, 2026-12-19 (main 824600a)

Run 1 used only `analysant-core`'s own tests, but the identity tests live in the `analysant` crate (`crates/analysant/tests/identity.rs`), so run 1's
`identity.rs` misses (38) overstate the gap. `cargo mutants -p analysant-core --test-package analysant-core --test-package analysant -f
crates/analysant-core/src/identity.rs --no-shuffle -j 1 --timeout-multiplier 3`, through `tools/build-slot.py`, **jobs = 1**, **no shared target dir**.

**60 mutants tested in 31 min: 34 caught, 10 missed, 4 unviable, 12 timeouts** (timeouts count as detected). Missed (all in `identity.rs`):
`reidentify` lines 238 (1), 252 (3), 277 (3); `ambiguity_findings` line 375 (3). Not triaged: whether each is an equivalent mutant or a test gap is not yet known.
**Read run 1's other files the same way:** `markdown.rs`, `ledger_file.rs`, `en.rs`, `pack.rs` and `corpus.rs` are also exercised by tests in the `analysant` crate, so their
run 1 misses are upper bounds, not findings, until re-run with `--test-package analysant`.

## Run 3: `markdown.rs` and `ledger_file.rs`, against both crates' tests, 2026-12-19 (main 703c442)

Same command shape as run 2 with `-f` for each of the two files; **jobs = 1**, **no shared target dir**.
**168 mutants tested in 65 min: 108 caught, 17 missed, 24 unviable, 19 timeouts** (timeouts count as detected). Run 1 had 44 misses in these two files (22 each).
Missed list: `docs/mutation-missed-md-ledger-2026-12-19.txt`. Not triaged.

## Before run 1

Hand-made mutations recorded in each slice's result paragraph in `docs/SPEC-STEP1.md` (search "mutation"): each names the mutation and
that a test caught it (CLI: row sort removed, header leaking the revision; judging: `>=` to `>` on the clears test, `UNJUDGEABLE` no longer
counted false). They show the named tests can fail; they are not a coverage figure.

## Run 4: `en.rs`, `pack.rs`, `corpus.rs`, `model.rs`, `ledger.rs`, `finding.rs`, against both crates' tests, 2026-12-19 (main 703c442)

One command with `-f` for each file, `--test-package analysant-core --test-package analysant`, **jobs = 1**, **no shared target dir** (output `C:/Projects/analysant-mut-out-rest`).
Baseline: passes (14 s build, 2.1 s test; mutant test timeout auto-set to 20 s).
**164 mutants tested in 69 min: 102 caught, 5 missed, 21 unviable, 36 timeouts.** Missed list: `docs/mutation-missed-rest-2026-12-19.txt`
(`en.rs:336:35` `-` to `/` in `sentences`; `model.rs:35:26` `|` to `^` in `UnitId::parse`; `pack.rs:110:9` `TableError` Display `fmt` to `Ok(Default::default())`;
`pack.rs:128:67` `&&` to `||` in `add_lexicon`; `pack.rs:146:27` `+` to `-` in `add_params`). Not triaged.

## Triage of identity.rs (run 2's 10 misses)

Tests added in `crates/analysant/tests/identity.rs`, one per group:
- `:252` (3): `a_decided_pair_removes_the_other_candidates_for_the_same_new_claim`. Checked by a targeted run (`--re 'identity.rs:252:'`, baseline 17 s build + 2.1 s test, timeout 20 s): 3 mutants, 1 caught, 2 timeouts. **Correction (2026-12-21):** the claim that the two timeouts were hangs was wrong for `252:44` (`!=` to `==`): the identity step-2 run below, at a 120 s timeout, found it **missed** (the loop ends; one old claim is given to two new claims). Test `a_decided_pair_removes_the_other_candidates_for_the_same_old_claim` was added for it. **Known-bad, mutant applied by hand** (`edges.retain(|&(_, i2, j2)| i2 == i && j2 != j)` in a throwaway worktree): the new test **fails** ("the other new claim is minted, not also given the old id": both new claims got the old id) and the same-new-claim test still passes; reverted and removed. `252:49` (`&&` to `||`) was not rerun and stays a timeout at 20 s, unconfirmed.
- `:238` (1): `one_old_claim_with_two_equally_similar_new_claims_is_ambiguous`.
- `:277` (3): `a_reported_tie_drops_the_weaker_candidates_on_both_sides`.
- `:375` (3): `the_ambiguity_finding_counts_only_this_documents_live_claims`.
`:238`, `:277` and `:375`: targeted run (`--re 'identity.rs:(238|277|375):'`, baseline 14 s build + 2 s test, timeout 20 s) matched 13 mutants (the 7 missed ones and 6 others on those lines): **12 caught, 1 timeout**. The timeout is `identity.rs:375:53` `delete !` in `ambiguity_findings`; a hang is not explained by that code (it is a count), so it was **unconfirmed** until the 120 s rerun (`-o C:/Projects/analysant-mut-out-rerun2`, baseline 27 s build + 3 s test): **caught**. That rerun also matched `pack.rs:251` and `:252` (missed, as expected: it ran on a tree without the `normalize` span test; why the anchor matched them is not explained), see the verify run below.

## Timeouts: 71 across runs 1 to 4 (4 + 12 + 19 + 36)

A timeout counts as detected only if the unmutated baseline never hangs: baseline test time is 2.1 s and the timeout was auto-set to 20 s for run 1, run 4 and the `:252` run (runs 2 and 3: baseline time not recorded at the time).
Run 4's 36 by class:
- **Loop-index arithmetic, hang expected (14):** `en.rs` 308 to 337 in `sentences` (11 mutants), `finding.rs:113` `fnv1a` (2), `finding.rs:116` `fnv1a` (1). These change a loop counter or the hash loop, so a hang is the natural result. Not yet confirmed by a longer run.
- **Constant or return replacements and others, hang not explained (22):** `corpus.rs:53` (2), `en.rs:181`, `193`, `219`, `224`, `225`, `378`, `ledger.rs:73` (2), `ledger.rs:113`, `model.rs:32`, `model.rs:35`, `pack.rs:129`, `146`, `167` (2), `176` (3), `251`, `252`. **Unconfirmed**: could be a real hang, or only slowness under load. A rerun at a longer timeout decides; until then they are not counted as caught.
Runs 1 to 3 timeouts (35) are unclassified by name beyond run 1's four hash-code ones.

## Timeout rerun at 120 s (run 4's 22 unconfirmed), 2026-12-20
`cargo mutants -p analysant-core --test-package analysant-core --test-package analysant --re '<the 22 file:line anchors>' --no-shuffle -j 1 --timeout 120`, through `tools/build-slot.py`, **jobs = 1**, output `C:/Projects/analysant-mut-out-rerun`. Baseline 13.6 s build + 1.8 s test, main 3f22800 plus triage tests. The anchors matched 43 mutants (the 22 and 21 neighbours on the same lines): 28 caught, 13 missed, 1 unviable, 1 timeout. By name, the 22 became:
- **Caught (10):** `corpus.rs:53` (both), `en.rs:181`, `193`, `219`, `224`, `378`, `model.rs:32`, `model.rs:35` `|` to `&`, `pack.rs:129`. They were slow under load at 20 s, not hangs.
- **Missed (11), real test gaps or equivalent, not yet triaged:** `en.rs:225:65` `>` to `>=`; `ledger.rs:73:45` `|` to `^`; `ledger.rs:113` `Ledger::events` to `Vec::leak(Vec::new())`; `pack.rs:146:27` `+` to `*` and to `-`; `pack.rs:167` `has_lexicon` true and false; `pack.rs:176` `lexicon_names` (3 replacements); `pack.rs:251` and `252` Span field deletions. **So a timeout at 20 s was not evidence of detection for these.**
- **Still a timeout at 120 s (1):** `ledger.rs:73:45` `|` to `&` in `content_id`; a hang is plausible (run 1 had it as a timeout too), but not confirmed.
The 14 loop-index timeouts were not rerun. The `identity.rs:375:53` rerun is queued.

## Identity properties (proptest) and their known-bad check

`crates/analysant/tests/identity_props.rs`: three properties over documents of distinct claims (a second look changes nothing; every claim has its own id; editing one word of one claim keeps every id). All three pass on main.
**Known-bad, mutant applied by hand** (not by cargo-mutants), in a throwaway worktree: `identity.rs` step 2 `o.path == n.section_path` changed to `!=`. Result: `editing_one_word_of_one_claim_keeps_every_id` **fails** (minimal input n = 1, k = 0: the edited claim is no longer matched, so it goes gone and a new id is minted); the other two properties pass, as they should. The worktree was reverted and removed.
**One command for the mutation run** over the step-2 matching code that the properties target: `cargo mutants -p analysant-core --test-package analysant --re 'identity.rs:2[2-9][0-9]:' --no-shuffle -j 1 --timeout 120` through `tools/build-slot.py`. Not run yet; it queues behind the mutation slots.

## Dispositions of the 11 missed in the 120 s rerun, plus run 4's five (tests in `crates/analysant-core/tests/mutation_triage.rs` and `en.rs`)

Test written (pass on unmutated code). **Verify run** (`--re` on those 11 lines, `-o C:/Projects/analysant-mut-out-verify3`, baseline 22 s build + 2 s test, timeout 120 s): 22 mutants, **20 caught, 1 missed, 1 unviable**. The one miss is `pack.rs:251:9` (delete field `start`): the span's start is 0 and `Span::default()` gives 0, so it is **equivalent**, unobservable; `pack.rs:252` (the `end` field) is caught by the span test: `en.rs:225` (80 and 81 chars), `ledger.rs:113`, `pack.rs:146` (two), `pack.rs:167` (two), `pack.rs:176` (three), `pack.rs:251` and `252` (a recording pack; English ignores the span), and from run 4 `en.rs:336`, `pack.rs:110`, `pack.rs:128:67`, `pack.rs:146:27`.
Unobservable, no test: `ledger.rs:73:45` `|` to `^` and `model.rs:35:26` `|` to `^`: the operands share no set bits (the high half is shifted 64 bits; the id's accumulated value is shifted 5 bits before a 5-bit digit), so `|`, `^` and `+` give the same value.

## Dispositions of run 3's 17 misses (tests in `mutation_triage.rs` and `identity.rs`)

Test written, passes on unmutated code, **mutant check queued and not run yet**: `markdown.rs` 35, 66 (two), 156, 175, 187:34, 187:78 `<` to `==`, 192, 201:34, 201:61; `ledger_file.rs:410:33` (`!=` to `==`: an exact repeat is not a collision), `ledger_file.rs:620` (a directory is an error, not an empty ledger).
Unobservable, no test: `ledger_file.rs:410:27` guard to `false` (events that pass the id and text-hash checks have content-derived ids, so two different events cannot share one); `markdown.rs:190:43` and `204:43` (slice end `len - 1` to `len / 1` leaves the first cell and the separator test unchanged); `markdown.rs:187:78` and `201:78` `<` to `<=` (the input `||` yields no cell and no separator either way).

## Identity step-2 run (the proptest's one command), 2026-12-21

`cargo mutants -p analysant-core --test-package analysant --re 'identity.rs:2[2-9][0-9]:' --no-shuffle -j 1 --timeout 120`, through `tools/build-slot.py`, jobs = 1, output `C:/Projects/analysant-mut-out-step2`, on branch `triage-gaps` at 2fd3992. Baseline 12 s build + 2 s test. **22 mutants: 19 caught, 3 missed.** Missed: `identity.rs:252:44` (a real gap, see the correction above) and `pack.rs:251`, `252` (not identity code; the anchor matched them, and this command does not run `analysant-core`'s own tests, where their span test lives, so these two are an artifact of the command; verify3 above shows `252` caught and `251` equivalent). Not shown to be killed by the proptest alone: which of the 19 the properties killed was not measured.

## Tests for analysant-pragmatic and analysant-semantic: known-bad by hand

Three mutants applied by hand in a throwaway worktree (not by cargo-mutants), reverted and removed afterwards:
- `pragmatic` `lib.rs`: the rule name `"modal"` changed to `"modals"`, and the date dash check `w[4] == '-'` changed to `'/'`. Failing tests, by name: `a_date_is_four_two_two_digits_with_dashes`, `a_date_makes_a_list_item_a_report`, `a_directive_prefix_a_modal_and_a_leading_imperative_each_direct`, `a_status_marker_or_date_makes_a_name_a_report` (29 passed, 4 failed).
- `semantic` `lib.rs`: the active-concept filter `c.status == Status::Active` widened to `c.status != Status::Retired` (a proposed concept then resolves). Run on its own so the red in pragmatic cannot hide it: the new integration test `a_retired_or_proposed_concept_is_not_resolved` fails (18 passed, 1 failed), and so does the unit test `a_later_layer_replaces_a_concept_whole_and_proposed_entries_do_nothing`.
Mutation runs over both crates (`--test-package` of their own tests and `analysant`) are queued and have no result yet.

## Run 5: verify4 (42 mutants, `analysant-core`), 2026-12-21

`cargo mutants -j 1` from `analysant-wt-step2`, target dir and output `C:/Projects/analysant-mut-out-verify4`; baseline 15 s build + 2.3 s test; 20 s automatic timeout. 42 tested: 35 caught, 7 missed, 0 timeouts. `identity.rs:252` is now caught.
Missed, all already dispositioned in the sections above except one: `markdown.rs` 187:78, 190:43, 201:78 `<=`, 204:43, `ledger_file.rs:410:27`, `pack.rs:251` (equivalent or unobservable, as recorded). New variant: `markdown.rs:201:78` `<` to `==` in `is_table_separator`. It is observable: a one-character `|` line after the first line reaches the check from `parse` (line 35) and the mutant slices `[1..0]`. Test `a_lone_pipe_after_the_first_line_is_not_a_separator_and_not_a_panic` (`mutation_triage.rs`); known-bad by hand: with `== 2` it fails with a panic at `markdown.rs:204`, and passes on the real code.

## Run 6: `analysant-lexical` (64 mutants), 2026-12-21

`cargo mutants -p analysant-lexical -j 1`, output `C:/Projects/analysant-mut-out-lexical`; baseline 14 s build + 1.0 s test; 20 s automatic timeout. 64 tested: 31 caught, 1 missed, 11 unviable, 21 timeouts.
- Missed: `alias.rs:125:5` `tokenize -> vec![]`. Test `tokenize_returns_the_words_of_the_whole_text` (`analysant-lexical/src/lib.rs`); known-bad by hand (an early `return vec![]`): fails at `lib.rs:32`; passes on the real code.
- 21 timeouts, **unconfirmed**. The baseline test takes 1 s, so a 20 s limit is 20 times the baseline, but several are constant replacements (`lookup -> vec![]`, `is_empty -> true`, `population -> 0`) that cannot loop, so a hang is not the explanation. They count as caught only after the rerun at 120 s (`mut-rerun3.log`, output `C:/Projects/analysant-mut-out-rerun3`, queued): `alias.rs` 107:23, 109:24, 127:13, 128:13, 45:32, 74:9 (two), 90:27; `index.rs:47:9` (two); `lookup.rs` 20:5, 24:14, 24:19, 24:24 (three), 32:48 (two); `matching.rs:50:18` (three).

## Run 7: lexical timeouts at 120 s, `analysant-pragmatic`, `analysant-semantic`, 2026-12-23 (main dc7aa17)

All three: `cargo mutants -p <crate> --test-package <crate> -j 1 --timeout 120`, a single worktree at dc7aa17.
- **Lexical rerun of run 6's 21 timeouts** (baseline 29.9 s build + 1.3 s test; limit 120 s, 90 times the baseline). Result: 8 caught, 12 missed, 1 timeout. The one timeout is `alias.rs:90:27` (`+=` to `*=`): the loop cannot end, and the baseline never hangs, but it **stays unconfirmed** until a rerun at a longer limit. The 12 misses were the constant and boundary mutants that a 20 s limit had hidden behind load.
- **Pragmatic**: baseline 28.5 s build + 1.0 s test. 162 mutants: 123 caught, 21 missed, 18 unviable, 0 timeouts.
- **Semantic**: baseline 28.0 s build + 2.4 s test. 72 mutants: 46 caught, 3 missed, 23 unviable, 0 timeouts.

## Dispositions of run 7's 36 misses (tests committed; each mutant re-applied by `cargo mutants --re`, with a `--list` count above 0 as the control)

- **Lexical (12 misses; 16 mutants selected, 15 caught).** Eight tests in `analysant-lexical/src/lib.rs`: a comment line with two phrases (`alias.rs:45:32`), `is_empty` with a group (`:74:9`), a replacement not rescanned inside its own words (`:107:23`), the span `tokenize` hands the pack (`:128:13`), the entry population (`index.rs:47:9`, both), an entry equal to the whole text and an entry with no words (`lookup.rs:24:19` and `:24:24`, both), a needle equal to the haystack (`matching.rs:50:18`, both). **`alias.rs:127:13` (`start` deleted) is equivalent**: `Span::default().start` is 0. Reasoned, not proven.
- **Pragmatic (21 misses; 25 mutants selected, 25 caught).** Nine unit tests in `analysant-pragmatic/src/lib.rs` (`mod tests`, on the private helpers): `fragment_reason` (version opening, adverb quantifier, sentence period), `is_per_fragment`, `ends_with_temporal_tail`, `strip_parentheticals`, `has_date`, `strip_leading_span` and `is_definition_head`. One expectation was wrong when first written (a close with nothing open is swallowed, not kept); the test now says so.
- **Semantic (3 misses; 3 mutants selected, 2 caught).** `a_term_resolves_by_its_tokens_alone_or_by_its_key_alone` (`lib.rs:199:55`, built by hand because `normalize` drops a leading article before the tokens are stored) and `a_context_hands_the_pack_the_whole_text_as_its_span` (`:149:13`, a recording pack). **`lib.rs:148:13` (`start` deleted) is equivalent**, for the same reason as `alias.rs:127:13`. Reasoned, not proven.

## Run 8: the six placeholder crates, 2026-12-24 (main 1678d9f)

`cargo mutants -p <crate> --list` for each, with logical and rust as the positive controls (a count above 0 shows the query works): epistemic, temporal, deontic, discourse, ontological and structural list **0 mutants**; logical lists 188 and rust 385. The six have 2 lines of source each (a doc comment), no public item and no tests, so **0 mutants means nothing to mutate, not "mutation-clean"**. The ROADMAP names the condition that opens each one.

### Run 8, analysant-logical (main 1678d9f, `--list` = 188)

`cargo mutants -p analysant-logical -j 1`: **188 mutants, 120 caught, 61 missed, 7 unviable, 0 timeouts** (13 min; per-mutant build 2-3 s, test 0-1 s). 52 of the 61 misses are inside the retired contradiction lens (`ContradictionLens`: `generic_tokens`, `strict_sides`, `strict_shared`, `subject_tokens`, `context_of`, `split_contrast`, `statements_from_claims`, `statements_from_heading`, `same_family`, `strong_enough`, `sense_splits`, `find_contradictions`); the other 9 are `is_version` (3), `phrase_end` (3), `contains_standalone_word` (2) and `MissingData::fmt` (1). The crate's own tests do not pin these functions; Gate A runs them only through the `analysant` crate. (That was the run on main 1678d9f; tests for them followed, see the rerun below.); the list is in `analysant-mut-logical.log` beside the repo.

**Rerun with the new tests** (`cargo mutants -p analysant-logical -j 1` on a copy of the `docs-example-readme` tree, 969811b; the logical crate is unchanged since 076f323, which holds the 20 new tests): `--list` 188, **188 mutants, 180 caught, 0 missed, 7 unviable, 1 timeout** (adds up to 188). Before: 120 caught, 61 missed, 0 timeouts. The one timeout is `lib.rs:695:74` (`<` to `>` in `ContradictionLens::find_contradictions`): baseline test time 0.97 s, mutant limit 20 s; it is unexplained and stays unconfirmed, not counted as caught, until a longer-limit rerun. The stated prediction (52 to 58 of the 61 caught, at most 9 missed, 0 timeouts) was beaten on misses and missed on timeouts. Hand breaks for 20 of the functions at 076f323 each failed their named test (the harness is a private script, not in this repository).


### Run 8, analysant-rust (main 1678d9f, `--list` = 385)

`cargo mutants -p analysant-rust -j 1`: **385 mutants, 139 caught, 204 missed, 27 unviable, 15 timeouts** (78 min). The 204 misses by file: `comments.rs` 125, `pack.rs` 45, `index.rs` 23, `relate.rs` 9, `cfgeval.rs` 2. All 15 timeouts are in `comments.rs` (lines 17, 20, 21, 40, 43, 56, 63, 71, 90). **Baseline** (from `outcomes.json` of this run): build 31.7 s, unmutated tests 1.32 s; **limit** cargo-mutants used: 120 s per test run (about 90 times the baseline), so the baseline never hangs. 14 of the 15 are index or loop arithmetic that stops the scan advancing (`i += 1` to `-=` or `*=`, `<` to `==` or `>`, `!=` to `==` in the scan loops, `skip_string` returning 0 or 1 so the caller rescans), which is a hang by reading; they count as detected, "reasoned, not proven". `is_raw_start` line 90 (`==` to `!=`) is **not explained by reading**: it stays unconfirmed until a rerun at a longer limit. The crate has no `#[test]` in `src/` except one in `index.rs`; its tests are `tests/gate_rows.rs` (9) and `tests/shapes.rs` (16). **No test has been written for any of the 204 yet, so none counts as handled.**

Triage by function, read from the log (the counts add to 204). **Reachability:** `RustPack` and `CodeIndex` are built in `analysant/src/produce.rs` on every findings run, and `comment_lines` is called from `index.rs:127` when the index is built, so none of these is dead code: the class for every row is *reachable, no test pins it yet*. Whether any single mutant is equivalent is not yet decided (that needs each mutant read against its function); none is called equivalent here.

| file | function | misses |
|---|---|---|
| comments.rs | `skip_raw` | 33 |
| comments.rs | `comment_lines` | 33 |
| comments.rs | `skip_char_or_lifetime` | 23 |
| comments.rs | `is_raw_start` | 21 |
| comments.rs | `skip_string` | 15 |
| pack.rs | `RustPack::code_reference` | 26 |
| pack.rs | `tokenize` (4 + whole-body 1) | 5 |
| pack.rs | `IdentNormalizer` (`fold_case` 2, `is_stopword` 1, `is_leading_article` 1) | 4 |
| pack.rs | `is_cfg_not` | 2 |
| pack.rs | `max_listed_sites`, `is_test_predicate`, `is_cfg_attribute`, `is_cfg_any` | 4 |
| pack.rs | `sentences` (2), `extract`, `lexicons` (whole body) | 4 |
| index.rs | `Walker::item` | 8 |
| index.rs | `is_public`, `CodeIndex::code_reference` | 3 + 3 |
| index.rs | `item_count`, `file_name` | 2 + 2 |
| index.rs | `type_name`, `flatten`, `Walker::uses`, `CodeIndex::pack`, `file_count` | 5 |
| relate.rs | `verdict` 4, `relate_words` 3, `counts` 1, `liveness` 1 | 9 |
| cfgeval.rs | `split_commas`, `eval` | 2 |
 The full list is `analysant-mut-rust.log` beside the repo.

### Run 8, analysant-rust: tests added after the run (branch head 42ff211, later commits may change counts)
24 new tests: 7 in `comments.rs`, 7 in `pack.rs`, 10 in `tests/index_api.rs`. At 42ff211 `cargo test -p analysant-rust` passes them (lib 14, `index_api` 10, 0 failed). That shows they compile and agree with the code. Hand breaks at 42ff211 (scratch worktree, each anchor once, file restored): 13 of 13 failed their named test: `skip_string`, `is_raw_start`, `skip_raw`, `skip_char_or_lifetime`, `comment_lines` (line and block), `code_reference` (marked and external-roots), `tokenize` class, `sentences`, `IdentNormalizer::fold_case`, `is_cfg_not` and `max_listed_sites`. Index and relate hand breaks (main cce1330, 18 breaks, each anchor once, file restored): 17 failed their named test (`is_public`, `file_count`, `item_count`, `file_name`, `flatten` dot and call, `counts` field and fn, `liveness` three, `relate_words` three, `verdict` three) and 1 did not: the `type_name` reference arm, which no test pinned. A test was added for it (`a_method_of_an_impl_for_a_reference_is_qualified_by_the_referenced_type`, `index_api` now 11 tests, all passing) and the break then failed it by name. The rust mutation run has not been repeated on a committed SHA, so no mutant is yet counted as caught by a run; these are hand breaks only. The harnesses are private scripts (`analysant-breaks2.py`, `analysant-breaks3.py`), not in this repository.

The hand-break harness (13 breaks: each anchor must occur exactly once, the break is applied, the named test is run, the file is restored) is **not in this repository**. It is a private script kept at `C:/Projects/.lane-state/analysant-breaks2.py` on the maintainer's machine, so these rows cannot be rerun from the repo alone until it is moved here.

### Run 9, analysant-rust rerun with the new tests (committed 5938fed, `--list` = 385)

`cargo mutants -p analysant-rust -j 1`: **385 mutants, 307 caught, 21 missed, 28 unviable, 29 timeouts** (adds up to 385; 52 min). Before (run 8, main 1678d9f): 139 caught, 204 missed, 27 unviable, 15 timeouts. **Baseline** (`outcomes.json`): build 26.9 s, unmutated tests 6.69 s (run 8: 1.32 s, the machine was busier now); the timeouts ran about 34 s each.

The 21 misses: `comments.rs` 12 (`comment_lines` line 49 three comparisons, `skip_string` 65 `+=`, `is_raw_start` 79 and 84, `skip_char_or_lifetime` 122 to 127 six), `index.rs` 4 (`CodeIndex::pack` returning a default pack, which is equivalent: `Default` is `RustPack::new()`; the `TraitItem::Const` and `TraitItem::Type` arms deleted; `Walker::uses` `==`), `pack.rs` 3 (`code_reference` two `>` to `>=`, `extract -> vec![]`, which is equivalent: the original already returns `Vec::new()`), `relate.rs` 1 (`relate_words` `<` to `<=` at 120:66). **None of these has a test yet; the two equivalent ones are `CodeIndex::pack` and `extract` (reasoned, not proven).**

The 29 timeouts are all in `comments.rs` (index and loop-step arithmetic in `comment_lines`, `skip_string`, `is_raw_start`, `skip_raw`, `skip_char_or_lifetime`, and `skip_*` bodies replaced by 0 or 1, which never advance the scanner). That reading is reasoned, not proven: they stay unconfirmed, not counted as caught, until a longer-limit rerun, because the unmutated baseline did finish (6.69 s).


### Run 9 follow-up: tests for the rust misses (branch head ad7abb8, later commits may change counts)

Three tests (`a_raw_byte_string_hides_comment_markers_and_so_does_a_raw_string_after_code`, `a_character_literal_with_an_escape_is_skipped_to_its_closing_quote`, `a_lone_path_prefix_or_external_root_that_is_called_is_still_that_name`) pass with the rest of the crate (lib 17 passed, 0 failed). Hand breaks of the matching mutants (11, each anchor once, file restored): **11 of 11 failed their named test**: `comments.rs` 49:35, 49:50, 79:22, 84:11, 122:16, 124:17, 124:35, 125:15, 127:18 and `pack.rs` 197, 206. That is a hand break, not a mutation count: no mutant is counted as caught until the rerun below.

Not tested, with the reason: `CodeIndex::pack`, `extract -> vec![]`, `comments.rs:49:42` (`&&` to `||`: whenever `is_raw_start` is true the first half is implied) and `relate.rs:120` (`<` to `<=`: `by_name` keys are unique, so a tie cannot occur) are equivalent, **reasoned, not proven**; `index.rs:413` and `:414` (the trait `const` and `type` arms) are equivalent because the trait branch clears `header.items` before it counts uses (read in the code), reasoned, not proven; `index.rs:495` (`==` to `!=`) is reasoned equivalent through the `enclosing` filter in `relate.rs`, not proven. `comments.rs:65:23` (`+=` to `-=` in `skip_string`) was open at this point; Run 10 below closes it.

### Run 10: rust rerun, `skip_string` and `relate_words`

**Rerun on 59f59dc** (`--list` 385, `--timeout 120`; baseline unmutated: build 26.0 s, test 1.68 s, so the limit is 71 times the baseline test): 385 = 322 caught + 8 missed + 30 unviable + 25 timeouts. The 8 misses: `comments.rs` 49:42 and 65:23, `index.rs` 96:9, 413, 414 and 495, `pack.rs` 323:9, `relate.rs` 120:66. All but 65:23 are the equivalents named above (reasoned, not proven). The 25 timeouts are all in `comments.rs`: loop-step arithmetic and `skip_*` bodies replaced by 0 or 1, which cannot advance the scanner. **Timeout, unconfirmed**: they are reasoned hangs, they are not counted as caught, and the baseline finishing in 1.68 s does not by itself confirm any one of them.

**65:23.** A test (`an_escaped_quote_at_the_start_of_a_string_does_not_end_it`) passes on the code as it stood. The mutants `-=` and `*=` at 65:23 were then both caught by a run (12 mutants on a clean copy of 706c890: 3 caught, 8 missed, 1 unviable). A hand break of `-=` failed the test by name with a subtract overflow.

**Line count after a backslash and a newline inside a string.** `a_backslash_newline_inside_a_string_still_counts_the_line` has a plain-newline control and the backslash case; the whole crate passes with it (19, 9, 12, 12 tests).

**`relate_words`.** It now walks its names in sorted order; the winner is picked by the total order (rank, query), so behaviour is unchanged and the public API is untouched. `the_strongest_of_several_identifiers_with_the_same_words_wins_even_when_it_sorts_last` passed 6 of 6 runs on the code and failed 6 of 6 with `<` changed to `==` (hand break). Before the sort, `<` to `==` was caught by the 385 run only by map-order luck, and was missed on the 12-mutant run.

**Mutation on `skip_string` and `relate_words` (head 8bd9844 content, `--list` 23 for `skip_string`, 28 with `relate_words`; baseline build 23 s, test 1 s; limit 120 s, a ratio of 120):** 28 = 23 caught + 1 missed + 1 unviable + 3 timeouts. The miss is `relate_words` `<` to `<=`: **equivalent, reasoned, not proven** (the (rank, query) pairs are unique). The 3 timeouts (`skip_string` replaced by 0 and by 1, and 77:20 `+=` to `*=`) are loops that cannot advance: **timeout, unconfirmed**, not counted as caught.
**`analysant-lexical`, `alias.rs:90:27` at `--timeout 300` (clean copy of 8bd9844, `--list` control inside the run):** 4 mutants matched = 2 caught, 1 missed, 1 timeout. `AliasTable::canonicalize` `+=` to `*=` at 90:27 still times out at 300 s: a loop that cannot advance, **timeout, unconfirmed**, not counted as caught. The miss, `alias.rs:127:13` (delete field `start` from the `Span` expression in `tokenize`), is **equivalent, reasoned from the derive, not shown by a run**: `Span` derives `Default` (`analysant-core/src/model.rs:66-67`), so `start` is 0, and `tokenize` (`alias.rs:125-131`) writes `..Span::default()`, which fills the deleted field with the same 0.

## Run 11: `analysant-core`, first attempt, 2026-12-27 (clean archive of bf39908, `--list` = 392 over 9 files)

**Wrong test scope, not used.** The nine per-file runs used `cargo mutants -p analysant-core` with the default test package, so only `analysant-core`'s own tests ran against each mutant. Most of the tests that cover `identity.rs`, `ledger_file.rs` and `markdown.rs` live in the `analysant` crate (`crates/analysant/tests/identity.rs`, `identity_props.rs`, `ledger_version.rs` and others) and never ran. No count from these nine runs is quoted anywhere. The per-file mutant totals did add up to the whole-crate list (392).

**Scope check for the rerun.** On a copy of the same archive, the edge filter of `reidentify` (`identity.rs:223:59`, delete `!`) was broken by hand. `cargo test -p analysant-core` alone found nothing wrong. `cargo test -p analysant-core -p analysant` failed 10 tests, among them `an_edited_sentence_keeps_its_id_and_the_old_text_stays_in_the_ledger`, `two_equally_similar_candidates_are_ambiguous_not_picked`, `the_file_round_trips_byte_for_byte_and_is_one_record_per_line` and `editing_one_word_of_one_claim_keeps_every_id`. The rerun uses `--test-package analysant-core --test-package analysant` for that reason. The other crates that depend on `analysant-core` (`-lexical`, `-semantic`, `-pragmatic`, `-logical`, `-rust`) also exercise it; mutants the rerun still misses are rerun with the whole workspace's tests before any test is written for them.

## Next
The other ten crates, one per run, each on a committed SHA with a `--list` count above 0 as the control: epistemic, temporal, logical, deontic, discourse, ontological, structural, rust, analysant, and analysant-core outside the files already done. The `alias.rs:90:27` hang is not confirmed by the 300 s rerun below.
