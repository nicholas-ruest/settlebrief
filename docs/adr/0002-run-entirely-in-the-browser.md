# ADR 0002: Run entirely in the browser

- Status: accepted (2026-12-29)

## Context
Solicitations and past-performance text are commercially sensitive.

## Alternatives considered
A hosted Rust API with accounts; a desktop binary.

## Decision
Compile the Rust workspace to WebAssembly and ship static files. No server receives documents.

## Tradeoffs and consequences
No sharing or multi-user editing; storage is one browser profile plus saved files. CSP limits connections to the same origin.

## Validation
Browser journeys fail on any unexpected request error; index.html carries the CSP.
