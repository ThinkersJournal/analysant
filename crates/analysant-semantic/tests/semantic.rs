// SPDX-License-Identifier: MIT OR Apache-2.0
//! `analysant-semantic`: every public type and function, and every way a concept table is refused. The unit tests in
//! the crate cover the main paths; these cover the parsing details, the status values, the layers and the failures.

use analysant_core::{English, NormalForm, normalize};
use analysant_semantic::{
    ConceptId, ConceptStore, Context, LayerSource, Resolution, SenseId, Status, TermRelation,
};

fn layer(name: &str, text: &str) -> LayerSource {
    LayerSource {
        name: name.into(),
        text: text.into(),
    }
}

fn load<'a>(en: &'a English, text: &str) -> ConceptStore<'a> {
    ConceptStore::load(en, &[layer("t", text)]).expect("a valid table")
}

fn refused(text: &str) -> (usize, String, String) {
    let en = English::new();
    let e = ConceptStore::load(&en, &[layer("t", text)])
        .err()
        .expect("refused");
    (e.line, e.table, e.reason)
}

fn nf(en: &English, s: &str) -> NormalForm {
    normalize(en, s)
}

// ---- parsing: what a concept holds -------------------------------------------------------------

#[test]
fn a_concept_holds_what_its_lines_say() {
    let en = English::new();
    let s = load(
        &en,
        "# comment\n\nconcept Multi Path DAG\ncanonical: dag\nforms: multi-path graph | path graph\n\
         status: retired\nevidence: spike.md:12\nevidence: second.md:3\n\
         sense one | the first | cues: alpha, beta | excludes: gamma\n\
         test same: a | b\ntest not-same: c | d | e\n",
    );
    let c = &s.concepts()[0];
    assert_eq!(c.id, ConceptId("Multi Path DAG".into()));
    assert_eq!(c.layer, "t");
    assert_eq!(
        c.canonical,
        ["dag"],
        "an explicit canonical replaces the id's words"
    );
    assert_eq!(
        c.forms,
        vec![
            vec!["multi".to_string(), "path".into(), "graph".into()],
            vec!["path".into(), "graph".into()]
        ]
    );
    assert_eq!(c.status, Status::Retired);
    assert_eq!(c.evidence, ["spike.md:12", "second.md:3"]);
    assert_eq!(c.senses.len(), 1);
    let sense = &c.senses[0];
    assert_eq!(sense.id, SenseId("one".into()));
    assert_eq!(sense.gloss, "the first");
    assert_eq!(
        sense.cues,
        vec![vec!["alpha".to_string()], vec!["beta".to_string()]]
    );
    assert_eq!(sense.excludes, vec![vec!["gamma".to_string()]]);
    assert_eq!(c.tests.len(), 2);
    assert!(c.tests[0].same && c.tests[0].phrases == ["a", "b"]);
    assert!(!c.tests[1].same && c.tests[1].phrases == ["c", "d", "e"]);
}

#[test]
fn the_default_canonical_is_the_id_folded_and_the_default_status_is_active() {
    let en = English::new();
    let s = load(&en, "concept Graph Store\n");
    let c = &s.concepts()[0];
    assert_eq!(c.canonical, ["graph", "store"]);
    assert_eq!(c.status, Status::Active);
    assert!(
        c.forms.is_empty() && c.senses.is_empty() && c.evidence.is_empty() && c.tests.is_empty()
    );
}

#[test]
fn the_three_statuses_parse() {
    let en = English::new();
    for (word, want) in [
        ("active", Status::Active),
        ("proposed", Status::Proposed),
        ("retired", Status::Retired),
    ] {
        let s = load(&en, &format!("concept a\nstatus: {word}\n"));
        assert_eq!(s.concepts()[0].status, want);
    }
}

// ---- parsing: every refusal names its line ------------------------------------------------------

#[test]
fn every_malformed_line_is_refused_with_its_line_and_table() {
    let cases: [(&str, usize, &str); 9] = [
        // A bare `concept` line is trimmed to "concept": not a concept line (it has no id), so it is a stray line.
        ("concept \n", 1, "a line before any `concept <id>`"),
        ("forms: a\n", 1, "a line before any `concept <id>`"),
        (
            "concept a\nconcept a\n",
            2,
            "duplicate concept id in one layer",
        ),
        ("concept a\ncanonical:   \n", 2, "empty canonical"),
        (
            "concept a\nstatus: maybe\n",
            2,
            "status is active, proposed or retired",
        ),
        (
            "concept a\nsense | gloss | cues: x\n",
            2,
            "a sense is `sense <id> | <gloss> | cues: ...`",
        ),
        (
            "concept a\nsense s |  | cues: x\n",
            2,
            "a sense is `sense <id> | <gloss> | cues: ...`",
        ),
        (
            "concept a\nsense s | g | colour: x\n",
            2,
            "a sense field is `cues:` or `excludes:`",
        ),
        (
            "concept a\nsense s | g\n",
            2,
            "a sense needs at least one cue",
        ),
    ];
    for (text, line, reason) in cases {
        let (l, table, r) = refused(text);
        assert_eq!(
            (l, table.as_str(), r.as_str()),
            (line, "t", reason),
            "{text:?}"
        );
    }
    assert_eq!(refused("concept a\nwhat is this\n").2, "unknown line");
}

