# StateFuse, arXiv:2607.05844

Label: [verified-by-fetch]
Fetched: 2027-01-01
Submitted: 2026-07-07
URL: https://arxiv.org/abs/2607.05844
Code claimed at: https://github.com/nZiben/statefuse

This note records what the fetched page says. The numbers are paper
claims. The claimed repository was not inspected on the scout.

## What the paper claims

Conflict-preserving memory contract on standard OpSet/CRDT merge. The
paper says it introduces no new join algebra. Resolvers operate at
projection time and cannot rewrite replicated state.

On a 282-question MemoryAgentBench conflict slice, the compared methods
tie on answer accuracy at 97.5%. Conflict-preserving surfaces keep
contradictions visible; collapsed surfaces do not. Under conservative
abstention the paper reports 64.9% accuracy and 2.1% false certainty
on those 282 questions.

The paper's own scope is contradiction surfacing, abstention, and
auditable correction.

## How this crate uses the paper

StateFuse keeps conflicts visible and does not compute certain answers.
`certain-memory-cert` is the other refusal: answer only when every
preferred repair agrees. The two claims stay distinct. This crate does
not re-measure the 282-question slice.
