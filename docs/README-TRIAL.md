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
