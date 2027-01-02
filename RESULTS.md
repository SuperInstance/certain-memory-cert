# RESULTS — certain-memory-cert 0.1.0

Measured 2027-01-01. Local runs on this machine. Nothing published in that session. Subsequently published on crates.io (max 0.1.0 at this prose correction).

Pre-registration: `PRE-REGISTRATION.md`
sha256 `d2be143ff1fa3d8b9ed5b281d3c328eaffee2aa492e59370781453f06fcb7c73`
Frozen at 2027-01-01T01:10:07Z, before the first `cargo test`. The hash
was rechecked after the runs and was unchanged. Kill text was not retuned.

This certifies certain answers under a declared priority. It does not
resolve conflicts by fiat.

## Toolchains

| Gate | Toolchain | Result |
| --- | --- | --- |
| `cargo test` | rustc 1.99.1 | 12/12 |
| `cargo test --all-targets` | rustc 1.99.1 | 11/11 |
| `cargo +1.70.0 test` | rustc 1.70.0 | 12/12 |
| `cargo +1.101 clippy --all-targets -- -D warnings` | clippy 0.1.101, rustc 1.101.0 | clean |
| `cargo fmt --check` | rustfmt 1.10.0-stable | clean |

`cargo test` counts: 0 lib unit tests, 7 battery, 1 freeze, 3 kills,
1 README doctest. Denominator 12.
`cargo test --all-targets` omits the doctest. Denominator 11.

MSRV 1.70 is inherited from `memory-lattice` 0.1.0, `receipt-ledger`
0.1.0, and `honest-core` 0.1.2. `Cargo.lock` was moved aside for the
1.70.0 run.

## Kills

Kills held / kills registered: **3/3**.

| ID | Observed | Hold |
| --- | --- | --- |
| K1 | Query of the incomparable undated pair returned `NotDetermined`. Receipt verdict `INCONCLUSIVE`. Both preferred version digests named. Lattice last-writer-wins digest was `[0xBB; 32]` and was not returned as the certain answer. | yes |
| K2 | Query of the agreeing undated pair returned `Determined` `[0xAA; 32]`. Receipt verdict `ACCEPT`. | yes |
| K3 | Stored PASS `[0xAA; 32]` against the K1 versions failed verification. Re-derived answer `NotDetermined`. | yes |

`examples/summary` printed `kills_held/kills_registered 3/3`.

## Supporting checks

Supporting checks held / declared: **7/7**.

| ID | Observed |
| --- | --- |
| S-COLLAPSE | Collapse of the K1 fixture refused. Receipt verdict `REFUSE-INCONSISTENT`. |
| S-TRUST | Higher trust outranked a later, lower-trust version. `Determined` `[0xAA; 32]`. |
| S-TIME | Equal trust, later valid time outranked. `Determined` `[0xBB; 32]`. |
| S-UNDATED | Equal trust, one undated version. `NotDetermined`. |
| S-TIED | Equal trust, equal dated time, disagreeing contents. `NotDetermined`. |
| S-EMPTY | Empty cell. Not `Determined`. Verdict `COULD-NOT-LOOK`. |
| S-CHAIN | Two query receipts. Unanchored verify `OK-UNANCHORED`, 2/2 records. |

Freeze check: 1/1. The recorded sha256 matched `PRE-REGISTRATION.md`.

## Composition

Direct dependencies, registry versions:

- `memory-lattice` 0.1.0, checksum `993f5b814ab8de2a78705661c6347187884471207cd0db4d9bf4419e7b86a2ae`
- `receipt-ledger` 0.1.0, checksum `d42a524677e6b314a61ea4e7c363b38bb6533e1f78ebdb1f578be5812005f4c3`
- `honest-core` 0.1.2, checksum `1fadb8ae8566dec99ffaa2a59133844d53e8469182cc49fe32cc7471af01001f`

`memory-lattice` pulls `tensor-region-merge` 0.1.1 and `weight-lattice`
0.1.1. `receipt-ledger` pulls `weight-journal` 0.1.2. No other crates
were resolved.

## Limits

A `Determined` answer is certain only under the declared priority and
the versions presented. It is not a claim that the fact is true in the
world.

CertMem paper numbers in `docs/source/certmem-arxiv-2612.24625.md` were
not re-measured. The claimed CertMem source tree was not inspected.

`publish = false` at the 0.1.0 session. Subsequently published on crates.io (max 0.1.0 at this prose correction).
