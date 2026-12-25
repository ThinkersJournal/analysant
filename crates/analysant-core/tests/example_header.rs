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

/// The header says every line ends in a newline and none is a `#` comment; the README says the findings header is not
/// in the ledger. Both are what `render` does.
#[test]
fn every_ledger_line_ends_in_a_newline_and_none_is_a_comment() {
    use analysant_core::ledger_file::{UnitKindName, build, render};
    use analysant_core::{UnitKind, content_id};

    let path = vec!["Top".to_string()];
    let id = content_id(UnitKind::Claim, "a.md", &path, "The queue is empty.", 0, 0);
    let events = [build::minted(
        id,
        UnitKindName::Claim,
        "a.md",
        &path,
        "The queue is empty.",
    )];
    let first = include_str!("fixtures/ledger-conformance/canonical.jsonl")
        .lines()
        .next()
        .expect("a first line")
        .to_string();
    assert_eq!(
        render(&[]),
        format!("{first}\n"),
        "the format line ends in a newline"
    );
    let text = render(&events);
    assert!(text.ends_with('\n'));
    assert_eq!(text.matches('\n').count(), text.lines().count());
    assert!(text.lines().all(|l| l.starts_with('{')), "{text}");
    assert!(
        include_str!("../examples/ledger_writer.rs")
            .contains("ends in a newline, and no line is a `#` comment")
    );
    assert!(
        std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../README.md")
        )
        .unwrap()
        .contains("the ledger file never holds a `#` line")
    );
}
