//! Solicitation context: titled, numbered sections and a declared page limit.
#![forbid(unsafe_code)]
use sb_kernel::{bounded_document, DomainError, Outcome};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Section {
    pub number: String,
    pub title: String,
    pub lines: Vec<String>,
}

/// Aggregate root: one parsed solicitation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Solicitation {
    pub title: String,
    pub page_limit: Option<u32>,
    pub sections: Vec<Section>,
    pub hidden_removed: usize,
}

/// Parse `# title`, `## <number> <title>` headings and an optional `Page limit: N`.
pub fn parse(source: &str) -> Outcome<Solicitation> {
    bounded_document("solicitation", source)?;
    let cleaned = sb_text::clean(source);
    let mut out = Solicitation {
        title: String::new(),
        page_limit: None,
        sections: vec![],
        hidden_removed: cleaned.removed,
    };
    for line in cleaned
        .text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
    {
        if let Some(heading) = line.strip_prefix("## ") {
            let (number, title) = heading.split_once(' ').unwrap_or((heading, heading));
            let number = number.trim_end_matches('.').to_string();
            if out.sections.iter().any(|s| s.number == number) {
                return Err(DomainError::new(
                    "duplicate_section",
                    format!("section {number} appears twice"),
                ));
            }
            out.sections.push(Section {
                number,
                title: title.to_string(),
                lines: vec![],
            });
        } else if let Some(title) = line.strip_prefix("# ") {
            out.title = title.to_string();
        } else if let Some(limit) = line.to_lowercase().strip_prefix("page limit:") {
            let pages: u32 = limit
                .split_whitespace()
                .next()
                .and_then(|n| n.parse().ok())
                .filter(|n| (1..=2000).contains(n))
                .ok_or_else(|| {
                    DomainError::new("bad_page_limit", "page limit must be 1 to 2000")
                })?;
            out.page_limit = Some(pages);
        } else if let Some(section) = out.sections.last_mut() {
            section.lines.push(line.to_string());
        }
    }
    if out.sections.is_empty() {
        return Err(DomainError::new(
            "no_sections",
            "add at least one '## 1.1 Title' section heading",
        ));
    }
    if out.title.is_empty() {
        out.title = "Untitled solicitation".into();
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads_sections_and_limit() {
        let s =
            parse("# RFP\nPage limit: 12 pages\n## 1. Approach\nThe vendor shall plan.").unwrap();
        assert_eq!(
            (s.page_limit, s.sections[0].number.as_str()),
            (Some(12), "1")
        );
    }
    #[test]
    fn rejects_duplicates_and_headingless_text() {
        assert_eq!(
            parse("## 1 A\n## 1 B").unwrap_err().code,
            "duplicate_section"
        );
        assert_eq!(parse("just prose").unwrap_err().code, "no_sections");
        assert_eq!(
            parse("Page limit: zero\n## 1 A").unwrap_err().code,
            "bad_page_limit"
        );
    }
}
