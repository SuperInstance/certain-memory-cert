# Local-first frontier facts used as context

These notes are context for the memory lane. This crate does not depend
on Automerge, Loro, or Braid. The facts below were fetched for the
2027-01-01 frontier report and are labeled as that report labeled them.

## Automerge signed history

Label: [verified-by-fetch]
Fetched: 2027-01-01
Release: Automerge JS 3.6.0, published 2026-12-18T15:52:16Z
URL: https://github.com/automerge/automerge/releases/tag/js/automerge-3.6.0

The release adds experimental attested mode. Documents sign history
with Ed25519. Merge between attested documents moves published history
only. Merge of an attested document with an unattested one throws.

Label: [verified-by-fetch]
Fetched: 2027-01-01
URL: https://crates.io/api/v1/crates/automerge

Max version 0.13.0, published 2026-12-18T15:31:34Z, `rust_version`
1.90.0. House MSRV for this certificate is 1.70. The Automerge crate
is not a dependency.

## Other local-first systems

Label: [verified-by-fetch]
Fetched: 2027-01-01
URL: https://streams.loro.dev/

The Loro Streams product page labels the product Alpha.

Label: [verified-by-fetch]
Fetched: 2027-01-01
URL: https://datatracker.ietf.org/doc/draft-toomim-httpbis-braid-http/

Braid-HTTP is an Internet-Draft, last updated 2026-11-02, intended
status Informational. It is a draft.

## How this crate uses these facts

Signed published history is a different certificate
(`attested-join-cert` in the frontier report). This crate answers a
query over versions already present. It does not verify author
signatures, and it does not sync documents.