#[test]
fn a_line_number_counts_blank_and_comment_lines() {
    assert_eq!(refused("# c\n\n\nconcept a\nbogus\n").0, 5);
}

// ---- layers --------------------------------------------------------------------------------------

#[test]
fn layers_load_lowest_first_and_a_later_concept_replaces_an_earlier_one_whole() {
    let en = English::new();
    let s = ConceptStore::load(
        &en,
        &[
            layer(
                "language",
                "concept alpha\nforms: x\nstatus: active\nconcept beta\n",
            ),
            layer("project", "concept alpha\nforms: y\n"),
        ],
    )
    .unwrap();
    assert_eq!(s.concepts().len(), 2);
    let alpha = s.concepts().iter().find(|c| c.id.0 == "alpha").unwrap();
    assert_eq!(alpha.layer, "project");
    assert_eq!(
        alpha.forms,
        vec![vec!["y".to_string()]],
        "replaced, not merged"
    );
    let beta = s.concepts().iter().find(|c| c.id.0 == "beta").unwrap();
    assert_eq!(beta.layer, "language");
    // The same id twice in one layer is an error, but across layers it is a replacement; and an empty store is fine.
    assert!(ConceptStore::load(&en, &[]).unwrap().concepts().is_empty());
}

#[test]
fn a_failing_layer_names_that_layer() {
    let en = English::new();
    let e = ConceptStore::load(&en, &[layer("ok", "concept a\n"), layer("bad", "oops\n")])
        .err()
        .unwrap();
    assert_eq!((e.table.as_str(), e.line), ("bad", 1));
}

// ---- resolve -------------------------------------------------------------------------------------

#[test]
fn a_term_resolves_by_its_canonical_a_form_or_its_key_and_a_plain_concept_has_no_sense() {
    let en = English::new();
    let s = load(&en, "concept multi path dag\nforms: multi-path graph\n");
    let ctx = Context::default();
    for term in ["multi path dag", "the multi path dag", "multi-path graph"] {
        match s.resolve(&nf(&en, term), &ctx) {
            Resolution::Concept {
                concept,
                sense,
                layer,
            } => {
                assert_eq!(concept.0, "multi path dag", "{term}");
                assert_eq!((sense, layer.as_str()), (None, "t"));
            }
            other => panic!("{term}: {other:?}"),
        }
    }
    assert_eq!(s.resolve(&nf(&en, "path dag"), &ctx), Resolution::Unknown);
}

#[test]
fn a_term_resolves_by_its_tokens_alone_or_by_its_key_alone() {
    // semantic lib.rs:199 `||` to `&&`: the two arms are independent, so a form that matches by only one still resolves.
    let en = English::new();
    let s = load(&en, "concept dag\n");
    let ctx = Context::default();
    let named = |t: &NormalForm| matches!(s.resolve(t, &ctx), Resolution::Concept { .. });
    let mut by_tokens = nf(&en, "dag");
    by_tokens.key = "something else".into();
    assert!(
        named(&by_tokens),
        "the tokens name the concept, the key does not"
    );
    let mut by_key = nf(&en, "dag");
    by_key.tokens.clear();
    assert!(
        named(&by_key),
        "the key names the concept, the tokens do not"
    );
    let mut neither = nf(&en, "dag");
    neither.key = "something else".into();
    neither.tokens.clear();
    assert!(!named(&neither));
}

/// A pack that wraps English and records the span every `tokenize` call is given.
struct Spy<'a>(&'a English, std::sync::Mutex<Vec<(usize, usize)>>);

