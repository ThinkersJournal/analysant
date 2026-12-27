// SPDX-License-Identifier: MIT OR Apache-2.0
//! `analysant-pragmatic`: every public function and type, and every rule the lens can name, with the error path.
//! Each test names a concrete input and the rule and kind it must produce; the controls say what must NOT fire.

use std::ops::Range;

use analysant_core::{
    Block, English, Form, Kind, LanguageKind, LanguagePack, Ledger, LexiconSet, Markdown,
    Normalizer, PackId, RawClaim, Span, Token, extract_document,
};
use analysant_pragmatic::{
    Classification, Config, LENS, MissingData, PragmaticLens, has_date, is_reportable,
    strip_backtick_spans,
};

/// Classify the first claim of `form` in `md`, under its heading path joined by " > ".
fn classify_with(config: Config, md: &str, form: Form) -> Option<Classification> {
    let en = English::new();
    let mut ledger = Ledger::default();
    let doc = extract_document(&Markdown, &en, &mut ledger, "a.md", md);
    let claim = doc
        .claims
        .iter()
        .find(|c| c.form == form)
        .unwrap_or_else(|| panic!("no {form:?} claim in {md:?}"));
    let section = doc.section_path(claim).join(" > ");
    PragmaticLens::new(&en, config)
        .expect("English carries the lexicons")
        .classify(claim, &section)
}

fn verdict(md: &str, form: Form) -> (Kind, String, Vec<String>) {
    let c = classify_with(Config::default(), md, form).expect("a verdict");
    assert_eq!(c.derivation.lens.0, LENS);
    (c.kind, c.derivation.rule, c.derivation.table_entries)
}

fn item(text: &str) -> (Kind, String, Vec<String>) {
    verdict(&format!("# Plan\n\n- {text}\n"), Form::ListItem)
}

fn bold(text: &str) -> (Kind, String, Vec<String>) {
    verdict(&format!("# Plan\n\n- **{text}**\n"), Form::Bold)
}

fn rule(v: (Kind, String, Vec<String>)) -> String {
    v.1
}

// ---- the constants and the config ------------------------------------------------------------

#[test]
fn the_lens_is_named_pragmatic_and_both_rule_groups_default_on() {
    assert_eq!(LENS, "pragmatic");
    let c = Config::default();
    assert!(c.fragment_rules && c.decision_outcomes);
}

// ---- construction and the missing-data error ---------------------------------------------------

const REQUIRED: [&str; 22] = [
    "status-markers",
    "outcome-markers",
    "imperatives",
    "modals",
    "descriptive-sections",
    "sentence-markers",
    "sentence-openings",
    "finite-verbs",
    "prepositions",
    "participles",
    "temporal-prepositions",
    "directive-prefixes",
    "description-openers",
    "copulas",
    "description-verbs",
    "quantifier-openers",
    "temporal-tails",
    "rule-openers",
    "not-yet-phrases",
    "gerund-suffixes",
    "adverb-suffixes",
    "leading-articles",
];

/// English with its lexicons swapped for `set`.
struct Bare {
    inner: English,
    set: LexiconSet,
}

impl LanguagePack for Bare {
    fn id(&self) -> PackId {
        self.inner.id()
    }
    fn script_kind(&self) -> LanguageKind {
        self.inner.script_kind()
    }
    fn tokenize(&self, span: &Span, text: &str) -> Vec<Token> {
        self.inner.tokenize(span, text)
    }
    fn sentences(&self, text: &str) -> Vec<Range<usize>> {
        self.inner.sentences(text)
    }
    fn normalizer(&self) -> &dyn Normalizer {
        self.inner.normalizer()
    }
    fn lexicons(&self) -> &LexiconSet {
        &self.set
    }
    fn extract(&self, block: &Block) -> Vec<RawClaim> {
        self.inner.extract(block)
    }
}

fn bare(skip_lexicon: Option<&str>, with_window: bool) -> Bare {
    let mut set = LexiconSet::default();
    for name in REQUIRED {
        if Some(name) != skip_lexicon {
            set.add_lexicon(name, "word\n");
        }
    }
    if with_window {
        set.add_params("p", "copula_window = 3\n").unwrap();
    }
    Bare {
        inner: English::new(),
        set,
    }
}

