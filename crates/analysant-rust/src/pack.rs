// SPDX-License-Identifier: MIT OR Apache-2.0
//! The pack: identifier tokens, the identifier-splitting normalizer, and the data files the rules read.

use analysant_core::{
    Block, LanguageKind, LanguagePack, LexiconSet, Normalizer, PackId, RawClaim, Span, Token,
    TokenClass,
};
use std::collections::HashSet;
use std::ops::Range;

const TEST_ATTRIBUTES: &str = include_str!("../data/rust/test-attributes.txt");
const TEST_CFG_PREDICATE: &str = include_str!("../data/rust/test-cfg-predicate.txt");
const CFG_ATTRIBUTE: &str = include_str!("../data/rust/cfg-attribute.txt");
const CFG_ALL: &str = include_str!("../data/rust/cfg-all.txt");
const CFG_ANY: &str = include_str!("../data/rust/cfg-any.txt");
const CFG_NOT: &str = include_str!("../data/rust/cfg-not.txt");
const TEST_PATH_SEGMENTS: &str = include_str!("../data/rust/test-path-segments.txt");
const TEST_CRATE_WORDS: &str = include_str!("../data/rust/test-crate-words.txt");
const PATH_SEPARATOR: &str = include_str!("../data/rust/path-separator.txt");
const ENTRY_POINTS: &str = include_str!("../data/rust/entry-points.txt");
const EXTERNAL_ROOTS: &str = include_str!("../data/rust/external-roots.txt");
const PATH_PREFIX_WORDS: &str = include_str!("../data/rust/path-prefix-words.txt");
const PARAMS: &str = include_str!("../data/rust/params.txt");

const REQUIRED_PARAMS: &[&str] = &["max_listed_sites"];

/// Split one identifier into lowercase words: snake_case on `_`, CamelCase on a lower-to-upper
/// boundary, SCREAMING_SNAKE on `_`. `pick_route` -> [pick, route]; `RuleRegistry` -> [rule, registry].
/// The spike's rule, reused as an idea (SPEC-STEP1 2.6).
pub fn split_ident_words(name: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut cur = String::new();
    let mut prev_lower_or_digit = false;
    for ch in name.chars() {
        if ch == '_' {
            if !cur.is_empty() {
                words.push(std::mem::take(&mut cur));
            }
            prev_lower_or_digit = false;
        } else if ch.is_uppercase() {
            if prev_lower_or_digit && !cur.is_empty() {
                words.push(std::mem::take(&mut cur));
            }
            cur.extend(ch.to_lowercase());
            prev_lower_or_digit = false;
        } else {
            cur.push(ch);
            prev_lower_or_digit = ch.is_lowercase() || ch.is_ascii_digit();
        }
    }
    if !cur.is_empty() {
        words.push(cur);
    }
    words
}

struct IdentNormalizer;

impl Normalizer for IdentNormalizer {
    fn fold_case(&self, text: &str) -> String {
        text.to_lowercase()
    }
    fn is_leading_article(&self, _norm: &str) -> bool {
        false
    }
    fn is_stopword(&self, _norm: &str) -> bool {
        false
    }
}

/// The Rust pack. Construction checks that every data file the rules read is present and every
/// required parameter is set; a missing one is an error, never a silent default.
pub struct RustPack {
    lexicons: LexiconSet,
    normalizer: IdentNormalizer,
    test_attributes: HashSet<String>,
    test_predicates: HashSet<String>,
    cfg_attribute: HashSet<String>,
    cfg_all: HashSet<String>,
    cfg_any: HashSet<String>,
    cfg_not: HashSet<String>,
    test_path_segments: HashSet<String>,
    test_crate_words: Vec<String>,
    entry_points: HashSet<String>,
}

impl Default for RustPack {
    fn default() -> Self {
        Self::new()
    }
}

