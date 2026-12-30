# Cooldown and peer comparison (2026-12-29, 21:31 EST)

Compared against the 16 successful ledger entries and the manifests of the other four slots on disk tonight.

| Selection | Cooldown rule | Result |
|---|---|---|
| Meta `starlark-rust` | project 30, org 3 successes | Not in any success entry. Slot 3 uses it too; if slot 3 qualified first, this would be barred. Neither has qualified. |
| Anthropic `buffa` | same | Not in any success entry (appeared in an incomplete 12-25 build). |
| Microsoft `monaco-editor` | same | Project unused; organization not in the last 3 successes. |
| Workflow | 20 successes | Outline assembly is distinct from the 12-15 tender-addendum impact planner, but the proposal domain overlaps. |
| Mechanism | 20 successes | Settled-answer pruning not used before. |
| Visualization | 20 successes | Typeset outline with evidence margin not used before. |

Peer slots' observed choices: slot 1 RuVector DAG and RVF crates, lol-html; slot 2 lol-html, SWC parser; slot 3 starlark, Amazon Ion, rvm-witness, RuCelium notary; slot 4 not read.

## Ruvnet search record

Excluded by the 10-success cooldown: RuVector, ruv-FANN, sublinear-time-solver, midstream, ruGraph, rufield, RuView, FACT, retort, autogenous, bmssp, rvQR, Rash, dspy.ts, code-mesh, and others named in those entries.
Inspected and rejected for lack of an honest role: `worldgraph` (spatial sensing graph), `ai-text-watermark` (needs a watermark key), `rultra-witness` (event type fixed to sensor readings and genome promotion), `rucelium-notary` (sensor evidence batches; already used by slot 3), `Polymath` (mathematics research, bundled SQLite), `ruflo`, `metaharness`, `dream-machine` (TypeScript agent tooling with nothing to run in a static browser app).

### Second pass (independent verification, 22:20 EST)

The list above was incomplete. `ruflo`, `metaharness` and `dream-machine` last shipped 11 successes ago, so they are outside the 10-success window, and `rvm` has never shipped.

| Candidate | Finding |
|---|---|
| `rvm-witness` 0.1.1 (`ruvnet/rvm`) | Considered for a verdict history. In the published source, `verify_chain` recomputes each record hash from the previous chain value and the sequence number only, not the record's contents. An unsigned history would detect missing or reordered entries but not edited ones, which the saved file's checksum already covers better. Not added. |
| `ruflo-kernel` (`ruvnet/metaharness`) | An agent-harness kernel (MCP registration, hooks, routing, claims). Nothing in a document workflow needs it. |
| `ruflo` Rust crates | An authorization/transport adapter with a stubbed transport, and a watermark snapshot marked non-canonical. |
| `dream-machine`, `agenticow` | TypeScript and JavaScript; this application runs no JavaScript domain logic. |
