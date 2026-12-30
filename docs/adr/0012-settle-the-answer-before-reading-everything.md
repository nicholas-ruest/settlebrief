# ADR 0012: Settle the answer before reading everything

- Status: accepted (2026-12-29)

## Context
Reading is the expensive step. Farsight (arXiv:2612.38503, 2026-12-23) computes a value only if it can change a query result.

## Alternatives considered
Read every eligible pair; stop at the first match by search rank.

## Decision
A pair is needed only if marking it Supports would change the cited set. The idea is adapted to a top-k over an ordered three-value domain; no upstream code is used.

## Tradeoffs and consequences
The guarantee covers which pairs are read, never whether a verdict is right. The idea itself is classical certain-answer reasoning.

## Validation
crates/settlement test: unnecessary_cells_cannot_change_the_answer (exhaustive for width 4).
