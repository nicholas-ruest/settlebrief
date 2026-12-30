# ADR 0025: Ship the patched DOMPurify inside Monaco

- Status: accepted (2026-12-29)

## Context
Monaco 0.58.0 vendors DOMPurify 3.4.17, which has published advisories; an npm override alone would not change the bundle.

## Alternatives considered
Ignoring it as unreachable; downgrading Monaco.

## Decision
Redirect Monaco's internal import to dompurify 3.5.2 at build time and assert the bundle contents.

## Tradeoffs and consequences
The alias must be rechecked on each Monaco upgrade.

## Validation
scripts/validate.sh greps the built bundle.
