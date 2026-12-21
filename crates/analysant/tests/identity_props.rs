// SPDX-License-Identifier: MIT OR Apache-2.0
//! SPEC-STEP1 1.4 as properties: for any document of distinct claims, a second look changes nothing, every
//! claim has its own id, and editing one word of one claim keeps every id. The claims share no words, so no
//! tie can arise; the tie cases are the named tests in `identity.rs`.

use analysant::extract_document;
use analysant::identity::{IdentityParams, Observation, Reidentified, observations, reidentify};
use analysant::ledger_file::{Event, state};
use analysant_core::{English, Ledger, Markdown};
use proptest::prelude::*;

const PARAMS: IdentityParams = IdentityParams {
    edit_similarity_permille: 600,
};
const DOC: &str = "a.md";

fn letter(n: usize) -> char {
    (b'a' + (n % 26) as u8) as char
}

/// Claim `i` of a document: eight words that no other claim shares. `edit` swaps the last word.
fn claim(i: usize, edit: bool) -> String {
    let mut words: Vec<String> = (0..8)
        .map(|k| format!("zq{}{}x", letter(i), letter(k)))
        .collect();
    if edit {
        words[7] = format!("zq{}yy", letter(i));
    }
    format!("{}.", words.join(" "))
}

fn markdown(n: usize, edited: Option<usize>) -> String {
    let mut md = String::from("# Plan\n\n");
    for i in 0..n {
        md.push_str(&format!("- {}\n", claim(i, edited == Some(i))));
    }
    md
}

fn cycle(events: &mut Vec<Event>, md: &str) -> (Reidentified, Vec<Observation>) {
    let en = English::new();
    let mut scratch = Ledger::default();
    let doc = extract_document(&Markdown, &en, &mut scratch, DOC, md);
    let obs = observations(&en, &doc);
    let prior = state(events).unwrap();
    let r = reidentify(&en, DOC, &prior, &obs, PARAMS);
    events.extend(r.events.clone());
    (r, obs)
}

proptest! {
    #[test]
    fn a_second_look_at_the_same_document_changes_nothing(n in 1usize..8) {
        let md = markdown(n, None);
        let mut ev = Vec::new();
        let (first, _) = cycle(&mut ev, &md);
        prop_assert_eq!(first.events.len(), n);
        let (again, _) = cycle(&mut ev, &md);
        prop_assert!(again.events.is_empty() && again.ambiguities.is_empty() && again.gone.is_empty());
    }

    #[test]
    fn every_claim_has_its_own_id(n in 1usize..8) {
        let mut ev = Vec::new();
        cycle(&mut ev, &markdown(n, None));
        let mut ids: Vec<_> = state(&ev).unwrap().into_iter().filter(|s| !s.gone).map(|s| s.unit).collect();
        prop_assert_eq!(ids.len(), n);
        ids.sort();
        ids.dedup();
        prop_assert_eq!(ids.len(), n);
    }

    #[test]
    fn editing_one_word_of_one_claim_keeps_every_id(n in 1usize..8, k in 0usize..8) {
        let k = k % n;
        let mut ev = Vec::new();
        cycle(&mut ev, &markdown(n, None));
        let mut before: Vec<_> = state(&ev).unwrap().into_iter().map(|s| s.unit).collect();
        let (r, _) = cycle(&mut ev, &markdown(n, Some(k)));
        prop_assert!(r.ambiguities.is_empty() && r.gone.is_empty());
        let mut after: Vec<_> = state(&ev).unwrap().into_iter().filter(|s| !s.gone).map(|s| s.unit).collect();
        before.sort();
        after.sort();
        prop_assert_eq!(before, after);
    }
}
