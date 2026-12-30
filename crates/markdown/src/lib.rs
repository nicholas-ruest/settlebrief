//! Markdown export with the same statuses and provenance as the Word export.
#![forbid(unsafe_code)]
use sb_budget::Budget;
use sb_outline::{label, Outline};

/// Keep untrusted text on one line and inert as Markdown or HTML.
fn inline(text: &str) -> String {
    text.chars()
        .map(|c| {
            if c.is_control() || matches!(c, '\u{2028}' | '\u{2029}') {
                ' '
            } else {
                c
            }
        })
        .flat_map(|c| {
            let escape = matches!(
                c,
                '\\' | '`' | '*' | '_' | '[' | ']' | '<' | '>' | '#' | '|'
            );
            escape.then_some('\\').into_iter().chain([c])
        })
        .collect()
}

pub fn export(outline: &Outline, budget: &Budget) -> String {
    let mut out = format!(
        "# {}\n\nEstimated pages: {:.1}",
        inline(&outline.title),
        f64::from(budget.estimated) / 1000.0
    );
    if let Some(limit) = budget.limit {
        out += &format!(
            " of {}{}",
            limit / 1000,
            if budget.over { " (OVER LIMIT)" } else { "" }
        );
    }
    out.push('\n');
    for part in &outline.parts {
        out += &format!("\n## {} {}\n", inline(&part.number), inline(&part.title));
        for e in &part.entries {
            out += &format!(
                "\n### {} — {}\n\n> {}\n\n",
                inline(&e.requirement_id),
                label(e.status),
                inline(&e.requirement)
            );
            for c in &e.citations {
                out += &format!(
                    "- Evidence {}: {} ({}), source {}\n",
                    inline(&c.evidence_id),
                    inline(&c.title),
                    c.year,
                    &c.digest[..c.digest.len().min(12)]
                );
            }
            if !e.note.is_empty() {
                out += &format!("- Note: {}\n", inline(&e.note));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hostile_titles_stay_inert() {
        let o = Outline {
            title: "<img src=x>\n# [a](b)".into(),
            page_limit: Some(1),
            parts: vec![],
        };
        let text = export(&o, &sb_budget::plan(&o));
        assert!(text.starts_with("# \\<img src=x\\> \\# \\[a\\](b)\n"));
    }
}
