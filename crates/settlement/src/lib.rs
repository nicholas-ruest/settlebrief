//! Settled-answer pruning, adapted from Farsight (arXiv:2612.38503, 23 Dec 2026).
//!
//! Each requirement holds its eligible candidates in the firm's preference order.
//! The answer is the top `k` non-`No` candidates by (verdict desc, preference asc).
//! An unread cell is *necessary* when giving it the largest domain value
//! (`Supports`) would still change that answer. Because `Supports` is the maximum,
//! that holds exactly when fewer than `k` known `Supports` precede the cell.
//!
//! Invariant: for every completion of the unnecessary cells the answer is unchanged.
//! Complexity: O(cells). Non-claim: nothing here judges whether a verdict is correct.
#![forbid(unsafe_code)]
use sb_judgment::Verdict;
use serde::{Deserialize, Serialize};

/// Which question the consultant is asking.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Goal {
    /// Cite the best `k` evidence items for every requirement.
    Outline,
    /// Can every mandatory requirement be supported at all?
    Screen,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub mandatory: bool,
    /// Eligible candidates in preference order; `None` means unread.
    pub cells: Vec<Option<Verdict>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum CellState {
    /// A verdict exists.
    Read,
    /// The verdict could still change the answer.
    Needed,
    /// Enough preferred support already exists.
    Settled,
    /// The goal does not depend on this requirement.
    Irrelevant,
}

/// Indices of the cited cells, in citation order.
pub fn answer(cells: &[Option<Verdict>], k: usize) -> Vec<usize> {
    let mut known: Vec<(usize, Verdict)> = cells
        .iter()
        .enumerate()
        .filter_map(|(i, v)| v.filter(|v| *v != Verdict::No).map(|v| (i, v)))
        .collect();
    known.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    known.into_iter().take(k).map(|(i, _)| i).collect()
}

/// Screen answer: `Some(true)` all mandatory rows supported, `Some(false)` one
/// can no longer be, `None` still open.
pub fn screen(rows: &[Row]) -> Option<bool> {
    let mut open = false;
    for row in rows.iter().filter(|r| r.mandatory) {
        if row.cells.contains(&Some(Verdict::Supports)) {
            continue;
        }
        if row.cells.iter().all(Option::is_some) {
            return Some(false);
        }
        open = true;
    }
    (!open).then_some(true)
}

/// Classify every cell for the goal. `k` is clamped to at least one.
pub fn classify(rows: &[Row], goal: Goal, k: usize) -> Vec<Vec<CellState>> {
    let k = if goal == Goal::Screen { 1 } else { k.max(1) };
    let decided = goal == Goal::Screen && screen(rows) == Some(false);
    rows.iter()
        .map(|row| {
            let irrelevant = goal == Goal::Screen && (!row.mandatory || decided);
            let mut preferred_support = 0;
            row.cells
                .iter()
                .map(|cell| match cell {
                    Some(v) => {
                        preferred_support += usize::from(*v == Verdict::Supports);
                        CellState::Read
                    }
                    None if irrelevant => CellState::Irrelevant,
                    // For Screen a later Supports anywhere in the row already settles it.
                    None if goal == Goal::Screen
                        && row.cells.contains(&Some(Verdict::Supports)) =>
                    {
                        CellState::Settled
                    }
                    None if preferred_support >= k => CellState::Settled,
                    None => CellState::Needed,
                })
                .collect()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use Verdict::{No, Partial, Supports};
    fn row(mandatory: bool, cells: &[Option<Verdict>]) -> Row {
        Row {
            mandatory,
            cells: cells.to_vec(),
        }
    }
    #[test]
    fn later_support_does_not_settle_earlier_preferred_cells() {
        let s = classify(
            &[row(true, &[None, Some(Supports), None])],
            Goal::Outline,
            1,
        );
        assert_eq!(
            s[0],
            vec![CellState::Needed, CellState::Read, CellState::Settled]
        );
    }
    #[test]
    fn partial_never_settles() {
        let s = classify(&[row(true, &[Some(Partial), None])], Goal::Outline, 1);
        assert_eq!(s[0][1], CellState::Needed);
    }
    #[test]
    fn failed_mandatory_row_settles_the_screen() {
        let rows = [
            row(true, &[Some(No)]),
            row(true, &[None, None]),
            row(false, &[None]),
        ];
        assert_eq!(screen(&rows), Some(false));
        let s = classify(&rows, Goal::Screen, 1);
        assert!(s[1]
            .iter()
            .chain(&s[2])
            .all(|c| *c == CellState::Irrelevant));
    }
    /// Exhaustive check of the losslessness invariant on every partial row of width 4.
    #[test]
    fn unnecessary_cells_cannot_change_the_answer() {
        let values = [None, Some(No), Some(Partial), Some(Supports)];
        let completions = [No, Partial, Supports];
        for code in 0..4usize.pow(4) {
            let cells: Vec<_> = (0..4).map(|i| values[code / 4usize.pow(i) % 4]).collect();
            for k in 1..=3 {
                let states = classify(&[row(true, &cells)], Goal::Outline, k);
                if states[0].contains(&CellState::Needed) {
                    for (i, s) in states[0].iter().enumerate() {
                        // Necessity: a needed cell really can change the answer.
                        if *s == CellState::Needed {
                            let mut with = cells.clone();
                            with[i] = Some(Supports);
                            assert_ne!(answer(&with, k), answer(&cells, k));
                        }
                    }
                }
                for (i, s) in states[0].iter().enumerate() {
                    if *s == CellState::Settled {
                        for v in completions {
                            let mut with = cells.clone();
                            with[i] = Some(v);
                            assert_eq!(answer(&with, k), answer(&cells, k), "{cells:?} k={k}");
                        }
                    }
                }
            }
        }
    }
}
