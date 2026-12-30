# Settlebrief: final receipt (2026-12-29, slot 5, independently verified)

**Result: INCOMPLETE. Not deployed. Not a successful build under the nightly contract.**

## Why now, who uses it, what recurring problem
AI tools make proposal text cheap, so the scarce part is showing which requirement each claim answers and what proof supports it. A consultant starting a proposal has a solicitation and a library of past work, and checks requirements against that library by hand on every bid. Settlebrief extracts requirements, proposes eligible evidence, records the consultant's verdicts, keeps gaps visible and exports an editable outline. The "why now" is a judgement, not a measured market claim.

## Rotation eligibility
Compared with 16 successful ledger entries and the other slots' choices in [docs/selections.md](docs/selections.md). Caveat: slot 3 also uses starlark-rust; had it qualified first, that project would be barred here. The proposal domain also overlaps an earlier tender-addendum build.

## Concept and mechanism
A document-first editor: outline navigator, typeset outline, and an evidence margin where choosing a verdict visibly binds a source item to a requirement. A verdict is requested only if it can still change the answer, adapting [Farsight](https://arxiv.org/abs/2612.38503) (23 December 2026). No Farsight code is used and no novelty is claimed.

## Held-out result (synthetic, 500 scenarios each, 0 answer mismatches; reproduced by the verifier)
| Comparison | Baseline reads | App reads | Fewer |
|---|---|---|---|
| Outline vs stop at first support | 35,985 | 35,985 | **0%** |
| Bid screen order vs document order | 478 | 138 | 71.1% |
| Outline vs reading everything | 60,864 | 35,991 | 40.9% |

The outline result is not a tuning problem. With independent verdicts, binding preference order and exact answers, every candidate ranked above the k-th supporting one must be read, as must the k supporters, and stopping there reads exactly those. This is an argument, not a citation. A search of 22-29 December sources found no method that qualifies; it was keyword-based and partial. A winning mechanism needs a different product question (linked verdicts, or existence-only screening with likelihood estimates), which was not built tonight.

## Integrations
- Enterprise, 3 of 3: Meta starlark-rust 0.14.3 (`e6bcc4ef`), Anthropic buffa 0.10.0 (`bf467e17`), Microsoft monaco-editor 0.58.0 (`a310cd1f`). The verifier matched all three revisions to the upstream release tags.
- Official Ruvnet, **0 of 3**. The author's search record was incomplete; [the second pass](docs/selections.md#ruvnet-search-record) covers `rvm`, `ruflo` and `metaharness`. None was added, because none had a role that does real work here.

## Changed during verification
- Short requirement titles replace truncated ones in the outline navigator.
- The evidence card names the source, the requirement and the relation between them.
- The Export menu closes on Escape or an outside click and returns focus.
- Long unbroken text wraps. A verdict label that broke across two lines was fixed.
- **Data-loss defect fixed:** if the copy of unreadable saved work could not be set aside, the sample could be autosaved over the original. Restore rules moved from TypeScript to a Rust repository port; autosave now turns off in that case (ADR 0027).
- Corrected the package repository URL, and marked the preview-publishing ADR 0026 superseded.

These changes have tests but no separate reviewer. The earlier independent review and test writing covered the author's code ([docs/review.md](docs/review.md)).

## Implementation
21 Rust crates, 11 documented bounded contexts, 27 ADRs. 3,279 non-test Rust lines, 470 TypeScript lines, no handwritten JavaScript (87.5% Rust). MIT license. The crate and context counts are documented, but domain depth is **not** met.

## Validation
`./scripts/validate.sh`, run locally and by CI, exits nonzero.

| Stage | Result |
|---|---|
| inventory, SVG, format, warning-denied Clippy | pass |
| Rust tests, release build, docs, unsafe-code scan, RustSec | pass (RustSec: informational warnings only) |
| held-out benchmark, contract drift | pass |
| frontend install, WASM build, typecheck, lint, 5 unit tests, build, production dependency audit | pass |
| browser journeys and WCAG A/AA scan, desktop and mobile | 26 pass |
| release qualification | **FAIL, 3 gates** |

Unmet: three Ruvnet integrations; a qualifying frontier mechanism with a winning disjoint holdout; domain events and repository ports across contexts.

## Browser evidence
[Desktop](docs/screenshots/desktop.png), [mobile outline](docs/screenshots/mobile-outline.png), [mobile evidence](docs/screenshots/mobile-evidence.png), [Playwright trace](docs/evidence/desktop-bind-trace.zip). Regenerated from the production build and inspected. Their blob SHAs on `main` match the local files. Overflow, keyboard, focus return and the main editing journey were tested against a **local** production build only, because nothing is deployed.

## Exact receipt
- Validated source commit: `306910da4f06ae262ec0ad770ec750fb835b16e3` (default branch `main` when checked)
- Hosted run: [52671135177](https://github.com/nicholas-ruest/settlebrief-dream-machine-20261229/actions/runs/52671135177): `validate` failed at release qualification, `deploy` skipped
- Evidence artifact `evidence-306910da…`, digest `sha256:244dd155f9dd171ae978b4d85a5d800bc897f5934eaa0a29d7d801fcccf3ec6f`
- Live URL: none (Pages returns 404). Deployed SHA: none.
- The repository is public and loads anonymously.
- This receipt and a note in `docs/review.md` are a later documentation-only commit; its CI fails the same way by design.

Not counted as a delivery: no ledger entry and no Core Memory outcome.

## Limitations
- The live Core Memory service did not connect in the verification session; the saved retrieval from the start of the run was used. Prior builds were compared through their ledger records, not by opening their applications.
- Candidates are lexical and capped at 8 per requirement, so a gap means "no eligible match found". Eligibility rules are conditions only. No PDF or Word import. Page counts are estimates. The WebAssembly is about 4 MB. No real consultant has used or measured it.
