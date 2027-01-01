//! Certificate that a memory answer is certain under a declared priority.
//!
//! A `memory-lattice` store converges. Its content register still picks
//! one digest by last-writer-wins. This crate keeps every version and
//! returns a value only when every preferred repair yields that value.
//! Otherwise it returns [`QueryAnswer::NotDetermined`], names the
//! disagreeing version digests, and writes the refusal on the receipt
//! chain.
//!
//! The declared partial priority is trust, then valid time. Undated or
//! tied versions stay incomparable. A single-winner collapse of an
//! incomparable disagreeing fixture is refused.
//!
//! This certifies certain answers under a declared priority. It does not
//! resolve conflicts by fiat. It does not extract facts with a language
//! model.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod answer;
mod priority;
mod store;
mod version;

pub use answer::{rederive, verify_stored_pass, QueryAnswer, VerifyFail};
pub use memory_lattice::HlcWord;
pub use priority::{outranks, preferred_indices};
pub use receipt_ledger::{digest_hex, Digest, Ledger, Outcome, Receipt, Refusal, Verdict};
pub use store::{CertainStore, CollapseRefused, QueryReceipt, ACTION_COLLAPSE, ACTION_QUERY};
pub use version::Version;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
