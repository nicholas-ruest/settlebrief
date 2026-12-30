# ADR 0017: Loading re-derives everything

- Status: accepted (2026-12-29)

## Context
A saved file could claim statuses the sources do not justify.

## Alternatives considered
Storing computed statuses in the file.

## Decision
Files hold sources, verdicts and notes only; candidates and statuses are recomputed on load.

## Tradeoffs and consequences
A future retrieval change can alter which verdicts are visible.

## Validation
crates/workspace test: save_load_preserves_judgments.
