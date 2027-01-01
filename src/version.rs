//! One stored memory version and its canonical digest.

use honest_core::Sha256;
use receipt_ledger::Digest;

/// One version of one memory cell.
///
/// `valid_time` is the declared valid time. `None` is undated. Arrival
/// time is not a field of this record: the priority does not read it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Version {
    /// Writer label. Not a priority key.
    pub actor: u32,
    /// Declared trust. Higher trust outranks lower trust.
    pub trust: u32,
    /// Declared valid time. `None` stays incomparable with every other
    /// version of equal trust.
    pub valid_time: Option<u64>,
    /// Content digest this version asserts.
    pub content: [u8; 32],
}

impl Version {
    /// Build a version. The digest is derived later from the cell name
    /// and these fields.
    pub const fn new(actor: u32, trust: u32, valid_time: Option<u64>, content: [u8; 32]) -> Self {
        Self {
            actor,
            trust,
            valid_time,
            content,
        }
    }

    /// Canonical version digest for `cell`.
    ///
    /// Encoding tag `CMCVER1`: cell name, content, trust, valid time,
    /// actor. Little-endian integers. No floats.
    pub fn digest(&self, cell: &str) -> Digest {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"CMCVER1");
        put_str(&mut bytes, cell);
        bytes.extend_from_slice(&self.content);
        bytes.extend_from_slice(&self.trust.to_le_bytes());
        match self.valid_time {
            None => bytes.push(0),
            Some(t) => {
                bytes.push(1);
                bytes.extend_from_slice(&t.to_le_bytes());
            }
        }
        bytes.extend_from_slice(&self.actor.to_le_bytes());
        Sha256::digest_parts(&[&bytes])
    }
}

fn put_str(out: &mut Vec<u8>, s: &str) {
    out.extend_from_slice(&(s.len() as u32).to_le_bytes());
    out.extend_from_slice(s.as_bytes());
}
