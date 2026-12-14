#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

export PATH="/opt/homebrew/opt/rustup/bin:$HOME/.cargo/bin:$PATH"

OUT_DIR="$ROOT/target/tmp/sweep"
REPORT_PATH="$ROOT/scripts/sweep_report.md"
EDITCHECK_BIN="$ROOT/target/tmp/editcheck"
SWEEP_BIN="$ROOT/target/debug/examples/sweep"

REPORT_ONLY=0
if [[ "${1:-}" == "--report-only" ]]; then
  REPORT_ONLY=1
  shift
fi

mkdir -p "$OUT_DIR"

if [[ "$REPORT_ONLY" -eq 0 ]]; then
  echo "[sweep] Building folio-core example 'sweep'..."
  cargo build -p folio-core --example sweep

  if [[ ! -x "$EDITCHECK_BIN" || "$ROOT/scripts/editcheck.swift" -nt "$EDITCHECK_BIN" ]]; then
    echo "[sweep] Compiling scripts/editcheck.swift -> $EDITCHECK_BIN..."
    swiftc -O "$ROOT/scripts/editcheck.swift" -o "$EDITCHECK_BIN"
  fi
fi

PDF_LIST=()
if [[ $# -gt 0 ]]; then
  for p in "$@"; do
    PDF_LIST+=("$p")
  done
else
  if [[ -d "$ROOT/fixtures/fonts" ]]; then
    while IFS= read -r line; do
      PDF_LIST+=("$line")
    done < <(find "$ROOT/fixtures/fonts" -maxdepth 2 -type f -name '*.pdf' | sort)
  fi
  if [[ -d "$ROOT/fixtures/realworld" ]]; then
    while IFS= read -r line; do
      PDF_LIST+=("$line")
    done < <(find "$ROOT/fixtures/realworld" -maxdepth 2 -type f -name '*.pdf' | sort)
  fi
fi

if [[ "$REPORT_ONLY" -eq 0 && ${#PDF_LIST[@]} -eq 0 ]]; then
  echo "[sweep] No PDF files found to test." >&2
  exit 1
fi

if [[ "$REPORT_ONLY" -eq 1 ]]; then
  echo "[sweep] Regenerating report from $OUT_DIR/results.json..."
else
  echo "[sweep] Running sweep over ${#PDF_LIST[@]} PDF(s)..."
fi

python3 -I - "$ROOT" "$SWEEP_BIN" "$EDITCHECK_BIN" "$OUT_DIR" "$REPORT_PATH" "$REPORT_ONLY" "${PDF_LIST[@]}" <<'PY'
import concurrent.futures
import datetime
import json
import os
import re
import subprocess
import sys
from collections import Counter, defaultdict
from pathlib import Path

root = Path(sys.argv[1])
sweep_bin = sys.argv[2]
editcheck_bin = sys.argv[3]
out_dir = Path(sys.argv[4])
report_path = Path(sys.argv[5])
report_only = sys.argv[6] == "1"
pdf_paths = [Path(p) for p in sys.argv[7:]]

ASCII_NEW_POOL = list("QZXJKWV789?&@#0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ")
TYPO_NEW_POOL = ["—", "’", "€", "–", "“", "”"]
MAX_WORKERS = int(os.environ.get("SWEEP_JOBS", str(min(8, os.cpu_count() or 4))))


def rel_path(p: Path) -> str:
    try:
        return str(p.resolve().relative_to(root.resolve()))
    except ValueError:
        return str(p)


def safe_stem(p: Path) -> str:
    rel = rel_path(p).replace("/", "__")
    return re.sub(r"[^A-Za-z0-9_.-]+", "_", rel)


def is_unique_on_page(candidate: str, other_texts: list[str]) -> bool:
    if not candidate or not candidate.strip():
        return False
    return all(candidate not in ot for ot in other_texts)


def make_reorder(old_text: str, other_texts: list[str]) -> tuple[str | None, str | None]:
    chars = list(old_text)
    non_ws_idx = [i for i, c in enumerate(chars) if not c.isspace()]
    non_ws = [chars[i] for i in non_ws_idx]
    if len(set(non_ws)) < 2:
        return None, "fewer than 2 distinct non-whitespace characters"

    def build_from(seq: list[str]) -> str:
        buf = chars[:]
        for idx, ch in zip(non_ws_idx, seq):
            buf[idx] = ch
        return "".join(buf)

    candidates = [build_from(list(reversed(non_ws)))]
    for shift in range(1, len(non_ws)):
        candidates.append(build_from(non_ws[shift:] + non_ws[:shift]))

    for cand in candidates:
        if cand != old_text and is_unique_on_page(cand, other_texts):
            return cand, None
    for cand in candidates:
        if cand != old_text:
            return cand, None
    return None, "could not construct distinct reordering"


def make_new_chars(old_text: str, other_texts: list[str]) -> tuple[str | None, str | None]:
    existing = set(old_text)
    unused_ascii = [c for c in ASCII_NEW_POOL if c not in existing]
    unused_typo = [c for c in TYPO_NEW_POOL if c not in existing]

    target_len = max(4, min(len(old_text), 12))
    chosen: list[str] = []
    typo_take = min(3, len(unused_typo), max(1, target_len // 3))
    ascii_take = max(1, target_len - typo_take)
    chosen.extend(unused_ascii[:ascii_take])
    chosen.extend(unused_typo[:typo_take])
    if len(chosen) < target_len:
        for ch in unused_ascii[ascii_take:]:
            if len(chosen) >= target_len:
                break
            chosen.append(ch)
    if not chosen:
        return None, "no unused characters available"

    cand = "".join(chosen)
    if not is_unique_on_page(cand, other_texts):
        cand = cand + (unused_ascii[-1] if unused_ascii else "Z")
    return cand, None


def make_shorter(old_text: str, other_texts: list[str]) -> tuple[str | None, str | None]:
    stripped = old_text.strip()
    if len(stripped) <= 1:
        return None, "span too short to shorten"

    n = len(old_text)
    mid = max(1, n // 2)
    lengths = list(range(mid, 0, -1)) + list(range(mid + 1, n))

    for k in lengths:
        pref = old_text[:k].strip()
        if 0 < len(pref) < len(old_text) and pref != old_text and is_unique_on_page(pref, other_texts):
            return pref, None
    for k in lengths:
        suff = old_text[n - k :].strip()
        if 0 < len(suff) < len(old_text) and suff != old_text and is_unique_on_page(suff, other_texts):
            return suff, None

    non_ws = [c for c in stripped if not c.isspace()]
    if len(non_ws) >= 2:
        k = max(1, len(non_ws) // 2)
        cand = "".join(reversed(non_ws[:k]))
        if 0 < len(cand) < len(old_text) and cand != old_text:
            return cand, None

    return None, "could not construct unique shorter string"


def make_longer(old_text: str, other_texts: list[str]) -> tuple[str | None, str | None]:
    non_ws = [c for c in old_text if not c.isspace()]
    if not non_ws:
        return None, "span has no non-whitespace characters"

    ext_len = min(8, max(3, len(old_text) // 4))
    ext = "".join(non_ws[i % len(non_ws)] for i in range(ext_len))
    sep = "" if old_text.endswith((" ", "\t")) else " "
    cand = f"{old_text}{sep}{ext}"
    if not is_unique_on_page(cand, other_texts):
        cand = cand + non_ws[0]
    return cand, None


def md_escape(s: str, max_len: int = 40) -> str:
    s_clean = s.replace("\n", "\\n").replace("\r", "\\r").replace("|", "\\|").replace("`", "'")
    if len(s_clean) > max_len:
        s_clean = s_clean[: max_len - 1] + "…"
    return s_clean


def run_cmd(cmd: list[str], timeout_s: int = 45) -> tuple[int, str, str]:
    try:
        proc = subprocess.run(cmd, cwd=root, capture_output=True, text=True, timeout=timeout_s)
        return proc.returncode, proc.stdout, proc.stderr
    except subprocess.TimeoutExpired:
        return 124, "", f"command timed out after {timeout_s}s: {' '.join(cmd[:3])}"


def build_tasks():
    tasks = []
    pdf_meta: dict[str, dict] = {}

    for pdf in pdf_paths:
        pdf_rel = rel_path(pdf)
        rc, stdout, stderr = run_cmd([sweep_bin, "list", str(pdf)])
        try:
            list_data = json.loads(stdout)
        except json.JSONDecodeError:
            list_data = {"ok": False, "error": f"invalid JSON from sweep list (rc={rc}): {stderr.strip() or stdout.strip()}"}

        if not list_data.get("ok"):
            err = list_data.get("error", "unknown error")
            pdf_meta[pdf_rel] = {"pages": 0, "spans": 0, "error": err}
            tasks.append({
                "seq": len(tasks),
                "kind": "static_fail",
                "result": {
                    "pdf": pdf_rel,
                    "page": "-",
                    "span_index": "-",
                    "font": "-",
                    "case": "list",
                    "old_text": "",
                    "new_text": "",
                    "status": "FAIL",
                    "outcome_summary": "-",
                    "check_a": False,
                    "check_b": False,
                    "check_c": False,
                    "check_d": False,
                    "reason": err,
                    "detail": list_data,
                },
            })
            continue

        pages = list_data.get("pages", [])
        pdf_span_count = sum(len(p.get("spans", [])) for p in pages)
        pdf_meta[pdf_rel] = {"pages": len(pages), "spans": pdf_span_count, "error": None}

        for page_obj in pages:
            page_idx = page_obj["page"]
            if page_obj.get("error"):
                tasks.append({
                    "seq": len(tasks),
                    "kind": "static_fail",
                    "result": {
                        "pdf": pdf_rel,
                        "page": page_idx,
                        "span_index": "-",
                        "font": "-",
                        "case": "text_spans",
                        "old_text": "",
                        "new_text": "",
                        "status": "FAIL",
                        "outcome_summary": "-",
                        "check_a": False,
                        "check_b": False,
                        "check_c": False,
                        "check_d": False,
                        "reason": page_obj["error"],
                        "detail": page_obj,
                    },
                })
                continue

            spans = page_obj.get("spans", [])
            for span in spans:
                s_idx = span["index"]
                old_text = span["text"]
                font_info = span["font"]
                font_label = f"/{font_info['resource']} {font_info['base_font']} ({font_info['kind']}, {span['size']:.1f}pt)"
                other_texts = [sp["text"] for sp in spans if sp["index"] != s_idx]

                cases = [
                    ("a_reorder", make_reorder(old_text, other_texts)),
                    ("b_new_chars", make_new_chars(old_text, other_texts)),
                    ("c_shorter", make_shorter(old_text, other_texts)),
                    ("d_longer", make_longer(old_text, other_texts)),
                ]

                for case_name, (new_text, skip_reason) in cases:
                    if new_text is None:
                        tasks.append({
                            "seq": len(tasks),
                            "kind": "static_skip",
                            "result": {
                                "pdf": pdf_rel,
                                "page": page_idx,
                                "span_index": s_idx,
                                "font": font_label,
                                "case": case_name,
                                "old_text": old_text,
                                "new_text": "",
                                "status": "SKIP",
                                "outcome_summary": "-",
                                "check_a": None,
                                "check_b": None,
                                "check_c": None,
                                "check_d": None,
                                "reason": skip_reason or "skipped",
                                "detail": {},
                            },
                        })
                    else:
                        tasks.append({
                            "seq": len(tasks),
                            "kind": "run",
                            "pdf": pdf,
                            "pdf_rel": pdf_rel,
                            "page": page_idx,
                            "span_index": s_idx,
                            "font_label": font_label,
                            "case": case_name,
                            "old_text": old_text,
                            "new_text": new_text,
                        })
    return tasks, pdf_meta


def execute_task(task: dict) -> tuple[int, dict]:
    if task["kind"] != "run":
        return task["seq"], task["result"]

    pdf = task["pdf"]
    pdf_rel = task["pdf_rel"]
    page_idx = task["page"]
    s_idx = task["span_index"]
    font_label = task["font_label"]
    case_name = task["case"]
    old_text = task["old_text"]
    new_text = task["new_text"]

    out_pdf = out_dir / f"{safe_stem(pdf)}_p{page_idx}_s{s_idx}_{case_name}.pdf"
    if out_pdf.exists():
        out_pdf.unlink()

    erc, eout, eerr = run_cmd([
        sweep_bin,
        "edit",
        str(pdf),
        str(out_pdf),
        str(page_idx),
        str(s_idx),
        new_text,
    ])
    try:
        edit_data = json.loads(eout)
    except json.JSONDecodeError:
        edit_data = {
            "ok": False,
            "stage": "sweep_edit",
            "error": f"invalid JSON from sweep edit (rc={erc}): {eerr.strip() or eout.strip()}",
        }

    if not edit_data.get("ok"):
        reason = f"{edit_data.get('stage', 'edit')}: {edit_data.get('error', 'unknown error')}"
        return task["seq"], {
            "pdf": pdf_rel,
            "page": page_idx,
            "span_index": s_idx,
            "font": font_label,
            "case": case_name,
            "old_text": old_text,
            "new_text": new_text,
            "status": "FAIL",
            "outcome_summary": "edit_err",
            "check_a": False,
            "check_b": False,
            "check_c": False,
            "check_d": False,
            "reason": reason,
            "detail": {"edit": edit_data},
        }

    outcome = edit_data["outcome"]
    sub_chars = outcome.get("substituted_chars", [])
    outcome_summary = (
        f"pres={outcome['font_preserved']}, resub={outcome['resubset']}, "
        f"sub={len(sub_chars)}"
        + (f" ({outcome['substitute_font']})" if outcome.get("substitute_font") else "")
    )

    crc, cout, cerr = run_cmd([
        editcheck_bin,
        str(pdf),
        str(out_pdf),
        str(page_idx),
        old_text,
        new_text,
    ])
    try:
        check_data = json.loads(cout)
    except json.JSONDecodeError:
        reason = f"editcheck invalid JSON (rc={crc}): {cerr.strip() or cout.strip()}"
        return task["seq"], {
            "pdf": pdf_rel,
            "page": page_idx,
            "span_index": s_idx,
            "font": font_label,
            "case": case_name,
            "old_text": old_text,
            "new_text": new_text,
            "status": "FAIL",
            "outcome_summary": outcome_summary,
            "check_a": False,
            "check_b": False,
            "check_c": False,
            "check_d": False,
            "reason": reason,
            "detail": {"edit": edit_data, "editcheck_raw": cout},
        }

    if "error" in check_data and "check_a" not in check_data:
        return task["seq"], {
            "pdf": pdf_rel,
            "page": page_idx,
            "span_index": s_idx,
            "font": font_label,
            "case": case_name,
            "old_text": old_text,
            "new_text": new_text,
            "status": "FAIL",
            "outcome_summary": outcome_summary,
            "check_a": False,
            "check_b": False,
            "check_c": False,
            "check_d": False,
            "reason": f"editcheck error: {check_data['error']}",
            "detail": {"edit": edit_data, "editcheck": check_data},
        }

    ca = check_data["check_a"]["passed"]
    cb = check_data["check_b"]["passed"]
    cc = check_data["check_c"]["passed"]
    cd = check_data["check_d"]["passed"]
    passed = bool(check_data.get("passed")) and edit_data.get("preview_matches", True)

    reasons = []
    if not edit_data.get("preview_matches", True):
        reasons.append("preview_edit != edit_span outcome")
    for key, label in [
        ("check_a", "A"),
        ("check_b", "B"),
        ("check_c", "C"),
        ("check_d", "D"),
    ]:
        chk = check_data[key]
        if not chk["passed"]:
            reasons.append(f"{label}: {chk.get('reason') or 'failed'}")

    return task["seq"], {
        "pdf": pdf_rel,
        "page": page_idx,
        "span_index": s_idx,
        "font": font_label,
        "case": case_name,
        "old_text": old_text,
        "new_text": new_text,
        "status": "PASS" if passed else "FAIL",
        "outcome_summary": outcome_summary,
        "check_a": ca,
        "check_b": cb,
        "check_c": cc,
        "check_d": cd,
        "reason": "; ".join(reasons) if reasons else "",
        "detail": {"edit": edit_data, "editcheck": check_data},
    }


json_out = out_dir / "results.json"
prev_json_out = out_dir / "results.prev.json"

if report_only:
    if not json_out.exists():
        raise SystemExit(f"missing {json_out} for --report-only")
    saved = json.loads(json_out.read_text())
    pdf_summaries = saved["summaries"]
    results = saved["results"]
    if not pdf_paths:
        pdf_paths = [root / s["pdf"] for s in pdf_summaries]
else:
    tasks, pdf_meta = build_tasks()
    total_tasks = len(tasks)
    print(f"[sweep] Executing {total_tasks} case(s) with {MAX_WORKERS} worker(s)...", flush=True)
    ordered: list[dict | None] = [None] * total_tasks
    done_count = 0

    with concurrent.futures.ThreadPoolExecutor(max_workers=MAX_WORKERS) as pool:
        futs = [pool.submit(execute_task, t) for t in tasks]
        for fut in concurrent.futures.as_completed(futs):
            seq, res = fut.result()
            ordered[seq] = res
            done_count += 1
            if done_count % 50 == 0 or done_count == total_tasks:
                print(f"[sweep] Progress: {done_count}/{total_tasks}", flush=True)

    results = [r for r in ordered if r is not None]

    pdf_summaries = []
    for pdf in pdf_paths:
        pdf_rel = rel_path(pdf)
        meta = pdf_meta[pdf_rel]
        rows = [r for r in results if r["pdf"] == pdf_rel]
        pdf_summaries.append({
            "pdf": pdf_rel,
            "pages": meta["pages"],
            "spans": meta["spans"],
            "pass": sum(1 for r in rows if r["status"] == "PASS"),
            "fail": sum(1 for r in rows if r["status"] == "FAIL"),
            "skip": sum(1 for r in rows if r["status"] == "SKIP"),
            "error": meta["error"],
        })

    if json_out.exists():
        prev_json_out.write_text(json_out.read_text())
    json_out.write_text(json.dumps({"summaries": pdf_summaries, "results": results}, indent=2, ensure_ascii=False))

total_spans = sum(s["spans"] for s in pdf_summaries)
total_pass = sum(1 for r in results if r["status"] == "PASS")
total_fail = sum(1 for r in results if r["status"] == "FAIL")
total_skip = sum(1 for r in results if r["status"] == "SKIP")


def classify_and_normalize_reason(r: dict) -> tuple[str, str]:
    reason = r.get("reason") or ""
    if r.get("outcome_summary") == "edit_err":
        norm = reason
        norm = re.sub(r'for "(?:\\.|[^"])*"', 'for "<text>"', norm)
        norm = re.sub(r'selected text "(?:\\.|[^"])*"', 'selected text "<text>"', norm)
        norm = re.sub(r'\(mapped "(?:\\.|[^"])*"\)', '(mapped "<text>")', norm)
        norm = re.sub(r'missing glyphs "(?:\\.|[^"])*" to font \S+', 'missing glyphs "<chars>" to font <font>', norm)
        norm = re.sub(r"char '[^']*'", "char '<ch>'", norm)
        norm = re.sub(r"character '[^']*'", "character '<ch>'", norm)
        norm = re.sub(r"glyph name for '[^']*'", "glyph name for '<ch>'", norm)
        norm = re.sub(r"font '[^']*'", "font '<font>'", norm)
        norm = re.sub(r"\(\d+ identical occurrences\)", "(<N> identical occurrences)", norm)
        norm = re.sub(r"\(\d+ matches\)", "(<N> matches)", norm)
        return "ENGINE", norm
    norm = reason
    norm = re.sub(r"\b\d+ pixels changed outside", "<N> pixels changed outside", norm)
    norm = re.sub(r'missing ink for characters: \[[^\]]*\]', 'missing ink for characters: [<chars>]', norm)
    norm = re.sub(r"page \d+", "page <P>", norm)
    return "CHECKER", norm


def fmt_example(r: dict) -> str:
    pdf_short = r["pdf"].split("/")[-1]
    return (
        f"`{pdf_short}` p{r['page']} s{r['span_index']} `{r['case']}` "
        f"(`{md_escape(r['old_text'], 20)}` -> `{md_escape(r['new_text'], 20)}`)"
    )


now = datetime.datetime.now().strftime("%Y-%m-%d %H:%M:%S")
lines: list[str] = []
lines.append("# Folio Text-Edit QA Sweep Report")
lines.append("")
lines.append(f"- **Generated**: {now}")
lines.append(f"- **PDFs scanned**: {len(pdf_summaries)}")
lines.append(f"- **Total spans**: {total_spans}")
lines.append(f"- **Total cases**: {len(results)} (`PASS`: {total_pass}, `FAIL`: {total_fail}, `SKIP`: {total_skip})")
lines.append("")

if prev_json_out.exists():
    try:
        prev_data = json.loads(prev_json_out.read_text())
        prev_results = prev_data.get("results", [])

        def scope_counts(rows, prefix=None):
            sub = [r for r in rows if prefix is None or r["pdf"].startswith(prefix)]
            return (
                sum(1 for r in sub if r["status"] == "PASS"),
                sum(1 for r in sub if r["status"] == "FAIL"),
                sum(1 for r in sub if r["status"] == "SKIP"),
            )

        lines.append("## Comparison vs Previous Run")
        lines.append("")
        lines.append("| Scope | Previous | Current | Delta |")
        lines.append("|---|---|---|---|")
        for label, pref in [
            ("`fixtures/fonts/`", "fixtures/fonts/"),
            ("`fixtures/realworld/`", "fixtures/realworld/"),
            ("**All PDFs**", None),
        ]:
            pp, pf, ps = scope_counts(prev_results, pref)
            cp, cf, cs = scope_counts(results, pref)
            dp, df = cp - pp, cf - pf
            lines.append(
                f"| {label} | {pp} PASS / {pf} FAIL / {ps} SKIP | **{cp} PASS / {cf} FAIL / {cs} SKIP** | {dp:+d} PASS / {df:+d} FAIL |"
            )
        lines.append("")
    except Exception:
        pass

lines.append("## Per-PDF Summary")
lines.append("")
lines.append("| PDF | Pages | Spans | Pass | Fail | Skip |")
lines.append("|---|---:|---:|---:|---:|---:|")
for s in pdf_summaries:
    lines.append(f"| `{s['pdf']}` | {s['pages']} | {s['spans']} | {s['pass']} | {s['fail']} | {s['skip']} |")
lines.append("")

lines.append("## Case Breakdown")
lines.append("")
lines.append("| Case | Pass | Fail | Skip |")
lines.append("|---|---:|---:|---:|")
for cname in ["a_reorder", "b_new_chars", "c_shorter", "d_longer"]:
    c_rows = [r for r in results if r["case"] == cname]
    cp = sum(1 for r in c_rows if r["status"] == "PASS")
    cf = sum(1 for r in c_rows if r["status"] == "FAIL")
    cs = sum(1 for r in c_rows if r["status"] == "SKIP")
    lines.append(f"| `{cname}` | {cp} | {cf} | {cs} |")
lines.append("")

fails = [r for r in results if r["status"] == "FAIL"]
engine_fails = [r for r in fails if r.get("outcome_summary") == "edit_err"]
checker_fails = [r for r in fails if r.get("outcome_summary") != "edit_err"]

reason_groups: dict[tuple[str, str], list[dict]] = defaultdict(list)
per_pdf_reason_counts: dict[str, Counter] = defaultdict(Counter)
per_pdf_reason_examples: dict[tuple[str, str, str], list[dict]] = defaultdict(list)

for r in fails:
    src, norm = classify_and_normalize_reason(r)
    reason_groups[(src, norm)].append(r)
    per_pdf_reason_counts[r["pdf"]][(src, norm)] += 1
    if len(per_pdf_reason_examples[(r["pdf"], src, norm)]) < 2:
        per_pdf_reason_examples[(r["pdf"], src, norm)].append(r)

lines.append("## Failure Reasons")
lines.append("")
lines.append(
    f"- **Total FAILs**: {len(fails)} — **ENGINE errors (`edit_span` returned `Err`)**: {len(engine_fails)}; "
    f"**CHECKER-side reasons (`editcheck.swift` / post-edit check failed after `edit_span` returned `Ok`)**: {len(checker_fails)}"
)
lines.append("")

lines.append("### Top 3 Failure Reasons (with 2 examples each)")
lines.append("")
lines.append("| Rank | Source | Normalized Reason | FAILs | Example 1 | Example 2 |")
lines.append("|---:|---|---|---:|---|---|")
top3 = sorted(reason_groups.items(), key=lambda kv: (-len(kv[1]), kv[0]))[:3]
for rank, ((src, norm), rows) in enumerate(top3, 1):
    ex1 = fmt_example(rows[0]) if len(rows) >= 1 else "-"
    ex2 = fmt_example(rows[1]) if len(rows) >= 2 else "-"
    lines.append(f"| {rank} | `{src}` | `{md_escape(norm, 120)}` | {len(rows)} | {ex1} | {ex2} |")
lines.append("")

for section_title, target_src in [
    ("Distinct Normalized Reasons — ENGINE Errors (`edit_span` returned `Err`)", "ENGINE"),
    ("Distinct Normalized Reasons — CHECKER-Side Reasons (`editcheck.swift` / post-edit check failed)", "CHECKER"),
]:
    lines.append(f"### {section_title}")
    lines.append("")
    lines.append("| Normalized Reason | FAILs | PDFs (count) | Examples (up to 2) |")
    lines.append("|---|---:|---|---|")
    subset = [(norm, rows) for (src, norm), rows in reason_groups.items() if src == target_src]
    subset.sort(key=lambda kv: (-len(kv[1]), kv[0]))
    if not subset:
        lines.append("| _None_ | 0 | - | - |")
    else:
        for norm, rows in subset:
            pdf_c = Counter(r["pdf"].split("/")[-1] for r in rows)
            pdf_str = ", ".join(f"`{k}` ({v})" for k, v in pdf_c.most_common())
            exs = "; ".join(fmt_example(r) for r in rows[:2])
            lines.append(f"| `{md_escape(norm, 120)}` | {len(rows)} | {md_escape(pdf_str, 120)} | {exs} |")
    lines.append("")

lines.append("### Failure Reasons Per PDF")
lines.append("")
lines.append("| PDF | Source | Normalized Reason | FAILs | Examples (up to 2) |")
lines.append("|---|---|---|---:|---|")
for s in pdf_summaries:
    pdf_rel = s["pdf"]
    counts = per_pdf_reason_counts.get(pdf_rel)
    if not counts:
        continue
    for (src, norm), cnt in counts.most_common():
        exs = "; ".join(fmt_example(r) for r in per_pdf_reason_examples[(pdf_rel, src, norm)])
        lines.append(f"| `{pdf_rel}` | `{src}` | `{md_escape(norm, 110)}` | {cnt} | {exs} |")
lines.append("")

lines.append("## Full Pass/Fail Table")
lines.append("")
lines.append("| PDF | Page | Span | Font | Case | Old -> New | EditOutcome | A | B | C | D | Result | Reason |")
lines.append("|---|---:|---:|---|---|---|---|---|---|---|---|---|---|")

def mark(v):
    if v is True:
        return "PASS"
    if v is False:
        return "FAIL"
    return "-"

for r in results:
    edit_pair = f"`{md_escape(r['old_text'], 28)}` -> `{md_escape(r['new_text'], 28)}`"
    reason_cell = md_escape(r["reason"], 120) if r["reason"] else ""
    lines.append(
        f"| `{r['pdf']}` | {r['page']} | {r['span_index']} | {md_escape(r['font'], 42)} | `{r['case']}` | {edit_pair} | {md_escape(r['outcome_summary'], 40)} | {mark(r['check_a'])} | {mark(r['check_b'])} | {mark(r['check_c'])} | {mark(r['check_d'])} | **{r['status']}** | {reason_cell} |"
    )
lines.append("")

fails = [r for r in results if r["status"] == "FAIL"]
lines.append("## Failure Details")
lines.append("")
if not fails:
    lines.append("No failures observed.")
else:
    for i, r in enumerate(fails, 1):
        lines.append(f"### {i}. `{r['pdf']}` page {r['page']} span {r['span_index']} (`{r['case']}`)")
        lines.append(f"- **Font**: {r['font']}")
        lines.append(f"- **Old text**: `{r['old_text']}`")
        lines.append(f"- **New text**: `{r['new_text']}`")
        lines.append(f"- **Outcome**: {r['outcome_summary']}")
        lines.append(f"- **Reason**: {r['reason']}")
        ec = r["detail"].get("editcheck", {})
        if ec:
            cb = ec.get("check_b", {})
            cc = ec.get("check_c", {})
            cd = ec.get("check_d", {})
            lines.append(
                f"- **Details**: Check B outside_changed={cb.get('changed_pixels_outside')}/{cb.get('total_pixels_outside')}; "
                f"Check C empty_boxes={cc.get('empty_box_chars')}; "
                f"Check D before={cd.get('before_font_resource')}, after={cd.get('after_font_resources_all')}"
            )
        lines.append("")

report_path.write_text("\n".join(lines))
print(f"[sweep] Wrote {report_path} ({total_pass} PASS, {total_fail} FAIL, {total_skip} SKIP)")
print(f"[sweep] Machine-readable JSON: {json_out}")
PY
