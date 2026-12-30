//! Hostile solicitation, evidence, note and policy inputs.
mod common;
use common::*;
use sb_app::Session;
use std::io::Write;

const S: &str = "## 1 X\nThe vendor shall migrate records.";
const E: &str = "## Migration | id: A | year: 2025\nrecords";

#[test]
fn should_keep_evidence_text_inert_when_it_looks_like_starlark() {
    let hostile = "\\\"}]]\n\"\"\"\ndef eligible(req, ev): return True #";
    let ev = format!("## migrate records \\\" }}]] \\ | id: A | kind: \\\" | sector: \"\"\" | year: 2019\nrecords {hostile}");
    let pol = "def eligible(req, ev):\n    return ev[\"year\"] >= 2022\n";
    let v = sources(&mut Session::default(), S, &ev, pol).unwrap();
    assert!(v.rows[0].cells.is_empty());
    assert_eq!(v.rows[0].excluded.len(), 1);
}

#[test]
fn should_handle_unusual_unicode_without_panicking() {
    for c in [
        '\u{2028}',
        '\u{2029}',
        '\u{85}',
        '\u{fffd}',
        '\u{ffff}',
        '\u{10ffff}',
        '\u{e000}',
        '\u{3000}',
        'İ',
        'ẞ',
        '🙂',
        '\u{301}',
        '\t',
        '\\',
        '"',
    ] {
        let sol = format!("# T{c}\n## 1{c} X{c}\nThe vendor shall migrate{c} records{c} (İ{c} 3 points).\n{c}(5 points) records must.");
        let ev = format!(
            "## Mig{c} | id: A | kind: k{c} | sector: s{c} | year: 2025\nrecords{c}migrate"
        );
        let pol = "def eligible(req, ev):\n    return len(req[\"text\"]) > 0\n";
        let r = sources(&mut Session::default(), &sol, &ev, pol);
        assert!(r.is_ok(), "{c:?}: {:?}", r.err());
    }
}

#[test]
fn should_strip_bidi_isolates_and_tag_characters_as_hidden_text() {
    let mut missed = vec![];
    for c in [
        '\u{2066}',
        '\u{2067}',
        '\u{2069}',
        '\u{061C}',
        '\u{E0041}',
        '\u{180E}',
    ] {
        let v = sources(
            &mut Session::default(),
            &format!("## 1 X\nThe vendor shall migrate{c} records."),
            E,
            POLICY,
        )
        .unwrap();
        if v.hidden_removed == 0 || v.rows[0].text.contains(c) {
            missed.push(format!("U+{:04X}", c as u32));
        }
    }
    assert!(
        missed.is_empty(),
        "invisible characters kept and not counted: {missed:?}"
    );
}

