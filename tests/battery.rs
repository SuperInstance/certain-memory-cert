//! Supporting checks. These are not kills.

use certain_memory_cert::{
    CertainStore, CollapseRefused, HlcWord, Outcome, QueryAnswer, Refusal, Verdict, Version,
};

fn record_pair(cell: &str, a: Version, b: Version) -> CertainStore {
    let mut store = CertainStore::new("battery");
    store.record(cell, a, HlcWord::new(1000, 0));
    store.record(cell, b, HlcWord::new(2000, 0));
    store
}

#[test]
fn s_collapse_refuses_incomparable_fixture() {
    let mut store = record_pair(
        "pref",
        Version::new(1, 1, None, [0xAA; 32]),
        Version::new(2, 1, None, [0xBB; 32]),
    );
    let err = store.collapse("pref").unwrap_err();
    match err {
        CollapseRefused::NotDetermined { disagreeing } => assert_eq!(disagreeing.len(), 2),
        other => panic!("expected NotDetermined collapse refusal, got {other:?}"),
    }
    let last = store
        .ledger()
        .get(store.ledger().len() - 1)
        .expect("collapse wrote a receipt");
    assert_eq!(last.receipt.verdict, Verdict::refuse(Refusal::Inconsistent));
    assert_eq!(store.lattice_value("pref"), Some([0xBB; 32]));
}

#[test]
fn s_trust_higher_trust_outranks() {
    let mut store = record_pair(
        "trust",
        Version::new(1, 2, Some(1), [0xAA; 32]),
        Version::new(2, 1, Some(9), [0xBB; 32]),
    );
    let queried = store.query("trust");
    assert_eq!(
        queried.answer,
        QueryAnswer::Determined { value: [0xAA; 32] }
    );
}

#[test]
fn s_time_later_valid_time_outranks() {
    let mut store = record_pair(
        "time",
        Version::new(1, 1, Some(1), [0xAA; 32]),
        Version::new(2, 1, Some(9), [0xBB; 32]),
    );
    let queried = store.query("time");
    assert_eq!(
        queried.answer,
        QueryAnswer::Determined { value: [0xBB; 32] }
    );
}

#[test]
fn s_undated_stays_incomparable() {
    let mut store = record_pair(
        "undated",
        Version::new(1, 1, None, [0xAA; 32]),
        Version::new(2, 1, Some(9), [0xBB; 32]),
    );
    let queried = store.query("undated");
    assert!(matches!(queried.answer, QueryAnswer::NotDetermined { .. }));
}

#[test]
fn s_tied_stays_incomparable() {
    let mut store = record_pair(
        "tied",
        Version::new(1, 1, Some(5), [0xAA; 32]),
        Version::new(2, 1, Some(5), [0xBB; 32]),
    );
    let queried = store.query("tied");
    assert!(matches!(queried.answer, QueryAnswer::NotDetermined { .. }));
}

#[test]
fn s_empty_could_not_look() {
    let mut store = CertainStore::new("battery");
    let queried = store.query("missing");
    assert_eq!(queried.answer, QueryAnswer::Empty);
    assert!(!queried.answer.is_determined());
    assert_eq!(queried.receipt.verdict, Verdict::CouldNotLook);
    assert_eq!(queried.receipt.verdict.code(), "COULD-NOT-LOOK");
}

#[test]
fn s_chain_unanchored_verify() {
    let mut store = record_pair(
        "pref",
        Version::new(1, 1, None, [0xAA; 32]),
        Version::new(2, 1, None, [0xBB; 32]),
    );
    store.query("pref");
    store.record(
        "agree",
        Version::new(1, 1, None, [0xAA; 32]),
        HlcWord::new(3000, 0),
    );
    store.record(
        "agree",
        Version::new(2, 1, None, [0xAA; 32]),
        HlcWord::new(4000, 0),
    );
    store.query("agree");
    match store.ledger().verify(None) {
        Ok(Outcome::Unanchored { records }) => assert_eq!(records, 2),
        other => panic!("expected OK-UNANCHORED, got {other:?}"),
    }
}
