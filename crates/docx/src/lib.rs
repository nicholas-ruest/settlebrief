//! Editable Word export: a minimal, deterministic OOXML package in a stored ZIP.
#![forbid(unsafe_code)]
use sb_budget::Budget;
use sb_outline::{label, Outline};

fn escape(text: &str) -> String {
    text.chars()
        .filter(|&c| (c >= ' ' || c == '\t' || c == '\n') && !matches!(c, '\u{FFFE}' | '\u{FFFF}'))
        .map(|c| match c {
            '&' => "&amp;".to_string(),
            '<' => "&lt;".to_string(),
            '>' => "&gt;".to_string(),
            '"' => "&quot;".to_string(),
            c => c.to_string(),
        })
        .collect()
}

fn paragraph(style: &str, text: &str) -> String {
    format!("<w:p><w:pPr><w:pStyle w:val=\"{style}\"/></w:pPr><w:r><w:t xml:space=\"preserve\">{}</w:t></w:r></w:p>", escape(text).replace('\n', "</w:t><w:br/><w:t xml:space=\"preserve\">"))
}

fn document(outline: &Outline, budget: &Budget) -> String {
    let mut body = paragraph("Title", &outline.title);
    let limit = budget.limit.map_or("no stated limit".into(), |l| {
        format!(
            "limit {}{}",
            l / 1000,
            if budget.over { ", OVER LIMIT" } else { "" }
        )
    });
    body += &paragraph(
        "Normal",
        &format!(
            "Estimated pages: {:.1} ({limit})",
            f64::from(budget.estimated) / 1000.0
        ),
    );
    for part in &outline.parts {
        body += &paragraph("Heading1", &format!("{} {}", part.number, part.title));
        for e in &part.entries {
            body += &paragraph(
                "Heading2",
                &format!("{} [{}]", e.requirement_id, label(e.status)),
            );
            body += &paragraph("Quote", &e.requirement);
            for c in &e.citations {
                body += &paragraph(
                    "Normal",
                    &format!(
                        "Evidence {}: {} ({}), source {}",
                        c.evidence_id,
                        c.title,
                        c.year,
                        &c.digest[..c.digest.len().min(12)]
                    ),
                );
            }
            if !e.note.is_empty() {
                body += &paragraph("Normal", &format!("Note: {}", e.note));
            }
            body += &paragraph("Normal", "Response: ");
        }
    }
    format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?><w:document xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"><w:body>{body}<w:sectPr/></w:body></w:document>")
}

fn styles() -> String {
    let style = |id: &str, name: &str, size: u32, extra: &str| {
        format!("<w:style w:type=\"paragraph\" w:styleId=\"{id}\"><w:name w:val=\"{name}\"/><w:rPr>{extra}<w:sz w:val=\"{size}\"/></w:rPr></w:style>")
    };
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?><w:styles xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\">{}{}{}{}{}</w:styles>",
        style("Normal", "Normal", 22, ""),
        style("Title", "Title", 40, "<w:b/>"),
        style("Heading1", "heading 1", 32, "<w:b/>"),
        style("Heading2", "heading 2", 26, "<w:b/>"),
        style("Quote", "Quote", 22, "<w:i/>")
    )
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = u32::MAX;
    for &byte in data {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xEDB8_8320 & (0u32.wrapping_sub(crc & 1)));
        }
    }
    !crc
}

/// Uncompressed ZIP with fixed timestamps, so identical input gives identical bytes.
fn zip(files: &[(&str, String)]) -> Vec<u8> {
    let (mut out, mut central) = (Vec::new(), Vec::new());
    let u16le = |v: &mut Vec<u8>, n: u16| v.extend_from_slice(&n.to_le_bytes());
    let u32le = |v: &mut Vec<u8>, n: u32| v.extend_from_slice(&n.to_le_bytes());
    for (name, content) in files {
        let data = content.as_bytes();
        let (offset, crc, size) = (out.len() as u32, crc32(data), data.len() as u32);
        u32le(&mut out, 0x0403_4b50);
        for n in [20, 0, 0, 0, 0x21] {
            u16le(&mut out, n);
        }
        for n in [crc, size, size] {
            u32le(&mut out, n);
        }
        u16le(&mut out, name.len() as u16);
        u16le(&mut out, 0);
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(data);
        u32le(&mut central, 0x0201_4b50);
        for n in [20, 20, 0, 0, 0, 0x21] {
            u16le(&mut central, n);
        }
        for n in [crc, size, size] {
            u32le(&mut central, n);
        }
        for n in [name.len() as u16, 0, 0, 0, 0] {
            u16le(&mut central, n);
        }
        u32le(&mut central, 0);
        u32le(&mut central, offset);
        central.extend_from_slice(name.as_bytes());
    }
    let (start, length) = (out.len() as u32, central.len() as u32);
    out.extend_from_slice(&central);
    u32le(&mut out, 0x0605_4b50);
    for n in [0, 0, files.len() as u16, files.len() as u16] {
        u16le(&mut out, n);
    }
    u32le(&mut out, length);
    u32le(&mut out, start);
    u16le(&mut out, 0);
    out
}

pub fn export(outline: &Outline, budget: &Budget) -> Vec<u8> {
    let types = "<?xml version=\"1.0\" encoding=\"UTF-8\"?><Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Override PartName=\"/word/document.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml\"/><Override PartName=\"/word/styles.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml\"/></Types>";
    let rel = |id: &str, kind: &str, target: &str| {
        format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?><Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"{id}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/{kind}\" Target=\"{target}\"/></Relationships>")
    };
    zip(&[
        ("[Content_Types].xml", types.to_string()),
        (
            "_rels/.rels",
            rel("rId1", "officeDocument", "word/document.xml"),
        ),
        (
            "word/_rels/document.xml.rels",
            rel("rId1", "styles", "styles.xml"),
        ),
        ("word/document.xml", document(outline, budget)),
        ("word/styles.xml", styles()),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn crc_matches_known_vector_and_text_is_escaped() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        let o = Outline {
            title: "A<B> & \"C\"\u{1}".into(),
            page_limit: None,
            parts: vec![],
        };
        let b = sb_budget::plan(&o);
        let bytes = export(&o, &b);
        assert_eq!(&bytes[..2], b"PK");
        assert!(String::from_utf8_lossy(&bytes).contains("A&lt;B&gt; &amp; &quot;C&quot;<"));
        assert_eq!(bytes, export(&o, &b));
    }
}
