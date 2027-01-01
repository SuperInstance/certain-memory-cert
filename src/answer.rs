//! Certain-answer re-derivation and stored-PASS verification.

use receipt_ledger::Digest;

use crate::priority::preferred_indices;
use crate::version::Version;

/// The answer a query may return.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum QueryAnswer {
    /// Every preferred repair yields this content digest.
    Determined {
        /// The content digest every preferred repair yields.
        value: Digest,
    },
    /// Preferred repairs disagree. The named digests are the preferred
    /// version digests, sorted ascending.
    NotDetermined {
        /// Version digests of the disagreeing preferred versions.
        disagreeing: Vec<Digest>,
    },
    /// The cell has no versions. The procedure could not look.
    Empty,
}

impl QueryAnswer {
    /// True only for [`QueryAnswer::Determined`].
    pub fn is_determined(&self) -> bool {
        matches!(self, Self::Determined { .. })
    }
}

/// Re-derive the certain answer for `cell` from `versions`.
///
/// A value is returned only when every preferred repair yields that
/// value. Otherwise the answer is [`QueryAnswer::NotDetermined`] and
/// names the preferred version digests. An empty cell is
/// [`QueryAnswer::Empty`].
pub fn rederive(cell: &str, versions: &[Version]) -> QueryAnswer {
    if versions.is_empty() {
        return QueryAnswer::Empty;
    }
    let preferred = preferred_indices(versions);
    if preferred.is_empty() {
        return QueryAnswer::Empty;
    }
    let first = versions[preferred[0]].content;
    let agrees = preferred.iter().all(|&i| versions[i].content == first);
    if agrees {
        return QueryAnswer::Determined { value: first };
    }
    let mut disagreeing: Vec<Digest> = preferred
        .iter()
        .map(|&i| versions[i].digest(cell))
        .collect();
    disagreeing.sort_unstable();
    QueryAnswer::NotDetermined { disagreeing }
}

/// Why a stored PASS failed verification.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VerifyFail {
    /// Re-derived repairs disagree, so a stored PASS is refused.
    RepairsDisagree {
        /// Re-derived preferred version digests.
        disagreeing: Vec<Digest>,
    },
    /// Re-derived value differs from the stored PASS value.
    ValueMismatch {
        /// Value the stored PASS claimed.
        stored: Digest,
        /// Value the repairs actually yield.
        rederived: Digest,
    },
    /// The cell has no versions, so a stored PASS cannot be re-derived.
    Empty,
}

/// Verify a stored PASS by re-deriving the preferred repairs.
///
/// A stored PASS fails when the re-derived repairs disagree, when they
/// yield a different value, or when the cell is empty.
pub fn verify_stored_pass(
    cell: &str,
    versions: &[Version],
    stored_value: Digest,
) -> Result<Digest, VerifyFail> {
    match rederive(cell, versions) {
        QueryAnswer::Determined { value } if value == stored_value => Ok(value),
        QueryAnswer::Determined { value } => Err(VerifyFail::ValueMismatch {
            stored: stored_value,
            rederived: value,
        }),
        QueryAnswer::NotDetermined { disagreeing } => {
            Err(VerifyFail::RepairsDisagree { disagreeing })
        }
        QueryAnswer::Empty => Err(VerifyFail::Empty),
    }
}
