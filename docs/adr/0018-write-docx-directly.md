# ADR 0018: Write DOCX directly

- Status: accepted (2026-12-29)

## Context
Consultants finish responses in Word.

## Alternatives considered
A JavaScript DOCX library; HTML download renamed to .doc.

## Decision
Emit a minimal OOXML package with a stored ZIP, fixed timestamps and escaped text.

## Tradeoffs and consequences
No images, tables or templates; uncompressed output.

## Validation
crates/docx tests; export journey checks the package signature.
