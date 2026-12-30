# ADR 0008: Lexical retrieval proposes, people judge

- Status: accepted (2026-12-29)

## Context
Candidate pairs must be found locally and explainably.

## Alternatives considered
Downloading an embedding model; sending text to an API.

## Decision
BM25 over evidence title and body, eight candidates per requirement.

## Tradeoffs and consequences
Synonyms are missed, so a reported gap means no eligible lexical match, not proof of absence. This is the largest recall limit.

## Validation
crates/retrieval tests.