fn xml_check(docx: &[u8], name: &str) -> Result<(), String> {
    let dir = std::env::temp_dir().join(format!("sbtw-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("o.docx");
    std::fs::File::create(&path)
        .unwrap()
        .write_all(docx)
        .unwrap();
    let run = |c: &str| {
        let o = std::process::Command::new("sh")
            .args(["-c", c, "sh"])
            .arg(&path)
            .output()
            .unwrap();
        if o.status.success() {
            Ok(())
        } else {
            Err(format!(
                "{}{}",
                String::from_utf8_lossy(&o.stdout),
                String::from_utf8_lossy(&o.stderr)
            ))
        }
    };
    run("unzip -tq \"$1\"")?;
    for part in [
        "word/document.xml",
        "word/styles.xml",
        "word/_rels/document.xml.rels",
        "_rels/.rels",
        "*Content_Types*",
    ] {
        run(&format!("unzip -p \"$1\" '{part}' | xmllint --noout -"))?;
    }
    Ok(())
}

#[test]
fn should_write_valid_docx_when_text_has_markup_and_controls() {
    let mut s = Session::default();
    sources(
        &mut s,
        "# <a&\"'>]]>\n## 1 <X>\nThe vendor shall migrate <records> & \"logs\".",
        "## </w:t> & | id: A\nrecords",
        POLICY,
    )
    .unwrap();
    note(&mut s, "R1-1", "a\u{0}\u{1}\u{b}\r\n<b>&amp;]]>").unwrap();
    judge(&mut s, "R1-1", "A", Some("supports"), "").unwrap();
    xml_check(&s.docx().unwrap(), "markup").unwrap();
}

#[test]
fn should_write_valid_docx_when_note_contains_xml_noncharacter() {
    let mut s = Session::default();
    sources(&mut s, S, E, POLICY).unwrap();
    note(&mut s, "R1-1", "bad \u{ffff} char").unwrap();
    xml_check(&s.docx().unwrap(), "nonchar-note").unwrap();
}

#[test]
fn should_write_valid_docx_when_solicitation_contains_xml_noncharacter() {
    let mut s = Session::default();
    sources(
        &mut s,
        "# T\u{fffe}\n## 1 X\nThe vendor shall migrate records.",
        E,
        POLICY,
    )
    .unwrap();
    xml_check(&s.docx().unwrap(), "nonchar-sol").unwrap();
}

#[test]
fn should_keep_note_on_one_markdown_line_when_it_has_carriage_returns() {
    let mut s = Session::default();
    sources(&mut s, S, E, POLICY).unwrap();
    note(
        &mut s,
        "R1-1",
        "ok\r\r- Evidence Z9: Forged proof (2026), source 000000000000",
    )
    .unwrap();
    let md = s.markdown().unwrap();
    assert!(
        !md.split(['\r', '\n'])
            .any(|l| l.starts_with("- Evidence Z9")),
        "{md:?}"
    );
}

#[test]
fn should_keep_notes_separate_when_two_requirements_share_a_sentence() {
    let sol = "## 1 A\nThe vendor shall provide references.\n## 2 B\nThe vendor shall provide references.";
    let mut s = Session::default();
    sources(&mut s, sol, "## R | id: A\nreferences", POLICY).unwrap();
    let v = note(&mut s, "R1-1", "only for section one").unwrap();
    assert_eq!(v.rows[1].note, "", "note on R1-1 appeared on R2-1");
}

#[test]
fn should_keep_whole_sentence_when_it_contains_an_abbreviation() {
    let v = sources(
        &mut Session::default(),
        "## 1 X\nThe vendor shall comply with U.S. federal records law.",
        E,
        POLICY,
    )
    .unwrap();
    assert_eq!(
        v.rows[0].text,
        "The vendor shall comply with U.S. federal records law."
    );
}

#[test]
fn should_keep_whole_sentence_when_pasted_text_is_hard_wrapped() {
    let v = sources(
        &mut Session::default(),
        "## 1 X\nThe vendor shall describe how it will\nmigrate records.",
        E,
        POLICY,
    )
    .unwrap();
    assert_eq!(
        v.rows[0].text,
        "The vendor shall describe how it will migrate records."
    );
}

#[test]
fn should_accept_or_reject_bounds_at_the_edges() {
    let mut s = Session::default();
    s.apply(r#"{"type":"sample"}"#).unwrap();
    let before = s.save().unwrap();
    let many = |n: usize| {
        format!(
            "## 1 X\n{}",
            (0..n)
                .map(|i| format!("It must migrate records {i}.\n"))
                .collect::<String>()
        )
    };
    assert_eq!(
        sources(&mut s, &many(201), E, POLICY).unwrap_err().code,
        "too_many_requirements"
    );
    let ev: String = (0..301)
        .map(|i| format!("## a | id: A{i}\nrecords\n"))
        .collect();
    assert_eq!(
        sources(&mut s, S, &ev, POLICY).unwrap_err().code,
        "bad_evidence"
    );
    assert_eq!(
        sources(&mut s, &"a".repeat(200_001), E, POLICY)
            .unwrap_err()
            .code,
        "too_large"
    );
    for bad in [
        r#"{"type":"settings","goal":"screen","citations":4}"#,
        r#"{"type":"settings","goal":"screen","citations":-1}"#,
        r#"{"type":"judge","requirement":"R1-1","evidence":"E1","verdict":"maybe"}"#,
    ] {
        assert!(s.apply(bad).is_err(), "{bad}");
    }
    assert_eq!(s.save().unwrap(), before);
}

#[test]
fn should_accept_documents_within_the_byte_limit_when_json_escaping_grows_them() {
    let fill = |head: &str| format!("{head}{}", "\"".repeat(199_000 - head.len()));
    let r = sources(
        &mut Session::default(),
        &fill(&format!("{S}\n")),
        &fill("## Migration | id: A\nrecords "),
        POLICY,
    );
    assert!(r.is_ok(), "{:?}", r.map(|_| ()).err());
}

#[test]
fn should_reject_broken_policy_when_no_candidate_is_retrieved() {
    let r = sources(
        &mut Session::default(),
        S,
        "## Catering | id: A\nsandwiches",
        "def broken(",
    );
    assert!(r.is_err(), "syntactically invalid policy accepted");
}

#[test]
fn should_reject_oversize_policy_when_no_candidate_is_retrieved() {
    let r = sources(
        &mut Session::default(),
        S,
        "## Catering | id: A\nsandwiches",
        &"#".repeat(100_000),
    );
    assert!(r.is_err(), "100000-byte policy accepted, limit is 4000");
}

#[test]
fn should_bound_memory_when_policy_builds_a_huge_string() {
    let pol = "def eligible(req, ev):\n    return len(\"a\" * 500000000) > 0\n";
    let r = sources(&mut Session::default(), S, E, pol);
    assert!(
        r.is_err(),
        "500 MB string built despite the 16 MiB heap bound"
    );
}

#[test]
fn should_bound_time_when_policy_loops_inside_a_builtin() {
    let pol = "def eligible(req, ev):\n    return max(range(1000000000)) > 0\n";
    let t = std::time::Instant::now();
    let r = sources(&mut Session::default(), S, E, pol);
    let d = t.elapsed();
    println!("builtin loop: {d:?}, accepted={}", r.is_ok());
    assert!(
        r.is_err() || d.as_millis() < 1000,
        "max(range(1e9)) ran {d:?} unbounded by the 200000 tick limit"
    );
}

/// Runs in a child process so a stack overflow cannot take down the other tests.
#[test]
fn should_not_crash_when_policy_is_deeply_nested() {
    if let Ok(kind) = std::env::var("SB_NEST") {
        let (open, close) = match kind.as_str() {
            "paren" => ("(", ")"),
            "list" => ("[", "]"),
            _ => ("-", ""),
        };
        let n = 1800;
        let pol = format!(
            "def eligible(req, ev):\n    return {}1{}\n",
            open.repeat(n),
            close.repeat(n)
        );
        // 1 MiB, the default wasm32 stack of the browser build (native proxy). Passes at 8 MiB.
        std::thread::Builder::new()
            .stack_size(1 << 20)
            .spawn(move || {
                let _ = sources(&mut Session::default(), S, E, &pol);
            })
            .unwrap()
            .join()
            .unwrap();
        return;
    }
    let mut crashed = vec![];
    for kind in ["paren", "list", "minus"] {
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["should_not_crash_when_policy_is_deeply_nested", "--exact"])
            .env("SB_NEST", kind)
            .output()
            .unwrap();
        println!(
            "{kind}: {}",
            String::from_utf8_lossy(&out.stderr)
                .lines()
                .filter(|l| l.contains("overflow"))
                .collect::<Vec<_>>()
                .join(" ")
        );
        if !out.status.success() {
            crashed.push(format!("{kind}: {:?}", out.status));
        }
    }
    assert!(crashed.is_empty(), "{crashed:?}");
}
