//! Board: the read model joining requirements, eligible candidates and verdicts.
#![forbid(unsafe_code)]
use sb_coverage::{assess, Coverage};
use sb_evidence::Evidence;
use sb_judgment::Ledger;
use sb_kernel::Outcome;
use sb_requirements::{Obligation, Requirement};
use sb_settlement::{classify, screen, CellState, Goal, Row};
use sb_solicitation::Solicitation;

/// Lexical candidates retrieved per requirement before the policy runs.
pub const CANDIDATE_LIMIT: usize = 8;

/// Parsed, policy-filtered inputs. Rebuilt only when a source document changes.
#[derive(Debug, Clone)]
pub struct Corpus {
    pub solicitation: Solicitation,
    pub requirements: Vec<Requirement>,
    pub evidence: Vec<Evidence>,
    /// Per requirement: eligible evidence positions, firm preference order.
    pub eligible: Vec<Vec<usize>>,
    /// Per requirement: retrieved but excluded by policy.
    pub excluded: Vec<Vec<usize>>,
    /// Per requirement: eligible matches beyond the reading cap.
    pub truncated: Vec<usize>,
}

pub fn corpus(solicitation_text: &str, evidence_text: &str, policy: &str) -> Outcome<Corpus> {
    let solicitation = sb_solicitation::parse(solicitation_text)?;
    let requirements = sb_requirements::extract(&solicitation)?;
    let evidence = sb_evidence::parse(evidence_text)?;
    let index = sb_retrieval::Index::new(&evidence);
    let (mut eligible, mut excluded, mut truncated) = (vec![], vec![], vec![]);
    for requirement in &requirements {
        let found: Vec<usize> = index
            .candidates(requirement, usize::MAX)
            .iter()
            .filter_map(|c| evidence.iter().position(|e| e.id == c.evidence_id))
            .collect();
        let items: Vec<&Evidence> = found.iter().map(|&i| &evidence[i]).collect();
        let passes = if items.is_empty() {
            vec![]
        } else {
            sb_eligibility::evaluate(policy, requirement, &items)?
        };
        let mut keep: Vec<usize> = found
            .iter()
            .zip(&passes)
            .filter(|(_, p)| **p)
            .map(|(i, _)| *i)
            .collect();
        // Cap by relevance only after the rule has seen every match.
        truncated.push(keep.len().saturating_sub(CANDIDATE_LIMIT));
        keep.truncate(CANDIDATE_LIMIT);
        // Firm preference: newest, then shortest, then id.
        keep.sort_by(|&a, &b| {
            let (a, b) = (&evidence[a], &evidence[b]);
            b.year
                .cmp(&a.year)
                .then(a.millipages.cmp(&b.millipages))
                .then_with(|| a.id.cmp(&b.id))
        });
        excluded.push(
            found
                .iter()
                .zip(&passes)
                .filter(|(_, p)| !**p)
                .map(|(i, _)| *i)
                .collect(),
        );
        eligible.push(keep);
    }
    Ok(Corpus {
        solicitation,
        requirements,
        evidence,
        eligible,
        excluded,
        truncated,
    })
}

/// Everything derived from a corpus plus the ledger.
#[derive(Debug, Clone)]
pub struct Board {
    pub rows: Vec<Row>,
    pub states: Vec<Vec<CellState>>,
    pub coverage: Vec<Coverage>,
    pub screen: Option<bool>,
}

pub fn derive(corpus: &Corpus, ledger: &Ledger, goal: Goal, k: usize) -> Board {
    let rows: Vec<Row> = corpus
        .requirements
        .iter()
        .zip(&corpus.eligible)
        .map(|(r, items)| Row {
            mandatory: r.obligation == Obligation::Must,
            cells: items
                .iter()
                .map(|&i| {
                    ledger
                        .get(&r.digest, &corpus.evidence[i].digest)
                        .map(|j| j.verdict)
                })
                .collect(),
        })
        .collect();
    let states = classify(&rows, goal, k);
    let k = if goal == Goal::Screen { 1 } else { k };
    let coverage = rows
        .iter()
        .zip(&states)
        .map(|(r, s)| assess(r, s, k))
        .collect();
    let screen = screen(&rows);
    Board {
        rows,
        states,
        coverage,
        screen,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const POLICY: &str = "def eligible(req, ev):\n    return ev[\"year\"] >= 2022\n";
    #[test]
    fn rule_runs_before_the_candidate_cap() {
        let mut library: String = (0..9)
            .map(|i| format!("## records migration | id: O{i} | year: 2015\nrecords migration\n"))
            .collect();
        library += "## Current | id: NEW | year: 2026\nOne records mention inside a much longer and otherwise unrelated narrative.\n";
        let c = corpus(
            "## 1 X\nThe vendor shall perform records migration.",
            &library,
            POLICY,
        )
        .unwrap();
        assert_eq!(c.evidence[c.eligible[0][0]].id, "NEW");
    }
    #[test]
    fn policy_excludes_and_preference_orders() {
        let c = corpus(
            "## 1 X\nThe vendor shall migrate records.",
            "## Old migration | id: A | year: 2019\nrecords\n## Newer migration | id: B | year: 2025\nrecords\n## Mid migration | id: C | year: 2023\nrecords",
            POLICY,
        )
        .unwrap();
        let ids: Vec<&str> = c.eligible[0]
            .iter()
            .map(|&i| c.evidence[i].id.as_str())
            .collect();
        assert_eq!(ids, ["B", "C"]);
        assert_eq!(c.excluded[0].len(), 1);
        let b = derive(&c, &Ledger::default(), Goal::Outline, 1);
        assert_eq!(b.states[0].len(), 2);
    }
}
