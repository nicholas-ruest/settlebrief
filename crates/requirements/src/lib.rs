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

fn sentences(line: &str) -> impl Iterator<Item = &str> {
    line.split_inclusive(". ")
        .map(str::trim)
        .filter(|s| !s.is_empty())
}

/// Extract requirements in document order with stable per-section ids.
pub fn extract(solicitation: &Solicitation) -> Outcome<Vec<Requirement>> {
    let mut out: Vec<Requirement> = vec![];
    for section in &solicitation.sections {
        let mut n = 0;
        for sentence in section.lines.iter().flat_map(|l| sentences(l)) {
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
                digest: digest(&[sentence]),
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
    fn prose_without_obligations_is_rejected() {
        let s = sb_solicitation::parse("## 1 X\nWelcome.").unwrap();
        assert_eq!(extract(&s).unwrap_err().code, "no_requirements");
    }
}
