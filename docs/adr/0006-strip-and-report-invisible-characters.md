# ADR 0006: Strip and report invisible characters

- Status: accepted (2026-12-29)

## Context
Text pasted from PDFs carries zero-width and bidirectional controls that break matching and can mislead readers.

## Alternatives considered
Keeping bytes verbatim; rejecting the whole document.

## Decision
Remove invisible and control characters before parsing and show the count for the solicitation.

## Tradeoffs and consequences
Exports differ from the pasted bytes where hidden characters existed.

## Validation
crates/text test: hidden_characters_are_counted.
