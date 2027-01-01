//! Declared partial priority: trust, then valid time.
//!
//! Undated or tied versions stay incomparable. A preferred version is a
//! version that no other version outranks.

use crate::version::Version;

/// True when `a` outranks `b` under the declared partial priority.
///
/// Higher trust outranks. Equal trust outranks only when both valid
/// times are dated and `a` is strictly later. Every other pair stays
/// incomparable, including undated pairs and ties.
pub fn outranks(a: &Version, b: &Version) -> bool {
    if a.trust > b.trust {
        return true;
    }
    if a.trust < b.trust {
        return false;
    }
    match (a.valid_time, b.valid_time) {
        (Some(ta), Some(tb)) => ta > tb,
        _ => false,
    }
}

/// Indices of versions that no other version outranks, in input order.
pub fn preferred_indices(versions: &[Version]) -> Vec<usize> {
    let mut preferred = Vec::new();
    for (i, candidate) in versions.iter().enumerate() {
        let dominated = versions
            .iter()
            .enumerate()
            .any(|(j, other)| i != j && outranks(other, candidate));
        if !dominated {
            preferred.push(i);
        }
    }
    preferred
}