#[test]
fn a_pack_with_every_lexicon_and_the_window_builds_a_lens() {
    assert!(PragmaticLens::new(&bare(None, true), Config::default()).is_ok());
    assert!(PragmaticLens::new(&English::new(), Config::default()).is_ok());
}

#[test]
fn a_pack_with_nothing_reports_every_missing_lexicon_and_the_window() {
    let empty = Bare {
        inner: English::new(),
        set: LexiconSet::default(),
    };
    let err = PragmaticLens::new(&empty, Config::default()).err().unwrap();
    assert_eq!(err.0.len(), 23, "22 lexicons and the window: {:?}", err.0);
    assert_eq!(err.0[0], "status-markers");
    assert_eq!(err.0[22], "param copula_window");
}

#[test]
fn one_missing_lexicon_is_the_only_one_named() {
    let err = PragmaticLens::new(&bare(Some("copulas"), true), Config::default())
        .err()
        .unwrap();
    assert_eq!(err, MissingData(vec!["copulas".to_string()]));
}

#[test]
fn a_missing_window_is_named_as_a_param() {
    let err = PragmaticLens::new(&bare(None, false), Config::default())
        .err()
        .unwrap();
    assert_eq!(err, MissingData(vec!["param copula_window".to_string()]));
}

#[test]
fn the_missing_data_error_displays_the_names() {
    let e = MissingData(vec!["modals".into(), "copulas".into()]);
    assert_eq!(
        e.to_string(),
        "pack lacks data the pragmatic lens reads: modals, copulas"
    );
    let boxed: Box<dyn std::error::Error> = Box::new(e);
    assert!(boxed.to_string().contains("modals"));
}

// ---- list items: status first ------------------------------------------------------------------

#[test]
fn a_status_marker_makes_a_list_item_a_report() {
    let (kind, rule, entries) = item("As-built: the parser was retired");
    assert_eq!((kind, rule.as_str()), (Kind::Report, "status marker"));
    assert_eq!(entries.len(), 1);
}

#[test]
fn a_decision_outcome_is_a_report_and_the_switch_turns_it_off() {
    let md = "# Plan\n\n- The proposal was rejected last week\n";
    let on = classify_with(Config::default(), md, Form::ListItem).unwrap();
    assert_eq!(
        (on.kind, on.derivation.rule.as_str()),
        (Kind::Report, "decision outcome")
    );
    let off = classify_with(
        Config {
            decision_outcomes: false,
            ..Config::default()
        },
        md,
        Form::ListItem,
    )
    .unwrap();
    assert_ne!(off.derivation.rule, "decision outcome");
    assert_eq!(off.kind, Kind::Directive);
}

#[test]
fn an_outcome_word_inside_code_or_a_hyphenated_compound_is_not_a_decision() {
    assert_ne!(
        rule(item("The `rejected` flag stays a code token")),
        "decision outcome"
    );
    assert_ne!(
        rule(item("Keep the hard-rejected inputs")),
        "decision outcome"
    );
    assert_eq!(
        rule(item("Revisit what was declined, soon")),
        "decision outcome"
    );
}

#[test]
fn a_date_makes_a_list_item_a_report() {
    let (kind, rule, _) = item("Shipped on 2026-07-29 to everyone");
    assert_eq!((kind, rule.as_str()), (Kind::Report, "dated (YYYY-MM-DD)"));
}

#[test]
fn a_status_phrase_matches_whole_words_only() {
    // "gone" is a status marker; "undergone" must not hit it.
    assert_ne!(rule(item("Review the undergone changes")), "status marker");
    assert_eq!(rule(item("The cache is gone now")), "status marker");
}

// ---- list items: directives --------------------------------------------------------------------

#[test]
fn a_directive_prefix_a_modal_and_a_leading_imperative_each_direct() {
    let (k, r, e) = item("TODO wire it up");
    assert_eq!(
        (k, r.as_str(), e),
        (
            Kind::Directive,
            "directive prefix",
            vec!["todo".to_string()]
        )
    );
    let (k, r, e) = item("The store must flush on exit");
    assert_eq!(
        (k, r.as_str(), e),
        (Kind::Directive, "modal", vec!["must".to_string()])
    );
    let (k, r, e) = item("Add a retry loop");
    assert_eq!(
        (k, r.as_str(), e),
        (
            Kind::Directive,
            "leading imperative",
            vec!["add".to_string()]
        )
    );
}

