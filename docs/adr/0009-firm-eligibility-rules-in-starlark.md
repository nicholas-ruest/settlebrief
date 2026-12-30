# ADR 0009: Firm eligibility rules in Starlark

- Status: accepted (2026-12-29)

## Context
Firms differ on what evidence may be offered (age, kind, sector).

## Alternatives considered
Fixed filter form; JavaScript expressions; a custom mini-language.

## Decision
Use facebook/starlark-rust with a function eligible(req, ev).

## Tradeoffs and consequences
Adds roughly megabytes of WebAssembly. Python-like syntax must be learned.

## Validation
crates/eligibility test: filters_by_year.
