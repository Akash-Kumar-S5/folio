//! P8: multi-line paragraph editing.
//!
//! A paragraph is a run of consecutive lines (spans) with the same font
//! resource, size and colour, a regular leading, and a shared left edge,
//! centre or right edge. `edit_paragraph` re-wraps new text to the original
//! column width using the font's own glyph widths, then reuses `edit_span`
//! for each line, adding lines (a copy of the last line's text state moved
//! down by the leading) or removing them (their show operators blanked).

use super::*;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ParagraphId {
    pub page: usize,
    pub first_line: SpanId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParagraphAlign {
    Left,
    Center,
    Right,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Paragraph {
    pub id: ParagraphId,
    pub page: usize,
    /// Lines joined with single spaces.
    pub text: String,
    pub lines: Vec<TextSpan>,
    /// Union of the line rects, displayed top-left points.
    pub rect: PdfRect,
    /// Baseline-to-baseline distance in points (0 for a single line).
    pub leading: f32,
    /// Widest line measured with the font's glyph widths, in points.
    pub column_width: f32,
    pub align: ParagraphAlign,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ParagraphOutcome {
    /// The wrapped lines that were written, top to bottom.
    pub lines: Vec<String>,
    /// One outcome per line that went through `edit_span`.
    pub line_outcomes: Vec<EditOutcome>,
    pub added_lines: usize,
    pub removed_lines: usize,
}

impl ParagraphOutcome {
    /// True when every edited line kept the original font.
    pub fn font_preserved(&self) -> bool {
        self.line_outcomes
            .iter()
            .all(|outcome| outcome.font_preserved)
    }
}

struct Open {
    lines: Vec<TextSpan>,
    left_ok: bool,
    center_ok: bool,
    right_ok: bool,
}

fn edge_tolerance(size: f32) -> f32 {
    (size * 0.15).max(1.5)
}

fn normalize(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl PdfDocument {
    /// Group the page's text spans into paragraphs, top to bottom.
    pub fn paragraphs(&self, page: usize) -> Result<Vec<Paragraph>> {
        let mut spans: Vec<TextSpan> = self
            .text_spans(page)?
            .into_iter()
            .filter(|span| span.id.stream_index < FORM_STREAM_BASE && !span.text.trim().is_empty())
            .collect();
        spans.sort_by(|a, b| {
            a.baseline
                .total_cmp(&b.baseline)
                .then(a.rect.x.total_cmp(&b.rect.x))
        });

        let mut open: Vec<Open> = Vec::new();
        let mut done: Vec<Open> = Vec::new();
        for span in spans {
            let mut joined = false;
            for paragraph in open.iter_mut() {
                let last = paragraph.lines.last().expect("non-empty");
                let first = &paragraph.lines[0];
                let size = last.size.max(1.0);
                let gap = span.baseline - last.baseline;
                let regular = if paragraph.lines.len() >= 2 {
                    let leading =
                        last.baseline - paragraph.lines[paragraph.lines.len() - 2].baseline;
                    (gap - leading).abs() <= (size * 0.15).max(1.0)
                } else {
                    gap >= size * 0.9 && gap <= size * 2.5
                };
                if span.font.resource != last.font.resource
                    || (span.size - last.size).abs() >= 0.1
                    || span.color != last.color
                    || !regular
                {
                    continue;
                }
                let tolerance = edge_tolerance(size);
                let left_ok = paragraph.left_ok && (span.rect.x - first.rect.x).abs() <= tolerance;
                let center_ok = paragraph.center_ok
                    && ((span.rect.x + span.rect.w / 2.0) - (first.rect.x + first.rect.w / 2.0))
                        .abs()
                        <= tolerance;
                let right_ok = paragraph.right_ok
                    && ((span.rect.x + span.rect.w) - (first.rect.x + first.rect.w)).abs()
                        <= tolerance;
                if left_ok || center_ok || right_ok {
                    paragraph.left_ok = left_ok;
                    paragraph.center_ok = center_ok;
                    paragraph.right_ok = right_ok;
                    paragraph.lines.push(span.clone());
                    joined = true;
                    break;
                }
            }
            // Close paragraphs the reading position has moved well past.
            let (still_open, closed): (Vec<Open>, Vec<Open>) =
                open.into_iter().partition(|paragraph| {
                    let last = paragraph.lines.last().expect("non-empty");
                    span.baseline - last.baseline <= last.size.max(1.0) * 2.5
                });
            open = still_open;
            done.extend(closed);
            if !joined {
                open.push(Open {
                    lines: vec![span],
                    left_ok: true,
                    center_ok: true,
                    right_ok: true,
                });
            }
        }
        done.extend(open);

        let bytes = self.textedit_source_bytes();
        let pdf = lopdf::Document::load_mem(&bytes)
            .map_err(|error| FolioError::Other(format!("could not parse PDF text: {error}")))?;
        let page_id = *pdf
            .get_pages()
            .values()
            .nth(page)
            .ok_or(FolioError::PageOutOfRange(page))?;
        let parsed = interpret_page(&pdf, page_id);

        let mut paragraphs: Vec<Paragraph> = done
            .into_iter()
            .map(|open| {
                let lines = open.lines;
                let measure = Measure::for_resource(&parsed, &lines[0].font.resource);
                let column_width = lines
                    .iter()
                    .map(|line| measure.width(&line.text, line.size))
                    .fold(0.0f32, f32::max);
                let leading = if lines.len() >= 2 {
                    (lines[lines.len() - 1].baseline - lines[0].baseline) / (lines.len() - 1) as f32
                } else {
                    0.0
                };
                let align = if lines.len() < 2 || open.left_ok {
                    ParagraphAlign::Left
                } else if open.center_ok {
                    ParagraphAlign::Center
                } else {
                    ParagraphAlign::Right
                };
                let (x0, y0, x1, y1) = lines.iter().fold(
                    (f32::MAX, f32::MAX, f32::MIN, f32::MIN),
                    |(x0, y0, x1, y1), line| {
                        (
                            x0.min(line.rect.x),
                            y0.min(line.rect.y),
                            x1.max(line.rect.x + line.rect.w),
                            y1.max(line.rect.y + line.rect.h),
                        )
                    },
                );
                Paragraph {
                    id: ParagraphId {
                        page,
                        first_line: lines[0].id.clone(),
                    },
                    page,
                    text: lines
                        .iter()
                        .map(|line| normalize(&line.text))
                        .collect::<Vec<_>>()
                        .join(" "),
                    rect: PdfRect::new(x0, y0, x1 - x0, y1 - y0),
                    leading,
                    column_width,
                    align,
                    lines,
                }
            })
            .collect();
        paragraphs.sort_by(|a, b| {
            a.rect
                .y
                .total_cmp(&b.rect.y)
                .then(a.rect.x.total_cmp(&b.rect.x))
        });
        Ok(paragraphs)
    }

    /// Replace a paragraph's text, re-wrapped to its original column width.
    /// On any failure the document is restored to its state before the call.
    pub fn edit_paragraph(&mut self, id: &ParagraphId, new_text: &str) -> Result<ParagraphOutcome> {
        let paragraph = self
            .paragraphs(id.page)?
            .into_iter()
            .find(|paragraph| paragraph.id == *id)
            .ok_or_else(|| FolioError::Other("paragraph is stale or no longer exists".into()))?;
        let new_lines = self.wrap_for(&paragraph, new_text)?;
        if new_lines.iter().all(String::is_empty) {
            return Err(FolioError::Other("replacement text cannot be empty".into()));
        }
        let original = self.textedit_source_bytes();
        match self.apply_paragraph_edit(&paragraph, &new_lines) {
            Ok(outcome) => Ok(outcome),
            Err(error) => {
                self.reload_from_pdf_bytes(&original)?;
                Err(error)
            }
        }
    }

    /// Wrap `text` to the paragraph's column using its font's glyph widths.
    pub fn wrap_paragraph_text(&self, id: &ParagraphId, text: &str) -> Result<Vec<String>> {
        let paragraph = self
            .paragraphs(id.page)?
            .into_iter()
            .find(|paragraph| paragraph.id == *id)
            .ok_or_else(|| FolioError::Other("paragraph is stale or no longer exists".into()))?;
        self.wrap_for(&paragraph, text)
    }

    fn wrap_for(&self, paragraph: &Paragraph, text: &str) -> Result<Vec<String>> {
        let bytes = self.textedit_source_bytes();
        let pdf = lopdf::Document::load_mem(&bytes)
            .map_err(|error| FolioError::Other(format!("could not parse PDF text: {error}")))?;
        let page_id = *pdf
            .get_pages()
            .values()
            .nth(paragraph.page)
            .ok_or(FolioError::PageOutOfRange(paragraph.page))?;
        let parsed = interpret_page(&pdf, page_id);
        let measure = Measure::for_resource(&parsed, &paragraph.lines[0].font.resource);
        // Each hard line (`\n`) wraps on its own; an empty hard line stays a
        // blank line that still takes one leading step. Trailing blanks draw
        // nothing, so they are dropped.
        let mut lines = Vec::new();
        for hard_line in text.split('\n') {
            let wrapped = measure.wrap(
                hard_line.trim_end_matches('\r'),
                paragraph.lines[0].size,
                paragraph.column_width,
            );
            if wrapped.is_empty() {
                lines.push(String::new());
            } else {
                lines.extend(wrapped);
            }
        }
        while lines.last().is_some_and(String::is_empty) {
            lines.pop();
        }
        Ok(lines)
    }

    fn apply_paragraph_edit(
        &mut self,
        paragraph: &Paragraph,
        new_lines: &[String],
    ) -> Result<ParagraphOutcome> {
        let page = paragraph.page;
        let resource = paragraph.lines[0].font.resource.clone();
        let baselines: Vec<f32> = paragraph.lines.iter().map(|line| line.baseline).collect();
        let size = paragraph.lines[0].size;
        let old_count = paragraph.lines.len();
        let keep = old_count.min(new_lines.len());
        let line_vector = self.line_vector(paragraph)?;
        let mut blank_later = Vec::new();
        let mut line_outcomes = Vec::new();

        // 1. Edit the lines that stay.
        for (index, new_line) in new_lines.iter().enumerate().take(keep) {
            let span = self.line_at(page, &resource, baselines[index], size)?;
            if new_line.is_empty() {
                // Blank it after lines are added: the last original line is
                // their template and must still be drawn.
                blank_later.push(index);
                continue;
            }
            if normalize(&span.text) == normalize(new_line) {
                continue;
            }
            line_outcomes.push(self.edit_span(&span.id, new_line)?);
        }

        // 2. Add lines below the last original line.
        for (index, new_line) in new_lines.iter().enumerate().skip(old_count) {
            if new_line.is_empty() {
                continue;
            }
            let steps = (index - (old_count - 1)) as f32;
            let source = self.line_at(page, &resource, baselines[old_count - 1], size)?;
            let placeholder =
                self.append_line_copy(&source, (line_vector.0 * steps, line_vector.1 * steps))?;
            let expected = baselines[old_count - 1] + paragraph_leading(paragraph, size) * steps;
            let copy = self
                .text_spans(page)?
                .into_iter()
                .filter(|span| {
                    span.font.resource == resource
                        && normalize(&span.text) == normalize(&placeholder)
                })
                .min_by(|a, b| {
                    (a.baseline - expected)
                        .abs()
                        .total_cmp(&(b.baseline - expected).abs())
                })
                .ok_or_else(|| {
                    FolioError::Other("added paragraph line was not found after insertion".into())
                })?;
            line_outcomes.push(self.edit_span(&copy.id, new_line)?);
        }

        // 3. Remove surplus lines and blank hard-break lines, bottom-up.
        blank_later.extend(keep..old_count);
        blank_later.sort_unstable();
        for index in blank_later.into_iter().rev() {
            let span = self.line_at(page, &resource, baselines[index], size)?;
            self.blank_line(&span)?;
        }

        Ok(ParagraphOutcome {
            lines: new_lines.to_vec(),
            line_outcomes,
            added_lines: new_lines.len().saturating_sub(old_count),
            removed_lines: old_count.saturating_sub(new_lines.len()),
        })
    }

    /// The span of `resource` nearest to a displayed baseline.
    fn line_at(&self, page: usize, resource: &str, baseline: f32, size: f32) -> Result<TextSpan> {
        self.text_spans(page)?
            .into_iter()
            .filter(|span| {
                span.font.resource == resource && span.id.stream_index < FORM_STREAM_BASE
            })
            .filter(|span| (span.baseline - baseline).abs() <= (size * 0.3).max(1.0))
            .min_by(|a, b| {
                (a.baseline - baseline)
                    .abs()
                    .total_cmp(&(b.baseline - baseline).abs())
            })
            .ok_or_else(|| {
                FolioError::Other(format!(
                    "paragraph line at baseline {baseline:.1} was not found"
                ))
            })
    }

    /// Default-user-space vector from one line's start to the next.
    fn line_vector(&self, paragraph: &Paragraph) -> Result<(f32, f32)> {
        let bytes = self.textedit_source_bytes();
        let pdf = load(&bytes)?;
        let page_id = page_id(&pdf, paragraph.page)?;
        let parsed = interpret_page(&pdf, page_id);
        let starts: Vec<(f32, f32)> = paragraph
            .lines
            .iter()
            .filter_map(|line| {
                line_group(&parsed.records, &line.id).map(|group| parsed.records[group.start].start)
            })
            .collect();
        if starts.len() >= 2 && starts.len() == paragraph.lines.len() {
            let n = (starts.len() - 1) as f32;
            let last = starts[starts.len() - 1];
            return Ok(((last.0 - starts[0].0) / n, (last.1 - starts[0].1) / n));
        }
        // Single line: 1.2 em, perpendicular to the text direction.
        let group = line_group(&parsed.records, &paragraph.lines[0].id).ok_or_else(|| {
            FolioError::Other("paragraph line has no content-stream operators".into())
        })?;
        let record = &parsed.records[group.start];
        let (dx, dy) = (record.end.0 - record.start.0, record.end.1 - record.start.1);
        let length = (dx * dx + dy * dy).sqrt().max(f32::EPSILON);
        let step = record.size * 1.2;
        Ok((dy / length * step, -dx / length * step))
    }

    /// Blank every show operator of a line (spaces keep stream offsets stable).
    fn blank_line(&mut self, span: &TextSpan) -> Result<()> {
        let bytes = self.textedit_source_bytes();
        let mut pdf = load(&bytes)?;
        let page_id = page_id(&pdf, span.page)?;
        let (stream_id, ranges) = {
            let parsed = interpret_page(&pdf, page_id);
            let group = line_group(&parsed.records, &span.id).ok_or_else(|| {
                FolioError::Other("paragraph line has no content-stream operators".into())
            })?;
            let stream_id = *pdf
                .get_page_contents(page_id)
                .get(span.id.stream_index)
                .ok_or_else(|| FolioError::Other("paragraph line stream is missing".into()))?;
            let ranges: Vec<_> = parsed.records[group]
                .iter()
                .map(|record| record.op_range.clone())
                .collect();
            (stream_id, ranges)
        };
        let stream = pdf
            .get_object_mut(stream_id)
            .and_then(lopdf::Object::as_stream_mut)
            .map_err(|error| FolioError::Other(error.to_string()))?;
        let mut data = stream
            .decompressed_content()
            .unwrap_or_else(|_| stream.content.clone());
        for range in ranges {
            if range.end <= data.len() {
                data[range].fill(b' ');
            }
        }
        stream.set_plain_content(data);
        self.reload_after_page_edit(&save(&mut pdf)?, span.page)
    }

    /// Append a copy of `source`'s line, moved by `offset` in default user
    /// space, showing its own codes reversed so its text is unique on the
    /// page. Returns the copy's decoded text.
    fn append_line_copy(&mut self, source: &TextSpan, offset: (f32, f32)) -> Result<String> {
        let bytes = self.textedit_source_bytes();
        let mut pdf = load(&bytes)?;
        let page_id = page_id(&pdf, source.page)?;
        let page_text = normalize(&self.page_text(source.page)?);
        let (block, placeholder) = {
            let parsed = interpret_page(&pdf, page_id);
            let group = line_group(&parsed.records, &source.id).ok_or_else(|| {
                FolioError::Other("paragraph line has no content-stream operators".into())
            })?;
            let records = &parsed.records[group];
            let first = &records[0];
            let decoder = &parsed.decoders[first.font_id];
            let unit = decoder.code_len();
            let codes: Vec<u8> = records
                .iter()
                .flat_map(|record| record.codes.iter().copied())
                .collect();
            let mut units: Vec<&[u8]> = codes
                .chunks(unit)
                .filter(|chunk| chunk.len() == unit)
                .collect();
            units.reverse();
            if units.is_empty() {
                return Err(FolioError::Other(
                    "paragraph line has no character codes to copy".into(),
                ));
            }
            let mut chosen = None;
            for shift in 0..units.len() {
                let candidate: Vec<u8> = units[shift..]
                    .iter()
                    .chain(units[..shift].iter())
                    .flat_map(|chunk| chunk.iter().copied())
                    .collect();
                let text = normalize(&decoder.decode(&candidate));
                if !text.is_empty() && !page_text.contains(&text) && text != normalize(&source.text)
                {
                    chosen = Some((candidate, text));
                    break;
                }
            }
            let (candidate, text) = chosen.ok_or_else(|| {
                FolioError::Other("could not make a unique placeholder for a new line".into())
            })?;
            let desired = multiply(&first.ctm, &[1.0, 0.0, 0.0, 1.0, offset.0, offset.1]);
            let cm = multiply(&desired, &invert(&parsed.final_ctm));
            let hex: String = candidate.iter().map(|byte| format!("{byte:02X}")).collect();
            let m = |m: &Matrix| {
                m.iter()
                    .map(|v| format!("{v:.5}"))
                    .collect::<Vec<_>>()
                    .join(" ")
            };
            let block = format!(
                "\nq {cm} cm BT /{font} {size:.5} Tf {tc:.5} Tc {tw:.5} Tw {tz:.5} Tz {ts:.5} Ts \
                 {r:.4} {g:.4} {b:.4} rg {tm} Tm <{hex}> Tj ET Q\n",
                cm = m(&cm),
                font = first.font_resource,
                size = first.font_size,
                tc = first.char_spacing,
                tw = first.word_spacing,
                tz = first.horizontal_scale * 100.0,
                ts = first.rise,
                r = first.color[0],
                g = first.color[1],
                b = first.color[2],
                tm = m(&first.tm_start),
            );
            (block, text)
        };
        let stream_id = *pdf
            .get_page_contents(page_id)
            .last()
            .ok_or_else(|| FolioError::Other("page has no content stream".into()))?;
        let stream = pdf
            .get_object_mut(stream_id)
            .and_then(lopdf::Object::as_stream_mut)
            .map_err(|error| FolioError::Other(error.to_string()))?;
        let mut data = stream
            .decompressed_content()
            .unwrap_or_else(|_| stream.content.clone());
        data.extend_from_slice(block.as_bytes());
        stream.set_plain_content(data);
        self.reload_after_page_edit(&save(&mut pdf)?, source.page)?;
        Ok(placeholder)
    }
}

fn paragraph_leading(paragraph: &Paragraph, size: f32) -> f32 {
    if paragraph.leading > 0.0 {
        paragraph.leading
    } else {
        size * 1.2
    }
}

fn line_group(records: &[ShowRecord], id: &SpanId) -> Option<std::ops::Range<usize>> {
    group_records(records).into_iter().find(|group| {
        let first = &records[group.start];
        first.source == ShowSource::Page(id.stream_index) && first.offset == id.first_op_index
    })
}

fn invert(m: &Matrix) -> Matrix {
    let det = m[0] * m[3] - m[1] * m[2];
    if det.abs() < f32::EPSILON {
        return IDENTITY;
    }
    [
        m[3] / det,
        -m[1] / det,
        -m[2] / det,
        m[0] / det,
        (m[2] * m[5] - m[3] * m[4]) / det,
        (m[1] * m[4] - m[0] * m[5]) / det,
    ]
}

fn load(bytes: &[u8]) -> Result<lopdf::Document> {
    lopdf::Document::load_mem(bytes)
        .map_err(|error| FolioError::Other(format!("could not parse PDF text: {error}")))
}

fn page_id(pdf: &lopdf::Document, page: usize) -> Result<lopdf::ObjectId> {
    pdf.get_pages()
        .values()
        .nth(page)
        .copied()
        .ok_or(FolioError::PageOutOfRange(page))
}

fn save(pdf: &mut lopdf::Document) -> Result<Vec<u8>> {
    let mut output = Vec::new();
    pdf.save_to(&mut output)
        .map_err(|error| FolioError::Other(format!("could not save paragraph edit: {error}")))?;
    Ok(output)
}

/// Text measurement with one font's glyph widths.
pub(super) struct Measure {
    widths: std::collections::HashMap<char, f32>,
    fallback: f32,
}

impl Measure {
    fn for_resource(parsed: &PageText<'_>, resource: &str) -> Self {
        parsed
            .records
            .iter()
            .find(|record| {
                record.font_resource == resource && matches!(record.source, ShowSource::Page(_))
            })
            .map(|record| {
                let decoder = &parsed.decoders[record.font_id];
                Self {
                    widths: decoder.char_widths(),
                    fallback: decoder.fallback_advance(),
                }
            })
            .unwrap_or(Self {
                widths: Default::default(),
                fallback: 0.5,
            })
    }

    fn advance(&self, character: char) -> f32 {
        if let Some(width) = self.widths.get(&character) {
            return *width;
        }
        if character == ' ' {
            self.fallback * 0.5
        } else {
            self.fallback
        }
    }

    pub(super) fn width(&self, text: &str, size: f32) -> f32 {
        text.trim_end()
            .chars()
            .map(|c| self.advance(c))
            .sum::<f32>()
            * size
    }

    /// Greedy word wrap; a word wider than the column gets a line of its own.
    pub(super) fn wrap(&self, text: &str, size: f32, column: f32) -> Vec<String> {
        let limit = column + 0.5;
        let mut lines = Vec::new();
        let mut current = String::new();
        for word in text.split_whitespace() {
            let candidate = if current.is_empty() {
                word.to_owned()
            } else {
                format!("{current} {word}")
            };
            if current.is_empty() || self.width(&candidate, size) <= limit {
                current = candidate;
            } else {
                lines.push(std::mem::take(&mut current));
                current = word.to_owned();
            }
        }
        if !current.is_empty() {
            lines.push(current);
        }
        lines
    }
}
