//! Print the pre-registered kill outcomes with denominators.

use certain_memory_cert::{
    verify_stored_pass, CertainStore, HlcWord, QueryAnswer, VerifyFail, Version,
};

fn main() {
    let mut k1 = CertainStore::new("summary");
    k1.record(
        "pref",
        Version::new(1, 1, None, [0xAA; 32]),
        HlcWord::new(1000, 0),
    );
    k1.record(
        "pref",
        Version::new(2, 1, None, [0xBB; 32]),
        HlcWord::new(2000, 0),
    );
    let k1_answer = k1.query("pref").answer;
    let k1_hold = matches!(k1_answer, QueryAnswer::NotDetermined { .. });

    let mut k2 = CertainStore::new("summary");
    k2.record(
        "agree",
        Version::new(1, 1, None, [0xAA; 32]),
        HlcWord::new(1000, 0),
    );
    k2.record(
        "agree",
        Version::new(2, 1, None, [0xAA; 32]),
        HlcWord::new(2000, 0),
    );
    let k2_answer = k2.query("agree").answer;
    let k2_hold = k2_answer == QueryAnswer::Determined { value: [0xAA; 32] };

    let versions = [
        Version::new(1, 1, None, [0xAA; 32]),
        Version::new(2, 1, None, [0xBB; 32]),
    ];
    let k3_hold = matches!(
        verify_stored_pass("pref", &versions, [0xAA; 32]),
        Err(VerifyFail::RepairsDisagree { .. })
    );

    let held = [k1_hold, k2_hold, k3_hold]
        .iter()
        .filter(|held| **held)
        .count();
    println!("kills_held/kills_registered {held}/3");
    println!("K1 NotDetermined hold {k1_hold}");
    println!("K2 Determined hold {k2_hold}");
    println!("K3 stored PASS refused hold {k3_hold}");
    println!(
        "lattice_lww_digest_is_not_the_certain_answer {}",
        k1.lattice_value("pref") == Some([0xBB; 32]) && k1_hold
    );
}
