//! Held-out ablation. Scenarios are synthetic; thresholds are in `bench.toml`.
#![forbid(unsafe_code)]
use sb_judgment::Verdict;
use sb_settlement::{answer, classify, screen, CellState, Goal, Row};

/// SplitMix64, so scenarios are reproducible from the seed alone.
struct Rng(u64);
impl Rng {
    fn below(&mut self, n: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        (z ^ (z >> 31)) % n
    }
}

/// Hidden truth for one scenario: 20 to 40 rows of 0 to 8 candidates.
pub fn scenario(seed: u64) -> Vec<(bool, Vec<Verdict>)> {
    let mut rng = Rng(seed);
    (0..20 + rng.below(21))
        .map(|_| {
            let mandatory = rng.below(10) < 6;
            let support = 5 + rng.below(45);
            let cells = (0..rng.below(9))
                .map(|_| {
                    let roll = rng.below(100);
                    if roll < support {
                        Verdict::Supports
                    } else if roll < support + 20 {
                        Verdict::Partial
                    } else {
                        Verdict::No
                    }
                })
                .collect();
            (mandatory, cells)
        })
        .collect()
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Tally {
    /// Reads by the baseline: every eligible pair.
    pub baseline: u64,
    /// Reads by settlement pruning.
    pub candidate: u64,
    /// Answers that differ from the exhaustive answer.
    pub mismatches: u64,
}

/// Read necessary cells from the truth until none remain.
pub fn run(truth: &[(bool, Vec<Verdict>)], goal: Goal, k: usize) -> Tally {
    let mut rows: Vec<Row> = truth
        .iter()
        .map(|(m, c)| Row {
            mandatory: *m,
            cells: vec![None; c.len()],
        })
        .collect();
    let full: Vec<Row> = truth
        .iter()
        .map(|(m, c)| Row {
            mandatory: *m,
            cells: c.iter().map(|v| Some(*v)).collect(),
        })
        .collect();
    let mut tally = Tally {
        baseline: truth.iter().map(|r| r.1.len() as u64).sum(),
        ..Tally::default()
    };
    loop {
        let states = classify(&rows, goal, k);
        let next = states.iter().enumerate().find_map(|(i, s)| {
            s.iter()
                .position(|c| *c == CellState::Needed)
                .map(|j| (i, j))
        });
        let Some((i, j)) = next else { break };
        rows[i].cells[j] = Some(truth[i].1[j]);
        tally.candidate += 1;
    }
    tally.mismatches = match goal {
        Goal::Screen => u64::from(screen(&rows) != screen(&full)),
        Goal::Outline => rows
            .iter()
            .zip(&full)
            .filter(|(a, b)| answer(&a.cells, k) != answer(&b.cells, k))
            .count() as u64,
    };
    tally
}

pub fn suite(seeds: std::ops::Range<u64>, goal: Goal, k: usize) -> Tally {
    seeds
        .map(|s| run(&scenario(s), goal, k))
        .fold(Tally::default(), |a, b| Tally {
            baseline: a.baseline + b.baseline,
            candidate: a.candidate + b.candidate,
            mismatches: a.mismatches + b.mismatches,
        })
}

/// Order in which necessary cells are read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    /// First open row in document order.
    Document,
    /// The order the application asks in (`sb_review::queue`).
    Product,
}

/// Reads until the answer settles, and whether it matched the full answer.
pub fn run_ordered(
    truth: &[(bool, Vec<Verdict>)],
    goal: Goal,
    k: usize,
    order: Order,
) -> (u64, bool) {
    let mut rows: Vec<Row> = truth
        .iter()
        .map(|(m, c)| Row {
            mandatory: *m,
            cells: vec![None; c.len()],
        })
        .collect();
    let full: Vec<Row> = truth
        .iter()
        .map(|(m, c)| Row {
            mandatory: *m,
            cells: c.iter().map(|v| Some(*v)).collect(),
        })
        .collect();
    let mut reads = 0;
    loop {
        let states = classify(&rows, goal, k);
        let next = match order {
            Order::Document => states.iter().enumerate().find_map(|(i, s)| {
                s.iter()
                    .position(|c| *c == CellState::Needed)
                    .map(|j| (i, j))
            }),
            Order::Product => sb_review::queue(&rows, &states, goal)
                .first()
                .map(|a| (a.row, a.cell)),
        };
        let Some((i, j)) = next else { break };
        rows[i].cells[j] = Some(truth[i].1[j]);
        reads += 1;
    }
    let same = match goal {
        Goal::Screen => screen(&rows) == screen(&full),
        Goal::Outline => rows
            .iter()
            .zip(&full)
            .all(|(a, b)| answer(&a.cells, k) == answer(&b.cells, k)),
    };
    (reads, same)
}

/// The strong baseline, written without the settlement module: walk each row in
/// preference order and stop at the k-th support.
pub fn lazy_stop_reads(truth: &[(bool, Vec<Verdict>)], k: usize) -> u64 {
    truth
        .iter()
        .map(|(_, cells)| {
            let mut found = 0;
            cells
                .iter()
                .take_while(|v| {
                    let more = found < k;
                    found += usize::from(**v == Verdict::Supports);
                    more
                })
                .count() as u64
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Development seeds only. Held-out seeds run from the binary.
    #[test]
    fn development_seeds_are_lossless() {
        for goal in [Goal::Outline, Goal::Screen] {
            let t = suite(1..51, goal, 1);
            assert_eq!(t.mismatches, 0);
            assert!(t.candidate <= t.baseline);
        }
        assert_eq!(scenario(7), scenario(7));
        let truth = vec![(true, vec![Verdict::No, Verdict::Supports, Verdict::No])];
        assert_eq!(lazy_stop_reads(&truth, 1), 2);
        assert_eq!(
            run_ordered(&truth, Goal::Outline, 1, Order::Product),
            (2, true)
        );
    }
}