#[test]
fn a_modal_matches_whole_words_only() {
    // "shall" must not hit "shallow".
    assert_ne!(rule(item("The shallow copy is cheap")), "modal");
}

#[test]
fn a_leading_bold_or_code_span_is_skipped_before_the_imperative() {
    assert_eq!(rule(item("**now** add the table")), "leading imperative");
    assert_eq!(rule(item("`store` add the table")), "leading imperative");
}

// ---- list items: descriptions ------------------------------------------------------------------

#[test]
fn a_descriptive_section_makes_its_items_descriptions() {
    let (k, r, _) = verdict(
        "# Plan\n\n## See also\n\n- Something plain\n",
        Form::ListItem,
    );
    assert_eq!((k, r.as_str()), (Kind::Description, "descriptive section"));
}

#[test]
fn a_link_led_item_is_a_cross_reference() {
    let (k, r, _) = item("[the spec](spec.md) covers it");
    assert_eq!(
        (k, r.as_str()),
        (Kind::Description, "link-led cross-reference")
    );
}

#[test]
fn a_rule_opener_states_a_rule() {
    let (k, r, _) = item("Rule that ids are stable");
    assert_eq!((k, r.as_str()), (Kind::Description, "states a rule"));
}

#[test]
fn a_definition_head_describes() {
    for text in [
        "**core**: the claim model",
        "**Side-table metadata.** Information about tables",
        "**Shared** (weights and caches): reused",
        "Name: a gloss",
    ] {
        assert_eq!(rule(item(text)), "definition head", "{text}");
    }
    assert_ne!(
        rule(item("**core** (see the spec) holds it")),
        "definition head"
    );
}

#[test]
fn an_article_then_a_copula_within_the_window_is_a_description() {
    assert_eq!(rule(item("The store is a map of ids")), "copula opening");
    // No article opener, so no copula opening; a bare item is a directive.
    let (k, r, _) = item("Graph is a map");
    assert_eq!(
        (k, r.as_str()),
        (
            Kind::Directive,
            "default: a bare list item is presumed directed"
        )
    );
    // The copula must fall within the window (8 words).
    assert_ne!(
        rule(item("The one two three four five six seven eight is late")),
        "copula opening"
    );
}

#[test]
fn an_article_a_subject_and_a_plain_verb_state_a_fact() {
    assert_eq!(
        rule(item("The scheduler stores jobs in memory.")),
        "states a fact"
    );
    assert_eq!(rule(item("Each worker reads its queue")), "states a fact");
    // A modal or an imperative still makes a directive: those rules run first.
    assert_eq!(rule(item("The scheduler must store jobs")), "modal");
    // No article opener: a bare item stays directed.
    let (k, _, _) = item("Scheduler stores jobs in memory");
    assert_eq!(k, Kind::Directive);
    // The verb right after the opener is not a subject-then-verb.
    let (k, _, _) = item("The stores jobs");
    assert_eq!(k, Kind::Directive);
    // The verb must fall within the window (8 words).
    let (k, _, _) = item("The one two three four five six seven stores jobs");
    assert_eq!(k, Kind::Directive);
}

#[test]
fn a_bare_list_item_defaults_to_a_directive() {
    let (k, r, e) = item("Metrics dashboards");
    assert_eq!(
        (k, r.as_str()),
        (
            Kind::Directive,
            "default: a bare list item is presumed directed"
        )
    );
    assert!(e.is_empty());
}

// ---- names -------------------------------------------------------------------------------------

#[test]
fn a_short_phrase_defaults_to_a_name() {
    let (k, r, _) = bold("Graph store");
    assert_eq!(
        (k, r.as_str()),
        (Kind::Name, "default: a short phrase is a name")
    );
}

#[test]
fn a_table_cell_is_classified_like_a_bold_name() {
    let (k, r, _) = verdict(
        "# Plan\n\n| Name | What |\n| --- | --- |\n| Graph store | x |\n",
        Form::TableCell,
    );
    assert_eq!(
        (k, r.as_str()),
        (Kind::Name, "default: a short phrase is a name")
    );
}

