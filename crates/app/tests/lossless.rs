//! Pruned reading must give the same answer as reading everything.
mod common;
use common::*;
use sb_app::{Session, View};
use std::collections::HashMap;

const WORDS: [&str; 8] = [
    "migration",
    "security",
    "training",
    "audit",
    "backup",
    "portal",
    "records",
    "testing",
];
const VERDICTS: [&str; 3] = ["no", "partial", "supports"];

fn fixture(rng: &mut Rng) -> (String, String) {
    let mut sol = String::from("# T\nPage limit: 5\n## 1 A\n");
    for i in 0..1 + rng.below(6) {
        let modal = if rng.below(4) == 0 { "should" } else { "shall" };
        sol += &format!(
            "The vendor {modal} handle {} {} item{i} ({} points).\n",
            WORDS[rng.below(8)],
            WORDS[rng.below(8)],
            rng.below(30)
        );
    }
    let mut ev = String::new();
    for i in 0..1 + rng.below(14) {
        ev += &format!(
            "## Ev{i} | id: E{i} | year: {} | pages: 0.{}\n{} {} number{i}\n",
            2020 + rng.below(4),
            1 + rng.below(9),
            WORDS[rng.below(8)],
            WORDS[rng.below(8)]
        );
    }
    (sol, ev)
}

fn summary(v: &View) -> Vec<(String, String, Vec<String>)> {
    v.rows
        .iter()
        .map(|r| {
            let mut cited: Vec<(u8, usize, String)> = r
                .cells
                .iter()
                .enumerate()
                .filter(|(_, c)| c.cited)
                .map(|(i, c)| {
                    (
                        if format!("{:?}", c.verdict).contains("Supports") {
                            0
                        } else {
                            1
                        },
                        i,
                        c.evidence.clone(),
                    )
                })
                .collect();
            cited.sort();
            (
                r.requirement.clone(),
                format!("{:?}", r.status),
                cited.into_iter().map(|c| c.2).collect(),
            )
        })
        .collect()
}

#[test]
fn should_match_reading_everything_when_verdicts_are_random() {
    let (mut saved, mut total) = (0, 0);
    for seed in 0..600u64 {
        let mut rng = Rng(seed * 7919 + 1);
        let (sol, ev) = fixture(&mut rng);
        let mut truth: HashMap<(String, String), &str> = HashMap::new();
        let mut a = Session::default();
        let mut v = sources(&mut a, &sol, &ev, POLICY).unwrap();
        let all: Vec<(String, String)> = v
            .rows
            .iter()
            .flat_map(|r| {
                r.cells
                    .iter()
                    .map(move |c| (r.requirement.clone(), c.evidence.clone()))
            })
            .collect();
        let bias = rng.below(3);
        for p in &all {
            let x = if rng.below(2) == 0 {
                bias
            } else {
                rng.below(3)
            };
            truth.insert(p.clone(), VERDICTS[x]);
        }
        let goal = ["outline", "screen"][rng.below(2)];
        let k = 1 + rng.below(3);
        let _ = settings(&mut a, goal, k);
        // Wander: change goal/k, judge out of order, retract, undo.
        for _ in 0..rng.below(12) {
            if all.is_empty() {
                break;
            }
            let p = &all[rng.below(all.len())];
            match rng.below(5) {
                0 => {
                    settings(
                        &mut a,
                        ["outline", "screen"][rng.below(2)],
                        1 + rng.below(3),
                    );
                }
                1 => {
                    judge(&mut a, &p.0, &p.1, None, "").unwrap();
                }
                2 => {
                    let _ = a.apply(r#"{"type":"undo"}"#);
                }
                _ => {
                    judge(&mut a, &p.0, &p.1, Some(truth[p]), "").unwrap();
                }
            }
        }
        v = settings(&mut a, goal, k);
        let mut steps = 0;
        while !v.queue.is_empty() {
            let q = &v.queue[rng.below(v.queue.len())];
            let p = (q.requirement.clone(), q.evidence.clone());
            v = judge(&mut a, &p.0, &p.1, Some(truth[&p]), "").unwrap();
            steps += 1;
            assert!(steps <= all.len(), "seed {seed}: queue does not terminate");
        }
        assert_eq!(v.effort.needed, 0, "seed {seed}");
        total += v.effort.eligible;
        saved += v.effort.avoided;
        let mut b = Session::default();
        sources(&mut b, &sol, &ev, POLICY).unwrap();
        let mut full = settings(&mut b, goal, k);
        for p in &all {
            full = judge(&mut b, &p.0, &p.1, Some(truth[p]), "").unwrap();
        }
        assert_eq!(v.screen, full.screen, "seed {seed} goal {goal} k {k}");
        if goal == "outline" {
            assert_eq!(
                summary(&v),
                summary(&full),
                "seed {seed} k {k}\n{sol}\n{ev}"
            );
            assert_eq!(a.markdown().unwrap(), b.markdown().unwrap(), "seed {seed}");
            assert_eq!(a.docx().unwrap(), b.docx().unwrap(), "seed {seed}");
        }
    }
    println!("pairs avoided {saved}/{total}");
}
