# ADR 0010: Bound rule evaluation

- Status: accepted (2026-12-29)

## Context
A rule is untrusted input that runs on the user's machine.

## Alternatives considered
Trusting the rule; running it in a worker with a timer.

## Decision
No load statements; limits of 200k ticks, 16 MiB heap, depth 32 and 4,000 bytes of source; result must be a bool.

## Tradeoffs and consequences
A legitimate but expensive rule is rejected.

## Validation
crates/eligibility test: rejects_non_bool_load_and_runaway.
