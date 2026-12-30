# ADR 0001: Build outline assembly, not amendment tracing

- Status: accepted (2026-12-29)

## Context
Consultants must turn a solicitation into a response skeleton with proof behind each claim. An earlier build in this series already traces tender addenda to affected answers.

## Alternatives considered
An addendum impact view; an AI draft writer; a compliance matrix spreadsheet export.

## Decision
Scope the product to assembling the first outline and showing exactly which requirements have proof.

## Tradeoffs and consequences
No prose generation, so nothing can be invented on the firm's behalf. The consultant still writes the response.

## Validation
web/e2e/journeys.spec.ts: build the whole outline and export it.
