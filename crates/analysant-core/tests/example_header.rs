// SPDX-License-Identifier: MIT OR Apache-2.0
//! The `ledger_writer` example's header quotes the file's format line; it must be the line the file really starts with.

#[test]
fn the_example_header_quotes_the_real_format_line() {
    let source = include_str!("../examples/ledger_writer.rs");
    let canonical = include_str!("fixtures/ledger-conformance/canonical.jsonl");
    let first = canonical.lines().next().expect("a first line");
    assert!(first.starts_with("{\"type\":\"format\""), "{first}");
    assert!(
        source.contains(&format!("`{first}`")),
        "the example header does not quote {first}"
    );
}
