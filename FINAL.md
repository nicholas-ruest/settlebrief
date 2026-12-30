# Settlebrief: final receipt (2026-12-29, slot 5)

**Result: INCOMPLETE. Not deployed. Not a successful build under the nightly contract.**

## Why now, who uses it, what recurring problem
AI tools make proposal text cheap, so the scarce part is showing which requirement each claim answers and what proof supports it. A consultant starting a proposal has a solicitation and a library of past work, and checks requirements against that library by hand on every bid. Settlebrief extracts requirements, proposes eligible evidence, records the consultant's verdicts, keeps gaps visible and exports an editable outline. The "why now" is a judgement, not a measured market claim.

## Rotation eligibility
Compared with 16 successful ledger entries and the other slots' choices in [docs/selections.md](docs/selections.md). Caveat: slot 3 also uses starlark-rust; had it qualified first, that project would be barred here. The proposal domain also overlaps an earlier tender-addendum build.

## Concept and mechanism
A document-first editor: outline navigator, typeset outline, and an evidence margin where choosing a verdict visibly binds a source item to a requirement. A verdict is requested only if it can still change the answer, adapting [Farsight](https://arxiv.org/abs/2612.38503) (23 December 2026). No Farsight code is used and no novelty is claimed.

## Held-out result (synthetic, 500 scenarios each, 0 answer mismatches)
| Comparison | Baseline reads | App reads | Fewer |
|---|---|---|---|
| Outline vs stop at first support | 35,985 | 35,985 | **0%** |
| Bid screen order vs document order | 478 | 138 | 71.1% |
| Outline vs reading everything | 60,864 | 35,991 | 40.9% |

The mechanism does not beat a sensible baseline for outlines. This is why the frontier gate is unmet.

## Integrations
- Enterprise, 3 of 3: Meta starlark-rust 0.14.3 (`e6bcc4ef`), Anthropic buffa 0.10.0 (`bf467e17`), Microsoft monaco-editor 0.58.0 (`a310cd1f`). Accept, reject and removal behaviour are tabled in the [README](README.md).
- Official Ruvnet, **0 of 3**: no eligible project had an honest runtime role.

## Implementation
21 Rust crates, 11 bounded contexts, 26 ADRs. 3,095 non-test Rust lines, 469 TypeScript presentation lines, no handwritten JavaScript. Rust compiles to WebAssembly; the page runs entirely in the browser. MIT license.

An independent reviewer and a separate test writer found defects that were then fixed ([docs/review.md](docs/review.md)). The fixes were not re-reviewed.

## Validation
One command, `./scripts/validate.sh`, locally and in CI. Exit status is nonzero.

| Stage | Result |
|---|---|
| inventory, SVG, format, warning-denied Clippy | pass |
| Rust tests, release build, docs, unsafe-code scan, RustSec | pass (RustSec: informational warnings only) |
| held-out benchmark, contract drift | pass |
| frontend install, WASM build, typecheck, lint, unit tests, build, production dependency audit | pass |
| browser journeys and WCAG A/AA scan, desktop and mobile | 18 pass |
| release qualification | **FAIL, 3 gates** |

Unmet: three Ruvnet integrations; a fresh frontier mechanism with a winning disjoint holdout; domain events and repository ports across contexts.

## Browser evidence
[Desktop](docs/screenshots/desktop.png) · [mobile outline](docs/screenshots/mobile-outline.png) · [mobile evidence](docs/screenshots/mobile-evidence.png) · [Playwright trace](docs/evidence/desktop-bind-trace.zip) (stack file and WebAssembly body removed). The blob SHAs of these four files on `main` matched the local files.

## Exact receipt
- Validated source commit: `0b29668a160a25c0c12d3e06971cacdce85cb7d8`
- Hosted run: [52667094465](https://github.com/nicholas-ruest/settlebrief-dream-machine-20261229/actions/runs/52667094465): `validate` failed at release qualification, `deploy` skipped
- Evidence artifact `evidence-0b29668a…`, digest `sha256:b054d5511edb2a79c35de94446a0b574a7643209db408ae14fbe4001a74183f3`
- Live URL: none (Pages returns 404). Deployed SHA: none.
- Adding this receipt creates a later, documentation-only commit whose CI fails the same way by design.

## Limitations
Candidates are lexical and capped at 8 per requirement, so a gap means "no eligible match found". Eligibility rules are conditions only. No PDF or Word import. Page counts are estimates. The WebAssembly is about 4 MB (1.5 MB gzipped). No real consultant has used or measured it. See [README](README.md#limits-and-non-claims).
