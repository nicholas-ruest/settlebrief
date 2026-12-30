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
    Sources { solicitation: String, evidence: String, policy: String },
    Judge { requirement: String, evidence: String, verdict: Option<Verdict>, #[serde(default)] note: String },
    Note { requirement: String, note: String },
    Settings { goal: Goal, citations: usize },
}

#[derive(Debug, Default)]
pub struct Session {
    workspace: Option<Workspace>,
}

fn none() -> DomainError {
    DomainError::new("no_workspace", "load a solicitation first")
}

impl Session {
    /// Apply one command atomically and return the new view.
    pub fn apply(&mut self, json: &str) -> Outcome<View> {
        if json.len() > 3 * sb_kernel::MAX_DOC_BYTES {
            return Err(DomainError::new("too_large", "command is too large"));
        }
        let command: Command = serde_json::from_str(json).map_err(|e| DomainError::new("bad_command", e.to_string()))?;
        let next = match command {
            Command::Sample {} => Workspace::open(SAMPLE_SOLICITATION, SAMPLE_EVIDENCE, SAMPLE_POLICY)?,
            Command::Sources { solicitation, evidence, policy } => match &self.workspace {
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
                    Command::Judge { requirement, evidence, verdict, note } => next.judge(&requirement, &evidence, verdict, &note)?,
                    Command::Note { requirement, note } => next.annotate(&requirement, &note)?,
                    Command::Settings { goal, citations } => next.configure(goal, citations)?,
                    Command::Sample {} | Command::Sources { .. } => return Err(none()),
                }
                next
            }
        };
        let rendered = view(&next);
        self.workspace = Some(next);
        Ok(rendered)
    }

    pub fn save(&self) -> Outcome<Vec<u8>> {
        Ok(self.workspace.as_ref().ok_or_else(none)?.save())
    }

    /// Restore a saved file. A rejected file leaves the current workspace alone.
    pub fn load(&mut self, bytes: &[u8]) -> Outcome<View> {
        let next = Workspace::load(bytes)?;
        let rendered = view(&next);
        self.workspace = Some(next);
        Ok(rendered)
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
        assert!(steps > 0 && steps < v.effort.eligible, "{steps} of {}", v.effort.eligible);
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
    fn restart_restores_view() {
        let mut a = Session::default();
        a.apply(r#"{"type":"sample"}"#).unwrap();
        let v = a.apply(r#"{"type":"settings","goal":"screen","citations":1}"#).unwrap();
        let mut b = Session::default();
        let w = b.load(&a.save().unwrap()).unwrap();
        assert_eq!(serde_json::to_string(&v).unwrap(), serde_json::to_string(&w).unwrap());
    }
}

/// Serialize a view. The contract holds only strings, integers and enums.
pub fn encode(view: &View) -> String {
    serde_json::to_string(view).unwrap_or_else(|_| "null".into())
}
