//! P7 performance benchmark for large & mixed-font PDFs.
//! Run with: cargo run --release --example perf -p folio-core

use folio_core::{PdfDocument, textedit::TextSpan};
use std::{
    fs,
    path::{Path, PathBuf},
    time::Instant,
};

fn make_same_subset_edit(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    if words.len() >= 3 {
        let mut reordered = Vec::with_capacity(words.len());
        reordered.push(words[1]);
        reordered.push(words[0]);
        reordered.extend_from_slice(&words[2..]);
        let candidate = reordered.join(" ");
        if candidate != text {
            return candidate;
        }
    }
    let mut chars: Vec<char> = text.chars().collect();
    if chars.len() >= 2 {
        let last = chars.len() - 1;
        chars.swap(0, last);
    }
    chars.into_iter().collect()
}

fn pick_editable_span(spans: &[TextSpan]) -> Option<&TextSpan> {
    spans
        .iter()
        .find(|s| s.text.contains("Editable"))
        .or_else(|| {
            spans
                .iter()
                .filter(|s| s.text.trim().len() >= 12)
                .max_by_key(|s| s.text.len())
        })
        .or_else(|| spans.first())
}

struct FilePerf {
    name: String,
    pages: usize,
    file_kb: u64,
    open_ms: f64,
    total_spans: usize,
    spans_total_ms: f64,
    spans_min_ms: f64,
    spans_mean_ms: f64,
    spans_p95_ms: f64,
    spans_max_ms: f64,
    edits: Vec<(usize, f64, bool, bool, String)>,
    save_ms: f64,
    reload_ms: f64,
}

