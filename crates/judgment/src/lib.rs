//! Judgment context: what a consultant observed after reading a pair.
#![forbid(unsafe_code)]
use sb_kernel::{DomainError, Outcome, MAX_NOTE_CHARS};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Ordered domain: `No < Partial < Supports`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Verdict {
    No,
    Partial,
    Supports,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Judgment {
    pub requirement_digest: String,
    pub evidence_digest: String,
    pub verdict: Verdict,
    pub note: String,
}

/// Aggregate root. Keys are content digests, so edited text cannot inherit a verdict.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Ledger {
    entries: BTreeMap<(String, String), Judgment>,
}

impl Ledger {
    pub fn record(&mut self, judgment: Judgment) -> Outcome<()> {
        if judgment.note.chars().count() > MAX_NOTE_CHARS {
            return Err(DomainError::new(
                "note_too_long",
                format!("note exceeds {MAX_NOTE_CHARS} characters"),
            ));
        }
        if judgment.requirement_digest.len() != 64 || judgment.evidence_digest.len() != 64 {
            return Err(DomainError::new(
                "bad_judgment",
                "judgment digests must be SHA-256",
            ));
        }
        let key = (
            judgment.requirement_digest.clone(),
            judgment.evidence_digest.clone(),
        );
        self.entries.insert(key, judgment);
        Ok(())
    }
    pub fn retract(&mut self, requirement_digest: &str, evidence_digest: &str) -> bool {
        self.entries
            .remove(&(requirement_digest.into(), evidence_digest.into()))
            .is_some()
    }
    pub fn get(&self, requirement_digest: &str, evidence_digest: &str) -> Option<&Judgment> {
        self.entries
            .get(&(requirement_digest.into(), evidence_digest.into()))
    }
    pub fn iter(&self) -> impl Iterator<Item = &Judgment> {
        self.entries.values()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn j(v: Verdict) -> Judgment {
        Judgment {
            requirement_digest: "a".repeat(64),
            evidence_digest: "b".repeat(64),
            verdict: v,
            note: String::new(),
        }
    }
    #[test]
    fn record_replaces_and_retracts() {
        let mut l = Ledger::default();
        l.record(j(Verdict::No)).unwrap();
        l.record(j(Verdict::Supports)).unwrap();
        assert_eq!(l.iter().count(), 1);
        assert!(l.retract(&"a".repeat(64), &"b".repeat(64)));
    }
    #[test]
    fn bounds_are_enforced() {
        let mut l = Ledger::default();
        let mut long = j(Verdict::No);
        long.note = "é".repeat(MAX_NOTE_CHARS + 1);
        assert_eq!(l.record(long).unwrap_err().code, "note_too_long");
    }
}
