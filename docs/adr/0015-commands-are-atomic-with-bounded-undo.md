# ADR 0015: Commands are atomic with bounded undo

- Status: accepted (2026-12-29)

## Context
Rejected input must not destroy work.

## Alternatives considered
Mutating in place; browser history.

## Decision
Clone, apply, validate, then swap. Keep the last 50 accepted states for Undo.

## Tradeoffs and consequences
Memory grows with library size; undo history does not survive a reload.

## Validation
crates/app tests: rejected_input_preserves_accepted_state and undo_returns_to_the_previous_accepted_state.