fn bench_pdf(path: &Path, out_dir: &Path) -> Result<FilePerf, Box<dyn std::error::Error>> {
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("unknown")
        .to_string();
    let file_kb = fs::metadata(path)?.len() / 1024;

    let t_open = Instant::now();
    let mut doc = PdfDocument::open(path)?;
    let open_ms = t_open.elapsed().as_secs_f64() * 1000.0;
    let pages = doc.page_count();

    let mut per_page_ms = Vec::with_capacity(pages);
    let mut total_spans = 0usize;
    let t_all_spans = Instant::now();
    for page in 0..pages {
        let tp = Instant::now();
        let spans = doc.text_spans(page)?;
        let dt = tp.elapsed().as_secs_f64() * 1000.0;
        per_page_ms.push(dt);
        total_spans += spans.len();
    }
    let spans_total_ms = t_all_spans.elapsed().as_secs_f64() * 1000.0;

    let mut sorted = per_page_ms.clone();
    sorted.sort_by(|a, b| a.total_cmp(b));
    let spans_min_ms = *sorted.first().unwrap_or(&0.0);
    let spans_max_ms = *sorted.last().unwrap_or(&0.0);
    let spans_mean_ms = if pages > 0 {
        per_page_ms.iter().sum::<f64>() / pages as f64
    } else {
        0.0
    };
    let p95_idx = ((pages as f64 * 0.95).ceil() as usize)
        .saturating_sub(1)
        .min(pages.saturating_sub(1));
    let spans_p95_ms = sorted.get(p95_idx).copied().unwrap_or(0.0);

    let target_pages: Vec<usize> = if pages >= 150 {
        vec![0, 74, 149]
    } else if pages >= 3 {
        vec![0, pages / 2 - 1, pages - 1]
    } else {
        vec![0]
    };

    let mut edits = Vec::new();
    let mut expected_checks: Vec<(usize, String)> = Vec::new();
    for page in target_pages {
        let spans = doc.text_spans(page)?;
        let span = pick_editable_span(&spans)
            .ok_or_else(|| format!("{name} page {} has no spans", page + 1))?;
        let new_text = make_same_subset_edit(&span.text);
        let t_edit = Instant::now();
        let outcome = doc.edit_span(&span.id, &new_text)?;
        let edit_ms = t_edit.elapsed().as_secs_f64() * 1000.0;
        edits.push((
            page + 1,
            edit_ms,
            outcome.font_preserved,
            outcome.resubset,
            if outcome.substituted_chars.is_empty() {
                "ok".to_string()
            } else {
                format!("sub({})", outcome.substituted_chars.len())
            },
        ));
        expected_checks.push((page, new_text));
    }

    let out_path = out_dir.join(format!("perf-{name}"));
    let t_save = Instant::now();
    doc.save(&out_path)?;
    let save_ms = t_save.elapsed().as_secs_f64() * 1000.0;

    let t_reload = Instant::now();
    let reloaded = PdfDocument::open(&out_path)?;
    let reload_ms = t_reload.elapsed().as_secs_f64() * 1000.0;
    assert_eq!(reloaded.page_count(), pages);
    for (p, expected) in &expected_checks {
        let txt = reloaded.page_text(*p)?;
        assert!(
            txt.contains(expected),
            "{name} page {} missing edited text '{expected}' after reload",
            p + 1
        );
    }

    Ok(FilePerf {
        name,
        pages,
        file_kb,
        open_ms,
        total_spans,
        spans_total_ms,
        spans_min_ms,
        spans_mean_ms,
        spans_p95_ms,
        spans_max_ms,
        edits,
        save_ms,
        reload_ms,
    })
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let root = manifest_dir.join("../..");
    let out_dir = root.join("target/tmp/perf");
    fs::create_dir_all(&out_dir)?;

    let cli_args: Vec<PathBuf> = std::env::args().skip(1).map(PathBuf::from).collect();
    let inputs = if cli_args.is_empty() {
        vec![
            root.join("fixtures/big/text-150p.pdf"),
            root.join("fixtures/big/mixed-40p.pdf"),
        ]
    } else {
        cli_args
    };

    let mut results = Vec::new();
    for path in inputs {
        results.push(bench_pdf(&path, &out_dir)?);
    }

    println!(
        "\n{:<20} {:>5} {:>7} {:>8} {:>9} {:>9} {:>9} {:>9} {:>9} {:>10} {:>8} {:>9}",
        "File",
        "Pages",
        "SizeKB",
        "Open(ms)",
        "Spans",
        "SpanMin",
        "SpanMean",
        "SpanP95",
        "SpanMax",
        "SpanTotal",
        "Save(ms)",
        "Reload(ms)"
    );
    println!("{}", "-".repeat(124));
    for r in &results {
        println!(
            "{:<20} {:>5} {:>7} {:>8.2} {:>9} {:>8.2}m {:>8.2}m {:>8.2}m {:>8.2}m {:>9.2}m {:>8.2} {:>9.2}",
            r.name,
            r.pages,
            r.file_kb,
            r.open_ms,
            r.total_spans,
            r.spans_min_ms,
            r.spans_mean_ms,
            r.spans_p95_ms,
            r.spans_max_ms,
            r.spans_total_ms,
            r.save_ms,
            r.reload_ms
        );
    }

    println!("\nEdit timings (edit_span includes prepare_edit + internal PDFKit reload):");
    println!(
        "{:<20} {:>6} {:>10} {:>14} {:>14} {:>10} {:>10}",
        "File", "Page", "Edit(ms)", "Edit+Save(ms)", "FontPreserved", "Resubset", "Status"
    );
    println!("{}", "-".repeat(92));
    for r in &results {
        for (page1, edit_ms, preserved, resubset, status) in &r.edits {
            println!(
                "{:<20} {:>6} {:>10.2} {:>14.2} {:>14} {:>10} {:>10}",
                r.name,
                page1,
                edit_ms,
                edit_ms + r.save_ms,
                preserved,
                resubset,
                status
            );
        }
    }

    println!("\nTargets: text_spans < 30.0 ms/page | edit + save < 300.0 ms (150-page file)");
    Ok(())
}
