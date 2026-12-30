# 🧭 Settlebrief

**Build a solicitation response outline with cited proof, and read only the evidence that can still change it.**

No account, nothing uploaded · MIT · **No live demo yet:** deployment is blocked until every release gate passes.

A consultant starting a proposal has a solicitation and a library of past work. The slow, error-prone part is checking every requirement against every plausible item. Settlebrief extracts the requirements, proposes candidates, applies your firm's eligibility rule, and then asks you about a pair only if your answer could change what gets cited. (For outlines that is the same as stopping at the first support; see the measurements.) Gaps and unread work stay labelled, and the outline exports to Word or Markdown.

> **Status: INCOMPLETE. CI fails on purpose at the release qualification step.** The nightly build contract this comes from requires three Ruvnet integrations; this application has none, because no eligible project had an honest runtime role. Other shortfalls are listed under [Limits](#limits-and-non-claims).

![Desktop: a citation bound under a requirement](docs/screenshots/desktop.png)

## Integrations

### Enterprise open source

| Project | Maintainer · license | Release · revision | What it does here · where | Tested accept / reject | Without it |
|---|---|---|---|---|---|
| [starlark-rust](https://github.com/facebook/starlark-rust) | Meta · Apache-2.0 | 0.14.3 · `e6bcc4ef` | Runs the firm's eligibility rule · `crates/eligibility/src/lib.rs` | `filters_by_year` / `rejects_non_bool_load_and_runaway` | No programmable rule; every lexical match must be read |
| [buffa](https://github.com/anthropics/buffa) | Anthropic · Apache-2.0 | 0.10.0 · `bf467e17` | Encodes saved workspaces and the autosave · `crates/codec` | `round_trips_and_rejects_tampering` / `rejects_future_version` | No save, reopen or restore |
| [monaco-editor](https://github.com/microsoft/monaco-editor) | Microsoft · MIT | 0.58.0 · `a310cd1f` | Edits the rule with syntax colour and error lines · `web/src/editor.ts` | browser journey `rule editor rejects a broken rule and applies a stricter one` | The rule would be a plain textarea |

### Official Ruvnet

| Project | Role |
|---|---|
| none | **0 of 3 required.** Some projects were inside the reuse cooldown; the eligible ones inspected had no role this application needs ([record](docs/selections.md#ruvnet-search-record)). |

## How it works

![Only reading that can change the answer](docs/explainers/settlement.svg)
![A verdict binds proof to a requirement](docs/explainers/binding.svg)
![One missing mandatory proof settles the screen](docs/explainers/bid-screen.svg)
![Edited sources cannot keep old verdicts](docs/explainers/invalidation.svg)

```mermaid
flowchart LR
  A[Solicitation text] --> B[Requirements]
  C[Evidence library] --> D[BM25 candidates]
  B --> D --> E[Starlark rule]
  E --> F[Settlement: what still needs reading]
  G[Your verdicts] --> F --> H[Outline] --> I[Word / Markdown]
```

On a phone the same work is split into Contents, Outline and Evidence.

<img src="docs/screenshots/mobile-outline.png" alt="Mobile outline view" width="270"> <img src="docs/screenshots/mobile-evidence.png" alt="Mobile evidence view after binding" width="270">

A [Playwright trace](docs/evidence/desktop-bind-trace.zip) of binding a citation on desktop opens with `npx playwright show-trace`. Its stack file and WebAssembly body were removed because they held build-machine paths.

## Settlement: what was measured

The idea comes from [Farsight](https://arxiv.org/abs/2612.38503) (Colaco, Pandey, Chakraborty and Mehrotra, 23 December 2026): compute an expensive value only if it can still change the query result. Here the expensive value is a person's verdict. No Farsight code is used.

**The honest result: in outline mode this adds nothing over common sense.** Reading in preference order and stopping at the first support needs exactly as many reads. What does help is the order the bid screen asks in.

| Held-out comparison (synthetic, 500 scenarios each) | Baseline reads | App reads | Fewer |
|---|---|---|---|
| Outline vs **stop at first support** (seeds 200000–200499) | 35,985 | 35,985 | **0%** |
| Bid screen, thinnest row first vs document order (same seeds) | 478 | 138 | 71.1% |
| Outline vs reading everything (seeds 90000–90499) | 60,864 | 35,991 | 40.9% |
| Bid screen vs reading everything (same seeds) | 60,864 | 494 | 99.2% |

There were 0 answer mismatches. Both sets of thresholds were written in `bench.toml` before their seeds were run; the second was added because the first baseline was too weak. The generator often produces mandatory requirements with no candidates, which flatters the screen. The benchmark does not exercise retrieval or the rule, and measures no real consultant.

- **Invariant:** for any values of skipped pairs, the cited set (outline) or yes/no answer (screen) matches reading every eligible pair. Checked exhaustively for rows of width 4.
- **Cost:** linear in candidate pairs.
- **Why outlines cannot do better:** if verdicts are independent, preference order is binding and the answer must be exact, then every candidate ranked above the k-th supporting one has to be read (any of them might be a better citation), as do the k supporters. Stopping at the k-th support reads exactly those. Saving reads would need linked verdicts or a weaker goal.

## Set up and verify

Needs Rust 1.99.1 (pinned), Node 22, `wasm-pack`, `cargo-audit`, `unzip` and `xmllint` (`libxml2-utils` on Ubuntu).

```bash
cd web && npm ci && npm run wasm && npm run dev     # run locally
cd web && npx playwright install chromium           # once, for browser tests
./scripts/validate.sh                               # the one fixed validation command
```

`validate.sh` runs inventory and SVG checks, format, warning-denied Clippy, tests, release build, docs, the unsafe-code scan, RustSec, the held-out benchmark, contract drift, then a locked frontend install, WASM build, typecheck, lint, unit tests, production build, production dependency audit, the browser journeys with an automated WCAG A/AA scan, and finally release qualification. CI runs the same command on each commit and deploys only if it passes, including the release qualification in `qualification.toml`.

## Layout

21 Rust crates, 11 [bounded contexts](docs/context-map.md) and 27 [decision records](docs/adr/README.md). `python3 scripts/inventory.py` prints the counts: 3,279 non-test Rust lines, 470 TypeScript presentation lines, no handwritten JavaScript.

## Privacy and security

Documents never leave the browser; the content security policy limits connections to the site's own origin. The outline autosaves to `localStorage` on this device, so clear site data on a shared computer. Pasted text, rules and saved files are size-bounded; rules are restricted to conditions and also run under tick, heap and depth limits; a rejected input leaves the accepted outline as it was. Saved files carry a checksum that detects damage, not forgery. All sample data is invented.

## Limits and non-claims

- Candidates are lexical and capped at the 8 most relevant eligible items per requirement. A synonym can be missed, so a gap means "no eligible match found", not "no proof exists".
- An eligibility rule is one function of conditions and returns: no loops, assignment or repetition, so that a pasted rule cannot freeze or crash the page.
- A bid screen needs at least one mandatory requirement, and it is advice, not a decision.
- Requirements come from modal verbs in pasted text. PDF and Word import are not supported.
- Page estimates are planning hints, not layout.
- Only the Workspace aggregate raises domain events, and the only repository port is for the workspace, so the domain-depth target is only partly met.
- `cargo audit` reports 13 informational warnings (unmaintained or unsound transitive crates) and no vulnerabilities.
- Eligibility and protobuf tooling make the WebAssembly about 4 MB (1.5 MB gzipped).
- Settlement is a known certain-answer idea applied to a review workflow. No novelty or "first" claim is made.
- Nothing here judges whether a verdict is correct or whether a response will win.

## License

[MIT](LICENSE). Third-party components keep their own licenses.
