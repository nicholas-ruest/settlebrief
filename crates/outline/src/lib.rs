//! Outline context: the response skeleton with citations and visible gaps.
#![forbid(unsafe_code)]
use sb_coverage::{Coverage, Status};
use sb_evidence::Evidence;
use sb_requirements::{Obligation, Requirement};
use sb_solicitation::Solicitation;
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Citation {
    pub evidence_id: String,
    pub title: String,
    pub year: u32,
    pub millipages: u32,
    pub digest: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Entry {
    pub requirement_id: String,
    pub requirement: String,
    pub mandatory: bool,
    pub points: u32,
    pub status: Status,
    pub citations: Vec<Citation>,
    pub note: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Part {
    pub number: String,
    pub title: String,
    pub entries: Vec<Entry>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Outline {
    pub title: String,
    pub page_limit: Option<u32>,
    pub parts: Vec<Part>,
}

/// Input for one requirement: its coverage, candidate evidence and note.
pub struct Line<'a> {
    pub requirement: &'a Requirement,
    pub coverage: &'a Coverage,
    pub candidates: Vec<&'a Evidence>,
    pub note: &'a str,
}

pub fn assemble(solicitation: &Solicitation, lines: &[Line<'_>]) -> Outline {
    let parts = solicitation
        .sections
        .iter()
        .filter_map(|section| {
            let entries: Vec<Entry> = lines
                .iter()
                .filter(|l| l.requirement.section == section.number)
                .map(|l| Entry {
                    requirement_id: l.requirement.id.clone(),
                    requirement: l.requirement.text.clone(),
                    mandatory: l.requirement.obligation == Obligation::Must,
                    points: l.requirement.points,
                    status: l.coverage.status,
                    citations: l
                        .coverage
                        .cited
                        .iter()
                        .filter_map(|&i| l.candidates.get(i))
                        .map(|e| Citation {
                            evidence_id: e.id.clone(),
                            title: e.title.clone(),
                            year: e.year,
                            millipages: e.millipages,
                            digest: e.digest.clone(),
                        })
                        .collect(),
                    note: l.note.to_string(),
                })
                .collect();
            (!entries.is_empty()).then(|| Part {
                number: section.number.clone(),
                title: section.title.clone(),
                entries,
            })
        })
        .collect();
    Outline {
        title: solicitation.title.clone(),
        page_limit: solicitation.page_limit,
        parts,
    }
}

/// Plain-language label that never turns unread into supported.
pub fn label(status: Status) -> &'static str {
    match status {
        Status::Covered => "Supported",
        Status::Partial => "Partial support only",
        Status::Gap => "GAP: no eligible support",
        Status::Open => "UNREVIEWED: do not submit",
        Status::Skipped => "Not screened",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn open_entries_are_flagged_and_sections_grouped() {
        let s = sb_solicitation::parse("## 1 A\nThe vendor shall plan.\n## 2 B\nNothing here.")
            .unwrap();
        let r = sb_requirements::extract(&s).unwrap();
        let c = Coverage {
            status: Status::Open,
            cited: vec![],
        };
        let o = assemble(
            &s,
            &[Line {
                requirement: &r[0],
                coverage: &c,
                candidates: vec![],
                note: "",
            }],
        );
        assert_eq!(o.parts.len(), 1);
        assert!(label(o.parts[0].entries[0].status).starts_with("UNREVIEWED"));
    }
}
