# 0027. Reopen rules live behind a repository port

Status: accepted (2026-12-29)

## Context
Autosave, restore and the unreadable-copy rule were written in TypeScript. That put a
workflow rule outside Rust, and it had a defect: if setting the unreadable copy aside
failed, the sample was still autosaved over the only original.

## Alternatives considered
- Patch the TypeScript condition. The rule would stay outside the domain and its tests.
- Use IndexedDB. More capacity, but asynchronous and a larger change than the defect needs.

## Decision
`sb_workspace::WorkspaceRepository` is the port. `restore`, `reopen` and `store` hold
the rules. `sb-wasm` adapts browser `localStorage` and decides nothing. If the copy
aside fails, the session turns autosave off.

## Tradeoffs and consequences
The WebAssembly module now calls browser storage. A blocked or full store leaves the
person with "Save file" only. The stored format is unchanged.

## Validation
`sb-app` tests `repository_resumes_stored_work` and
`unreadable_work_is_never_the_only_copy_overwritten`; browser journeys for the failed
copy and for the second tab.
