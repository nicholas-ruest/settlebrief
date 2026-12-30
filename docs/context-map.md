# Context map

Upstream contexts feed downstream ones; no context calls back up.

```mermaid
flowchart LR
  S[Solicitation] --> R[Requirements]
  E[Evidence library] --> T[Retrieval]
  R --> T --> P[Eligibility<br/>Starlark ACL]
  P --> B[Board read model]
  J[Judgment ledger] --> B
  B --> X[Settlement] --> C[Coverage] --> V[Review queue]
  C --> O[Outline] --> G[Page budget] --> D[DOCX / Markdown]
  J --> W[Workspace aggregate] --> K[Codec: buffa file ACL]
  W --> B
  O --> A[App command boundary] --> M[WASM] --> U[TypeScript view]
```

| Context | Language | Consistency boundary | Invariant | Crate and test |
|---|---|---|---|---|
| Solicitation | section, page limit | `Solicitation` | section numbers are unique | `solicitation` · rejects_duplicates_and_headingless_text |
| Requirements | obligation, points | `Requirement` | identity follows the sentence digest | `requirements` · classifies_and_scores |
| Evidence | item, provenance | evidence library | ids unique, every item has a body | `evidence` · rejects_malformed_items |
| Eligibility | rule, excluded | one bounded evaluation | result is boolean under limits | `eligibility` · rejects_non_bool_load_and_runaway |
| Judgment | verdict, ledger | `Ledger` | verdicts bind to both digests | `judgment` · record_replaces_and_retracts |
| Settlement | needed, settled | `Row` | unneeded cells cannot change the answer | `settlement` · unnecessary_cells_cannot_change_the_answer |
| Coverage | covered, gap, open | `Coverage` | unread is never "covered" while it matters | `coverage` · statuses_follow_final_evidence |
| Review | ask, effort | queue | one next ask per open row | `review` · screen_reads_the_thinnest_row_first |
| Outline | part, entry, citation | `Outline` | open work is labelled | `outline` · open_entries_are_flagged_and_sections_grouped |
| Budget | estimate, target | `Budget` | each cited item charged once | `budget` · shared_evidence_is_charged_once_and_limit_checked |
| Workspace | command, history | `Workspace` | a rejected command changes nothing | `workspace`, `app` · rejected_input_preserves_accepted_state |

Known depth gaps: only the Workspace aggregate raises domain events
(`sb_workspace::Event`); the other contexts raise none, and only the Workspace context defines a
repository port trait.
