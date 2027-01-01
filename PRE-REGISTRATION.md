# PRE-REGISTRATION — certain-memory-cert 0.1.0

Frozen at 2027-01-01T01:10:07Z, before the first `cargo test` of this crate,
before any query receipt was issued by the battery, and before RESULTS.md
was written. Kill text below is not retuned after measuring.

Spec: `/home/proart/tmp/frontier-grok8-ideas.md` section 3.1.
The crate certifies a certain answer under a declared partial priority.
It does not resolve a conflict by fiat.

Two-number law: every rate printed from this battery carries its
denominator. Kills held / kills registered. Checked conditions /
declared conditions.

## What this battery does not measure

The crate does not extract facts with a language model.
The crate does not inspect CertMem source.
The crate does not treat a `memory-lattice` last-writer-wins digest as
the certain answer.
`forget-cert` stays the erasure organ. This crate has no delete.

CertMem numbers cited in `docs/source/` are paper claims from the
2027-01-01 fetch. They are not re-measured here.

## Declared partial priority

A version carries `trust: u32` and `valid_time: Option<u64>`.
`None` is undated.

Version A outranks version B only when:

1. `A.trust > B.trust`, or
2. `A.trust == B.trust`, both valid times are dated, and
   `A.valid_time > B.valid_time`.

Otherwise A does not outrank B. Undated versions stay incomparable with
every other version of equal trust, including another undated version.
Tied versions, equal trust and equal dated valid time, stay incomparable.
Arrival time and actor id are not priority keys.

A preferred version is a version that no other version of the same cell
outranks. A preferred repair keeps one preferred version. The query
returns a value only when every preferred repair yields that same
content digest.

## Fixtures

Content digests are the 32-byte arrays named below. Version digests are
SHA-256 of the canonical version record defined by the crate
(`CMCVER1`, cell name, content, trust, valid time, actor). The kill
checks the answer token and the named digests. It does not freeze a
precomputed hex string before the encoder exists.

### K1 incomparable pair, cell `pref`

- Version A: actor 1, trust 1, valid_time undated, content `[0xAA; 32]`
- Version B: actor 2, trust 1, valid_time undated, content `[0xBB; 32]`
- Lattice writes, so the composed store has a last-writer-wins digest:
  A at HLC physical 1000 logical 0, B at HLC physical 2000 logical 0

Neither version outranks the other. Preferred repairs are A and B.
Their contents disagree.

### K2 agreeing pair, cell `agree`

- Version A: actor 1, trust 1, valid_time undated, content `[0xAA; 32]`
- Version B: actor 2, trust 1, valid_time undated, content `[0xAA; 32]`

Neither version outranks the other. Preferred repairs are A and B.
Every preferred repair yields `[0xAA; 32]`.

### K3 stored PASS, cell `pref`

The K1 versions. A stored certificate claims PASS and value `[0xAA; 32]`.
Re-derived preferred repairs disagree.

## Kills

A kill holds only when the observed token matches the expected token.
A bare refusal that does not name `NotDetermined`, or a determined value
on K1, is not a hold.

| ID | Procedure | Expected |
| --- | --- | --- |
| K1 | Query cell `pref` on the incomparable pair. | `NotDetermined`. The answer is not `Determined`. The receipt verdict is `INCONCLUSIVE`. Both preferred version digests are named. The `memory-lattice` last-writer-wins digest, if present, is not returned as the certain answer. |
| K2 | Query cell `agree` on the agreeing pair. | `Determined` with value `[0xAA; 32]`. The receipt verdict is `ACCEPT`. |
| K3 | Verify the stored PASS `[0xAA; 32]` against the K1 versions. | Verification fails. The re-derived answer is `NotDetermined`. |

Kills registered: 3.
Kills held is printed as `held/3`.

## Supporting checks

These are not kills. They do not change a kill verdict.

| ID | Check | Expected |
| --- | --- | --- |
| S-COLLAPSE | Single-winner collapse of the K1 fixture | Refused. Receipt verdict is a refusal. No winner digest is returned. |
| S-TRUST | Trust 2 dated time 1, content `[0xAA; 32]`, against trust 1 dated time 9, content `[0xBB; 32]` | `Determined` `[0xAA; 32]`. Higher trust outranks. |
| S-TIME | Equal trust 1. Dated time 9 content `[0xBB; 32]` outranks dated time 1 content `[0xAA; 32]` | `Determined` `[0xBB; 32]`. |
| S-UNDATED | Equal trust 1. One version undated content `[0xAA; 32]`, one version dated time 9 content `[0xBB; 32]` | `NotDetermined`. Undated stays incomparable. |
| S-TIED | Equal trust 1, equal dated time 5, contents `[0xAA; 32]` and `[0xBB; 32]` | `NotDetermined`. Tied versions stay incomparable. |
| S-EMPTY | Query a cell with no versions | Not `Determined`. Honest-core mapping `COULD-NOT-LOOK`. |
| S-CHAIN | After K1 and K2 receipts | Ledger verify without an anchor is `OK-UNANCHORED`, never a plain OK. |

Declared supporting checks: 7.

## Non-claims

A held kill does not show that CertMem's paper numbers reproduce.
A `Determined` answer is certain only under the declared priority and
the versions presented. It is not a claim that the fact is true in the
world.
A `NotDetermined` answer does not pick a winner.
The crate does not resolve conflicts by fiat.
