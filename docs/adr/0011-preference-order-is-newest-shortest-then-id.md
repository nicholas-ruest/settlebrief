# ADR 0011: Preference order is newest, shortest, then id

- Status: accepted (2026-12-29)

## Context
Pruning is only exact against a fixed order for equally strong evidence.

## Alternatives considered
Order by retrieval score; let users drag to reorder.

## Decision
Cite by verdict strength, then newer year, fewer pages, id.

## Tradeoffs and consequences
A consultant who prefers an older, richer case must lower it via the rule or sources.

## Validation
crates/board test: policy_excludes_and_preference_orders.
