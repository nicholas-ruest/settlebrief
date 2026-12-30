//! Review context: the order to read necessary pairs and the effort saved.
#![forbid(unsafe_code)]
use sb_settlement::{CellState, Goal, Row};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Ask {
    pub row: usize,
    pub cell: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Effort {
    pub eligible: usize,
    pub read: usize,
    pub needed: usize,
    /// Unread pairs that cannot change the answer.
    pub avoided: usize,
}

/// One next pair per open row. Screening reads the thinnest rows first so that
/// a blocking gap is found early; outlining follows document order.
pub fn queue(rows: &[Row], states: &[Vec<CellState>], goal: Goal) -> Vec<Ask> {
    let mut asks: Vec<Ask> = states
        .iter()
        .enumerate()
        .filter_map(|(row, s)| {
            s.iter()
                .position(|c| *c == CellState::Needed)
                .map(|cell| Ask { row, cell })
        })
        .collect();
    if goal == Goal::Screen {
        asks.sort_by_key(|a| {
            (
                states[a.row]
                    .iter()
                    .filter(|c| **c == CellState::Needed)
                    .count(),
                rows[a.row].cells.len(),
                a.row,
            )
        });
    }
    asks
}

pub fn effort(states: &[Vec<CellState>]) -> Effort {
    let all = states.iter().flatten();
    let count = |wanted: CellState| all.clone().filter(|c| **c == wanted).count();
    Effort {
        eligible: all.clone().count(),
        read: count(CellState::Read),
        needed: count(CellState::Needed),
        avoided: count(CellState::Settled) + count(CellState::Irrelevant),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sb_settlement::classify;
    #[test]
    fn screen_reads_the_thinnest_row_first() {
        let rows = vec![
            Row {
                mandatory: true,
                cells: vec![None, None],
            },
            Row {
                mandatory: true,
                cells: vec![None],
            },
        ];
        let states = classify(&rows, Goal::Screen, 1);
        assert_eq!(
            queue(&rows, &states, Goal::Screen)[0],
            Ask { row: 1, cell: 0 }
        );
        assert_eq!(
            queue(&rows, &states, Goal::Outline)[0],
            Ask { row: 0, cell: 0 }
        );
        assert_eq!(effort(&states).needed, 3);
    }
}
