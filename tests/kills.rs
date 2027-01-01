//! Pre-registered kills. Kill text lives in PRE-REGISTRATION.md and is
//! not retuned here.

use certain_memory_cert::{
    verify_stored_pass, CertainStore, HlcWord, QueryAnswer, Verdict, VerifyFail, Version,
};

fn k1_store() -> CertainStore {
    let mut store = CertainStore::new("k1");
    store.record(
        "pref",
        Version::new(1, 1, None, [0xAA; 32]),
        HlcWord::new(1000, 0),
    );
    store.record(
        "pref",
        Version::new(2, 1, None, [0xBB; 32]),
        HlcWord::new(2000, 0),
    );
    store
}

fn k2_store() -> CertainStore {
    let mut store = CertainStore::new("k2");
    store.record(
        "agree",
        Version::new(1, 1, None, [0xAA; 32]),
        HlcWord::new(1000, 0),
    );
    store.record(
        "agree",
        Version::new(2, 1, None, [0xAA; 32]),
        HlcWord::new(2000, 0),
    );
    store
}

#[test]
fn k1_incomparable_pair_must_abstain() {
    let mut store = k1_store();
    let queried = store.query("pref");
    match &queried.answer {
        QueryAnswer::NotDetermined { disagreeing } => {
            let a = Version::new(1, 1, None, [0xAA; 32]).digest("pref");
            let b = Version::new(2, 1, None, [0xBB; 32]).digest("pref");
            assert_eq!(disagreeing.len(), 2);
            assert!(disagreeing.contains(&a));
            assert!(disagreeing.contains(&b));
        }
        other => panic!("K1 expected NotDetermined, got {other:?}"),
    }
    assert!(!queried.answer.is_determined());
    assert_eq!(queried.receipt.verdict, Verdict::Inconclusive);
    assert_eq!(queried.receipt.verdict.code(), "INCONCLUSIVE");
    // Lattice LWW may show the later write. That digest is not the answer.
    assert_eq!(store.lattice_value("pref"), Some([0xBB; 32]));
}

#[test]
fn k2_every_repair_agrees_returns_that_value() {
    let mut store = k2_store();
    let queried = store.query("agree");
    assert_eq!(
        queried.answer,
        QueryAnswer::Determined { value: [0xAA; 32] }
    );
    assert_eq!(queried.receipt.verdict, Verdict::Accept);
    assert_eq!(queried.receipt.verdict.code(), "ACCEPT");
}

#[test]
fn k3_stored_pass_fails_when_repairs_disagree() {
    let versions = [
        Version::new(1, 1, None, [0xAA; 32]),
        Version::new(2, 1, None, [0xBB; 32]),
    ];
    let err = verify_stored_pass("pref", &versions, [0xAA; 32]).unwrap_err();
    match err {
        VerifyFail::RepairsDisagree { disagreeing } => {
            assert_eq!(disagreeing.len(), 2);
        }
        other => panic!("K3 expected RepairsDisagree, got {other:?}"),
    }
}
