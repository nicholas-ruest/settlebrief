use sb_bench::{lazy_stop_reads, run_ordered, scenario, suite, Order};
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
    let (mut lazy, mut outline, mut document, mut product, mut wrong) = (0, 0, 0, 0, 0u64);
    for seed in 200_000..200_500 {
        let truth = scenario(seed);
        lazy += lazy_stop_reads(&truth, 1);
        outline += run_ordered(&truth, Goal::Outline, 1, Order::Product).0;
        let (d, d_ok) = run_ordered(&truth, Goal::Screen, 1, Order::Document);
        let (p, p_ok) = run_ordered(&truth, Goal::Screen, 1, Order::Product);
        document += d;
        product += p;
        wrong += u64::from(!d_ok) + u64::from(!p_ok);
    }
    let percent = |base: u64, new: u64| 100.0 * (1.0 - new as f64 / base as f64);
    println!("H1 outline_k1_vs_lazy_stop: baseline={lazy} candidate={outline} reduction={:.2}% (report only)", percent(lazy, outline));
    let pass = wrong == 0 && percent(document, product) >= 10.0;
    failed |= !pass;
    println!("H2 screen_order_vs_document: baseline={document} candidate={product} reduction={:.2}% mismatches={wrong} threshold=10% pass={pass}", percent(document, product));
    std::process::exit(i32::from(failed));
}
