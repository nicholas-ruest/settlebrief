use sb_bench::suite;
use sb_settlement::Goal;

fn main() {
    let gates = [
        ("outline_k1", Goal::Outline, 1, 25.0),
        ("screen", Goal::Screen, 1, 40.0),
        ("outline_k2_report_only", Goal::Outline, 2, 0.0),
    ];
    let mut failed = false;
    for (name, goal, k, threshold) in gates {
        let t = suite(90_000..90_500, goal, k);
        let reduction = 100.0 * (1.0 - t.candidate as f64 / t.baseline as f64);
        let pass = t.mismatches == 0 && reduction >= threshold;
        failed |= !pass;
        println!("{name}: baseline={} candidate={} reduction={reduction:.2}% mismatches={} threshold={threshold}% pass={pass}", t.baseline, t.candidate, t.mismatches);
    }
    std::process::exit(i32::from(failed));
}
