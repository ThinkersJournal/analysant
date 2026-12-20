// SPDX-License-Identifier: MIT OR Apache-2.0
//! Tests added for mutants that survived (docs/MUTATION-RECORD.md, runs 1 to 4 and the 120 s rerun). Each names the
//! mutant it pins.

use std::ops::Range;
use std::sync::Mutex;

use analysant_core::{
    Block, English, LanguageKind, LanguagePack, Ledger, LexiconSet, Normalizer, PackId, RawClaim,
    Span, Token, UnitKind, normalize,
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
