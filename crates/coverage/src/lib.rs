//! Coverage context: what each requirement can honestly claim right now.
#![forbid(unsafe_code)]
use sb_judgment::Verdict;
use sb_settlement::{answer, CellState, Row};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    /// Cited support is final.
    Covered,
    /// Only partial support is final.
    Partial,
    /// Every eligible candidate was read and none helps.
    Gap,
    /// Reading is still needed.
    Open,
    /// The screen does not depend on this requirement.
    Skipped,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Coverage {
    pub status: Status,
    /// Candidate positions to cite, best first.
    pub cited: Vec<usize>,
}

pub fn assess(row: &Row, states: &[CellState], k: usize) -> Coverage {
    let cited = answer(&row.cells, k);
    let status = if states.contains(&CellState::Needed) {
        Status::Open
    } else if cited
        .iter()
        .any(|&i| row.cells[i] == Some(Verdict::Supports))
    {
        Status::Covered
    } else if states.contains(&CellState::Irrelevant) {
        Status::Skipped
    } else if cited.is_empty() {
        Status::Gap
    } else {
        Status::Partial
    };
    Coverage { status, cited }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sb_settlement::{classify, Goal};
    fn status(cells: &[Option<Verdict>]) -> Status {
        let row = Row {
            mandatory: true,
            cells: cells.to_vec(),
        };
        let states = classify(std::slice::from_ref(&row), Goal::Outline, 1);
        assess(&row, &states[0], 1).status
    }
    #[test]
    fn statuses_follow_final_evidence() {
        assert_eq!(status(&[]), Status::Gap);
        assert_eq!(status(&[Some(Verdict::No)]), Status::Gap);
        assert_eq!(status(&[Some(Verdict::Partial)]), Status::Partial);
        assert_eq!(status(&[Some(Verdict::Partial), None]), Status::Open);
        assert_eq!(status(&[Some(Verdict::Supports), None]), Status::Covered);
    }
}