impl RustPack {
    /// # Panics
    /// If a data file embedded in this crate is malformed (a build-time defect, caught by the tests).
    pub fn new() -> Self {
        let mut lexicons = LexiconSet::default();
        for (name, text) in [
            ("test-attributes", TEST_ATTRIBUTES),
            ("test-cfg-predicate", TEST_CFG_PREDICATE),
            ("cfg-attribute", CFG_ATTRIBUTE),
            ("cfg-all", CFG_ALL),
            ("cfg-any", CFG_ANY),
            ("cfg-not", CFG_NOT),
            ("test-path-segments", TEST_PATH_SEGMENTS),
            ("test-crate-words", TEST_CRATE_WORDS),
            ("entry-points", ENTRY_POINTS),
            ("path-separator", PATH_SEPARATOR),
            ("external-roots", EXTERNAL_ROOTS),
            ("path-prefix-words", PATH_PREFIX_WORDS),
        ] {
            lexicons.add_lexicon(name, text);
        }
        lexicons
            .add_params("rust params", PARAMS)
            .unwrap_or_else(|e| panic!("{e}"));
        for p in REQUIRED_PARAMS {
            assert!(
                lexicons.param(p).is_some(),
                "rust pack: parameter {p} missing"
            );
        }
        let set = |n: &str| -> HashSet<String> { lexicons.entries(n).iter().cloned().collect() };
        let pack = Self {
            test_attributes: set("test-attributes"),
            test_predicates: set("test-cfg-predicate"),
            cfg_attribute: set("cfg-attribute"),
            cfg_all: set("cfg-all"),
            cfg_any: set("cfg-any"),
            cfg_not: set("cfg-not"),
            test_path_segments: set("test-path-segments"),
            test_crate_words: lexicons.entries("test-crate-words").to_vec(),
            entry_points: set("entry-points"),
            normalizer: IdentNormalizer,
            lexicons,
        };
        for n in [
            "test-attributes",
            "test-cfg-predicate",
            "cfg-attribute",
            "cfg-all",
            "cfg-any",
            "cfg-not",
            "test-path-segments",
            "entry-points",
            "path-separator",
            "external-roots",
            "path-prefix-words",
        ] {
            assert!(
                !pack.lexicons.entries(n).is_empty(),
                "rust pack: lexicon {n} is empty"
            );
        }
        pack
    }

    /// A path (relative, `/`-separated) is test code when a segment is a test directory or file, or
    /// when its first segment (the crate directory) contains a test-support word.
    pub fn is_test_path(&self, rel_path: &str) -> bool {
        let mut segments = rel_path.split('/');
        let first = segments.next();
        if first.is_some_and(|f| self.test_path_segments.contains(f)) {
            return true;
        }
        if segments.any(|s| self.test_path_segments.contains(s)) {
            return true;
        }
        first.is_some_and(|f| self.test_crate_words.iter().any(|w| f.contains(w.as_str())))
    }

    /// The name a document's text refers to, in the form `CodeIndex::relate` takes (`name` or
    /// `Type::member`), or `None` when the text does not name an item of this tree: it is not
    /// identifier-shaped, it is a bare lowercase word with nothing that marks it as code, or its path
    /// starts in the standard library. Leading `crate`/`self`/`super` segments are dropped.
    ///
    /// Identifier-shaped is a Rust convention, so it lives here and not in the engine: segments are
    /// separated by the pack's path separator, each is letters, digits and `_` not starting with a
    /// digit, and the name is *marked* as code by a trailing call, a path of two segments or more,
    /// an `_`, or a lower-to-upper change of case (`pick_route`, `PlanStore`, `Cache::resolve`).
    pub fn code_reference(&self, text: &str) -> Option<String> {
        let sep = self.path_separator();
        let trimmed = text.trim();
        let (body, called) = match trimmed.strip_suffix("()") {
            Some(b) => (b, true),
            None => (trimmed, false),
        };
        let mut segments: Vec<&str> = body.split(sep).collect();
        let is_ident = |s: &str| {
            let mut chars = s.chars();
            chars.next().is_some_and(|c| c.is_alphabetic() || c == '_')
                && s.chars().all(|c| c.is_alphanumeric() || c == '_')
        };
        if segments.iter().any(|s| !is_ident(s)) {
            return None;
        }
        while segments.len() > 1
            && self
                .lexicons
                .entries("path-prefix-words")
                .iter()
                .any(|w| w == segments[0])
        {
            segments.remove(0);
        }
        if segments.len() > 1
            && self
                .lexicons
                .entries("external-roots")
                .iter()
                .any(|w| w == segments[0])
        {
            return None;
        }
        let last = segments.last().copied()?;
        let case_change = last
            .chars()
            .zip(last.chars().skip(1))
            .any(|(a, b)| a.is_lowercase() && b.is_uppercase());
        let marked = called || segments.len() > 1 || last.contains('_') || case_change;
        marked.then(|| segments.join(sep))
    }
    /// The separator in a qualified name (`Type` + separator + `member`).
    pub fn path_separator(&self) -> &str {
        self.lexicons
            .entries("path-separator")
            .first()
            .map_or("", String::as_str)
    }

