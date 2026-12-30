# ADR 0024: Load Monaco only for the rule editor

- Status: accepted (2026-12-29)

## Context
The rule needs syntax colouring and error lines, but the editor is large.

## Alternatives considered
A textarea; CodeMirror; loading Monaco at start.

## Decision
Use microsoft/monaco-editor, imported on first opening of the Eligibility rule tab.

## Tradeoffs and consequences
A 2.8 MB chunk on that action. Without Monaco the rule would be a plain textarea.

## Validation
Journey: rule editor rejects a broken rule and applies a stricter one.
