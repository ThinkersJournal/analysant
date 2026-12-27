// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the index and the relation report for small synthetic sources: the accessors, which items
//! are indexed, what counts as public, and how uses split into production and test.

use analysant_rust::{CodeIndex, CodeItemKind, Context, Reach, Relation, RustPack};

fn index(files: &[(&str, &str)]) -> CodeIndex {
    let mut i = CodeIndex::new(RustPack::new());
    for (path, text) in files {
        i.add_source(path, text);
    }
    assert!(i.failures().is_empty(), "{:?}", i.failures());
    i
}

#[test]
fn the_index_counts_its_files_and_items_and_names_them() {
    let i = index(&[
        (
            "a/src/lib.rs",
            "pub fn pick_route() {}\npub struct Cache;\n",
        ),
        ("b/src/x.rs", "pub fn other() {}\n"),
    ]);
    assert_eq!(i.file_count(), 2);
    assert!(i.item_count() >= 3);
    assert_eq!(i.item_count(), i.items().len());
    assert_eq!(i.file_name(0), "a/src/lib.rs");
    assert_eq!(i.file_name(1), "b/src/x.rs");
    assert_eq!(
        i.code_reference("Cache::resolve"),
        Some("Cache::resolve".to_string())
    );
    assert_eq!(i.code_reference("plan"), None);
}

#[test]
fn every_kind_of_item_is_indexed_and_a_traits_own_names_are_not_uses_of_themselves() {
    let src = "pub union U { pub a: u32 }\npub static S: u32 = 1;\npub type T = u32;\nmacro_rules! m { () => {} }\npub trait Tr { fn f(&self); const KONST: u32; type Assoc; }\n";
    let i = index(&[("a/src/lib.rs", src)]);
    let kind = |n: &str| {
        i.items()
            .iter()
            .find(|it| it.qualified == n)
            .map(|it| it.kind)
    };
    assert_eq!(kind("U"), Some(CodeItemKind::Union));
    assert_eq!(kind("S"), Some(CodeItemKind::Static));
    assert_eq!(kind("T"), Some(CodeItemKind::Type));
    assert_eq!(kind("m"), Some(CodeItemKind::Macro));
    assert_eq!(kind("Tr"), Some(CodeItemKind::Trait));
    assert_eq!(kind("Tr::f"), Some(CodeItemKind::Fn));
    assert_eq!(i.relate("KONST").mentions.code_production, 0);
    assert_eq!(i.relate("Assoc").mentions.code_production, 0);
}

#[test]
fn only_an_inherited_visibility_is_private() {
    let i = index(&[(
        "a/src/lib.rs",
        "pub fn a() {}\nfn b() {}\npub(crate) fn c() {}\n",
    )]);
    let public = |n: &str| i.items().iter().find(|it| it.name == n).unwrap().public;
    assert!(public("a"));
    assert!(!public("b"));
    assert!(public("c"));
}

#[test]
fn a_dot_makes_a_field_read_and_no_other_punctuation_does() {
    let i = index(&[(
        "a/src/lib.rs",
        "pub struct S { pub val: u32 }\npub fn h(a: u32, val: u32) {}\n",
    )]);
    assert_eq!(
        i.relate("val").reach,
        Some(Reach::Uncalled { test_uses: 0 })
    );
}

#[test]
fn a_dotted_non_call_is_not_a_use_of_a_function() {
    let i = index(&[(
        "a/src/lib.rs",
        "pub fn go() {}\npub fn read(s: u32) -> u32 { s.go }\n",
    )]);
    assert_eq!(i.relate("go").reach, Some(Reach::Uncalled { test_uses: 0 }));
}

#[test]
fn a_cfg_is_a_predicate_only_as_a_lone_name_or_a_name_and_a_parenthesised_list() {
    let src = "#[cfg(all[test])]\nfn bracket() {}\n#[cfg(all(test = \"x\"))]\nfn odd() {}\n#[cfg(all(test))]\nfn plain_test() {}\n";
    let i = index(&[("a/src/lib.rs", src)]);
    let ctx = |n: &str| i.items().iter().find(|it| it.name == n).unwrap().context;
    assert_eq!(ctx("bracket"), Context::Production);
    assert_eq!(ctx("odd"), Context::Production);
    assert_eq!(ctx("plain_test"), Context::Test);
}

