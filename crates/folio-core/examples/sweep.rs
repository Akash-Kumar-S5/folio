//! QA sweep helper modeled on `te_probe.rs`.
//!
//! Usage:
//!   cargo run -p folio-core --example sweep -- list <in.pdf>
//!   cargo run -p folio-core --example sweep -- edit <in.pdf> <out.pdf> <page_0_based> <span_index> <new_text>

use folio_core::PdfDocument;
use folio_core::textedit::{EditOutcome, FontKind, TextSpan};
use std::path::Path;
use std::process;

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn font_kind_str(kind: FontKind) -> &'static str {
    match kind {
        FontKind::Type1 => "Type1",
        FontKind::TrueType => "TrueType",
        FontKind::Type0Cid => "Type0Cid",
        FontKind::Type3 => "Type3",
        FontKind::Std14 => "Std14",
    }
}

fn span_json(index: usize, span: &TextSpan) -> String {
    format!(
        "{{\"index\":{},\"stream_index\":{},\"first_op_index\":{},\"text\":{},\"rect\":{{\"x\":{:.3},\"y\":{:.3},\"w\":{:.3},\"h\":{:.3}}},\"baseline\":{:.3},\"size\":{:.3},\"color\":[{},{},{},{}],\"font\":{{\"resource\":{},\"base_font\":{},\"family\":{},\"bold\":{},\"italic\":{},\"monospace\":{},\"serif\":{},\"kind\":{},\"embedded\":{},\"subset\":{}}}}}",
        index,
        span.id.stream_index,
        span.id.first_op_index,
        json_escape(&span.text),
        span.rect.x,
        span.rect.y,
        span.rect.w,
        span.rect.h,
        span.baseline,
        span.size,
        span.color.r,
        span.color.g,
        span.color.b,
        span.color.a,
        json_escape(&span.font.resource),
        json_escape(&span.font.base_font),
        json_escape(&span.font.family),
        span.font.bold,
        span.font.italic,
        span.font.monospace,
        span.font.serif,
        json_escape(font_kind_str(span.font.kind)),
        span.font.embedded,
        span.font.subset,
    )
}

fn outcome_json(o: &EditOutcome) -> String {
    let sub_chars: Vec<String> = o
        .substituted_chars
        .iter()
        .map(|c| {
            let mut buf = [0u8; 4];
            json_escape(c.encode_utf8(&mut buf))
        })
        .collect();
    let sub_font = match &o.substitute_font {
        Some(f) => json_escape(f),
        None => "null".to_string(),
    };
    format!(
        "{{\"font_preserved\":{},\"resubset\":{},\"substituted_chars\":[{}],\"substitute_font\":{}}}",
        o.font_preserved,
        o.resubset,
        sub_chars.join(","),
        sub_font,
    )
}

fn cmd_list(pdf_path: &str) -> i32 {
    let doc = match PdfDocument::open(Path::new(pdf_path)) {
        Ok(d) => d,
        Err(e) => {
            println!(
                "{{\"ok\":false,\"pdf\":{},\"error\":{}}}",
                json_escape(pdf_path),
                json_escape(&e.to_string())
            );
            return 1;
        }
    };
    let page_count = doc.page_count();
    let mut pages_json = Vec::with_capacity(page_count);
    for p in 0..page_count {
        let size = doc.page_size(p);
        match doc.text_spans(p) {
            Ok(spans) => {
                let spans_json: Vec<String> = spans
                    .iter()
                    .enumerate()
                    .map(|(i, s)| span_json(i, s))
                    .collect();
                let (w, h) = match size {
                    Ok(sz) => (sz.width, sz.height),
                    Err(_) => (0.0, 0.0),
                };
                pages_json.push(format!(
                    "{{\"page\":{},\"width\":{:.3},\"height\":{:.3},\"spans\":[{}]}}",
                    p,
                    w,
                    h,
                    spans_json.join(",")
                ));
            }
            Err(e) => {
                pages_json.push(format!(
                    "{{\"page\":{},\"error\":{},\"spans\":[]}}",
                    p,
                    json_escape(&e.to_string())
                ));
            }
        }
    }
    println!(
        "{{\"ok\":true,\"pdf\":{},\"page_count\":{},\"pages\":[{}]}}",
        json_escape(pdf_path),
        page_count,
        pages_json.join(",")
    );
    0
}

