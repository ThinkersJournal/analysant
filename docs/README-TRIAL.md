# README trial

The README's install-and-try block, run as written except the install line.

**Local tree, not registry:** crates.io has `analysant` 0.3.4 (`cargo search`, 2026-12-20), not 0.4.3, so the trial used
`cargo install --locked --path crates/analysant` at main head `3f22800` (release build 39 s, installed `analysant.exe` 0.4.3), into a scratch root.
To repeat on the registry after the publish: `cargo install analysant`, then the same commands.

Scratch repo of two tracked Markdown files (`ROADMAP.md`, `NOTES.md`), one commit:
- `analysant counts .`: exit 0, header lines plus rows `contradiction contradiction 0` and `untasked untasked n/a`.
- `analysant findings . --plan ROADMAP.md`: exit 0, header only, no findings (`plan lines 4, claims 1, absent 0`).
- `analysant findings . --plan ROADMAP.md --format jsonl`: exit 0, one JSON object.
- `analysant --help`: usage matches the README's commands.

Discrepancy found and fixed: the README said the contradiction lens is retired and should not be enabled, but a run with no config reports
`lens contradiction: analysed (pairs 0, suppressed 0)`. The code is the truth: `produce.rs` runs the lens on every call and sets its status to
`Analysed`, and `crates/analysant/tests/cli.rs` (the "silence is not clean" test, line 351) pins the header. The README now says the lens still runs
and is listed as analysed, that its findings carry no accuracy claim, and that a switch to turn it off is not built.
Also fixed: the README status line said 0.3.x; now 0.4.x.

## Crate list (2026-12-21, main 860e5a1)

The README names 13 crates; the workspace has the same 13 (`crates/*/Cargo.toml` names); `cargo search` finds all 13 on crates.io at 0.3.4. No crate is missing from either side.

## Cold trials by fresh agents (2026-12-21)

Three fresh Sonnet agents, README only plus the built binary, each on a small plan and notes (3, 5 and 5 lines). Guesses they reported:
- Trial 1 (README before "Reading the output"): config file and its place, what a plan is, every header count, whether an empty table means clean, `n/a`, why a lone claim was withheld. Fixed by the "Reading the output" section.
- Trial 2 (after it): the key rule, the `search`/`control`/`refs` columns, how to read a near-miss row. Fixed by the worked example.
- Trial 3 (after that): no README gap left except that the output does not say WHICH claim was set aside (the header gives a count only); fixed afterwards: the findings output now names each set-aside claim (file, line, id, kind).

## Trial 4 (after the set-aside listing)

Fresh agent, README and binary only. It named both set-aside claims with their reasons and told the near miss ("ships"/"Ship") from the real gap. Three guesses remained: what `plan lines` counts, that matching has no stemming, and what `kind=report` means; the README now says each (checked against the code, `produce.rs` keeps every line of a plan file, blank ones too; my first wording said non-empty and was wrong, corrected before commit).

## Trial 5 (final wording, binary built from 0bd8f89 plus the lexicon widening)

Fresh agent. It read the output correctly: the two set-asides with their kinds, `plan lines 4` as every line of the plan, "ships" against "Ship" as a near miss, and the real gap. Two points it had to guess: what a near miss is (it called "Roll-out the new schema" a near miss for "Retire the old parser", which shares no word with it: wrong) and how a hyphen is handled in the key. The README now defines a near miss and says a hyphen splits a word. A sixth reading of that sentence is not run.

## Trial 7 (README at 71bc1c3, new task): no guesses

Fresh agent, README and binary only. It read both set-asides with their kinds, the near miss ("replacement" against "replace"), the two real gaps, `plan lines 4` and `claims 5` correctly, and reported no point where the README left it to guess. Guesses per reading, trials 1 to 7: about 12, 8, 1, 3, 2, 1, 0. One clean reading is not proof; it is the stopping point asked for.

