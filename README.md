# AnalysAnt

Generic text-analysis libraries: one shared claim model, a language-pack seam (a language is data, not code in the engine), and one
library per kind of analysis. Lexical and semantic analysis are the base; pragmatic, epistemic, temporal/provenance, logical,
deontic/modal, discourse/rhetorical, ontological and structural analysis are built on them. English and Rust are the first two
languages, so text can be checked against code.

**Status (0.4.x, pre-1.0): usable for a narrow job, experimental beyond it.** What works today:

- `analysant-core`: the claim model, the language-pack seam, Markdown and English adapters, content-derived unit ids, and the
  `.analysant/ledger.jsonl` file format (read, merge, re-identify). A writing tool (EditAnt) is the ledger writer; its conformance kit is
  `docs/LEDGER-WRITER-CONFORMANCE.md`.
- `analysant`: the findings producer and the `analysant` command line. The one check that has a measured result is the narrow untasked
  check, `[untasked] absent_artifact = true` (run it with the `findings` line under "Install and try it"). The contradiction lens is **retired**: it still runs unless you switch it off (`[contradiction] enabled = false` in `.analysant/project.toml`) and is listed in the output headers as `analysed` (`not analysed` when switched off), but no accuracy is claimed for its findings and none should be acted on.
- Gate B (precision measured by blind judges) is reported in `docs/GATE-B-REPORT.md` and `docs/GATE-B-DRIFT.md`. It is a report, not a gate.
- The other lens crates (`-lexical`, `-semantic`, `-pragmatic`, `-logical`, `-rust`, ...) are libraries in progress; several are placeholders.
  Their API may change in any 0.n minor release.

Install and try it (from a git work tree; only `git ls-files` files are read):

```text
cargo install analysant
analysant counts .                       # counts per lens and kind, no paths or text
analysant findings . --plan ROADMAP.md   # one line per finding (tsv, or --format jsonl)
analysant --help
```

Two words the rest of this file uses: a **claim** is one statement the engine finds in a Markdown file (a list item, a bold phrase, a table cell), with an id made from its content; the **ledger** is `.analysant/ledger.jsonl`, an append-only file of events (`minted`, `revised`, `moved`, `gone`) that follows each claim through edits, so a reworded claim keeps its unit id. The command line above does not need a ledger. If you are writing a tool that writes one, start with the example `crates/analysant-core/examples/ledger_writer.rs`; it needs a clone of this repository (`cargo run -p analysant-core --example ledger_writer`), because `cargo install analysant` installs only the command line.

### Reading the output

A plan is any tracked Markdown file you name with `--plan` (or list under `[corpus] plan_files` in `.analysant/project.toml`); every line of it is searched. The other tracked Markdown files are the documents being checked. There is no special plan format.

`findings` prints header lines starting with `#`, then one tab-separated row per finding under `# columns:`. The line to read is `# lens untasked: analysed (plan lines N, claims N, absent N, set aside N, owned N, withheld N, mentioned N)`:

- `plan lines`: every line read from the plan files (headings and blank lines included), which a claim's words are looked for in. Words match exactly, with no stemming: "ships" does not match "ship", which is why a near miss shows `matched=0`. A near miss is a finding whose idea the plan does state, in other words (you see it by reading the finding next to the plan); a finding that shares no idea with any plan line is a real untasked claim. A hyphen splits a word in the key: "Roll-out" is the words `roll` and `out`. One line can give two claims: a bold phrase inside a list item is read as the list item and as a bold name, so `claims` can be larger than the number of lines and the same text can appear in two rows. `claims`: claims in the documents that were checked.
- `mentioned`: a plan line contains every word of the claim's key, so the claim is tasked. `absent`: no plan line does. `absent` counts all three groups below: the rows under `# columns:` are `absent` minus `set aside` minus `owned`.
- `set aside`: absent claims that are not directing work (a description, a status note), so they need no plan row. Each one is named on its own `# set aside: file:line id kind=...: text` line under the untasked line, with the kind that explains why. `owned`: absent, but in a note a plan row owns. The kind is what the pragmatic lens made of the claim: `description` says what something is, `report` records a dated or status fact; neither directs work.
- `withheld`: would have been findings, but the check's own control failed or could not run. **A withheld claim is not clean.**

