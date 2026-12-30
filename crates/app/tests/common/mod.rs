#![allow(dead_code)]
use sb_app::{Session, View};
use serde_json::json;

pub const POLICY: &str = "def eligible(req, ev):\n    return True\n";

pub struct Rng(pub u64);
impl Rng {
    pub fn below(&mut self, n: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 33) as usize) % n
    }
}

pub fn sources(s: &mut Session, sol: &str, ev: &str, pol: &str) -> sb_kernel::Outcome<View> {
    s.apply(&json!({"type":"sources","solicitation":sol,"evidence":ev,"policy":pol}).to_string())
}
pub fn judge(
    s: &mut Session,
    r: &str,
    e: &str,
    verdict: Option<&str>,
    note: &str,
) -> sb_kernel::Outcome<View> {
    s.apply(
        &json!({"type":"judge","requirement":r,"evidence":e,"verdict":verdict,"note":note})
            .to_string(),
    )
}
pub fn settings(s: &mut Session, goal: &str, k: usize) -> View {
    s.apply(&json!({"type":"settings","goal":goal,"citations":k}).to_string())
        .unwrap()
}
pub fn note(s: &mut Session, r: &str, n: &str) -> sb_kernel::Outcome<View> {
    s.apply(&json!({"type":"note","requirement":r,"note":n}).to_string())
}
