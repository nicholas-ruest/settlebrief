//! Page budget context. Estimates, not layout: each cited item is charged once.
#![forbid(unsafe_code)]
use sb_outline::Outline;
use serde::Serialize;
use std::collections::BTreeSet;

/// Writing allowance per requirement, in thousandths of a page.
pub const PER_REQUIREMENT: u32 = 250;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PartBudget {
    pub number: String,
    pub estimated: u32,
    /// Share of the limit proportional to points, when both exist.
    pub target: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Budget {
    pub estimated: u32,
    pub limit: Option<u32>,
    pub over: bool,
    pub parts: Vec<PartBudget>,
}

pub fn plan(outline: &Outline) -> Budget {
    let mut seen = BTreeSet::new();
    let total_points: u64 = outline
        .parts
        .iter()
        .flat_map(|p| &p.entries)
        .map(|e| u64::from(e.points))
        .sum();
    let limit = outline.page_limit.map(|p| p * 1000);
    let parts: Vec<PartBudget> = outline
        .parts
        .iter()
        .map(|part| {
            let mut estimated = 0;
            let mut points = 0u64;
            for entry in &part.entries {
                estimated += PER_REQUIREMENT;
                points += u64::from(entry.points);
                for c in &entry.citations {
                    if seen.insert(c.evidence_id.clone()) {
                        estimated += c.millipages;
                    }
                }
            }
            let target = limit
                .filter(|_| total_points > 0)
                .map(|l| (u64::from(l) * points / total_points) as u32);
            PartBudget {
                number: part.number.clone(),
                estimated,
                target,
            }
        })
        .collect();
    let estimated = parts.iter().map(|p| p.estimated).sum();
    Budget {
        estimated,
        limit,
        over: limit.is_some_and(|l| estimated > l),
        parts,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sb_coverage::Status;
    use sb_outline::{Citation, Entry, Part};
    #[test]
    fn shared_evidence_is_charged_once_and_limit_checked() {
        let cite = Citation {
            evidence_id: "A".into(),
            title: "t".into(),
            year: 2025,
            millipages: 900,
            digest: String::new(),
        };
        let entry = Entry {
            requirement_id: "r".into(),
            requirement: "x".into(),
            mandatory: true,
            points: 10,
            status: Status::Covered,
            citations: vec![cite],
            note: String::new(),
        };
        let o = Outline {
            title: "t".into(),
            page_limit: Some(1),
            parts: vec![Part {
                number: "1".into(),
                title: "a".into(),
                entries: vec![entry.clone(), entry],
            }],
        };
        let b = plan(&o);
        assert_eq!(
            (b.estimated, b.over, b.parts[0].target),
            (1400, true, Some(1000))
        );
    }
}
