//! One command at the size limits.
mod common;
use common::*;
use sb_app::{encode, Session};
use std::time::Instant;

#[test]
fn should_answer_one_command_quickly_at_maximum_size() {
    let w = [
        "alpha", "bravo", "carbon", "delta", "echo", "foxtrot", "golf", "hotel", "india", "juliet",
    ];
    let sol = format!(
        "## 1 A\n{}",
        (0..200)
            .map(|i| format!(
                "The vendor shall do {} {} {} task{i}.\n",
                w[i % 10],
                w[(i / 10) % 10],
                w[(i * 3) % 10]
            ))
            .collect::<String>()
    );
    let ev: String = (0..300)
        .map(|i| {
            format!(
                "## E{i} | id: E{i} | year: 2025\n{}\n",
                format!("{} {} ", w[i % 10], w[(i / 7) % 10]).repeat(40)
            )
        })
        .collect();
    let mut s = Session::default();
    let t = Instant::now();
    let v = sources(&mut s, &sol, &ev, POLICY).unwrap();
    let load = t.elapsed();
    assert_eq!(v.rows.len(), 200);
    let q = v.queue[0].clone();
    let t = Instant::now();
    let v = judge(&mut s, &q.requirement, &q.evidence, Some("supports"), "").unwrap();
    let one = t.elapsed();
    let t = Instant::now();
    let json = encode(&v);
    let enc = t.elapsed();
    let bytes = s.save().unwrap();
    let t = Instant::now();
    Session::default().load(&bytes).unwrap();
    let reload = t.elapsed();
    println!(
        "sources {load:?}; judge {one:?}; encode {enc:?} ({} bytes); load {reload:?}; pairs {}",
        json.len(),
        v.effort.eligible
    );
    assert!(one.as_millis() < 500, "judge took {one:?}");
    assert!(load.as_secs() < 5, "sources took {load:?}");
}
