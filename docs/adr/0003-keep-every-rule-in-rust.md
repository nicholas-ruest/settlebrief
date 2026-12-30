# ADR 0003: Keep every rule in Rust

- Status: accepted (2026-12-29)

## Context
Coverage, ordering and pruning decide what a consultant may claim.

## Alternatives considered
Deriving statuses in TypeScript from raw data; a shared rules file.

## Decision
Rust emits a complete view (statuses, queue, labels, budget). TypeScript only renders it and sends commands.

## Tradeoffs and consequences
The view repeats data such as excerpt bodies, which costs bytes but removes a second source of truth.

## Validation
Contract drift check in scripts/validate.sh; web/tests/render.test.ts.
