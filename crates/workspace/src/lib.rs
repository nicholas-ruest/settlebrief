//! Workspace aggregate. A command either yields a new valid state or changes nothing.
#![forbid(unsafe_code)]
mod repository;
pub use repository::{reopen, restore, store, Restored, WorkspaceRepository};
use sb_board::{corpus, Corpus};
use sb_codec::{JudgmentRecord, NoteRecord, WorkspaceFile, VERSION};
use sb_judgment::{Judgment, Ledger, Verdict};
use sb_kernel::{DomainError, Outcome, MAX_NOTE_CHARS};
use sb_settlement::Goal;
use std::collections::BTreeMap;

pub const MAX_CITATIONS: usize = 3;

/// What an accepted command changed, in domain terms.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    VerdictRecorded {
        requirement: String,
        evidence: String,
        verdict: Verdict,
    },
    VerdictRetracted {
        requirement: String,
        evidence: String,
    },
    NoteChanged {
        requirement: String,
    },
    GoalChanged {
        goal: Goal,
        citations: usize,
    },
    /// Sources changed; `detached` verdicts no longer match any eligible pair.
    SourcesRevised {
        requirements: usize,
        detached: usize,
    },
}

#[derive(Debug, Clone)]
pub struct Workspace {
    pub solicitation_text: String,
    pub evidence_text: String,
    pub policy: String,
    pub goal: Goal,
    pub citations: usize,
    pub ledger: Ledger,
    /// Consultant notes keyed by requirement digest.
    pub notes: BTreeMap<String, String>,
    pub corpus: Corpus,
    /// Event raised by the command that produced this state.
    pub event: Option<Event>,
}

impl Workspace {
    pub fn open(solicitation: &str, evidence: &str, policy: &str) -> Outcome<Self> {
        Ok(Self {
            corpus: corpus(solicitation, evidence, policy)?,
            solicitation_text: solicitation.into(),
            evidence_text: evidence.into(),
            policy: policy.into(),
            goal: Goal::Outline,
            citations: 1,
            ledger: Ledger::default(),
            notes: BTreeMap::new(),
            event: None,
        })
    }

    /// Replace source documents, keeping judgments whose text is unchanged.
    pub fn revise(&mut self, solicitation: &str, evidence: &str, policy: &str) -> Outcome<()> {
        let next = corpus(solicitation, evidence, policy)?;
        self.corpus = next;
        self.solicitation_text = solicitation.into();
        self.evidence_text = evidence.into();
        self.policy = policy.into();
        self.event = Some(Event::SourcesRevised {
            requirements: self.corpus.requirements.len(),
            detached: self.detached(),
        });
        Ok(())
    }

    /// Verdicts kept on file that no current eligible pair matches.
    pub fn detached(&self) -> usize {
        let corpus = &self.corpus;
        let live = corpus
            .requirements
            .iter()
            .zip(&corpus.eligible)
            .flat_map(|(r, items)| items.iter().map(move |&i| (r, &corpus.evidence[i])))
            .filter(|(r, e)| self.ledger.get(&r.digest, &e.digest).is_some())
            .map(|(r, e)| (&r.digest, &e.digest))
            .collect::<std::collections::BTreeSet<_>>()
            .len();
        self.ledger.iter().count().saturating_sub(live)
    }

    fn pair(&self, requirement_id: &str, evidence_id: &str) -> Outcome<(String, String)> {
        let row = self
            .corpus
            .requirements
            .iter()
            .position(|r| r.id == requirement_id)
            .ok_or_else(|| DomainError::new("unknown_requirement", requirement_id))?;
        let item = self.corpus.eligible[row]
            .iter()
            .map(|&i| &self.corpus.evidence[i])
            .find(|e| e.id == evidence_id)
            .ok_or_else(|| {
                DomainError::new(
                    "ineligible_pair",
                    format!("{evidence_id} is not an eligible candidate"),
                )
            })?;
        Ok((
            self.corpus.requirements[row].digest.clone(),
            item.digest.clone(),
        ))
    }

    /// Record a verdict, or retract it with `None`.
    pub fn judge(
        &mut self,
        requirement_id: &str,
        evidence_id: &str,
        verdict: Option<Verdict>,
        note: &str,
    ) -> Outcome<()> {
        let (requirement_digest, evidence_digest) = self.pair(requirement_id, evidence_id)?;
        let (requirement, evidence) = (requirement_id.to_string(), evidence_id.to_string());
        match verdict {
            Some(verdict) => {
                self.ledger.record(Judgment {
                    requirement_digest,
                    evidence_digest,
                    verdict,
                    note: note.into(),
                })?;
                self.event = Some(Event::VerdictRecorded {
                    requirement,
                    evidence,
                    verdict,
                });
            }
            None => {
                self.ledger.retract(&requirement_digest, &evidence_digest);
                self.event = Some(Event::VerdictRetracted {
                    requirement,
                    evidence,
                });
            }
        }
        Ok(())
    }