fn cmd_edit(in_pdf: &str, out_pdf: &str, page: usize, span_index: usize, new_text: &str) -> i32 {
    let mut doc = match PdfDocument::open(Path::new(in_pdf)) {
        Ok(d) => d,
        Err(e) => {
            println!(
                "{{\"ok\":false,\"stage\":\"open\",\"error\":{}}}",
                json_escape(&e.to_string())
            );
            return 1;
        }
    };
    let spans = match doc.text_spans(page) {
        Ok(s) => s,
        Err(e) => {
            println!(
                "{{\"ok\":false,\"stage\":\"text_spans\",\"error\":{}}}",
                json_escape(&e.to_string())
            );
            return 1;
        }
    };
    let Some(span) = spans.get(span_index).cloned() else {
        println!(
            "{{\"ok\":false,\"stage\":\"lookup\",\"error\":{}}}",
            json_escape(&format!(
                "span_index {} out of range (len={})",
                span_index,
                spans.len()
            ))
        );
        return 1;
    };

    let preview = doc.preview_edit(&span.id, new_text);
    let outcome = match doc.edit_span(&span.id, new_text) {
        Ok(o) => o,
        Err(e) => {
            println!(
                "{{\"ok\":false,\"stage\":\"edit_span\",\"old_text\":{},\"new_text\":{},\"font_resource\":{},\"base_font\":{},\"error\":{}}}",
                json_escape(&span.text),
                json_escape(new_text),
                json_escape(&span.font.resource),
                json_escape(&span.font.base_font),
                json_escape(&e.to_string())
            );
            return 1;
        }
    };
    let preview_matches = preview.as_ref().ok() == Some(&outcome);

    if let Err(e) = doc.save(Path::new(out_pdf)) {
        println!(
            "{{\"ok\":false,\"stage\":\"save\",\"old_text\":{},\"new_text\":{},\"outcome\":{},\"preview_matches\":{},\"error\":{}}}",
            json_escape(&span.text),
            json_escape(new_text),
            outcome_json(&outcome),
            preview_matches,
            json_escape(&e.to_string())
        );
        return 1;
    }

    println!(
        "{{\"ok\":true,\"page\":{},\"span_index\":{},\"old_text\":{},\"new_text\":{},\"font_resource\":{},\"base_font\":{},\"font_kind\":{},\"outcome\":{},\"preview_matches\":{}}}",
        page,
        span_index,
        json_escape(&span.text),
        json_escape(new_text),
        json_escape(&span.font.resource),
        json_escape(&span.font.base_font),
        json_escape(font_kind_str(span.font.kind)),
        outcome_json(&outcome),
        preview_matches,
    );
    0
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let code = match args.get(1).map(String::as_str) {
        Some("list") if args.len() == 3 => cmd_list(&args[2]),
        Some("edit") if args.len() == 7 => {
            let page: usize = match args[4].parse() {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("invalid page: {e}");
                    process::exit(2);
                }
            };
            let span_index: usize = match args[5].parse() {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("invalid span_index: {e}");
                    process::exit(2);
                }
            };
            cmd_edit(&args[2], &args[3], page, span_index, &args[6])
        }
        _ => {
            eprintln!(
                "Usage:\n  {} list <in.pdf>\n  {} edit <in.pdf> <out.pdf> <page_0_based> <span_index> <new_text>",
                args.first().map(String::as_str).unwrap_or("sweep"),
                args.first().map(String::as_str).unwrap_or("sweep"),
            );
            2
        }
    };
    process::exit(code);
}
