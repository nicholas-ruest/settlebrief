//! Shared kernel: digests, limits and the single domain error type.
#![forbid(unsafe_code)]
use serde::Serialize;
use sha2::{Digest, Sha256};

/// Largest solicitation or evidence document accepted, in bytes.
pub const MAX_DOC_BYTES: usize = 200_000;
/// Largest number of requirements extracted from one solicitation.
pub const MAX_REQUIREMENTS: usize = 200;
/// Largest number of evidence items in one library.
pub const MAX_EVIDENCE: usize = 300;
/// Largest consultant note, in characters.
pub const MAX_NOTE_CHARS: usize = 2_000;

/// A rejected input or command. `code` is stable and safe to branch on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DomainError {
    pub code: &'static str,
    pub message: String,
}

impl DomainError {
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

impl std::fmt::Display for DomainError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for DomainError {}

/// Result alias used across contexts.
pub type Outcome<T> = Result<T, DomainError>;

/// Full SHA-256 hex digest over length-prefixed parts, so part boundaries matter.
pub fn digest(parts: &[&str]) -> String {
    let mut hash = Sha256::new();
    for part in parts {
        hash.update((part.len() as u64).to_le_bytes());
        hash.update(part.as_bytes());
    }
    hash.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

/// Reject documents that are empty or over the size bound.
pub fn bounded_document(label: &str, text: &str) -> Outcome<()> {
    if text.trim().is_empty() {
        return Err(DomainError::new("empty", format!("{label} is empty")));
    }
    if text.len() > MAX_DOC_BYTES {
        return Err(DomainError::new(
            "too_large",
            format!("{label} exceeds {MAX_DOC_BYTES} bytes"),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn digest_respects_part_boundaries() {
        assert_ne!(digest(&["ab", "c"]), digest(&["a", "bc"]));
        assert_eq!(digest(&["a"]).len(), 64);
    }
    #[test]
    fn documents_are_bounded() {
        assert_eq!(bounded_document("x", "  ").unwrap_err().code, "empty");
        let big = "a".repeat(MAX_DOC_BYTES + 1);
        assert_eq!(bounded_document("x", &big).unwrap_err().code, "too_large");
    }
}