#[test]
fn a_status_marker_or_date_makes_a_name_a_report() {
    assert_eq!(bold("retired parser").0, Kind::Report);
    assert_eq!(rule(bold("Parser 2026-07-29")), "dated (YYYY-MM-DD)");
}

#[test]
fn a_sentence_or_a_rule_is_not_a_name() {
    let (k, r, e) = bold("the parser is fast");
    assert_eq!(
        (k, r.as_str(), e),
        (Kind::Description, "finite verb", vec!["is".to_string()])
    );
    let (k, r, _) = bold("Before parsing");
    assert_eq!(
        (k, r.as_str()),
        (Kind::Description, "clause or rule opening")
    );
    assert_eq!(rule(bold("core: the model")), "definition head");
}

#[test]
fn a_descriptive_section_makes_a_name_a_description() {
    let (k, r, _) = verdict("# Plan\n\n## See also\n\n- **Graph store**\n", Form::Bold);
    assert_eq!((k, r.as_str()), (Kind::Description, "descriptive section"));
}

#[test]
fn each_fragment_rule_fires_and_the_switch_turns_them_all_off() {
    let cases = [
        ("v2 format", "fragment: version opening"),
        ("a -> b", "fragment: arrow"),
        ("Only parsers", "fragment: quantifier opening"),
        ("Quickly", "fragment: quantifier opening"),
        ("Loading graphs", "fragment: verb opening"),
        ("Loaded graphs", "fragment: verb opening"),
        ("Add the table", "fragment: verb opening"),
        ("Parser not yet wired", "fragment: not yet"),
        ("per tier in memory", "fragment: per-fragment"),
        ("Graph cached", "fragment: predicative participle"),
        ("Graph at startup", "fragment: temporal tail"),
        ("Nodes before edges.", "fragment: sentence period"),
    ];
    for (text, want) in cases {
        let (k, r, _) = bold(text);
        assert_eq!((k, r.as_str()), (Kind::Description, want), "{text}");
        let md = format!("# Plan\n\n- **{text}**\n");
        let off = classify_with(
            Config {
                fragment_rules: false,
                ..Config::default()
            },
            &md,
            Form::Bold,
        )
        .unwrap();
        assert_eq!(off.kind, Kind::Name, "fragment rules off: {text}");
    }
}

#[test]
fn a_verb_word_used_as_a_noun_stays_a_name() {
    for text in [
        "Cache management",
        "per-tier free memory",
        "Graph cached nodes",
        "v-model",
        "Add-loaded registry",
    ] {
        let (k, r, _) = bold(text);
        assert_eq!(k, Kind::Name, "{text}: {r}");
    }
}

#[test]
fn a_parenthetical_is_a_gloss_not_grammar() {
    // The same phrase with and without a trailing gloss classifies alike.
    assert_eq!(bold("Graph store (is cached at startup)").0, Kind::Name);
}

#[test]
fn a_code_identifier_names_and_other_forms_are_not_classified() {
    let (k, r, _) = verdict("# Plan\n\n- Use `fn_name` here\n", Form::CodeSpan);
    assert_eq!((k, r.as_str()), (Kind::Name, "code identifier"));
    // Any form the lens has no rules for gets no verdict: it never guesses.
    let en = English::new();
    let mut ledger = Ledger::default();
    let doc = extract_document(
        &Markdown,
        &en,
        &mut ledger,
        "a.md",
        "# Plan\n\n- Add a retry loop\n",
    );
    let lens = PragmaticLens::new(&en, Config::default()).unwrap();
    let mut claim = doc
        .claims
        .iter()
        .find(|c| c.form == Form::ListItem)
        .unwrap()
        .clone();
    assert!(lens.classify(&claim, "Plan").is_some());
    for form in [
        Form::Sentence,
        Form::TableRow,
        Form::Heading,
        Form::Question,
        Form::Other("x".into()),
    ] {
        claim.form = form.clone();
        assert_eq!(lens.classify(&claim, "Plan"), None, "{form:?}");
    }
}

// ---- the free functions ------------------------------------------------------------------------

