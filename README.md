# certain-memory-cert

A memory store can converge and still have no certain answer. Two devices
can keep two versions of the same cell. A last-writer-wins register will
show one digest. That digest is a winner. It is not a proof that every
preferred repair yields the same value.

This crate is a certificate over a `memory-lattice` store. Each cell keeps
every version that no other version outranks under a declared partial
priority: trust, then valid time. Undated versions stay incomparable.
Tied versions stay incomparable. A query returns a value only when every
preferred repair yields that value. Otherwise the answer is
`NotDetermined`, the disagreeing version digests are named, and the
refusal is written on the receipt chain.

A single-winner collapse of an incomparable disagreeing fixture is
refused.

This certifies certain answers under a declared priority. It does not
resolve conflicts by fiat. It does not extract facts with a language
model. `forget-cert` stays the erasure organ.

## Use

Two undated versions of equal trust disagree. The lattice may still show
the later write. The certificate abstains.

```rust
use certain_memory_cert::{CertainStore, HlcWord, QueryAnswer, Version};

let mut store = CertainStore::new("reader");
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

let queried = store.query("pref");
assert!(matches!(
    queried.answer,
    QueryAnswer::NotDetermined { .. }
));
assert_eq!(store.lattice_value("pref"), Some([0xBB; 32]));
assert!(store.collapse("pref").is_err());
```

Two undated versions that assert the same content agree. Every preferred
repair yields that value, so the query returns it.

A stored PASS is checked by re-deriving the repairs. If those repairs
disagree, verification fails.

## What the receipt says

| Query result | Receipt verdict | What a reader may conclude |
| --- | --- | --- |
| Every preferred repair yields one value | `ACCEPT` | The value is certain under the declared priority and the versions presented |
| Preferred repairs disagree | `INCONCLUSIVE` | The answer is `NotDetermined`. The named digests are the disagreeing versions |
| The cell has no versions | `COULD-NOT-LOOK` | The procedure could not look |
| Collapse of a disagreeing incomparable fixture | `REFUSE-INCONSISTENT` | No winner was chosen |

Without an out-of-band anchor, ledger verification is `OK-UNANCHORED`.
That is internal consistency. It is not a plain OK.

## Composition

- `memory-lattice` 0.1.0 keeps the offline store and its last-writer-wins
  content register. The certificate reads that register and does not
  treat it as the certain answer.
- `receipt-ledger` 0.1.0 stores the query and collapse receipts.
- `honest-core` 0.1.2 supplies the closed verdict vocabulary.

MSRV is 1.70, inherited from `memory-lattice` 0.1.0. The crate has no
third-party dependencies beyond those composed crates. `publish = false` at the 0.1.0 session. Subsequently published on crates.io (max 0.1.0 at this prose correction).

## Limits

A `Determined` answer is certain only under the declared priority and the
versions presented. It is not a claim that the fact is true in the world.
A `NotDetermined` answer does not pick a winner.

CertMem, arXiv:2612.24625, is the December 2026 paper that states the
certain-answer rule. The numbers in `docs/source/` are paper claims from
the 2027-01-01 fetch. This crate does not re-measure them, and it does
not inspect the claimed CertMem source tree.

Pre-registration: `PRE-REGISTRATION.md`, sha256
`d2be143ff1fa3d8b9ed5b281d3c328eaffee2aa492e59370781453f06fcb7c73`.
The kill text was frozen before the first test and was not retuned.

## License

MIT OR Apache-2.0 — see [`LICENSE-MIT`](LICENSE-MIT) and [`LICENSE-APACHE`](LICENSE-APACHE).
