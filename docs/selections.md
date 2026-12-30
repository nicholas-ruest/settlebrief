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