    pub(crate) fn is_test_attribute(&self, name: &str) -> bool {
        self.test_attributes.contains(name)
    }
    pub(crate) fn is_test_predicate(&self, name: &str) -> bool {
        self.test_predicates.contains(name)
    }
    pub(crate) fn is_cfg_attribute(&self, name: &str) -> bool {
        self.cfg_attribute.contains(name)
    }
    pub(crate) fn is_cfg_all(&self, name: &str) -> bool {
        self.cfg_all.contains(name)
    }
    pub(crate) fn is_cfg_any(&self, name: &str) -> bool {
        self.cfg_any.contains(name)
    }
    pub(crate) fn is_cfg_not(&self, name: &str) -> bool {
        self.cfg_not.contains(name)
    }
    pub(crate) fn is_entry_point(&self, name: &str) -> bool {
        self.entry_points.contains(name)
    }
    pub(crate) fn max_listed_sites(&self) -> usize {
        self.lexicons.param("max_listed_sites").unwrap_or(1)
    }
}

impl LanguagePack for RustPack {
    fn id(&self) -> PackId {
        PackId {
            name: "rust",
            version: env!("CARGO_PKG_VERSION"),
        }
    }

    fn script_kind(&self) -> LanguageKind {
        LanguageKind::Formal
    }

    /// Identifier tokens: each maximal run of alphanumerics and `_`, normalized to its words joined
    /// by a space (`pick_route` -> `pick route`).
    fn tokenize(&self, span: &Span, text: &str) -> Vec<Token> {
        let _ = span;
        let mut out = Vec::new();
        let mut start: Option<usize> = None;
        let push = |range: Range<usize>, out: &mut Vec<Token>| {
            let word = &text[range.clone()];
            let class = if word.chars().all(|c| c.is_ascii_digit()) {
                TokenClass::Number
            } else {
                TokenClass::Identifier
            };
            out.push(Token {
                text: word.to_string(),
                span: range,
                norm: split_ident_words(word).join(" "),
                class,
            });
        };
        for (i, ch) in text.char_indices() {
            let in_ident = ch.is_alphanumeric() || ch == '_';
            match (in_ident, start) {
                (true, None) => start = Some(i),
                (false, Some(s)) => {
                    push(s..i, &mut out);
                    start = None;
                }
                _ => {}
            }
        }
        if let Some(s) = start {
            push(s..text.len(), &mut out);
        }
        out
    }

    /// An item is the unit, not a sentence: the whole text is one range.
    fn sentences(&self, text: &str) -> Vec<Range<usize>> {
        std::iter::once(0..text.len())
            .filter(|r| !r.is_empty())
            .collect()
    }

    fn normalizer(&self) -> &dyn Normalizer {
        &self.normalizer
    }

    fn lexicons(&self) -> &LexiconSet {
        &self.lexicons
    }

