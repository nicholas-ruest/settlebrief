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
    pub state: CellState,
    pub verdict: Option<sb_judgment::Verdict>,
    pub cited: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct RowView {
    pub requirement: String,
    pub text: String,
    pub mandatory: bool,
    pub status: sb_coverage::Status,
    pub cells: Vec<Cell>,
    pub excluded: Vec<String>,
    pub note: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Ask {
    pub requirement: String,
    pub requirement_text: String,
    pub evidence: String,
    pub evidence_title: String,
    pub evidence_body: String,
    pub evidence_year: u32,
}

#[derive(Debug, Serialize)]
pub struct View {
    pub title: String,
    pub goal: Goal,
    pub citations: usize,
    pub screen: Option<bool>,
    pub hidden_removed: usize,
    pub effort: Effort,
    pub rows: Vec<RowView>,
    pub queue: Vec<Ask>,
    pub budget: Budget,
    pub solicitation_text: String,
    pub evidence_text: String,
    pub policy: String,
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
    outline_of(ws, &board(ws))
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
            text: r.text.clone(),
            mandatory: b.rows[i].mandatory,
            status: b.coverage[i].status,
            cells: c.eligible[i]
                .iter()
                .enumerate()
                .map(|(j, &e)| Cell {
                    evidence: c.evidence[e].id.clone(),
                    state: b.states[i][j],
                    verdict: b.rows[i].cells[j],
                    cited: b.coverage[i].cited.contains(&j),
                })
                .collect(),
            excluded: c.excluded[i].iter().map(|&e| c.evidence[e].id.clone()).collect(),
            note: ws.notes.get(&r.digest).cloned().unwrap_or_default(),
        })
        .collect();
    let asks = queue(&b.rows, &b.states, ws.goal)
        .into_iter()
        .map(|a| {
            let (r, e) = (&c.requirements[a.row], &c.evidence[c.eligible[a.row][a.cell]]);
            Ask {
                requirement: r.id.clone(),
                requirement_text: r.text.clone(),
                evidence: e.id.clone(),
                evidence_title: e.title.clone(),
                evidence_body: e.body.clone(),
                evidence_year: e.year,
            }
        })
        .collect();
    View {
        title: c.solicitation.title.clone(),
        goal: ws.goal,
        citations: ws.citations,
        screen: b.screen,
        hidden_removed: c.solicitation.hidden_removed,
        effort: effort(&b.states),
        rows,
        queue: asks,
        budget: sb_budget::plan(&outline_of(ws, &b)),
        solicitation_text: ws.solicitation_text.clone(),
        evidence_text: ws.evidence_text.clone(),
        policy: ws.policy.clone(),
    }
}
