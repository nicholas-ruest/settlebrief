//! JSON command boundary. The browser sends a command and renders the returned view.
#![forbid(unsafe_code)]
mod view;
use sb_judgment::Verdict;
use sb_kernel::{DomainError, Outcome};
use sb_settlement::Goal;
use sb_workspace::Workspace;
use serde::Deserialize;
pub use view::{view, View};

pub const SAMPLE_SOLICITATION: &str = include_str!("../sample/solicitation.md");
pub const SAMPLE_EVIDENCE: &str = include_str!("../sample/evidence.md");
pub const SAMPLE_POLICY: &str = include_str!("../sample/policy.star");

/// Commands accepted from the interface. Unknown fields are refused.
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Command {
    Sample {},
    Sources {
        solicitation: String,
        evidence: String,
        policy: String,
    },
    Judge {
        requirement: String,
        evidence: String,
        verdict: Option<Verdict>,
        #[serde(default)]
        note: String,
    },
    Note {
        requirement: String,
        note: String,
    },
    Settings {
        goal: Goal,
        citations: usize,
    },
    Undo {},
}

/// Accepted states kept for undo.
pub const HISTORY_LIMIT: usize = 50;

#[derive(Debug, Default)]
pub struct Session {
    workspace: Option<Workspace>,
    history: Vec<Workspace>,
}

fn none() -> DomainError {
    DomainError::new("no_workspace", "load a solicitation first")
}

impl Session {
    /// Apply one command atomically and return the new view.
    pub fn apply(&mut self, json: &str) -> Outcome<View> {
        if json.len() > 16 * sb_kernel::MAX_DOC_BYTES {
            return Err(DomainError::new("too_large", "command is too large"));
        }
        let command: Command = serde_json::from_str(json)
            .map_err(|e| DomainError::new("bad_command", e.to_string()))?;
        if matches!(command, Command::Undo {}) {
            let previous = self
                .history
                .pop()
                .ok_or_else(|| DomainError::new("nothing_to_undo", "there is no earlier step"))?;
            let rendered = self.render(&previous);
            self.workspace = Some(previous);
            return Ok(rendered);
        }
        let next = match command {
            Command::Sample {} => {
                Workspace::open(SAMPLE_SOLICITATION, SAMPLE_EVIDENCE, SAMPLE_POLICY)?
            }
            Command::Sources {
                solicitation,
                evidence,
                policy,
            } => match &self.workspace {
                Some(current) => {
                    let mut next = current.clone();
                    next.revise(&solicitation, &evidence, &policy)?;
                    next
                }
                None => Workspace::open(&solicitation, &evidence, &policy)?,
            },
            other => {
                let mut next = self.workspace.clone().ok_or_else(none)?;
                match other {
                    Command::Judge {
                        requirement,
                        evidence,
                        verdict,
                        note,
                    } => next.judge(&requirement, &evidence, verdict, &note)?,
                    Command::Note { requirement, note } => next.annotate(&requirement, &note)?,
                    Command::Settings { goal, citations } => next.configure(goal, citations)?,
                    Command::Sample {} | Command::Sources { .. } | Command::Undo {} => {
                        return Err(none())
                    }
                }
                next
            }
        };
        Ok(self.accept(next))
    }

    fn render(&self, workspace: &Workspace) -> View {
        let mut rendered = view(workspace);
        rendered.can_undo = !self.history.is_empty();
        rendered
    }

    fn accept(&mut self, next: Workspace) -> View {
        if let Some(previous) = self.workspace.replace(next) {
            self.history.push(previous);
            if self.history.len() > HISTORY_LIMIT {
                self.history.remove(0);
            }
        }
        let mut rendered = self
            .workspace
            .as_ref()
            .map(view)
            .expect("workspace was just set");
        rendered.can_undo = !self.history.is_empty();
        rendered
    }

    pub fn save(&self) -> Outcome<Vec<u8>> {
        Ok(self.workspace.as_ref().ok_or_else(none)?.save())
    }

    /// Restore a saved file. A rejected file leaves the current workspace alone.
    pub fn load(&mut self, bytes: &[u8]) -> Outcome<View> {
        Ok(self.accept(Workspace::load(bytes)?))
    }

    pub fn docx(&self) -> Outcome<Vec<u8>> {
        let outline = view::outline(self.workspace.as_ref().ok_or_else(none)?);
        Ok(sb_docx::export(&outline, &sb_budget::plan(&outline)))
    }

    pub fn markdown(&self) -> Outcome<String> {
        let outline = view::outline(self.workspace.as_ref().ok_or_else(none)?);
        Ok(sb_markdown::export(&outline, &sb_budget::plan(&outline)))
    }
}

/// Serialize a view. The contract holds only strings, integers and enums.
pub fn encode(view: &View) -> String {
    serde_json::to_string(view).unwrap_or_else(|_| "null".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sample_journey_reaches_a_final_outline() {
        let mut s = Session::default();
        let mut v = s.apply(r#"{"type":"sample"}"#).unwrap();
        let mut steps = 0;
        while let Some(ask) = v.queue.first().cloned() {
            let cmd = serde_json::json!({"type":"judge","requirement":ask.requirement,"evidence":ask.evidence,"verdict":"supports"});
            v = s.apply(&cmd.to_string()).unwrap();
            steps += 1;
        }
        assert!(
            steps > 0 && steps < v.effort.eligible,
            "{steps} of {}",
            v.effort.eligible
        );
        assert_eq!(v.effort.needed, 0);
        assert!(s.markdown().unwrap().contains("Supported"));
        assert_eq!(&s.docx().unwrap()[..2], b"PK");
    }
    #[test]
    fn rejected_input_preserves_accepted_state() {
        let mut s = Session::default();
        s.apply(r#"{"type":"sample"}"#).unwrap();
        let before = s.save().unwrap();
        for bad in [
            r#"{"type":"sources","solicitation":"x","evidence":"y","policy":"z"}"#,
            r#"{"type":"judge","requirement":"nope","evidence":"E1","verdict":"no"}"#,
            r#"{"type":"sample","extra":1}"#,
            "not json",
        ] {
            assert!(s.apply(bad).is_err(), "{bad}");
        }
        assert!(s.load(b"junk").is_err());
        assert_eq!(s.save().unwrap(), before);
    }
    #[test]
    fn undo_returns_to_the_previous_accepted_state() {
        let mut s = Session::default();
        let first = s.apply(r#"{"type":"sample"}"#).unwrap();
        assert!(!first.can_undo);
        assert_eq!(
            s.apply(r#"{"type":"undo"}"#).unwrap_err().code,
            "nothing_to_undo"
        );
        let before = s.save().unwrap();
        let ask = first.queue[0].clone();
        let cmd = serde_json::json!({"type":"judge","requirement":ask.requirement,"evidence":ask.evidence,"verdict":"no"});
        assert!(s.apply(&cmd.to_string()).unwrap().can_undo);
        s.apply(r#"{"type":"undo"}"#).unwrap();
        assert_eq!(s.save().unwrap(), before);
    }
    #[test]
    fn restart_restores_view() {
        let mut a = Session::default();
        a.apply(r#"{"type":"sample"}"#).unwrap();
        let mut v = a
            .apply(r#"{"type":"settings","goal":"screen","citations":1}"#)
            .unwrap();
        let mut b = Session::default();
        let w = b.load(&a.save().unwrap()).unwrap();
        v.can_undo = false;
        assert_eq!(
            serde_json::to_string(&v).unwrap(),
            serde_json::to_string(&w).unwrap()
        );
    }
}
