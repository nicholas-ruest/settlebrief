# ADR 0007: Identity is a content digest

- Status: accepted (2026-12-29)

## Context
A verdict about one wording must not silently apply to another.

## Alternatives considered
Keying by requirement number or evidence id.

## Decision
Judgments are keyed by SHA-256 of requirement text and of evidence content plus provenance.

## Tradeoffs and consequences
Any edit, even a typo fix, makes that pair unread again.

## Validation
crates/workspace test: failed_revision_keeps_state_and_edits_void_verdicts.
