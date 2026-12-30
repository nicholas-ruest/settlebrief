# ADR 0005: Explicit headings instead of layout guessing

- Status: accepted (2026-12-29)

## Context
PDF and Word structure extraction is unreliable.

## Alternatives considered
Parsing PDF or DOCX uploads; heuristic heading detection.

## Decision
Accept pasted text with '## number title' headings and an optional page limit; reject duplicates and heading-less input.

## Tradeoffs and consequences
One manual step on import. Errors are explicit instead of silently wrong sections.

## Validation
crates/solicitation tests.
