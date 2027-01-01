# memory-lattice 0.1.0

Label: [verified-by-fetch]
Fetched: 2027-01-01
Crate page: https://crates.io/crates/memory-lattice
Registry version: 0.1.0
`rust-version`: 1.70
Checksum: `993f5b814ab8de2a78705661c6347187884471207cd0db4d9bf4419e7b86a2ae`
Created: 2026-12-31T03:41:17.597186Z

Local source read for the public API: the published 0.1.0 crate.

## What the crate already does

Offline-first CRDT agent memory. Named cells join across devices.
Every merge emits a `receipt-ledger` receipt. MSRV 1.70.

The content register is last-writer-wins. It orders content by
`(logical time, actor, digest)`. Region-edit conflicts are reported
with provenance. There is no delete and no transport. `bare-lattice`
is mapped, not depended: its MSRV is 1.79.

The crate description says cells auto-resolve conflicts. The README
says region conflicts are data. The public content accessor
`cell.value()` returns one digest, or `None` when no value was written.

## How this crate uses it

`certain-memory-cert` composes `memory-lattice` 0.1.0 by registry
version. Recording a version also writes the content digest into the
lattice, so the composed store still converges. The certificate keeps
the versions the lattice register does not. A last-writer-wins digest
is not treated as the certain answer.
