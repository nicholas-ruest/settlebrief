# ADR 0014: Screening reads thin rows first

- Status: accepted (2026-12-29)

## Context
A blocking gap should surface with the fewest reads.

## Alternatives considered
Document order for both goals; points-weighted order.

## Decision
Screen orders asks by fewest remaining candidates; outline keeps document order.

## Tradeoffs and consequences
The held-out benchmark reads in document order, so it does not measure this scheduling choice.

## Validation
crates/review test: screen_reads_the_thinnest_row_first.
