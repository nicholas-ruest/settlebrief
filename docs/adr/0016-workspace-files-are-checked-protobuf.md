# ADR 0016: Workspace files are checked protobuf

- Status: accepted (2026-12-29)

## Context
Saved work must reopen exactly and fail clearly if damaged.

## Alternatives considered
JSON files; zip archives.

## Decision
Encode with anthropics/buffa behind a magic header, version and SHA-256 checksum; compile the schema with protox so no protoc is needed.

## Tradeoffs and consequences
Files are not human readable. The checksum detects damage, not deliberate forgery.

## Validation
crates/codec tests.
