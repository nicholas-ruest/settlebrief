# ADR 0013: A separate bid screen goal

- Status: accepted (2026-12-29)

## Context
Early in a pursuit the question is whether to bid, not what to cite.

## Alternatives considered
Only an outline mode; a numeric bid score.

## Decision
Screen asks whether every mandatory requirement can be fully supported; one exhausted row decides no.

## Tradeoffs and consequences
Partial support does not count. Lexical recall limits mean the answer is advice, not a decision.

## Validation
crates/settlement test: failed_mandatory_row_settles_the_screen.
