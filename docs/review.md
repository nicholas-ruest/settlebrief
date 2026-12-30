# Independent review and test writing (2026-12-29)

A read-only reviewer agent and a separate test-writer agent, neither of which wrote the implementation, examined the application. The test writer worked in a private copy.

| Finding | From | Fix | Regression check |
|---|---|---|---|
| Top-8 candidate cut ran before the eligibility rule, producing false gaps | reviewer | rule first, then cap; hidden count shown | board `rule_runs_before_the_candidate_cap` |
| Hard-wrapped lines and "U.S." truncated requirements | both | paragraph rejoin, abbreviation handling | requirements `wrapped_lines_and_abbreviations_stay_whole` |
| A pasted rule could crash or freeze the engine | both | rules limited to one function of conditions | eligibility `rejects_non_bool_load_and_runaway`, `tests/hostile.rs` |
| Unreadable saved work was overwritten | reviewer | kept under a backup key | browser journey |
| A second tab overwrote the first | reviewer | adopt the other tab's state | not covered by an automated test |
| A held number key recorded unread verdicts | reviewer | ignore repeats; shortcuts only inside the evidence panel | keyboard journey |
| Notes lost or a click swallowed | reviewer | character limit; no redraw on note save | browser journey |
| Identical sentences shared notes and verdicts | both | identity includes section and occurrence | requirements test |
| Plural forms caused false gaps | reviewer | plural folding, softer wording | text test |
| Bid-screen export could cite a less preferred item; invalid XML | both | exports always use outline mode; noncharacters stripped | `tests/hostile.rs` |
| Some accepted workspaces could not be reopened | test writer | file limit covers the largest accepted workspace | `tests/files.rs` |
| Hidden bidirectional and tag characters survived | test writer | removed and counted | `tests/hostile.rs` |
| A note could forge a Markdown citation line | test writer | control characters neutralised | `tests/hostile.rs` |
| Broken rules accepted when nothing matched | test writer | rule always evaluated | `tests/hostile.rs` |
| Valid documents rejected once JSON-escaped | test writer | larger command bound | `tests/hostile.rs` |

The test writer's 600 randomised cases found pruned reading identical to reading everything for outlines and for the screen's yes/no answer.

The reviewer also showed that the first benchmark baseline was unfair: against stopping at the first support, settlement saves nothing in outline mode. That is now the headline result in the README.

The fixes above were not re-reviewed independently.

Changes made after this review (short titles, the source-to-requirement strip, menu focus,
the workspace repository port and its browser adapter) have tests but no separate reviewer.