#[test]
fn a_test_definition_is_listed_after_the_production_one() {
    let i = index(&[(
        "a/src/lib.rs",
        "pub fn go() {}\n#[cfg(test)]\nmod t { pub fn go() {} }\n",
    )]);
    let v = i.relate("go");
    assert_eq!(v.relation, Relation::Implements);
    let ctx: Vec<Context> = v.definitions.iter().map(|s| s.context).collect();
    assert_eq!(ctx, vec![Context::Production, Context::Test]);
}

#[test]
fn uses_split_into_production_and_test_and_a_name_seen_only_in_tests_is_tests() {
    let i = index(&[(
        "a/src/lib.rs",
        "pub fn go() {}\npub fn run() { go() }\n#[cfg(test)]\nmod t { use super::*; #[test] fn t1() { go(); } }\n",
    )]);
    let m = i.relate("go").mentions;
    assert_eq!((m.code_production, m.code_test), (1, 1));
    let j = index(&[(
        "a/src/lib.rs",
        "#[cfg(test)]\nmod t { pub fn helper() {} }\n",
    )]);
    assert_eq!(j.relate("helper").relation, Relation::Tests);
    let k = index(&[(
        "a/src/lib.rs",
        "#[cfg(test)]\nmod t { fn x() { ghost(); } }\n",
    )]);
    assert_eq!(k.relate("ghost").relation, Relation::Tests);
    assert_eq!(k.relate("nothing").relation, Relation::Missing);
}

#[test]
fn a_shared_name_counts_every_other_production_definition() {
    let src = "pub struct A;\npub struct B;\npub struct C;\nimpl A { pub fn resolve(&self) { target() } }\nimpl B { pub fn resolve(&self) {} }\nimpl C { pub fn resolve(&self) {} }\npub fn target() {}\npub fn run(b: B) { b.resolve() }\n";
    let i = index(&[("a/src/lib.rs", src)]);
    match i.relate("target").reach.unwrap() {
        Reach::CalledIfSharedNameResolves {
            sharing_definitions,
            ..
        } => assert_eq!(sharing_definitions, 2),
        other => panic!("{other:?}"),
    }
}

#[test]
fn identifiers_with_the_same_words_resolve_to_the_strongest_relation_then_the_first_name() {
    let words = ["pick".to_string(), "route".to_string()];
    let i = index(&[(
        "a/src/lib.rs",
        "pub fn pick_route() {}\npub struct PickRoute;\n",
    )]);
    assert_eq!(i.relate_words(&words).query, "PickRoute");
    let j = index(&[(
        "a/src/lib.rs",
        "pub fn pick_route() {}\n#[cfg(test)]\nmod t { pub struct PickRoute; }\n",
    )]);
    let v = j.relate_words(&words);
    assert_eq!(v.query, "pick_route");
    assert_eq!(v.relation, Relation::Implements);
}

#[test]
fn the_strongest_of_several_identifiers_with_the_same_words_wins_even_when_it_sorts_last() {
    // Six spellings of `pick route` under `cfg(test)` that all sort before the real function, so
    // a pick that keeps the first name met (in name order) returns one of them.
    let words = ["pick".to_string(), "route".to_string()];
    let src = "pub fn pick_route() {}\n#[cfg(test)]\nmod t {\n    pub struct PICK_ROUTE;\n    pub struct PickRoute;\n    pub struct Pick_route;\n    pub struct _pick_route;\n    pub struct pickRoute;\n    pub struct pick_Route;\n}\n";
    let i = index(&[("a/src/lib.rs", src)]);
    let v = i.relate_words(&words);
    assert_eq!(v.query, "pick_route");
    assert_eq!(v.relation, Relation::Implements);
}

#[test]
fn a_method_of_an_impl_for_a_reference_is_qualified_by_the_referenced_type() {
    let i = index(&[(
        "a/src/lib.rs",
        "pub struct Foo;\npub trait Go { fn go(&self); }\nimpl Go for &Foo { fn go(&self) {} }\n",
    )]);
    assert!(
        i.items().iter().any(|it| it.qualified == "Foo::go"),
        "{:?}",
        i.items().iter().map(|it| &it.qualified).collect::<Vec<_>>()
    );
}