    /// A format block (Markdown) carries no Rust items; code items come from `CodeIndex::add_source`.
    fn extract(&self, _block: &Block) -> Vec<RawClaim> {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(text: &str) -> Option<String> {
        RustPack::new().code_reference(text)
    }

    fn some(s: &str) -> Option<String> {
        Some(s.to_string())
    }

    #[test]
    fn a_marked_identifier_is_a_code_reference_and_a_bare_lowercase_word_is_not() {
        assert_eq!(RustPack::new().path_separator(), "::");
        assert_eq!(r("pick_route"), some("pick_route"));
        assert_eq!(r("  pick_route  "), some("pick_route"));
        assert_eq!(r("plan()"), some("plan"));
        assert_eq!(r("plan"), None);
        assert_eq!(r("Cache::resolve"), some("Cache::resolve"));
        assert_eq!(r("PlanStore"), some("PlanStore"));
        assert_eq!(r("cacheAble"), some("cacheAble"));
        assert_eq!(r("aB"), some("aB"));
        assert_eq!(r("Cache"), None);
        assert_eq!(r("ABC"), None);
        assert_eq!(r("Ab"), None);
        assert_eq!(r("_x"), some("_x"));
        assert_eq!(r("a1_b"), some("a1_b"));
    }

    #[test]
    fn a_name_that_is_not_identifier_shaped_is_no_reference() {
        for text in ["", "1abc_d", "a-b", "a$b_c", "a::", "::x", "a::1b", "a b_c"] {
            assert_eq!(r(text), None, "{text:?}");
        }
    }

    #[test]
    fn leading_crate_self_super_are_dropped_and_standard_library_paths_are_not_ours() {
        assert_eq!(r("crate::cache::resolve"), some("cache::resolve"));
        assert_eq!(r("self::x_y"), some("x_y"));
        assert_eq!(r("super::super::Cache::get"), some("Cache::get"));
        assert_eq!(r("crate::Cache"), None);
        assert_eq!(r("crate"), None);
        assert_eq!(r("std::fs::read"), None);
        assert_eq!(r("crate::std::foo"), None);
        assert_eq!(r("core::mem::swap"), None);
        // A first segment that merely resembles a root is kept.
        assert_eq!(r("stdx::read"), some("stdx::read"));
        assert_eq!(r("alloc_all::go"), some("alloc_all::go"));
    }

    #[test]
    fn identifiers_tokenize_to_their_words_with_spans_and_classes() {
        let p = RustPack::new();
        let text = "pick_route  Foo9 42 4a";
        let span = Span {
            start: 0,
            end: text.len(),
            line_start: 1,
            line_end: 1,
        };
        let toks = p.tokenize(&span, text);
        let rows: Vec<(&str, Range<usize>, &str, bool)> = toks
            .iter()
            .map(|t| {
                (
                    t.text.as_str(),
                    t.span.clone(),
                    t.norm.as_str(),
                    t.class == TokenClass::Number,
                )
            })
            .collect();
        assert_eq!(
            rows,
            vec![
                ("pick_route", 0..10, "pick route", false),
                ("Foo9", 12..16, "foo9", false),
                ("42", 17..19, "42", true),
                ("4a", 20..22, "4a", false),
            ]
        );
        assert!(p.tokenize(&span, "").is_empty());
        assert!(p.tokenize(&span, " :: ").is_empty());
    }

    #[test]
    fn an_item_is_one_sentence_and_empty_text_has_none() {
        let p = RustPack::new();
        assert_eq!(p.sentences("abc def"), vec![0..7]);
        assert!(p.sentences("").is_empty());
    }

    #[test]
    fn the_identifier_normalizer_lowercases_and_drops_nothing() {
        let p = RustPack::new();
        let n = p.normalizer();
        assert_eq!(n.fold_case("PickRoute"), "pickroute");
        assert!(!n.is_stopword("the"));
        assert!(!n.is_leading_article("the"));
    }

    #[test]
    fn the_pack_hands_out_its_own_lexicons_and_its_name_tables_answer_by_name() {
        let p = RustPack::new();
        assert!(!p.lexicons().entries("entry-points").is_empty());
        assert!(p.is_test_attribute("test"));
        assert!(!p.is_test_attribute("main"));
        assert!(p.is_test_predicate("test"));
        assert!(!p.is_test_predicate("main"));
        assert!(p.is_cfg_attribute("cfg"));
        assert!(!p.is_cfg_attribute("test"));
        assert!(p.is_cfg_all("all"));
        assert!(!p.is_cfg_all("any"));
        assert!(p.is_cfg_any("any"));
        assert!(!p.is_cfg_any("all"));
        assert!(p.is_cfg_not("not"));
        assert!(!p.is_cfg_not("all"));
        assert!(p.is_entry_point("main"));
        assert!(!p.is_entry_point("test"));
        assert_eq!(p.max_listed_sites(), 8);
    }

    #[test]
    fn a_lone_path_prefix_or_external_root_that_is_called_is_still_that_name() {
        assert_eq!(r("self()"), some("self"));
        assert_eq!(r("crate()"), some("crate"));
        assert_eq!(r("std()"), some("std"));
    }
}
