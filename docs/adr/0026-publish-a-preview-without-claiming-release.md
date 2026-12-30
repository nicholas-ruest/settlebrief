# ADR 0026: Publish a preview without claiming release

- Status: superseded (2026-12-29, 22:30 EST)

The run instruction now requires deployment only when every gate passes. CI enforces that: no preview is published.

## Context
The full run contract needs three Ruvnet integrations, which no honest runtime role supplies here.

## Alternatives considered
Adding token dependencies to fill the count; withholding any public demo.

## Decision
Deploy the working application, state the shortfalls in README and receipt, and do not add it to the success ledger.

## Tradeoffs and consequences
The repository is public but not a counted success.

## Validation
README status section and FINAL.md.