No data rows with `withheld 0` means the check ran and found nothing. No rows with `withheld` above 0, or a line that says `not analysed`, means it did not check. In `counts`, `n/a` means that lens did not run. `revision` and `worktree` record the commit read and whether the tree had uncommitted changes.

A worked example. `ROADMAP.md` (the plan) has `- Build the exporter before the release.`, `- The intake service validates every request.` and `- Retire the old parser.`; `NOTES.md` has `- The intake service validates every request before queueing it.` and `- Wire up the retry queue for failed exports.`. After `analysant findings . --plan ROADMAP.md` the header says `claims 2, absent 2, withheld 0, mentioned 0` and there are two rows. In a row, `search` is `plan-lines=5;key=wire up retry queue failed exports;matched=0`: the key is the claim's words without filler words (such as `the`, `it`, `for`), and `matched=0` means no plan line contains all of them. `control` is `SelfFind:found`: before reporting an absence the tool checked it can find a claim in that claim's own text, so the absence is believable. `refs` is the kind of claim (`form=ListItem`). The second row is a real untasked note. The first is a near miss: the plan line says the same thing but lacks the words `before queueing`, and matching is by words, not meaning, so a paraphrase or a longer sentence is reported; a person decides.

The check needs at least two checkable claims in the documents: with one, nothing else can serve as its control, and an absence is `withheld`, not reported.

To turn on the narrow check (an unticked box naming a file or symbol the tree no longer has), put this in `.analysant/project.toml`; it needs no plan:

```toml
[untasked]
absent_artifact = true
```

Crates: `analysant`, `analysant-core`, `analysant-lexical`, `analysant-semantic`, `analysant-pragmatic`, `analysant-epistemic`,
`analysant-temporal`, `analysant-logical`, `analysant-deontic`, `analysant-discourse`, `analysant-ontological`,
`analysant-structural`, `analysant-rust`. The design is `docs/SPEC-STEP1.md`; changes are in `CHANGELOG.md`; moving between versions
is `docs/UPGRADING.md`; planned work is `ROADMAP.md`. Minimum Rust 1.88.

Licence: MIT OR Apache-2.0.

## Known limits: the contradiction lens (slice 4)

> **Retired (CireSnave, 2026-11-23).** The contradiction lens is no longer a shipped feature: Gate B rounds 3 and 4 judged 0 true findings of every row judged, so no accuracy is claimed for it. The code runs it in every run unless you switch it off (the output headers show `lens contradiction: analysed`), so ignore its findings, or switch it off: in `.analysant/project.toml` at the root of the tree you analyse (create the file, or add the table to it if it exists) write `[contradiction]` and, under it, `enabled = false`. The header then reads ``# lens contradiction: not analysed (switched off: `enabled = false` under [contradiction] in .analysant/project.toml)``, no contradiction row is written, and the untasked check is unchanged. That header is part of the `findings` output only; the ledger file never holds a `#` line. The code and the report (`docs/GATE-B-REPORT.md`) stay. The directed-but-untasked check continues only in its narrow form, `[untasked] absent_artifact = true`.

The seed sense table for the reference corpus reproduces the spike's triage; it is **seed-fit, not generalisation**:

- Four "budget" pairs (a resource budget against a byte budget) are removed only by a sense cued on "consumer contract" in the
  section path. Without that cue the lens keeps four pairs the spike's report calls noise.
- Three "lifecycle" pairs are removed only by an `md` cue (the positive sides are links to a document).
- Sixteen pairs remain, and five noise classes are not handled: a denied token absent from the positive side, bare labels,
  scoped negation, scope notes, and a copula classification (15 pairs; the 16th is the real one).

The table is not tuned further on the pairs it already reproduces. Whether it generalises is for Gate B (non-reference projects).
