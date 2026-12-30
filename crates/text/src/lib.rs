//! Normalization of pasted text. Invisible characters are removed and counted.
#![forbid(unsafe_code)]

const STOP: &[&str] = &[
    "the",
    "and",
    "for",
    "with",
    "that",
    "this",
    "shall",
    "must",
    "should",
    "will",
    "may",
    "are",
    "offeror",
    "contractor",
    "vendor",
    "provide",
    "describe",
    "its",
    "from",
    "any",
    "all",
    "has",
    "have",
    "our",
    "not",
    "but",
    "was",
    "were",
    "their",
    "least",
    "one",
    "two",
    "points",
];

/// Text with control and zero-width characters removed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cleaned {
    pub text: String,
    pub removed: usize,
}

fn invisible(c: char) -> bool {
    matches!(c, '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{2064}' | '\u{FEFF}' | '\u{00AD}' | '\u{2066}'..='\u{2069}' | '\u{061C}' | '\u{180E}' | '\u{E0000}'..='\u{E007F}')
        || (c.is_control() && c != '\n' && c != '\t')
}

/// Remove characters a reader cannot see. CR is dropped without being counted.
pub fn clean(input: &str) -> Cleaned {
    let mut removed = 0;
    let text = input
        .chars()
        .filter(|&c| {
            if c == '\r' {
                return false;
            }
            let drop = invisible(c);
            removed += usize::from(drop);
            !drop
        })
        .collect();
    Cleaned { text, removed }
}

fn singular(word: String) -> String {
    if let Some(stem) = word.strip_suffix("ies").filter(|s| s.len() >= 3) {
        return format!("{stem}y");
    }
    if let Some(stem) = word.strip_suffix("sses") {
        return format!("{stem}ss");
    }
    match word.strip_suffix('s') {
        Some(stem) if stem.len() >= 3 && !stem.ends_with(['s', 'u', 'i']) => stem.to_string(),
        _ => word,
    }
}

/// Lower-case content words with a light plural fold.
pub fn tokens(input: &str) -> Vec<String> {
    input
        .split(|c: char| !c.is_alphanumeric())
        .map(str::to_lowercase)
        .filter(|w| w.chars().count() > 2 && !STOP.contains(&w.as_str()))
        .map(singular)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hidden_characters_are_counted() {
        let c = clean("a\u{200B}b\u{202E}c\r\n");
        assert_eq!((c.text.as_str(), c.removed), ("abc\n", 2));
    }
    #[test]
    fn stopwords_and_plurals_fold() {
        assert_eq!(
            tokens("The offeror shall describe migrations"),
            vec!["migration"]
        );
    }
}
