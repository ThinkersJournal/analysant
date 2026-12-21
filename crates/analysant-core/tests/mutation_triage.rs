// SPDX-License-Identifier: MIT OR Apache-2.0
//! Tests added for mutants that survived (docs/MUTATION-RECORD.md, runs 1 to 4 and the 120 s rerun). Each names the
//! mutant it pins.

use std::ops::Range;
use std::sync::Mutex;

use analysant_core::{
    Block, BlockKind, English, LanguageKind, LanguagePack, Ledger, LexiconSet, Normalizer, PackId,
    RawClaim, Span, Token, UnitKind, normalize,
};

/// pack.rs:167 `has_lexicon` and pack.rs:176 `lexicon_names`: what was added is reported, nothing else.
#[test]
fn a_lexicon_set_reports_the_lexicons_it_holds() {
    let mut set = LexiconSet::default();
    assert!(!set.has_lexicon("verbs"));
    assert_eq!(set.lexicon_names().count(), 0);
    set.add_lexicon("verbs", "run\njump\n");
    set.add_lexicon("nouns", "cat\n");
    assert!(set.has_lexicon("verbs") && set.has_lexicon("nouns"));
    assert!(!set.has_lexicon("adverbs"));
    let names: Vec<&str> = set.lexicon_names().collect();
    assert_eq!(names, ["nouns", "verbs"], "sorted, exactly the two added");
}

/// pack.rs:128:67 `&&` to `||`: a quote that is not a pair is kept as written.
#[test]
fn a_lexicon_line_is_unquoted_only_when_quoted_at_both_ends() {
    let mut set = LexiconSet::default();
    set.add_lexicon(
        "q",
        "\"pair\"\nopen\"\n\"half\n\"\n# comment\n\n  spaced  \n",
    );
    assert_eq!(
        set.entries("q"),
        ["pair", "open\"", "\"half", "\"", "spaced"]
    );
}

/// pack.rs:146:27 `idx + 1`: the error names the 1-based line of the bad entry; pack.rs:110 Display.
#[test]
fn a_params_error_names_its_line_and_displays_it() {
    let mut set = LexiconSet::default();
    let err = set.add_params("t", "a = 1\nb = x\n").unwrap_err();
    assert_eq!(err.line, 2);
    assert_eq!(err.table, "t");
    assert_eq!(
        err.to_string(),
        "t line 2: value is not a non-negative integer"
    );
    let first = set.add_params("t", "no equals sign\n").unwrap_err();
    assert_eq!(first.line, 1);
    assert_eq!(first.to_string(), "t line 1: expected `name = value`");
    let mut ok = LexiconSet::default();
    ok.add_params("t", "# c\n\nn = 7\n").unwrap();
    assert_eq!(ok.param("n"), Some(7));
}

/// ledger.rs:113 `Ledger::events`: every mint is recorded, in order.
#[test]
fn a_ledger_returns_the_events_it_recorded() {
    let mut ledger = Ledger::default();
    assert!(ledger.events().is_empty());
    let a = ledger.mint(UnitKind::Claim, "a.md", &["S".to_string()], "One.");
    let b = ledger.mint(UnitKind::Claim, "a.md", &["S".to_string()], "Two.");
    assert_ne!(a, b);
    assert_eq!(ledger.events().len(), 2);
}

/// A pack that records the span `normalize` hands to `tokenize`, otherwise English.
struct Spy {
    inner: English,
    seen: Mutex<Option<Span>>,
}

impl LanguagePack for Spy {
    fn id(&self) -> PackId {
        self.inner.id()
    }
    fn script_kind(&self) -> LanguageKind {
        self.inner.script_kind()
    }
    fn tokenize(&self, span: &Span, text: &str) -> Vec<Token> {
        *self.seen.lock().unwrap() = Some(*span);
        self.inner.tokenize(span, text)
    }
    fn sentences(&self, text: &str) -> Vec<Range<usize>> {
        self.inner.sentences(text)
    }
    fn normalizer(&self) -> &dyn Normalizer {
        self.inner.normalizer()
    }
    fn lexicons(&self) -> &LexiconSet {
        self.inner.lexicons()
    }
    fn extract(&self, block: &Block) -> Vec<RawClaim> {
        self.inner.extract(block)
    }
}

