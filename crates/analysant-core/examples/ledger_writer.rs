// SPDX-License-Identifier: MIT OR Apache-2.0
//! A reference ledger writer: what a writing tool (EditAnt, SPEC-STEP1 1.9 "Ledger writer: EditAnt")
//! does with this crate. It is for the author of a tool that writes the ledger; it is not the plan check (for
//! that, see "Install and try it" in the README).
//!
//! A *claim* is one statement the engine finds in a Markdown file. The *ledger* is `.analysant/ledger.jsonl`,
//! an append-only file of events (`minted`, `revised`, `moved`, `gone`) that follows each claim through edits so a
//! reworded claim keeps its `unit`. A `revision` is the version of the claim's text: 1 when minted, 2 after the first
//! rewording; a move or a removal carries the revision of the text it applies to (this example passes `2` by hand).
//!
//! The first line of the file is a `format` line, `{"type":"format","name":"analysant-ledger","version":1}`. Every line of the file, the format line included, ends in a newline, and no line is a `#` comment. On every other line, `unit` is the claim's
//! identity, kept through rewording; `id` names that one event (a hash of its content), so each line has its own;
//! `text_hash` is 16 hex digits of FNV-1a over the text. All three are made from content, with no counter or salt,
//! so the same content gives the same values on every run; they are not cryptographic.
//! The exact derivations are in `docs/LEDGER-WRITER-CONFORMANCE.md`: item 5 for `unit`; item 6 for `id` and `text_hash`
//! (FNV-1a 64, which parts, in which byte order).
//! The output goes to stdout; a real tool writes the same lines to `.analysant/ledger.jsonl`.
//!
//! Run (from a clone of this repository; `cargo install analysant` does not install examples):
//! - `cargo run -p analysant-core --example ledger_writer`: one claim minted, reworded, moved and removed, plus
//!   a second that stays, built by hand from the event constructors. The output is byte-for-byte
//!   `tests/fixtures/ledger-conformance/canonical.jsonl`; the test `ledger_conformance` holds it there.
//! - `... --example ledger_writer rewrite`: the path a real tool takes (`cycle` below: extract, `reidentify`,
//!   append the events it proposes). Fixture: `rewrite.jsonl` in the same folder.
//! - `... --example ledger_writer escaping`: how text with special characters is written. Fixture: `escaping.jsonl`.

use analysant_core::identity::{IdentityParams, observations, reidentify};
use analysant_core::ledger_file::{Event, UnitKindName, build, render, state};
use analysant_core::{English, Ledger, Markdown, extract_document};
use analysant_core::{UnitKind, content_id};

fn main() {
    // `ledger_writer` prints the canonical file; `ledger_writer escaping` prints the escaping file;
    // `ledger_writer rewrite` prints the delete-then-rewrite file.
    match std::env::args().nth(1).as_deref() {
        Some("escaping") => print!("{}", escaping()),
        Some("rewrite") => print!("{}", rewrite()),
        _ => print!("{}", canonical()),
    }
}

/// One writer cycle for one document, the way a writing tool does it: extract with a throwaway
/// `Ledger::default()` (only the texts and section paths of the claims are used, never
/// `claim.unit.id`), align that to the file's state with `reidentify`, and append the events it
/// proposes. `reidentify` mints a new unit's id with the right `generation` from the file's state, so
/// a sentence deleted and written again gets a new id and an id is never reused.
fn cycle(events: &mut Vec<Event>, document: &str, markdown: &str) {
    let pack = English::new();
    let doc = extract_document(&Markdown, &pack, &mut Ledger::default(), document, markdown);
    let observed = observations(&pack, &doc);
    let prior = state(events).expect("the file reads");
    let params = IdentityParams {
        edit_similarity_permille: 600,
    };
    let proposal = reidentify(&pack, document, &prior, &observed, params);
    events.extend(proposal.events);
}

/// The rewrite file: a claim is written, deleted (`gone`), then written again (a new id, generation 1).
pub fn rewrite() -> String {
    let mut events = Vec::new();
    cycle(
        &mut events,
        "a.md",
        "# Plan\n\n- The intake service validates every request.\n- The queue drains in arrival order.\n",
    );
    cycle(
        &mut events,
        "a.md",
        "# Plan\n\n- The queue drains in arrival order.\n",
    );
    cycle(
        &mut events,
        "a.md",
        "# Plan\n\n- The intake service validates every request.\n- The queue drains in arrival order.\n",
    );
    render(&events)
}

/// The escaping file: one claim whose text and path carry every character JSON writes specially,
/// and non-ASCII. The writer emits what `serde_json` emits: `"` and backslash escaped; backspace,
/// form feed, newline, carriage return and tab as `\b \f \n \r \t`; any other control character
/// below U+0020 as `\u00xx` (lower-case hex); U+007F, `/`, U+2028 and every non-ASCII character raw,
/// in UTF-8 (never `\u` escapes for them, no surrogate pairs). A reader accepts any valid JSON
/// escaping; a file a writer produces is byte-identical to the golden file for this content.
pub fn escaping() -> String {
    let path = vec![
        "Caf\u{e9} \u{65e5}\u{672c}".to_string(),
        "a/b \"q\" \\".to_string(),
    ];
    let text = "Tab\there, \"quote\", back\\slash, 1/2, nl\nx, \u{1f}unit-sep, \u{7f}del, \u{2028}ls, emoji \u{1f600}.";
    let u = content_id(UnitKind::Claim, "d/\u{e9}.md", &path, text, 0, 0);
    render(&[build::minted(
        u,
        UnitKindName::Claim,
        "d/\u{e9}.md",
        &path,
        text,
    )])
}

/// The canonical file: one claim minted, reworded, moved and then removed, plus a second claim that
/// stays. A writer appends events in this shape and never edits or deletes an earlier one.
pub fn canonical() -> String {
    let path = |p: &[&str]| p.iter().map(|s| (*s).to_string()).collect::<Vec<_>>();
    let a = content_id(
        UnitKind::Claim,
        "a.md",
        &path(&["Top", "Sub"]),
        "The cache is cold.",
        0,
        0,
    );
    let b = content_id(
        UnitKind::Claim,
        "a.md",
        &path(&["Top"]),
        "The queue is empty.",
        0,
        0,
    );
    let events = vec![
        build::minted(
            a,
            UnitKindName::Claim,
            "a.md",
            &path(&["Top", "Sub"]),
            "The cache is cold.",
        ),
        build::revised(a, "a.md", 2, "The cache is warm."),
        build::moved(a, "a.md", 2, &path(&["Top", "Other"])),
        build::gone(a, "a.md", 2),
        build::minted(
            b,
            UnitKindName::Claim,
            "a.md",
            &path(&["Top"]),
            "The queue is empty.",
        ),
    ];
    render(&events)
}
