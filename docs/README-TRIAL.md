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

Discrepancy found: the README says the contradiction lens is retired and should not be enabled, but a run with no config reports
`lens contradiction: analysed (pairs 0, suppressed 0)`, so the no-config baseline still runs it. Not changed here (behaviour, not wording); for the PM or pm-ants.
Fixed: the README status line said 0.3.x; now 0.4.x.
