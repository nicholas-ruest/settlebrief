//! BM25 candidate retrieval. It proposes pairs to read; it never claims support.
#![forbid(unsafe_code)]
use sb_evidence::Evidence;
use sb_requirements::Requirement;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Candidate {
    pub evidence_id: String,
    pub score_milli: u64,
}

/// Precomputed term statistics over one evidence library.
pub struct Index {
    documents: Vec<(String, BTreeMap<String, f64>, f64)>,
    frequency: BTreeMap<String, f64>,
    mean_length: f64,
}

impl Index {
    pub fn new(library: &[Evidence]) -> Self {
        let mut documents = vec![];
        let mut frequency: BTreeMap<String, f64> = BTreeMap::new();
        for item in library {
            let words = sb_text::tokens(&format!("{} {}", item.title, item.body));
            let length = words.len() as f64;
            let mut counts = BTreeMap::new();
            for w in words {
                *counts.entry(w).or_insert(0.0) += 1.0;
            }
            for w in counts.keys() {
                *frequency.entry(w.clone()).or_insert(0.0) += 1.0;
            }
            documents.push((item.id.clone(), counts, length));
        }
        let mean_length =
            documents.iter().map(|d| d.2).sum::<f64>() / documents.len().max(1) as f64;
        Self {
            documents,
            frequency,
            mean_length: mean_length.max(1.0),
        }
    }

    /// Best `limit` items sharing at least one content word, ties by id.
    pub fn candidates(&self, requirement: &Requirement, limit: usize) -> Vec<Candidate> {
        let query: BTreeSet<String> = sb_text::tokens(&requirement.text).into_iter().collect();
        let n = self.documents.len() as f64;
        let mut out: Vec<Candidate> = self
            .documents
            .iter()
            .filter_map(|(id, counts, length)| {
                let score: f64 = query
                    .iter()
                    .filter_map(|term| {
                        let tf = *counts.get(term)?;
                        let df = self.frequency[term];
                        let idf = (1.0 + (n - df + 0.5) / (df + 0.5)).ln();
                        Some(
                            idf * tf * 2.2 / (tf + 1.2 * (0.25 + 0.75 * length / self.mean_length)),
                        )
                    })
                    .sum();
                (score > 0.0).then(|| Candidate {
                    evidence_id: id.clone(),
                    score_milli: (score * 1000.0).round() as u64,
                })
            })
            .collect();
        out.sort_by(|a, b| {
            b.score_milli
                .cmp(&a.score_milli)
                .then_with(|| a.evidence_id.cmp(&b.evidence_id))
        });
        out.truncate(limit);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ranks_shared_terms_and_omits_unrelated() {
        let lib = sb_evidence::parse(
            "## Data migration | id: A\nmigration of records\n## Catering | id: B\nsandwiches",
        )
        .unwrap();
        let s =
            sb_solicitation::parse("## 1 X\nThe vendor shall perform records migration.").unwrap();
        let r = sb_requirements::extract(&s).unwrap();
        let c = Index::new(&lib).candidates(&r[0], 5);
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].evidence_id, "A");
    }
}
