//! View contract. TypeScript renders these fields and derives no rules from them.
use sb_board::{derive, Board};
use sb_budget::Budget;
use sb_outline::{assemble, Line, Outline};
use sb_review::{effort, queue, Effort};
use sb_settlement::{CellState, Goal};
use sb_workspace::Workspace;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct Cell {
    pub evidence: String,
    pub title: String,
    pub body: String,
    pub kind: String,
    pub sector: String,
    pub year: u32,
    pub millipages: u32,
    pub source: String,
    pub state: CellState,
    pub verdict: Option<sb_judgment::Verdict>,
    pub cited: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct RowView {
    pub requirement: String,
    pub section: String,
    pub points: u32,
    pub text: String,
    /// Requirement text without its boilerplate opening, for the navigator.
    pub label: String,
    /// A few words naming the topic, short enough for the navigator.
    pub title: String,
    pub mandatory: bool,
    pub status: sb_coverage::Status,
    pub cells: Vec<Cell>,
    pub excluded: Vec<Excluded>,
    pub truncated: usize,
    pub note: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Excluded {
    pub evidence: String,
    pub title: String,
    pub year: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct SectionView {
    pub number: String,
    pub title: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Ask {
    pub requirement: String,
    pub evidence: String,
}

#[derive(Debug, Serialize)]
pub struct View {
    pub title: String,
    pub can_undo: bool,
    pub sections: Vec<SectionView>,
    pub goal: Goal,
    pub citations: usize,
    pub screen: Option<bool>,
    pub hidden_removed: usize,
    /// Saved verdicts that no longer match any eligible pair.
    pub detached: usize,
    pub effort: Effort,
    pub rows: Vec<RowView>,
    pub queue: Vec<Ask>,
    pub budget: Budget,
    pub solicitation_text: String,
    pub evidence_text: String,
    pub policy: String,
}

fn short_label(text: &str) -> String {
    let mut rest = text.trim_end_matches('.');
    for modal in [" shall ", " must ", " should ", " may "] {
        if let Some(at) = rest.find(modal).filter(|&at| at < 40) {
            rest = &rest[at + modal.len()..];
            break;
        }
    }
    if let Some(at) = rest
        .rfind(" (")
        .filter(|&at| rest[at..].ends_with(" points)"))
    {
        rest = &rest[..at];
    }
    for opening in [
        "describe its approach to ",
        "describe its ",
        "document its ",
        "provide a ",
        "provide an ",
        "explain how ",
        "describe ",
    ] {
        let found = rest
            .get(..opening.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(opening));
        if found {
            rest = &rest[opening.len()..];
            break;
        }
    }
    let mut chars = rest.chars();
    chars
        .next()
        .map_or_else(String::new, |c| c.to_uppercase().chain(chars).collect())
}

/// Cut a label at its first qualifying clause so the navigator never truncates.
/// A cut that would leave a single word is skipped.
fn short_title(label: &str) -> String {
    let mut rest = label;
    for verb in ["Support ", "Hold ", "Provide ", "Include "] {
        if let Some(tail) = rest.strip_prefix(verb) {
            rest = tail;
            break;
        }
    }
    let cut = [
        " without ",
        " after ",
        " before ",
        " for ",
        " that ",
        " which ",
        " when ",
        " while ",
        " is ",
        " are ",
        " with ",
        ", ",
    ]
    .iter()
    .filter_map(|mark| rest.find(mark))
    .filter(|&at| rest[..at].contains(' '))
    .min();
    let words: Vec<&str> = rest[..cut.unwrap_or(rest.len())]
        .split_whitespace()
        .collect();
    let title = words[..words.len().min(6)].join(" ");
    let mut chars = title.chars();
    chars
        .next()
        .map_or_else(String::new, |c| c.to_uppercase().chain(chars).collect())
}

fn board(ws: &Workspace) -> Board {
    derive(&ws.corpus, &ws.ledger, ws.goal, ws.citations)
}

fn outline_of(ws: &Workspace, board: &Board) -> Outline {
    let c = &ws.corpus;
    let lines: Vec<Line<'_>> = c
        .requirements
        .iter()
        .enumerate()
        .map(|(i, requirement)| Line {
            requirement,
            coverage: &board.coverage[i],
            candidates: c.eligible[i].iter().map(|&e| &c.evidence[e]).collect(),
            note: ws.notes.get(&requirement.digest).map_or("", String::as_str),
        })
        .collect();
    assemble(&c.solicitation, &lines)
}

pub(crate) fn outline(ws: &Workspace) -> Outline {
    // A bid screen must never be exported as if it were the cited outline.
    outline_of(
        ws,
        &derive(&ws.corpus, &ws.ledger, Goal::Outline, ws.citations),
    )
}

pub fn view(ws: &Workspace) -> View {
    let b = board(ws);
    let c = &ws.corpus;
    let rows = c
        .requirements
        .iter()
        .enumerate()
        .map(|(i, r)| RowView {
            requirement: r.id.clone(),
            section: r.section.clone(),
            points: r.points,
            text: r.text.clone(),
            label: short_label(&r.text),
            title: short_title(&short_label(&r.text)),
            mandatory: b.rows[i].mandatory,
            status: b.coverage[i].status,
            cells: c.eligible[i]
                .iter()
                .enumerate()
                .map(|(j, &e)| Cell {
                    evidence: c.evidence[e].id.clone(),
                    title: c.evidence[e].title.clone(),
                    body: c.evidence[e].body.clone(),
                    kind: c.evidence[e].kind.clone(),
                    sector: c.evidence[e].sector.clone(),
                    year: c.evidence[e].year,
                    millipages: c.evidence[e].millipages,
                    source: c.evidence[e].digest.chars().take(12).collect(),
                    state: b.states[i][j],
                    verdict: b.rows[i].cells[j],
                    cited: b.coverage[i].cited.contains(&j),
                })
                .collect(),
            excluded: c.excluded[i]
                .iter()
                .map(|&e| Excluded {
                    evidence: c.evidence[e].id.clone(),
                    title: c.evidence[e].title.clone(),
                    year: c.evidence[e].year,
                })
                .collect(),
            truncated: c.truncated[i],
            note: ws.notes.get(&r.digest).cloned().unwrap_or_default(),
        })
        .collect();
    let asks = queue(&b.rows, &b.states, ws.goal)
        .into_iter()
        .map(|a| Ask {
            requirement: c.requirements[a.row].id.clone(),
            evidence: c.evidence[c.eligible[a.row][a.cell]].id.clone(),
        })
        .collect();
    View {
        title: c.solicitation.title.clone(),
        can_undo: false,
        sections: c
            .solicitation
            .sections
            .iter()
            .filter(|s| c.requirements.iter().any(|r| r.section == s.number))
            .map(|s| SectionView {
                number: s.number.clone(),
                title: s.title.clone(),
            })
            .collect(),
        goal: ws.goal,
        citations: ws.citations,
        screen: b.screen,
        hidden_removed: c.solicitation.hidden_removed,
        detached: ws.detached(),
        effort: effort(&b.states),
        rows,
        queue: asks,
        budget: sb_budget::plan(&outline_of(ws, &b)),
        solicitation_text: ws.solicitation_text.clone(),
        evidence_text: ws.evidence_text.clone(),
        policy: ws.policy.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::{short_label, short_title};
    #[test]
    fn titles_stop_at_the_first_clause_but_keep_two_words() {
        for (label, title) in [
            (
                "Migrating member records without service interruption",
                "Migrating member records",
            ),
            ("Data quality is validated after migration", "Data quality"),
            (
                "Support accessibility conformance testing",
                "Accessibility conformance testing",
            ),
            ("Staff training for the service desk", "Staff training"),
            (
                "Hold FedRAMP High authorization",
                "FedRAMP High authorization",
            ),
            ("Plans for recovery", "Plans for recovery"),
            ("", ""),
        ] {
            assert_eq!(short_title(label), title, "{label}");
        }
    }
    #[test]
    fn labels_drop_boilerplate_and_points() {
        assert_eq!(
            short_label("The offeror shall document its incident process (20 points)."),
            "Incident process"
        );
        assert_eq!(short_label("Résumés required."), "Résumés required");
    }
}
