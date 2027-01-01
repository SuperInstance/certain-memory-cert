# Changelog

## 0.1.0

- Keep every memory version that no other version outranks under a
  declared partial priority: trust, then valid time.
- Leave undated or tied versions incomparable.
- Return a query value only when every preferred repair yields that
  value. Otherwise return `NotDetermined` and name the disagreeing
  version digests.
- Write the query refusal on a `receipt-ledger` 0.1.0 chain.
- Refuse a single-winner collapse of an incomparable disagreeing fixture.
- Fail verification of a stored PASS when re-derived repairs disagree.
- Compose `memory-lattice` 0.1.0 without treating its last-writer-wins
  digest as the certain answer.
- Unpublished. `publish = false`.
