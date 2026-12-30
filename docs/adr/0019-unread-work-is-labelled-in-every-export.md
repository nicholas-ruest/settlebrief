# ADR 0019: Unread work is labelled in every export

- Status: accepted (2026-12-29)

## Context
A skeleton can be mistaken for a checked response.

## Alternatives considered
Omitting open items; a single disclaimer.

## Decision
Each requirement heading carries its status, including UNREVIEWED: do not submit.

## Tradeoffs and consequences
Exports of unfinished work look alarming by design.

## Validation
crates/outline test: open_entries_are_flagged_and_sections_grouped.