impl analysant_core::LanguagePack for Spy<'_> {
    fn id(&self) -> analysant_core::PackId {
        self.0.id()
    }
    fn script_kind(&self) -> analysant_core::LanguageKind {
        self.0.script_kind()
    }
    fn tokenize(&self, s: &analysant_core::Span, t: &str) -> Vec<analysant_core::Token> {
        self.1.lock().expect("lock").push((s.start, s.end));
        self.0.tokenize(s, t)
    }
    fn sentences(&self, t: &str) -> Vec<std::ops::Range<usize>> {
        self.0.sentences(t)
    }
    fn normalizer(&self) -> &dyn analysant_core::Normalizer {
        self.0.normalizer()
    }
    fn lexicons(&self) -> &analysant_core::LexiconSet {
        self.0.lexicons()
    }
    fn extract(&self, b: &analysant_core::Block) -> Vec<analysant_core::RawClaim> {
        self.0.extract(b)
    }
}

#[test]
fn a_context_hands_the_pack_the_whole_text_as_its_span() {
    // semantic lib.rs:149 (`end` deleted, missed). The `start` mutant (:148) is equivalent: `Span::default().start`
    // is 0 (reasoned, not proven).
    let en = English::new();
    let spy = Spy(&en, Default::default());
    let _ = Context::from_text(&spy, "multi path DAG");
    assert_eq!(*spy.1.lock().expect("lock"), [(0, 14)]);
}

#[test]
fn a_retired_or_proposed_concept_is_not_resolved() {
    let en = English::new();
    let ctx = Context::default();
    for status in ["retired", "proposed"] {
        let s = load(&en, &format!("concept alpha\nstatus: {status}\n"));
        assert_eq!(
            s.resolve(&nf(&en, "alpha"), &ctx),
            Resolution::Unknown,
            "{status}"
        );
    }
}

#[test]
fn context_words_are_the_folded_words_of_the_text_and_cues_match_whole_words() {
    let en = English::new();
    assert_eq!(
        Context::from_text(&en, "The VRAM, a Device").words,
        ["the", "vram", "a", "device"]
    );
    assert!(Context::default().words.is_empty());
    let s = load(
        &en,
        "concept budget\nsense mem | memory | cues: vram\nsense tol | tolerance | cues: epsilon\n",
    );
    let t = nf(&en, "budget");
    // "vramish" is not "vram": no cue, so both senses remain.
    match s.resolve(&t, &Context::from_text(&en, "the vramish thing")) {
        Resolution::Ambiguous { senses, .. } => assert_eq!(senses.len(), 2),
        other => panic!("{other:?}"),
    }
    // Both cues present: both senses are listed, in table order.
    match s.resolve(&t, &Context::from_text(&en, "vram and epsilon")) {
        Resolution::Ambiguous { senses, .. } => {
            assert_eq!(senses, [SenseId("mem".into()), SenseId("tol".into())]);
        }
        other => panic!("{other:?}"),
    }
    // A multi-word cue matches only as a phrase.
    let s = load(
        &en,
        "concept budget\nsense a | g | cues: per device\nsense b | g | cues: other\n",
    );
    assert!(matches!(
        s.resolve(&t, &Context::from_text(&en, "limit per device")),
        Resolution::Concept { sense: Some(SenseId(ref id)), .. } if id == "a"
    ));
    assert!(matches!(
        s.resolve(&t, &Context::from_text(&en, "device per")),
        Resolution::Ambiguous { .. }
    ));
}

// ---- canonicalize --------------------------------------------------------------------------------

#[test]
fn canonicalize_replaces_forms_and_records_which_were_applied() {
    let en = English::new();
    let s = load(&en, "concept dag\nforms: multi-path graph\n");
    let c = s.canonicalize(&nf(&en, "the multi-path graph is big"), &Context::default());
    assert_eq!(c.form.key, "dag is big");
    assert_eq!(c.applied, ["dag"]);
    let c = s.canonicalize(&nf(&en, "nothing to change"), &Context::default());
    assert!(c.applied.is_empty());
    assert_eq!(c.form.key, "nothing to change");
}

#[test]
fn an_unsettled_overloaded_concept_is_left_alone_and_a_settled_one_is_canonicalized() {
    let en = English::new();
    let s = load(
        &en,
        "concept budget\nforms: allowance\nsense mem | memory | cues: vram\nsense tol | tolerance | cues: epsilon\n",
    );
    let t = nf(&en, "the allowance");
    assert_eq!(
        s.canonicalize(&t, &Context::default()).form.key,
        "allowance"
    );
    assert_eq!(
        s.canonicalize(&t, &Context::from_text(&en, "vram"))
            .form
            .key,
        "budget"
    );
}

// ---- relate --------------------------------------------------------------------------------------

#[test]
fn two_forms_of_one_concept_are_the_same_and_the_reason_names_the_layer() {
    let en = English::new();
    let s = load(&en, "concept dag\nforms: multi-path graph\n");
    let v = s.relate(
        &nf(&en, "dag"),
        &nf(&en, "multi-path graph"),
        &Context::default(),
    );
    assert_eq!(v.value, Some(TermRelation::Same));
    assert_eq!(v.reasons[0].rule, "same-concept");
    assert!(v.reasons[0].note.contains("dag") && v.reasons[0].note.contains("(layer t)"));
}

