# Upgrading

Pre-1.0: the second number is the major. Every 0.n minor release may change `analysant-core`'s API except the items listed here.

## 0.2.x to 0.3.x
- **Ids.** Unit ids come from `analysant_core::content_id` only (unit kind, document, section path, text, occurrence, generation). Ids recorded
  by 0.1/0.2 do not match. Its output is pinned by `content_id_stability_vector`; changing it is a Breaking release. It is an identity, not an integrity check.
- **Ledger file.** `.analysant/ledger.jsonl` starts with the header line `{"type":"format","name":"analysant-ledger","version":1}`. A reader refuses a file without it
  (`UnsupportedVersion`) and `merge_text` refuses to merge different versions (`VersionMismatch`). Writes are whole-file rewrites under `.analysant/ledger.lock`.
- **Where things live.** `corpus`, `identity` and `ledger_file` are in `analysant-core` and re-exported by `analysant`; a writer needs only the core crate.
- **Judging key.** Verdict tables key findings by `project:id`.
- **Contradiction lens.** Retired; its options stay but are off by default and unsupported.

## Minimum Rust
The release after 0.3.7 and later: 1.88 (a dependency, `semanticant-core` 0.1.2, requires it). 0.3.7 and earlier: 1.85.
