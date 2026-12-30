//! Evidence context: the firm's reusable proof, with provenance fields.
#![forbid(unsafe_code)]
use sb_kernel::{bounded_document, digest, DomainError, Outcome, MAX_EVIDENCE};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Evidence {
    pub id: String,
    pub title: String,
    pub kind: String,
    pub year: u32,
    pub sector: String,
    /// Estimated response length in thousandths of a page.
    pub millipages: u32,
    pub body: String,
    /// Identity of content and provenance. Any edit voids earlier judgments.
    pub digest: String,
}

fn bad(message: impl Into<String>) -> DomainError {
    DomainError::new("bad_evidence", message)
}

fn header(line: &str) -> Outcome<Evidence> {
    let mut parts = line.split('|').map(str::trim);
    let title = parts
        .next()
        .filter(|t| !t.is_empty())
        .ok_or_else(|| bad("evidence title missing"))?;
    let mut e = Evidence {
        id: String::new(),
        title: title.into(),
        kind: "note".into(),
        year: 0,
        sector: "unspecified".into(),
        millipages: 500,
        body: String::new(),
        digest: String::new(),
    };
    for field in parts {
        let (key, value) = field
            .split_once(':')
            .ok_or_else(|| bad(format!("field '{field}' needs 'key: value'")))?;
        let value = value.trim();
        match key.trim() {
            "id" => e.id = value.into(),
            "kind" => e.kind = value.into(),
            "sector" => e.sector = value.into(),
            "year" => e.year = value.parse().map_err(|_| bad("year must be a number"))?,
            "pages" => {
                let pages: f64 = value.parse().map_err(|_| bad("pages must be a number"))?;
                if !(0.05..=20.0).contains(&pages) {
                    return Err(bad("pages must be between 0.05 and 20"));
                }
                e.millipages = (pages * 1000.0).round() as u32;
            }
            other => return Err(bad(format!("unknown field '{other}'"))),
        }
    }
    let valid_id = !e.id.is_empty()
        && e.id.len() <= 32
        && e.id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    if !valid_id {
        return Err(bad(format!(
            "'{title}' needs an id of letters, digits or '-'"
        )));
    }
    Ok(e)
}

/// Parse `## Title | id: E1 | kind: case-study | year: 2025 | pages: 0.5` blocks.
pub fn parse(source: &str) -> Outcome<Vec<Evidence>> {
    bounded_document("evidence library", source)?;
    let mut items: Vec<Evidence> = vec![];
    for line in sb_text::clean(source)
        .text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
    {
        if let Some(rest) = line.strip_prefix("## ") {
            let item = header(rest)?;
            if items.iter().any(|x| x.id == item.id) {
                return Err(bad(format!("duplicate evidence id {}", item.id)));
            }
            items.push(item);
            if items.len() > MAX_EVIDENCE {
                return Err(bad(format!("more than {MAX_EVIDENCE} items")));
            }
        } else if let Some(item) = items.last_mut() {
            if !item.body.is_empty() {
                item.body.push('\n');
            }
            item.body.push_str(line);
        }
    }
    if items.is_empty() {
        return Err(bad("no '## Title | id: E1' blocks found"));
    }
    for e in &mut items {
        if e.body.is_empty() {
            return Err(bad(format!("{} has no body text", e.id)));
        }
        e.digest = digest(&[
            &e.title,
            &e.kind,
            &e.year.to_string(),
            &e.sector,
            &e.millipages.to_string(),
            &e.body,
        ]);
    }
    Ok(items)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_provenance_fields() {
        let e = parse(
            "## Portal | id: E1 | kind: case-study | year: 2025 | pages: 0.4\nMigrated records.",
        )
        .unwrap();
        assert_eq!((e[0].millipages, e[0].year), (400, 2025));
    }
    #[test]
    fn edits_change_identity() {
        let a = parse("## P | id: E1\none").unwrap();
        let b = parse("## P | id: E1\ntwo").unwrap();
        assert_ne!(a[0].digest, b[0].digest);
    }
    #[test]
    fn rejects_malformed_items() {
        for bad in [
            "## P\nx",
            "## P | id: E1",
            "## P | id: E1 | pages: 99\nx",
            "## P | id: E1 | colour: red\nx",
            "## P | id: E1\nx\n## Q | id: E1\ny",
        ] {
            assert_eq!(parse(bad).unwrap_err().code, "bad_evidence", "{bad}");
        }
    }
}