## Trials 8 and 9 (README and `ledger_writer.rs` at 1678d9f and ac63930): the first-use example for a writing tool

Fresh agent each time, README and the example only, then it ran the example. Both runs exited 0 and the output matched the header (six lines: format, minted, revised, moved, gone, a second minted).
- **Trial 8 (main 1678d9f):** about eight guesses. "Ledger" and "claim" were never defined; where the output goes; what revision 1 and 2 mean; which mode is the real tool path; where `canonical.jsonl` lives; that the example needs a clone while the README installs the command line only. It also said a developer after the plan check would not know the next step from this example, which is true: it is for a tool author.
- **Trial 9 (ac63930, after the README and header fixes):** two guesses left (what the `format` line is, and whether the ids and `text_hash` are stable), both now stated in the header; and one README gap, that the status paragraph did not say which command runs the plan check, now pointed at the `findings` line.
- **Narrow checks on the edited paragraph (a small model, the paragraph and three output lines only):** the first found that line 3 has the same `unit` as line 2 but a different `id` with no explanation; the paragraph now says `unit` is the claim's identity and `id` names the one event. The second read that correctly (line 1, why the ids differ, same values on every run) and left only the hash internals as guesses, which the header now points to `docs/LEDGER-WRITER-CONFORMANCE.md` items 5 and 6 for. A third check on the pointer sentence found it did not say which item covers `unit` and which `id`, nor that item 6 gives the hash; it now says item 5 for `unit` and item 6 for `id` and `text_hash` (checked against the doc by reading it). That wording is untrialled.

## Trial 10 (README at f32a283): switching the contradiction lens off

Fresh agent, README only. It found the sentence, wrote the right file and lines, and read that the untasked check is unchanged. Three guesses: what the header says after the switch beyond `not analysed`; whether to create the file or append to it; which directory holds it. The Retired note now says the file is `.analysant/project.toml` at the root of the analysed tree, to create or add the table to, and shows the header text. That wording was then checked (trial 11, below). The same note also said the lens "still runs in every run"; it now says unless switched off.

## Trial 11 (the two edits after trial 10, and the ledger pointer in full): two narrow checks, not clean

A small model each, the full passage and no tools. Trial 10 is not called clean.
- **Lens-switch note (README at f7bde9c):** it created the file at the root of the analysed tree, added the table beneath an existing `[untasked]` table, found the two passages consistent, and read the header as `not analysed (switched off: ...)`. Guess left: what follows "switched off:". Now spelled out in full (`enabled = false` under [contradiction] in .analysant/project.toml). Untrialled.
- **ledger_writer header, read in full:** it named item 5 for `unit` and item 6 for `id` and `text_hash`, and read that the format line is exempt. Guess left: the format line's actual values. Now shown in the header. Untrialled. (An earlier doubt about "which line is the exception" came from an excerpt that cut the format-line sentence; the full paragraph does not have it.)

## Trial 12 (README and example at a488ea8): the two spelled-out lines only

After the two lines were pinned by tests (`lens_switch.rs`, `example_header.rs`; one changed character fails each), a small model with no tools read only the two passages. It wrote the switched-off header line and the ledger's first line exactly, and listed no guess about the text of either. **Clean for the exact text of those two lines, and for nothing else.** It noted two things the passages do not say: whether the header is written into the ledger file or only printed (the header is part of the `findings` output, not the ledger), and whether a newline ends the format line (each ledger line ends in one). Neither was in the question; neither is changed here.

## Trial 13 (702e2e2): the two sentences about the newline and the `#` line

A small model with no tools read only the two sentences. It answered all three questions correctly (the findings header is never written to the ledger; a newline ends the format line; no ledger line starts with `#`) and listed one guess: whether the text matches the code. That is the part a reader cannot settle; the test `every_ledger_line_ends_in_a_newline_and_none_is_a_comment` pins it (dropping the newline, or prefixing a comment mark, each fail it). Clean for those two sentences, and for nothing else.
