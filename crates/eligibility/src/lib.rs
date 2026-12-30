//! Firm eligibility rules in Starlark (facebook/starlark-rust).
//! The rules are the cheap filter: pairs they exclude are never shown for reading.
#![forbid(unsafe_code)]
use sb_evidence::Evidence;
use sb_kernel::{DomainError, Outcome};
use sb_requirements::{Obligation, Requirement};
use starlark::environment::{Globals, Module};
use starlark::eval::Evaluator;
use starlark::syntax::{AstModule, Dialect};

/// Largest policy source accepted.
pub const MAX_POLICY_BYTES: usize = 4_000;

fn fail(e: impl std::fmt::Display) -> DomainError {
    DomainError::new(
        "bad_policy",
        e.to_string().chars().take(400).collect::<String>(),
    )
}

/// Starlark string literal. JSON string escapes are valid Starlark for cleaned text.
fn quote(value: &str) -> String {
    let mut out = String::from("\"");
    for c in value.chars() {
        match c {
            '"' | '\\' => {
                out.push('\\');
                out.push(c);
            }
            '\n' => out.push_str("\\n"),
            c if c.is_control() => out.push(' '),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn requirement_literal(r: &Requirement) -> String {
    let obligation = if r.obligation == Obligation::Must {
        "must"
    } else {
        "should"
    };
    format!("{{\"id\": {}, \"section\": {}, \"obligation\": \"{obligation}\", \"points\": {}, \"text\": {}}}",
        quote(&r.id), quote(&r.section), r.points, quote(&r.text))
}

fn evidence_literal(e: &Evidence) -> String {
    format!("{{\"id\": {}, \"kind\": {}, \"sector\": {}, \"year\": {}, \"pages\": {}.{:03}, \"title\": {}}}",
        quote(&e.id), quote(&e.kind), quote(&e.sector), e.year, e.millipages / 1000, e.millipages % 1000, quote(&e.title))
}

/// Evaluate `eligible(req, ev)` for each listed evidence item under strict bounds.
/// No `load`, bounded ticks, heap and call depth. The result must be a bool.
pub fn evaluate(
    policy: &str,
    requirement: &Requirement,
    items: &[&Evidence],
) -> Outcome<Vec<bool>> {
    if policy.len() > MAX_POLICY_BYTES {
        return Err(DomainError::new(
            "bad_policy",
            format!("policy exceeds {MAX_POLICY_BYTES} bytes"),
        ));
    }
    let list: Vec<String> = items.iter().map(|e| evidence_literal(e)).collect();
    let call = format!(
        "\n[eligible({}, ev) for ev in [{}]]\n",
        requirement_literal(requirement),
        list.join(", ")
    );
    let source = format!("{policy}{call}");
    let ast = AstModule::parse("eligibility.star", source, &Dialect::Standard).map_err(fail)?;
    let globals = Globals::standard();
    let rendered = Module::with_temp_heap(|module| {
        let mut eval = Evaluator::new(&module);
        eval.set_max_tick_count(200_000)?;
        eval.set_max_heap_size(16 * 1024 * 1024)?;
        eval.set_max_callstack_size(32)?;
        let value = eval.eval_module(ast, &globals)?;
        Ok::<String, starlark::Error>(value.to_repr())
    })
    .map_err(fail)?;
    let inner = rendered
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .ok_or_else(|| fail("policy did not produce a list"))?;
    let out: Vec<bool> = inner
        .split(", ")
        .filter(|s| !s.is_empty())
        .map(|s| match s {
            "True" => Ok(true),
            "False" => Ok(false),
            _ => Err(fail("eligible() must return True or False")),
        })
        .collect::<Outcome<_>>()?;
    if out.len() != items.len() {
        return Err(fail("eligible() must return True or False"));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixtures() -> (Requirement, Vec<Evidence>) {
        let s = sb_solicitation::parse("## 1 X\nThe vendor shall migrate \"records\".").unwrap();
        let r = sb_requirements::extract(&s).unwrap().remove(0);
        let e =
            sb_evidence::parse("## Old | id: A | year: 2019\nx\n## New | id: B | year: 2025\ny")
                .unwrap();
        (r, e)
    }
    #[test]
    fn filters_by_year() {
        let (r, e) = fixtures();
        let got = evaluate(
            "def eligible(req, ev):\n    return ev[\"year\"] >= 2022\n",
            &r,
            &[&e[0], &e[1]],
        )
        .unwrap();
        assert_eq!(got, vec![false, true]);
    }
    #[test]
    fn rejects_non_bool_load_and_runaway() {
        let (r, e) = fixtures();
        for policy in [
            "def eligible(req, ev):\n    return 1\n",
            "load(\"x.star\", \"y\")\ndef eligible(req, ev):\n    return True\n",
            "def eligible(req, ev):\n    for i in range(100000000):\n        pass\n    return True\n",
            "def nope():\n    pass\n",
        ] {
            assert_eq!(evaluate(policy, &r, &[&e[0]]).unwrap_err().code, "bad_policy", "{policy}");
        }
    }
}