    pub fn annotate(&mut self, requirement_id: &str, note: &str) -> Outcome<()> {
        if note.chars().count() > MAX_NOTE_CHARS {
            return Err(DomainError::new(
                "note_too_long",
                format!("note exceeds {MAX_NOTE_CHARS} characters"),
            ));
        }
        let digest = self
            .corpus
            .requirements
            .iter()
            .find(|r| r.id == requirement_id)
            .ok_or_else(|| DomainError::new("unknown_requirement", requirement_id))?
            .digest
            .clone();
        if note.trim().is_empty() {
            self.notes.remove(&digest);
        } else {
            self.notes.insert(digest, note.into());
        }
        self.event = Some(Event::NoteChanged {
            requirement: requirement_id.into(),
        });
        Ok(())
    }

    pub fn configure(&mut self, goal: Goal, citations: usize) -> Outcome<()> {
        if !(1..=MAX_CITATIONS).contains(&citations) {
            return Err(DomainError::new("bad_setting", "citations must be 1 to 3"));
        }
        self.goal = goal;
        self.citations = citations;
        self.event = Some(Event::GoalChanged { goal, citations });
        Ok(())
    }

    pub fn save(&self) -> Vec<u8> {
        sb_codec::encode(&WorkspaceFile {
            version: VERSION,
            solicitation: self.solicitation_text.clone(),
            evidence: self.evidence_text.clone(),
            policy: self.policy.clone(),
            goal: u32::from(self.goal == Goal::Screen),
            citations: self.citations as u32,
            judgments: self
                .ledger
                .iter()
                .map(|j| JudgmentRecord {
                    requirement_digest: j.requirement_digest.clone(),
                    evidence_digest: j.evidence_digest.clone(),
                    verdict: j.verdict as u32,
                    note: j.note.clone(),
                    ..Default::default()
                })
                .collect(),
            notes: self
                .notes
                .iter()
                .map(|(d, n)| NoteRecord {
                    requirement_digest: d.clone(),
                    note: n.clone(),
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        })
    }

    pub fn load(bytes: &[u8]) -> Outcome<Self> {
        let file = sb_codec::decode(bytes)?;
        let mut ws = Self::open(&file.solicitation, &file.evidence, &file.policy)?;
        let goal = match file.goal {
            0 => Goal::Outline,
            1 => Goal::Screen,
            _ => return Err(DomainError::new("bad_file", "unknown goal")),
        };
        ws.configure(goal, file.citations as usize)?;
        for j in file.judgments {
            let verdict = match j.verdict {
                0 => Verdict::No,
                1 => Verdict::Partial,
                2 => Verdict::Supports,
                _ => return Err(DomainError::new("bad_file", "unknown verdict")),
            };
            ws.ledger.record(Judgment {
                requirement_digest: j.requirement_digest,
                evidence_digest: j.evidence_digest,
                verdict,
                note: j.note,
            })?;
        }
        for n in file.notes {
            if n.note.chars().count() > MAX_NOTE_CHARS {
                return Err(DomainError::new("bad_file", "note too long"));
            }
            ws.notes.insert(n.requirement_digest, n.note);
        }
        ws.event = None;
        Ok(ws)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const S: &str = "## 1 X\nThe vendor shall migrate records.";
    const E: &str = "## Migration | id: A | year: 2025\nrecords";
    const P: &str = "def eligible(req, ev):\n    return True\n";
    #[test]
    fn save_load_preserves_judgments() {
        let mut ws = Workspace::open(S, E, P).unwrap();
        ws.judge("R1-1", "A", Some(Verdict::Supports), "seen")
            .unwrap();
        ws.annotate("R1-1", "lead with this").unwrap();
        let back = Workspace::load(&ws.save()).unwrap();
        assert_eq!(back.ledger, ws.ledger);
        assert_eq!(back.notes, ws.notes);
    }
    #[test]
    fn failed_revision_keeps_state_and_edits_void_verdicts() {
        let mut ws = Workspace::open(S, E, P).unwrap();
        ws.judge("R1-1", "A", Some(Verdict::Supports), "").unwrap();
        assert!(ws.revise(S, E, "def broken(").is_err());
        assert_eq!(ws.policy, P);
        ws.revise(
            S,
            "## Migration | id: A | year: 2025\nrecords, rewritten",
            P,
        )
        .unwrap();
        let board = sb_board::derive(&ws.corpus, &ws.ledger, ws.goal, 1);
        assert_eq!(board.rows[0].cells, vec![None]);
    }
    #[test]
    fn revision_event_counts_detached_verdicts() {
        let mut ws = Workspace::open(S, E, P).unwrap();
        ws.judge("R1-1", "A", Some(Verdict::Supports), "").unwrap();
        assert!(matches!(ws.event, Some(Event::VerdictRecorded { .. })));
        ws.revise(S, "## Migration | id: A | year: 2025\nchanged records", P)
            .unwrap();
        assert_eq!(
            ws.event,
            Some(Event::SourcesRevised {
                requirements: 1,
                detached: 1
            })
        );
    }
    #[test]
    fn rejects_unknown_pairs_and_settings() {
        let mut ws = Workspace::open(S, E, P).unwrap();
        assert_eq!(
            ws.judge("R9", "A", None, "").unwrap_err().code,
            "unknown_requirement"
        );
        assert_eq!(
            ws.judge("R1-1", "Z", None, "").unwrap_err().code,
            "ineligible_pair"
        );
        assert_eq!(
            ws.configure(Goal::Outline, 0).unwrap_err().code,
            "bad_setting"
        );
    }
}
