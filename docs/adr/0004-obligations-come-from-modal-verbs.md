# ADR 0004: Obligations come from modal verbs

- Status: accepted (2026-12-29)

## Context
Requirements must be extracted without a model and predictably.

## Alternatives considered
A trained classifier; manual tagging of every sentence.

## Decision
shall, must and required are mandatory; should, may, desirable and preferred are desirable.

## Tradeoffs and consequences
Misses obligations phrased as tables or imperatives. Users can edit the source text to correct it.

## Validation
crates/requirements tests: classifies_and_scores.