#[test]
fn two_different_concepts_and_a_known_with_an_unknown_are_undecided_not_unrelated() {
    let en = English::new();
    let s = load(&en, "concept dag\nconcept tree\n");
    let ctx = Context::default();
    for (a, b) in [("dag", "tree"), ("dag", "unlisted"), ("unlisted", "dag")] {
        let v = s.relate(&nf(&en, a), &nf(&en, b), &ctx);
        assert_eq!(v.value, None, "{a} / {b}");
        assert_eq!(v.reasons[0].rule, "no-relation");
    }
    let v = s.relate(&nf(&en, "foo"), &nf(&en, "bar"), &ctx);
    assert_eq!((v.value, v.reasons[0].rule), (None, "no-relation"));
}

#[test]
fn an_ambiguous_side_makes_the_pair_undecided_whichever_side_it_is() {
    let en = English::new();
    let s = load(
        &en,
        "concept budget\nsense mem | memory | cues: vram\nsense tol | tolerance | cues: epsilon\nconcept dag\n",
    );
    let ctx = Context::default();
    for (a, b) in [("budget", "dag"), ("dag", "budget")] {
        let v = s.relate(&nf(&en, a), &nf(&en, b), &ctx);
        assert_eq!(
            (v.value, v.reasons[0].rule),
            (None, "ambiguous-sense"),
            "{a} / {b}"
        );
    }
}

#[test]
fn the_same_sense_read_in_two_contexts_is_the_same_and_two_senses_are_unrelated() {
    let en = English::new();
    let s = load(
        &en,
        "concept budget\nsense mem | memory | cues: vram\nsense tol | tolerance | cues: epsilon\n",
    );
    let t = nf(&en, "budget");
    let (vram, eps) = (
        Context::from_text(&en, "vram"),
        Context::from_text(&en, "epsilon"),
    );
    assert_eq!(
        s.relate_in(&t, &vram, &t, &vram).value,
        Some(TermRelation::Same)
    );
    let v = s.relate_in(&t, &vram, &t, &eps);
    assert_eq!(v.value, Some(TermRelation::Unrelated));
    assert_eq!(v.reasons[0].rule, "different-senses");
    assert!(v.reasons[0].note.contains("budget"));
}

#[test]
fn the_same_unknown_words_are_the_same_and_different_unknown_words_are_undecided() {
    let en = English::new();
    let s = load(&en, "concept dag\n");
    let ctx = Context::default();
    let v = s.relate(&nf(&en, "the foo bar"), &nf(&en, "foo bar"), &ctx);
    assert_eq!(
        (v.value, v.reasons[0].rule),
        (Some(TermRelation::Same), "same-words")
    );
    let v = s.relate(&nf(&en, "foo"), &nf(&en, "bar"), &ctx);
    assert_eq!(v.value, None);
}

// ---- table tests ---------------------------------------------------------------------------------

#[test]
fn run_tests_passes_a_sound_table_and_reports_each_failure_with_its_concept_and_layer() {
    let en = English::new();
    let ok = load(
        &en,
        "concept dag\nforms: multi-path graph\ntest same: dag | multi-path graph\ntest not-same: dag | tree\n",
    );
    assert_eq!(ok.run_tests(), []);

    let s = ConceptStore::load(
        &en,
        &[layer(
            "proj",
            "concept dag\nforms: multi-path graph\ntest same: dag | tree\ntest not-same: dag | multi-path graph\n",
        )],
    )
    .unwrap();
    let failures = s.run_tests();
    assert_eq!(failures.len(), 2);
    for f in &failures {
        assert_eq!((f.concept.0.as_str(), f.layer.as_str()), ("dag", "proj"));
    }
    assert!(
        failures[0].reason.starts_with("same "),
        "{}",
        failures[0].reason
    );
    assert!(
        failures[1].reason.starts_with("not-same "),
        "{}",
        failures[1].reason
    );
}

#[test]
fn a_not_same_test_fails_when_any_two_phrases_collapse() {
    let en = English::new();
    let s = load(
        &en,
        "concept dag\nforms: multi-path graph\ntest not-same: tree | dag | multi-path graph\n",
    );
    assert_eq!(s.run_tests().len(), 1);
    let s = load(
        &en,
        "concept dag\nforms: multi-path graph\ntest not-same: tree | dag | forest\n",
    );
    assert_eq!(s.run_tests(), []);
}
