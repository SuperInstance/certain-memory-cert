# CertMem, arXiv:2612.24625

Label: [verified-by-fetch]
Fetched: 2027-01-01
Submitted: 2026-12-15
URLs: https://arxiv.org/abs/2612.24625 and https://arxiv.org/html/2612.24625
Code claimed at: https://github.com/EonHao/CertMem

This note records what the fetched pages say. The numbers are paper
claims. They were not re-measured in this crate. The GitHub fetch showed
the repository exists, 0 stars, and no README body. The code was not
inspected.

## What the paper claims

Certain answers from inconsistent-database theory. A value is returned
only if it holds in every preferred repair; otherwise the answer is
undetermined.

The paper claims soundness, and maximality under stated conditions, and
polynomial time for a fixed rooted path query under keys, deletions, and
rules with at most one source per key.

Paper claims on the fetched pages:

- most accurate or tied in 7 of 9 settings
- the only method under 15% wrong answers in all 18 settings of Table 1
- FC-PO wrong-answer rate below 3% up to 262K tokens
- MEME 84.3–94.7% correct with 4.1–6.8% wrong
- replaying extracted FC-PO facts in three write orders leaves CertMem
  answers unchanged, while newest-by-arrival changes 47.1% of its answers

## How this crate uses the paper

The certain-answer rule is the reason a converged store still must not
answer when preferred repairs disagree. This crate implements that
refusal over a small version set and a declared partial priority. It
does not reproduce the paper's evaluation, and it does not run the
claimed code.
