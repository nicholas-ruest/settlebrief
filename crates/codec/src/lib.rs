//! Workspace files: buffa protobuf behind a magic header and SHA-256 checksum.
#![forbid(unsafe_code)]
use buffa::Message;
use sb_kernel::{digest, DomainError, Outcome};

/// Generated from `proto/workspace.proto`.
#[allow(clippy::all, unused_qualifications, missing_docs)]
pub mod pb {
    include!(concat!(env!("OUT_DIR"), "/workspace_gen.rs"));
}
pub use pb::settlebrief::v1::{JudgmentRecord, NoteRecord, WorkspaceFile};

pub const VERSION: u32 = 1;
const MAGIC: &[u8] = b"SBRF1";
/// Largest workspace file accepted.
/// Covers every accepted workspace: 1,600 pairs with maximum-length notes.
pub const MAX_FILE_BYTES: usize = 16_000_000;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn checksum(body: &[u8]) -> String {
    digest(&[&hex(body)])
}

pub fn encode(file: &WorkspaceFile) -> Vec<u8> {
    let body = file.encode_to_vec();
    let mut out = MAGIC.to_vec();
    out.extend_from_slice(checksum(&body).as_bytes());
    out.extend_from_slice(&body);
    out
}

pub fn decode(bytes: &[u8]) -> Outcome<WorkspaceFile> {
    let bad = |m: &str| DomainError::new("bad_file", m);
    if bytes.len() > MAX_FILE_BYTES {
        return Err(bad("file is too large"));
    }
    let rest = bytes
        .strip_prefix(MAGIC)
        .ok_or_else(|| bad("not a Settlebrief workspace file"))?;
    if rest.len() < 64 {
        return Err(bad("file is truncated"));
    }
    let (sum, body) = rest.split_at(64);
    if sum != checksum(body).as_bytes() {
        return Err(bad(
            "checksum does not match; the file was altered or truncated",
        ));
    }
    let file = WorkspaceFile::decode_from_slice(body).map_err(|e| bad(&e.to_string()))?;
    if file.version != VERSION {
        return Err(bad("unsupported workspace version"));
    }
    Ok(file)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trips_and_rejects_tampering() {
        let file = WorkspaceFile {
            version: VERSION,
            solicitation: "s".into(),
            ..Default::default()
        };
        let bytes = encode(&file);
        assert_eq!(decode(&bytes).unwrap().solicitation, "s");
        let mut altered = bytes.clone();
        *altered.last_mut().unwrap() ^= 1;
        assert_eq!(decode(&altered).unwrap_err().code, "bad_file");
        assert_eq!(decode(&bytes[..20]).unwrap_err().code, "bad_file");
        assert_eq!(decode(b"hello").unwrap_err().code, "bad_file");
    }
    #[test]
    fn rejects_future_version() {
        let file = WorkspaceFile {
            version: 9,
            ..Default::default()
        };
        assert_eq!(decode(&encode(&file)).unwrap_err().code, "bad_file");
    }
}
