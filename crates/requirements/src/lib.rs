//! Requirement context: sentences that oblige or invite a response.
#![forbid(unsafe_code)]
use sb_kernel::{digest, DomainError, Outcome, MAX_REQUIREMENTS};
use sb_solicitation::Solicitation;
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Obligation {
    Must,
    Should,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Requirement {
    pub id: String,
    pub section: String,
    pub text: String,
    pub obligation: Obligation,
    pub points: u32,
    /// Identity of the obligation text. A changed sentence voids earlier judgments.
    pub digest: String,
}

fn obligation(sentence: &str) -> Option<Obligation> {
    let words: Vec<String> = sentence
        .split(|c: char| !c.is_alphanumeric())
        .map(str::to_lowercase)
        .collect();
    let has = |w: &str| words.iter().any(|x| x == w);
    if has("shall") || has("must") || has("required") {
        Some(Obligation::Must)
    } else if has("should") || has("may") || has("desirable") || has("preferred") {
        Some(Obligation::Should)
    } else {
        None
    }
}

fn points(sentence: &str) -> u32 {
    let lower = sentence.to_lowercase();
    let Some(end) = lower.find(" points)") else {
        return 0;
    };
    let Some(start) = lower[..end].rfind('(') else {
        return 0;
    };
    lower[start + 1..end]
        .trim()
        .parse()
        .unwrap_or(0)
        .min(10_000)
}

fn list_item(line: &str) -> bool {
    let rest = line.trim_start_matches(|c: char| c.is_ascii_digit());
    line.starts_with(['-', '*', '\u{2022}', '('])
        || (rest.len() < line.len() && rest.starts_with([')', '.']))
}

/// Rejoin hard-wrapped lines. A new paragraph starts after a line that ends a
/// clause, or at a list marker.
fn paragraphs(lines: &[String]) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for line in lines {
        match out.last_mut() {
            Some(open) if !open.ends_with(['.', '!', '?', ':', ';']) && !list_item(line) => {
                open.push(' ');
                open.push_str(line);
            }
            _ => out.push(line.clone()),
        }
    }
    out
}

/// A full stop after an initial or a common abbreviation does not end a sentence.
fn abbreviation(before: &str) -> bool {
    let word = before
        .rsplit([' ', '('])
        .next()
        .unwrap_or_default()
        .trim_end_matches('.');
    let lower = word.to_lowercase();
    [
        "e.g", "i.e", "vs", "no", "inc", "u.s", "u.k", "st", "dr", "mr", "ms",
    ]
    .contains(&lower.as_str())
        || (word.chars().count() == 1 && word.chars().all(char::is_uppercase))
}

fn sentences(paragraph: &str) -> Vec<&str> {
    let (mut out, mut start) = (vec![], 0);
    for (at, _) in paragraph.match_indices(". ") {
        if !abbreviation(&paragraph[start..=at]) {
            out.push(paragraph[start..=at].trim());
            start = at + 2;
        }
    }
    out.push(paragraph[start..].trim());
    out.retain(|s| !s.is_empty());
    out
}

/// Extract requirements in document order with stable per-section ids.
pub fn extract(solicitation: &Solicitation) -> Outcome<Vec<Requirement>> {
    let mut out: Vec<Requirement> = vec![];
    for section in &solicitation.sections {
        let mut n = 0;
        let paragraphs = paragraphs(&section.lines);
        for sentence in paragraphs.iter().flat_map(|p| sentences(p)) {
            let sentence = sentence.trim_start_matches(['-', '*', ' ']);
            let Some(kind) = obligation(sentence) else {
                continue;
            };
            n += 1;
            out.push(Requirement {
                id: format!("R{}-{n}", section.number),
                section: section.number.clone(),
                text: sentence.to_string(),
                obligation: kind,
                points: points(sentence),
                // Identical sentences in different places keep separate verdicts.
                digest: digest(&[
                    &section.number,
                    &out.iter()
                        .filter(|r| r.section == section.number && r.text == sentence)
                        .count()
                        .to_string(),
                    sentence,
                ]),
            });
            if out.len() > MAX_REQUIREMENTS {
                return Err(DomainError::new(
                    "too_many_requirements",
                    format!("more than {MAX_REQUIREMENTS} requirements"),
                ));
            }
        }
    }
    if out.is_empty() {
        return Err(DomainError::new(
            "no_requirements",
            "no sentence uses shall, must, required, should or may",
        ));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn classifies_and_scores() {
        let s = sb_solicitation::parse("## 2 X\nThe vendor shall migrate data (20 points). It should train staff. Background only.").unwrap();
        let r = extract(&s).unwrap();
        assert_eq!(r.len(), 2);
        assert_eq!(
            (r[0].id.as_str(), r[0].points, r[1].obligation),
            ("R2-1", 20, Obligation::Should)
        );
    }
    #[test]
    fn wrapped_lines_and_abbreviations_stay_whole() {
        let s = sb_solicitation::parse("## 1 X\nThe offeror shall provide\nan authorization letter (30 points).\nThe U.S. Government requires that staff must train.\n## 2 Y\nThe U.S. Government requires that staff must train.").unwrap();
        let r = extract(&s).unwrap();
        assert_eq!((r.len(), r[0].points), (3, 30));
        assert!(r[1].text.starts_with("The U.S. Government"));
        assert_ne!(r[1].digest, r[2].digest);
    }
    #[test]
    fn prose_without_obligations_is_rejected() {
        let s = sb_solicitation::parse("## 1 X\nWelcome.").unwrap();
        assert_eq!(extract(&s).unwrap_err().code, "no_requirements");
    }
}