#[test]
fn only_directives_and_names_and_code_are_reportable() {
    assert!(is_reportable(&Form::ListItem, Kind::Directive));
    assert!(!is_reportable(&Form::ListItem, Kind::Description));
    assert!(!is_reportable(&Form::ListItem, Kind::Report));
    assert!(is_reportable(&Form::TableCell, Kind::Name));
    assert!(is_reportable(&Form::Bold, Kind::Name));
    assert!(!is_reportable(&Form::Bold, Kind::Description));
    assert!(!is_reportable(&Form::TableCell, Kind::Directive));
    assert!(is_reportable(&Form::CodeSpan, Kind::Name));
    assert!(is_reportable(&Form::CodeSpan, Kind::Report));
    assert!(!is_reportable(&Form::Sentence, Kind::Directive));
    assert!(!is_reportable(&Form::Heading, Kind::Name));
}

#[test]
fn backtick_spans_are_removed_in_pairs() {
    assert_eq!(strip_backtick_spans("a `b` c"), "a  c");
    assert_eq!(strip_backtick_spans("`a` and `b`"), " and ");
    assert_eq!(strip_backtick_spans("plain"), "plain");
    assert_eq!(
        strip_backtick_spans("a `b c"),
        "a `b c",
        "an unmatched backtick leaves the rest"
    );
    assert_eq!(strip_backtick_spans("x `y` z `w"), "x  z `w");
    assert_eq!(strip_backtick_spans(""), "");
}

#[test]
fn a_date_is_four_two_two_digits_with_dashes() {
    assert!(has_date("on 2026-07-29"));
    assert!(has_date("2026-07-29"));
    assert!(has_date("x2026-07-29y"));
    assert!(!has_date("2026-7-29"));
    assert!(!has_date("2026-07-2"));
    assert!(!has_date("20260729"));
    assert!(!has_date("2026/07/29"));
    assert!(!has_date("abcd-ef-gh"));
    assert!(!has_date(""));
}

/// "Add-on registry" is a noun phrase: a preposition after the hyphen makes a compound noun, not a clause. (Fixed
/// 2026-12-21; the Gate A rows are unchanged by it: `gate_v6_v7` and `gate_v8` pass line for line.)
#[test]
fn a_hyphenated_noun_phrase_add_on_registry_is_a_name() {
    for text in [
        "Add-on registry",
        "Log-in screen",
        "Pre-install check",
        "Re-run",
    ] {
        let (k, r, _) = bold(text);
        assert_eq!(
            (k, r.as_str()),
            (Kind::Name, "default: a short phrase is a name"),
            "{text}"
        );
    }
}

/// The other side of the preposition rule: a hyphenated phrasal imperative with an article-led object stays a verb
/// phrase. Known limit (the rule's doc): a bare object ("Log-in user") reads as a name.
#[test]
fn a_hyphenated_phrasal_imperative_with_an_object_is_still_a_verb_phrase() {
    for text in [
        "Sign-off the release",
        "Add-on the new registry",
        "Load-in the new data",
        "Log-in the user",
        "Write-over the old file",
        "Move-over the cache",
        "Roll-out the new schema",
        "Back-up the files",
        "Hand-over the keys",
    ] {
        let (k, r, _) = bold(text);
        assert_eq!(
            (k, r.as_str()),
            (Kind::Description, "fragment: verb opening"),
            "{text}"
        );
    }
}

/// The other readers of the prepositions list: `up`, `out` and `off` count as prepositions there too, since they
/// joined the list. Per-fragment: "per tier out of memory" has a second preposition. Predicative participle: a
/// participle followed by one ("Graph cached out").
#[test]
fn up_out_and_off_count_as_prepositions_in_the_per_and_participle_rules() {
    for (text, rule) in [
        ("per tier out memory", "fragment: per-fragment"),
        ("per tier off memory", "fragment: per-fragment"),
        ("Graph cached up", "fragment: predicative participle"),
        (
            "Graph cached out memory",
            "fragment: predicative participle",
        ),
        (
            "Graph cached off memory",
            "fragment: predicative participle",
        ),
    ] {
        let (k, r, _) = bold(text);
        assert_eq!((k, r.as_str()), (Kind::Description, rule), "{text}");
    }
}

/// Unchanged: a hyphenated imperative whose second part is neither a preposition nor a participle still reads as a
/// verb phrase.
#[test]
fn a_hyphenated_imperative_without_a_particle_is_still_a_verb_phrase() {
    let (k, r, _) = bold("Build-test cycle");
    assert_eq!(
        (k, r.as_str()),
        (Kind::Description, "fragment: verb opening")
    );
}