/// pack.rs:251 and :252: the English pack ignores the span, so only a pack that reads it can tell; the contract is that
/// `normalize` passes the whole text as the span.
#[test]
fn normalize_hands_the_whole_text_to_the_pack_as_its_span() {
    let spy = Spy {
        inner: English::new(),
        seen: Mutex::new(None),
    };
    normalize(&spy, "The graph is a model");
    let span = spy.seen.lock().unwrap().expect("tokenize was called");
    assert_eq!((span.start, span.end), (0, "The graph is a model".len()));
}

// ---- markdown.rs (run 3) ----

use analysant_core::{FormatAdapter, Markdown};

fn blocks(md: &str) -> Vec<Block> {
    Markdown.blocks(md)
}

fn cells(md: &str) -> Vec<String> {
    blocks(md)
        .into_iter()
        .filter_map(|b| b.table_cell)
        .collect()
}

/// markdown.rs:35 `idx > 0`: a separator row on the first line has no header line above it.
#[test]
fn a_separator_row_on_the_first_line_is_not_a_panic() {
    assert_eq!(cells("| --- |\n| a |\n"), ["a"]);
}

/// markdown.rs:66 `start + raw.len()`: a closed fence's span runs to the end of its closing line.
#[test]
fn a_closed_code_fence_spans_from_its_opening_to_the_end_of_its_closing_line() {
    let md = "```rust\nlet x;\n```\n";
    let b = blocks(md);
    let code = b
        .iter()
        .find(|b| matches!(b.kind, BlockKind::CodeBlock { .. }))
        .unwrap();
    assert_eq!((code.span.start, code.span.end), (0, md.trim_end().len()));
    assert_eq!((code.span.line_start, code.span.line_end), (1, 3));
    assert_eq!(code.text, "let x;\n");
}

/// markdown.rs:156 `!rest.is_empty()`: `#word` is text, not a heading.
#[test]
fn a_hash_without_a_space_is_not_a_heading() {
    let b = blocks("#nospace\n\nA claim here.\n");
    assert!(b.iter().all(|b| b.section.is_empty()), "{b:?}");
    assert!(
        !b.iter()
            .any(|b| matches!(b.kind, BlockKind::Heading { .. }))
    );
}

/// markdown.rs:175 `digits > 0`: a lone `.` or `)` is not a numbered marker.
#[test]
fn a_dot_or_paren_without_a_number_is_not_a_list_item() {
    for line in [". not a list", ") not a list"] {
        let b = blocks(&format!("{line}\n"));
        assert!(b.iter().all(|b| b.list_item.is_none()), "{line:?}: {b:?}");
    }
    let b = blocks("1. is one\n2) is two\n");
    assert_eq!(b[0].list_item.as_deref(), Some("is one"));
    assert_eq!(b[1].list_item.as_deref(), Some("is two"));
}

/// markdown.rs:187 and :201: a table row needs a pipe at both ends; one pipe is not a row.
#[test]
fn a_row_needs_a_pipe_at_both_ends() {
    assert!(cells("| a b\n").is_empty(), "no closing pipe");
    assert!(cells("ab | c |\n").is_empty(), "no opening pipe");
    assert!(
        cells("|\n").is_empty(),
        "a single pipe is not a row, and not a panic"
    );
    assert_eq!(cells("| a | b |\n"), ["a"]);
}

/// markdown.rs:192 `is_table_separator`: the separator row yields no cell.
#[test]
fn the_separator_row_is_not_a_cell_and_names_the_line_above_as_the_header() {
    assert_eq!(cells("| head |\n| --- |\n| body |\n"), ["body"]);
}

/// markdown.rs:201:34 and :201:61: a line that is not pipe-delimited is not a separator, so the line above stays a row.
#[test]
fn a_line_without_both_pipes_is_not_a_separator_row() {
    assert_eq!(cells("| a |\n- | - |\n"), ["a"], "no opening pipe");
    assert_eq!(cells("| a |\n| - -\n"), ["a"], "no closing pipe");
}

/// markdown.rs:201:78 `<` to `==` in `is_table_separator` (verify4): a one-character `|` line after the first line
/// reaches the separator check from `parse` (line 35); the mutant slices `[1..0]` and panics.
#[test]
fn a_lone_pipe_after_the_first_line_is_not_a_separator_and_not_a_panic() {
    assert_eq!(cells("| a |\n|\n"), ["a"]);
}
