//! The pre-registration hash is frozen. This test does not retune it.

use std::fs;

use certain_memory_cert::digest_hex;
use receipt_ledger::payload_sha256;

const FROZEN: &str = "d2be143ff1fa3d8b9ed5b281d3c328eaffee2aa492e59370781453f06fcb7c73";

#[test]
fn pre_registration_hash_is_frozen() {
    let body = fs::read("PRE-REGISTRATION.md").expect("PRE-REGISTRATION.md");
    let digest = payload_sha256(&body);
    assert_eq!(digest_hex(&digest), FROZEN);

    let recorded = fs::read_to_string("PRE-REGISTRATION.sha256").expect("PRE-REGISTRATION.sha256");
    assert!(
        recorded.starts_with(FROZEN),
        "recorded hash drifted: {recorded}"
    );
}
