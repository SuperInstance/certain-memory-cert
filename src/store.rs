//! Certificate store: versions kept beside a `memory-lattice` store.
//!
//! The lattice still converges by last-writer-wins. The certificate does
//! not treat that winner as the certain answer.

use std::collections::BTreeMap;
use std::string::String;
use std::vec::Vec;

use memory_lattice::{HlcWord, MemoryStore};
use receipt_ledger::{payload_sha256, Digest, Ledger, Receipt, Refusal, Verdict};

use crate::answer::{rederive, QueryAnswer};
use crate::version::Version;

/// Actor label used when the device label is empty.
const FALLBACK_DEVICE: &str = "certain-memory-cert/unlabeled";

/// Receipt action for a certain-answer query.
pub const ACTION_QUERY: &str = "certain-query";
/// Receipt action for a refused single-winner collapse.
pub const ACTION_COLLAPSE: &str = "certain-collapse";

/// One query and the receipt written for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QueryReceipt {
    /// Re-derived answer.
    pub answer: QueryAnswer,
    /// Receipt appended for this query.
    pub receipt: Receipt,
    /// Chain head after the receipt.
    pub head: Digest,
}

/// Why a single-winner collapse was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CollapseRefused {
    /// Preferred repairs disagree. Digests name the preferred versions.
    NotDetermined {
        /// Preferred version digests.
        disagreeing: Vec<Digest>,
    },
    /// The cell has no versions.
    Empty,
}

/// A memory-lattice store plus the versions the certificate keeps.
#[derive(Clone, Debug)]
pub struct CertainStore {
    device: &'static str,
    lattice: MemoryStore,
    versions: BTreeMap<String, Vec<Version>>,
    ledger: Ledger,
    clock: u64,
}

impl CertainStore {
    /// A new empty certificate store for `device`.
    pub fn new(device: &'static str) -> Self {
        let device = if device.is_empty() {
            FALLBACK_DEVICE
        } else {
            device
        };
        Self {
            device,
            lattice: MemoryStore::new(device),
            versions: BTreeMap::new(),
            ledger: Ledger::with_genesis(b"certain-memory-cert/v1/genesis"),
            clock: 0,
        }
    }

    /// Device label written on certificate receipts.
    pub fn device(&self) -> &str {
        self.device
    }

    /// The composed `memory-lattice` store.
    pub fn lattice(&self) -> &MemoryStore {
        &self.lattice
    }

    /// Last-writer-wins digest the lattice currently shows, if any.
    ///
    /// This digest is not the certain answer.
    pub fn lattice_value(&self, cell: &str) -> Option<[u8; 32]> {
        self.lattice.cell(cell).and_then(|c| c.value())
    }

    /// Versions kept for `cell`, in record order.
    pub fn versions(&self, cell: &str) -> &[Version] {
        self.versions.get(cell).map(Vec::as_slice).unwrap_or(&[])
    }

    /// Certificate receipt ledger.
    pub fn ledger(&self) -> &Ledger {
        &self.ledger
    }

    /// Record one version and write the same content into the lattice.
    ///
    /// The lattice may later show one last-writer-wins digest. The
    /// certificate keeps this version even when another version outranks
    /// it or stays incomparable with it.
    pub fn record(&mut self, cell: &str, version: Version, ts: HlcWord) {
        self.lattice
            .set_value(cell, version.actor, ts, version.content);
        self.versions
            .entry(cell.to_string())
            .or_default()
            .push(version);
        let raw = ts.raw();
        if raw > self.clock {
            self.clock = raw;
        }
    }

    /// Re-derive the certain answer and write the receipt.
    ///
    /// [`QueryAnswer::Determined`] is `ACCEPT`.
    /// [`QueryAnswer::NotDetermined`] is `INCONCLUSIVE`.
    /// [`QueryAnswer::Empty`] is `COULD-NOT-LOOK`.
    pub fn query(&mut self, cell: &str) -> QueryReceipt {
        let answer = rederive(cell, self.versions(cell));
        let verdict = match &answer {
            QueryAnswer::Determined { .. } => Verdict::Accept,
            QueryAnswer::NotDetermined { .. } => Verdict::Inconclusive,
            QueryAnswer::Empty => Verdict::CouldNotLook,
        };
        let payload = query_payload(cell, &answer);
        let receipt = self.push(ACTION_QUERY, payload_sha256(&payload), verdict);
        let head = self
            .ledger
            .iter()
            .last()
            .map(|e| e.head)
            .unwrap_or(receipt.payload_digest);
        QueryReceipt {
            answer,
            receipt,
            head,
        }
    }

    /// Return the certain value, or refuse a single-winner collapse.
    ///
    /// Collapse succeeds only when every preferred repair yields the same
    /// value. An incomparable disagreeing fixture is refused, and the
    /// refusal is written on the receipt chain.
    pub fn collapse(&mut self, cell: &str) -> Result<Digest, CollapseRefused> {
        let answer = rederive(cell, self.versions(cell));
        match answer {
            QueryAnswer::Determined { value } => {
                let payload = collapse_payload(cell, Some(value), &[]);
                self.push(ACTION_COLLAPSE, payload_sha256(&payload), Verdict::Accept);
                Ok(value)
            }
            QueryAnswer::NotDetermined { disagreeing } => {
                let payload = collapse_payload(cell, None, &disagreeing);
                self.push(
                    ACTION_COLLAPSE,
                    payload_sha256(&payload),
                    Verdict::refuse(Refusal::Inconsistent),
                );
                Err(CollapseRefused::NotDetermined { disagreeing })
            }
            QueryAnswer::Empty => {
                let payload = collapse_payload(cell, None, &[]);
                self.push(
                    ACTION_COLLAPSE,
                    payload_sha256(&payload),
                    Verdict::CouldNotLook,
                );
                Err(CollapseRefused::Empty)
            }
        }
    }

    fn push(&mut self, action: &'static str, payload: Digest, verdict: Verdict) -> Receipt {
        self.clock = self.clock.saturating_add(1);
        let receipt = Receipt::new(self.device, action, payload, verdict, self.clock, None);
        self.ledger
            .push(receipt)
            .expect("device label is non-empty by construction");
        self.ledger
            .get(self.ledger.len() - 1)
            .expect("receipt was just pushed")
            .receipt
    }
}

fn query_payload(cell: &str, answer: &QueryAnswer) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(b"CMCQ1");
    put_str(&mut bytes, cell);
    match answer {
        QueryAnswer::Determined { value } => {
            bytes.push(0);
            bytes.extend_from_slice(value);
        }
        QueryAnswer::NotDetermined { disagreeing } => {
            bytes.push(1);
            put_digests(&mut bytes, disagreeing);
        }
        QueryAnswer::Empty => bytes.push(2),
    }
    bytes
}

fn collapse_payload(cell: &str, winner: Option<Digest>, disagreeing: &[Digest]) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(b"CMCCL1");
    put_str(&mut bytes, cell);
    match winner {
        Some(value) => {
            bytes.push(1);
            bytes.extend_from_slice(&value);
        }
        None => bytes.push(0),
    }
    put_digests(&mut bytes, disagreeing);
    bytes
}

fn put_str(out: &mut Vec<u8>, s: &str) {
    out.extend_from_slice(&(s.len() as u32).to_le_bytes());
    out.extend_from_slice(s.as_bytes());
}

fn put_digests(out: &mut Vec<u8>, digests: &[Digest]) {
    out.extend_from_slice(&(digests.len() as u32).to_le_bytes());
    for digest in digests {
        out.extend_from_slice(digest);
    }
}
