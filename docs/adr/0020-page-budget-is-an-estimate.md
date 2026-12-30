# ADR 0020: Page budget is an estimate

- Status: accepted (2026-12-29)

## Context
Page limits shape outlines before layout exists.

## Alternatives considered
Rendering pages; ignoring length.

## Decision
Charge 0.25 page per requirement plus each cited item once, and split the limit by points.

## Tradeoffs and consequences
Not a layout engine; the number is a planning hint.

## Validation
crates/budget test.
