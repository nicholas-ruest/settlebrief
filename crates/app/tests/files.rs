//! Crafted and corrupted workspace files, rejection safety and undo.
mod common;
use common::*;
use sb_app::Session;
use sb_codec::{encode, JudgmentRecord, WorkspaceFile, VERSION};

fn sample() -> Session {
    let mut s = Session::default();
    s.apply(r#"{"type":"sample"}"#).unwrap();
    s
}
fn frame(body: &[u8]) -> Vec<u8> {
    let hex: String = body.iter().map(|b| format!("{b:02x}")).collect();
    let mut out = b"SBRF1".to_vec();
    out.extend_from_slice(sb_kernel::digest(&[&hex]).as_bytes());
    out.extend_from_slice(body);
    out
}
fn file() -> WorkspaceFile {
    WorkspaceFile {
        version: VERSION,
        solicitation: sb_app::SAMPLE_SOLICITATION.into(),
        evidence: sb_app::SAMPLE_EVIDENCE.into(),
        policy: sb_app::SAMPLE_POLICY.into(),
        citations: 1,
        ..Default::default()
    }
}

#[test]
fn should_reject_every_truncation_and_bit_flip_and_keep_state() {
    let mut s = sample();
    let good = s.save().unwrap();
    for n in (0..good.len()).step_by(7) {
        assert!(s.load(&good[..n]).is_err(), "truncated {n}");
    }
    for n in (0..good.len()).step_by(11) {
        let mut bad = good.clone();
        bad[n] ^= 0x10;
        assert!(s.load(&bad).is_err(), "flip {n}");
    }
    assert_eq!(s.save().unwrap(), good);
}

#[test]
fn should_not_panic_when_checksummed_body_is_random() {
    let mut s = sample();
    let good = s.save().unwrap();
    let body = good[69..].to_vec();
    let mut rng = Rng(5);
    for _ in 0..3000 {
        let mut b = body.clone();
        for _ in 0..1 + rng.below(4) {
            let i = rng.below(b.len());
            b[i] = rng.below(256) as u8;
        }
        b.truncate(1 + rng.below(b.len()));
        let mut t = Session::default();
        let _ = t.load(&frame(&b));
    }
}

#[test]
fn should_reject_invalid_field_values_and_keep_state() {
    let mut s = sample();
    let before = s.save().unwrap();
    let j = |v, len: usize, n: usize| JudgmentRecord {
        requirement_digest: "a".repeat(len),
        evidence_digest: "b".repeat(64),
        verdict: v,
        note: "n".repeat(n),
        ..Default::default()
    };
    let cases = [
        WorkspaceFile { goal: 2, ..file() },
        WorkspaceFile {
            citations: 0,
            ..file()
        },
        WorkspaceFile {
            citations: u32::MAX,
            ..file()
        },
        WorkspaceFile {
            version: 0,
            ..file()
        },
        WorkspaceFile {
            judgments: vec![j(3, 64, 0)],
            ..file()
        },
        WorkspaceFile {
            judgments: vec![j(1, 3, 0)],
            ..file()
        },
        WorkspaceFile {
            judgments: vec![j(1, 64, 2001)],
            ..file()
        },
        WorkspaceFile {
            policy: "def broken(".into(),
            ..file()
        },
    ];
    for c in cases {
        assert!(s.load(&encode(&c)).is_err(), "{c:?}");
    }
    assert_eq!(s.save().unwrap(), before);
}

#[test]
fn should_restore_each_accepted_state_when_undoing_past_the_limit() {
    let mut s = sample();
    let mut states = vec![s.save().unwrap()];
    for i in 0..60 {
        note(&mut s, "R1-1", &format!("n{i}")).unwrap();
        assert!(note(&mut s, "nope", "x").is_err());
        states.push(s.save().unwrap());
    }
    for i in 0..50 {
        s.apply(r#"{"type":"undo"}"#).unwrap();
        assert_eq!(s.save().unwrap(), states[59 - i]);
    }
    assert_eq!(
        s.apply(r#"{"type":"undo"}"#).unwrap_err().code,
        "nothing_to_undo"
    );
}

#[test]
fn should_reload_its_own_save_when_every_pair_has_a_maximum_note() {
    let words = "alpha bravo carbon delta echo";
    let sol = format!(
        "## 1 A\n{}",
        (0..200)
            .map(|i| format!("The vendor shall do {words} task{i}.\n"))
            .collect::<String>()
    );
    let ev: String = (0..8)
        .map(|i| format!("## E{i} | id: E{i}\n{words} {i}\n"))
        .collect();
    let mut s = Session::default();
    let v = sources(&mut s, &sol, &ev, POLICY).unwrap();
    let pairs: Vec<_> = v
        .rows
        .iter()
        .flat_map(|r| {
            r.cells
                .iter()
                .map(move |c| (r.requirement.clone(), c.evidence.clone()))
        })
        .collect();
    let long = "x".repeat(2000);
    let mut accepted = 0;
    for (r, e) in &pairs {
        if judge(&mut s, r, e, Some("partial"), &long).is_err() {
            break;
        }
        accepted += 1;
    }
    let bytes = s.save().unwrap();
    let out = Session::default().load(&bytes).map(|_| ());
    assert!(
        out.is_ok(),
        "{accepted}/{} judgments accepted, save = {} bytes, load: {:?}",
        pairs.len(),
        bytes.len(),
        out
    );
}
