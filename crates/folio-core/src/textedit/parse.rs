use super::*;

/// Fill colour in effect at each operator of a page's content streams,
/// computed once per stream (one decode + tokenize) and looked up per
/// fragment by binary search.
#[derive(Default)]
pub(super) struct TextColors {
    streams: std::collections::HashMap<usize, Option<Vec<(usize, [f32; 3])>>>,
}

impl TextColors {
    pub(super) fn color(
        &mut self,
        pdf: &lopdf::Document,
        page_id: lopdf::ObjectId,
        fragment: &TextFragment,
    ) -> Option<[f32; 3]> {
        let stream_index = fragment.source_stream?;
        let target_offset = fragment.source_op_start?;
        let states = self
            .streams
            .entry(stream_index)
            .or_insert_with(|| {
                let stream_id = *pdf.get_page_contents(page_id).get(stream_index)?;
                let stream = pdf.get_object(stream_id).ok()?.as_stream().ok()?;
                let data = stream.decompressed_content().ok()?;
                Some(color_states(&data))
            })
            .as_ref()?;
        // The colour after every token that starts before the show operator.
        let index = states.partition_point(|(offset, _)| *offset < target_offset);
        Some(index.checked_sub(1).map_or([0.0; 3], |i| states[i].1))
    }
}

fn color_states(data: &[u8]) -> Vec<(usize, [f32; 3])> {
    let mut states = Vec::new();
    let mut color = [0.0f32; 3];
    let mut stack = Vec::new();
    let mut operands = Vec::<f32>::new();
    for (offset, token) in pdf_operator_tokens(data) {
        match token.as_str() {
            "q" => stack.push(color),
            "Q" => {
                if let Some(saved) = stack.pop() {
                    color = saved;
                }
            }
            "rg" if operands.len() >= 3 => {
                color = [
                    operands[operands.len() - 3],
                    operands[operands.len() - 2],
                    operands[operands.len() - 1],
                ];
                operands.clear();
            }
            "sc" | "scn" if operands.len() >= 3 => {
                let count = operands.len();
                color = [
                    operands[count - 3],
                    operands[count - 2],
                    operands[count - 1],
                ];
                operands.clear();
            }
            "g" if !operands.is_empty() => {
                let gray = operands[operands.len() - 1];
                color = [gray; 3];
                operands.clear();
            }
            "k" if operands.len() >= 4 => {
                let offset = operands.len() - 4;
                let (c, m, y, k) = (
                    operands[offset],
                    operands[offset + 1],
                    operands[offset + 2],
                    operands[offset + 3],
                );
                color = [
                    1.0 - (c + k).min(1.0),
                    1.0 - (m + k).min(1.0),
                    1.0 - (y + k).min(1.0),
                ];
                operands.clear();
            }
            operator
                if operator
                    .chars()
                    .all(|c| c.is_ascii_digit() || c == '.' || c == '-' || c == '+') =>
            {
                if let Ok(value) = operator.parse::<f32>() {
                    operands.push(value);
                }
            }
            _ => operands.clear(),
        }
        states.push((offset, color));
    }
    states
}

pub(super) fn pdf_operator_tokens(data: &[u8]) -> Vec<(usize, String)> {
    let mut tokens = Vec::new();
    let mut index = 0;
    while index < data.len() {
        match data[index] {
            byte if byte.is_ascii_whitespace() => index += 1,
            b'%' => {
                while index < data.len() && data[index] != b'\n' && data[index] != b'\r' {
                    index += 1;
                }
            }
            b'(' => {
                index += 1;
                let mut depth = 1usize;
                while index < data.len() && depth > 0 {
                    match data[index] {
                        b'\\' => index = (index + 2).min(data.len()),
                        b'(' => {
                            depth += 1;
                            index += 1;
                        }
                        b')' => {
                            depth -= 1;
                            index += 1;
                        }
                        _ => index += 1,
                    }
                }
            }
            b'<' if data.get(index + 1) == Some(&b'<') => index += 2,
            b'<' => {
                index += 1;
                while index < data.len() && data[index] != b'>' {
                    index += 1;
                }
                index = (index + 1).min(data.len());
            }
            b'/' => {
                index += 1;
                while index < data.len() && !is_pdf_delimiter(data[index]) {
                    index += 1;
                }
            }
            byte if is_pdf_delimiter(byte) => index += 1,
            _ => {
                let start = index;
                while index < data.len() && !is_pdf_delimiter(data[index]) {
                    index += 1;
                }
                if let Ok(token) = std::str::from_utf8(&data[start..index]) {
                    tokens.push((start, token.to_owned()));
                }
            }
        }
    }
    tokens
}

pub(super) fn is_pdf_delimiter(byte: u8) -> bool {
    byte.is_ascii_whitespace() || b"()<>[]{}/%".contains(&byte)
}

pub(super) fn page_geometry(
    pdf: &lopdf::Document,
    page_id: lopdf::ObjectId,
) -> Result<(f32, f32, i32)> {
    let mut id = page_id;
    let mut box_values = None;
    // The nearest /Rotate wins, including an explicit 0 over a parent's value.
    let mut rotation: Option<i32> = None;
    for _ in 0..32 {
        let dictionary = pdf
            .get_object(id)
            .and_then(lopdf::Object::as_dict)
            .map_err(|error| FolioError::Other(error.to_string()))?;
        if box_values.is_none() {
            if let Ok(value) = dictionary.get(b"MediaBox") {
                let value = resolve(pdf, value);
                if let Some(Ok(values)) = value.map(lopdf::Object::as_array) {
                    if values.len() >= 4 {
                        let n = |index: usize| number(&values[index]);
                        box_values = Some((n(0), n(1), n(2), n(3)));
                    }
                }
            }
        }
        if rotation.is_none() {
            rotation = dictionary
                .get(b"Rotate")
                .ok()
                .and_then(|value| resolve(pdf, value))
                .and_then(|value| value.as_i64().ok())
                .map(|value| value as i32);
        }
        match dictionary
            .get(b"Parent")
            .and_then(lopdf::Object::as_reference)
        {
            Ok(parent) => id = parent,
            Err(_) => break,
        }
    }
    let (x0, y0, x1, y1) = box_values.unwrap_or((0.0, 0.0, 612.0, 792.0));
    Ok((
        (x1 - x0).abs(),
        (y1 - y0).abs(),
        rotation.unwrap_or(0).rem_euclid(360),
    ))
}

pub(super) fn used_simple_font_codes(
    pdf: &lopdf::Document,
    page_id: lopdf::ObjectId,
    resource: &str,
) -> Result<std::collections::HashSet<u8>> {
    use lopdf::Object;

    let bytes = pdf.get_page_content(page_id);
    let content = lopdf::content::Content::decode(&bytes).map_err(|error| {
        FolioError::Other(format!("could not inspect simple-font codes: {error}"))
    })?;
    let mut font = None::<Vec<u8>>;
    let mut used = std::collections::HashSet::new();
    for operation in content.operations {
        match operation.operator.as_str() {
            "Tf" => {
                font = operation.operands.first().and_then(|object| match object {
                    Object::Name(name) => Some(name.clone()),
                    _ => None,
                });
            }
            "Tj" if font.as_deref() == Some(resource.as_bytes()) => {
                if let Some(Object::String(bytes, _)) = operation.operands.first() {
                    used.extend(bytes.iter().copied());
                }
            }
            "TJ" if font.as_deref() == Some(resource.as_bytes()) => {
                if let Some(Object::Array(items)) = operation.operands.first() {
                    for bytes in items.iter().filter_map(|item| match item {
                        Object::String(bytes, _) => Some(bytes),
                        _ => None,
                    }) {
                        used.extend(bytes.iter().copied());
                    }
                }
            }
            _ => {}
        }
    }
    Ok(used)
}

// ---------------------------------------------------------------------------
// P3: content-stream interpreter. Walks page streams (state carries across a
// /Contents array) and Form XObjects, tracking q/Q, cm, text state and fill
// colour, and records every Tj/TJ/'/" with its decoded text and geometry.

/// SpanId.stream_index values at or above this mark text inside a Form XObject
/// (base + the page's n-th Form invocation). Such spans are read-only for now.
pub(super) const FORM_STREAM_BASE: usize = 1 << 24;
const MAX_FORM_DEPTH: usize = 12;

pub(super) type Matrix = [f32; 6];
pub(super) const IDENTITY: Matrix = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

pub(super) fn multiply(a: &Matrix, b: &Matrix) -> Matrix {
    [
        a[0] * b[0] + a[1] * b[2],
        a[0] * b[1] + a[1] * b[3],
        a[2] * b[0] + a[3] * b[2],
        a[2] * b[1] + a[3] * b[3],
        a[4] * b[0] + a[5] * b[2] + b[4],
        a[4] * b[1] + a[5] * b[3] + b[5],
    ]
}

pub(super) fn apply(m: &Matrix, x: f32, y: f32) -> (f32, f32) {
    (m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5])
}

/// One lexed content-stream operation; `offset` is the operator keyword's byte offset.
#[derive(Clone, Debug)]
pub(super) struct ContentOp {
    /// Byte offset of the first operand (or the operator when it has none).
    pub start: usize,
    pub offset: usize,
    pub operator: String,
    pub operands: Vec<lopdf::Object>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ShowSource {
    Page(usize),
    /// n-th Form XObject invocation on the page.
    Form(usize),
}

#[derive(Clone, Debug)]
pub(super) struct ShowRecord {
    pub source: ShowSource,
    pub offset: usize,
    pub font_resource: String,
    pub font_id: usize,
    pub text: String,
    /// Baseline start and end in default user space.
    pub start: (f32, f32),
    pub end: (f32, f32),
    /// Effective size: Tf size × vertical scale of Tm × CTM.
    pub size: f32,
    pub color: [f32; 3],
    /// Raw show-string bytes of this op, concatenated (kerning dropped).
    pub codes: Vec<u8>,
    pub font_size: f32,
    pub tm_start: Matrix,
    pub ctm: Matrix,
    pub char_spacing: f32,
    pub word_spacing: f32,
    pub horizontal_scale: f32,
    pub rise: f32,
    /// Byte range of the whole operation (operands + operator).
    pub op_range: std::ops::Range<usize>,
}

#[derive(Clone)]
struct GState {
    ctm: Matrix,
    font_resource: Option<String>,
    font: Option<usize>,
    font_size: f32,
    char_spacing: f32,
    word_spacing: f32,
    horizontal_scale: f32,
    leading: f32,
    rise: f32,
    fill: [f32; 3],
}

impl GState {
    fn new(ctm: Matrix) -> Self {
        Self {
            ctm,
            font_resource: None,
            font: None,
            font_size: 0.0,
            char_spacing: 0.0,
            word_spacing: 0.0,
            horizontal_scale: 1.0,
            leading: 0.0,
            rise: 0.0,
            fill: [0.0; 3],
        }
    }
}

pub(super) struct PageText<'a> {
    pub records: Vec<ShowRecord>,
    /// CTM in effect after the last content stream.
    pub final_ctm: Matrix,
    /// Decoders parallel to `fonts`.
    pub decoders: Vec<FontDecoder<'a>>,
    /// Fonts referenced by `ShowRecord::font_id`.
    pub fonts: Vec<&'a lopdf::Dictionary>,
}

struct Interpreter<'a> {
    pdf: &'a lopdf::Document,
    fonts: Vec<&'a lopdf::Dictionary>,
    decoders: Vec<FontDecoder<'a>>,
    records: Vec<ShowRecord>,
    form_invocations: usize,
    gs: GState,
    stack: Vec<GState>,
    tm: Matrix,
    tlm: Matrix,
}

/// Interpret every content stream of a page, including nested Form XObjects.
pub(super) fn interpret_page<'a>(
    pdf: &'a lopdf::Document,
    page_id: lopdf::ObjectId,
) -> PageText<'a> {
    let resources = inherited_resources(pdf, page_id);
    let mut interpreter = Interpreter {
        pdf,
        fonts: Vec::new(),
        decoders: Vec::new(),
        records: Vec::new(),
        form_invocations: 0,
        gs: GState::new(IDENTITY),
        stack: Vec::new(),
        tm: IDENTITY,
        tlm: IDENTITY,
    };
    for (index, stream_id) in pdf.get_page_contents(page_id).into_iter().enumerate() {
        let Some(data) = pdf
            .get_object(stream_id)
            .ok()
            .and_then(|object| object.as_stream().ok())
            .and_then(|stream| {
                stream
                    .decompressed_content()
                    .ok()
                    .or_else(|| Some(stream.content.clone()))
            })
        else {
            continue;
        };
        let ops = lex_content(&data);
        interpreter.run(&ops, ShowSource::Page(index), resources, 0);
    }
    PageText {
        records: interpreter.records,
        final_ctm: interpreter.gs.ctm,
        decoders: interpreter.decoders,
        fonts: interpreter.fonts,
    }
}

fn inherited_resources<'a>(
    pdf: &'a lopdf::Document,
    page_id: lopdf::ObjectId,
) -> Option<&'a lopdf::Dictionary> {
    let mut id = page_id;
    for _ in 0..32 {
        let dictionary = pdf.get_object(id).ok()?.as_dict().ok()?;
        if let Some(resources) = dictionary
            .get(b"Resources")
            .ok()
            .and_then(|value| resolve(pdf, value))
            .and_then(|object| object.as_dict().ok())
        {
            return Some(resources);
        }
        id = dictionary.get(b"Parent").ok()?.as_reference().ok()?;
    }
    None
}

fn resource_entry<'a>(
    pdf: &'a lopdf::Document,
    resources: Option<&'a lopdf::Dictionary>,
    category: &[u8],
    name: &[u8],
) -> Option<&'a lopdf::Object> {
    let category = resources?
        .get(category)
        .ok()
        .and_then(|value| resolve(pdf, value))?
        .as_dict()
        .ok()?;
    category.get(name).ok()
}

fn operand_number(operands: &[lopdf::Object], index: usize) -> Option<f32> {
    let object = operands.get(index)?;
    object
        .as_float()
        .ok()
        .or_else(|| object.as_i64().ok().map(|value| value as f32))
}

fn operand_numbers<const N: usize>(operands: &[lopdf::Object]) -> Option<[f32; N]> {
    if operands.len() < N {
        return None;
    }
    let start = operands.len() - N;
    let mut out = [0.0; N];
    for (slot, index) in out.iter_mut().zip(start..) {
        *slot = operand_number(operands, index)?;
    }
    Some(out)
}

impl<'a> Interpreter<'a> {
    fn run(
        &mut self,
        ops: &[ContentOp],
        source: ShowSource,
        resources: Option<&'a lopdf::Dictionary>,
        depth: usize,
    ) {
        for op in ops {
            let operands = op.operands.as_slice();
            match op.operator.as_str() {
                "q" => self.stack.push(self.gs.clone()),
                "Q" => {
                    if let Some(saved) = self.stack.pop() {
                        self.gs = saved;
                    }
                }
                "cm" => {
                    if let Some(m) = operand_numbers::<6>(operands) {
                        self.gs.ctm = multiply(&m, &self.gs.ctm);
                    }
                }
                "g" => {
                    if let Some([gray]) = operand_numbers::<1>(operands) {
                        self.gs.fill = [gray; 3];
                    }
                }
                "rg" => {
                    if let Some(rgb) = operand_numbers::<3>(operands) {
                        self.gs.fill = rgb;
                    }
                }
                "k" => {
                    if let Some([c, m, y, k]) = operand_numbers::<4>(operands) {
                        self.gs.fill = [
                            1.0 - (c + k).min(1.0),
                            1.0 - (m + k).min(1.0),
                            1.0 - (y + k).min(1.0),
                        ];
                    }
                }
                "sc" | "scn" => match operands
                    .iter()
                    .filter(|o| o.as_float().is_ok() || o.as_i64().is_ok())
                    .count()
                {
                    1 => {
                        if let Some([gray]) = operand_numbers::<1>(operands) {
                            self.gs.fill = [gray; 3];
                        }
                    }
                    3 => {
                        if let Some(rgb) = operand_numbers::<3>(operands) {
                            self.gs.fill = rgb;
                        }
                    }
                    _ => {}
                },
                "BT" => {
                    self.tm = IDENTITY;
                    self.tlm = IDENTITY;
                }
                "Tf" => {
                    if let (Some(lopdf::Object::Name(name)), Some(size)) =
                        (operands.first(), operand_number(operands, 1))
                    {
                        self.gs.font_resource = Some(String::from_utf8_lossy(name).into_owned());
                        self.gs.font_size = size;
                        self.gs.font = resource_entry(self.pdf, resources, b"Font", name)
                            .and_then(|value| resolve(self.pdf, value))
                            .and_then(|object| object.as_dict().ok())
                            .map(|dict| self.font_slot(dict));
                    }
                }
                "Tc" => self.gs.char_spacing = operand_number(operands, 0).unwrap_or(0.0),
                "Tw" => self.gs.word_spacing = operand_number(operands, 0).unwrap_or(0.0),
                "Tz" => {
                    self.gs.horizontal_scale = operand_number(operands, 0).unwrap_or(100.0) / 100.0
                }
                "TL" => self.gs.leading = operand_number(operands, 0).unwrap_or(0.0),
                "Ts" => self.gs.rise = operand_number(operands, 0).unwrap_or(0.0),
                "Td" => {
                    if let Some([tx, ty]) = operand_numbers::<2>(operands) {
                        self.next_line(tx, ty);
                    }
                }
                "TD" => {
                    if let Some([tx, ty]) = operand_numbers::<2>(operands) {
                        self.gs.leading = -ty;
                        self.next_line(tx, ty);
                    }
                }
                "Tm" => {
                    if let Some(m) = operand_numbers::<6>(operands) {
                        self.tm = m;
                        self.tlm = m;
                    }
                }
                "T*" => self.next_line(0.0, -self.gs.leading),
                "Tj" => {
                    if let Some(lopdf::Object::String(bytes, _)) = operands.first() {
                        self.show(source, op, &[ShowItem::Bytes(bytes)]);
                    }
                }
                "'" => {
                    self.next_line(0.0, -self.gs.leading);
                    if let Some(lopdf::Object::String(bytes, _)) = operands.last() {
                        self.show(source, op, &[ShowItem::Bytes(bytes)]);
                    }
                }
                "\"" => {
                    if operands.len() >= 3 {
                        self.gs.word_spacing = operand_number(operands, 0).unwrap_or(0.0);
                        self.gs.char_spacing = operand_number(operands, 1).unwrap_or(0.0);
                    }
                    self.next_line(0.0, -self.gs.leading);
                    if let Some(lopdf::Object::String(bytes, _)) = operands.last() {
                        self.show(source, op, &[ShowItem::Bytes(bytes)]);
                    }
                }
                "TJ" => {
                    if let Some(lopdf::Object::Array(items)) = operands.first() {
                        let items: Vec<ShowItem> = items
                            .iter()
                            .filter_map(|item| match item {
                                lopdf::Object::String(bytes, _) => Some(ShowItem::Bytes(bytes)),
                                other => other
                                    .as_float()
                                    .ok()
                                    .or_else(|| other.as_i64().ok().map(|v| v as f32))
                                    .map(ShowItem::Adjust),
                            })
                            .collect();
                        self.show(source, op, &items);
                    }
                }
                "Do" => {
                    if depth < MAX_FORM_DEPTH
                        && let Some(lopdf::Object::Name(name)) = operands.first()
                    {
                        self.do_form(resources, name, depth);
                    }
                }
                _ => {}
            }
        }
    }

    fn font_slot(&mut self, dict: &'a lopdf::Dictionary) -> usize {
        if let Some(index) = self
            .fonts
            .iter()
            .position(|known| std::ptr::eq(*known, dict))
        {
            return index;
        }
        self.fonts.push(dict);
        self.decoders.push(FontDecoder::new(self.pdf, dict));
        self.fonts.len() - 1
    }

    fn next_line(&mut self, tx: f32, ty: f32) {
        self.tlm = multiply(&[1.0, 0.0, 0.0, 1.0, tx, ty], &self.tlm);
        self.tm = self.tlm;
    }

    fn show(&mut self, source: ShowSource, op: &ContentOp, items: &[ShowItem<'_>]) {
        let offset = op.offset;
        let tm_start = self.tm;
        let mut codes = Vec::new();
        let Some(font_id) = self.gs.font else {
            return;
        };
        let font_size = self.gs.font_size;
        let th = self.gs.horizontal_scale;
        let start_matrix = multiply(&self.tm, &self.gs.ctm);
        let start = apply(&start_matrix, 0.0, 0.0);
        let size = font_size * (start_matrix[2].powi(2) + start_matrix[3].powi(2)).sqrt();
        let mut text = String::new();
        for item in items {
            match item {
                ShowItem::Bytes(bytes) => {
                    codes.extend_from_slice(bytes);
                    let decoder = &self.decoders[font_id];
                    text.push_str(&decoder.decode(bytes));
                    let mut advance = 0.0;
                    for (code, is_space) in decoder.codes(bytes) {
                        let mut w = decoder.advance(code) * font_size + self.gs.char_spacing;
                        if is_space {
                            w += self.gs.word_spacing;
                        }
                        advance += w * th;
                    }
                    self.tm = multiply(&[1.0, 0.0, 0.0, 1.0, advance, 0.0], &self.tm);
                }
                ShowItem::Adjust(adjust) => {
                    let advance = -adjust / 1000.0 * font_size * th;
                    // A large negative adjustment is a visual word gap.
                    if *adjust < -200.0 && !text.ends_with(char::is_whitespace) && !text.is_empty()
                    {
                        text.push(' ');
                    }
                    self.tm = multiply(&[1.0, 0.0, 0.0, 1.0, advance, 0.0], &self.tm);
                }
            }
        }
        let end = apply(&multiply(&self.tm, &self.gs.ctm), 0.0, 0.0);
        self.records.push(ShowRecord {
            source,
            offset,
            font_resource: self.gs.font_resource.clone().unwrap_or_default(),
            font_id,
            text,
            start,
            end,
            size,
            color: self.gs.fill,
            codes,
            font_size,
            tm_start,
            ctm: self.gs.ctm,
            char_spacing: self.gs.char_spacing,
            word_spacing: self.gs.word_spacing,
            horizontal_scale: th,
            rise: self.gs.rise,
            op_range: op.start..op.offset + op.operator.len(),
        });
    }

    fn do_form(&mut self, resources: Option<&'a lopdf::Dictionary>, name: &[u8], depth: usize) {
        let pdf = self.pdf;
        let Some(stream) = resource_entry(pdf, resources, b"XObject", name)
            .and_then(|value| resolve(pdf, value))
            .and_then(|object| object.as_stream().ok())
        else {
            return;
        };
        if stream.dict.get(b"Subtype").and_then(|o| o.as_name()).ok() != Some(b"Form".as_slice()) {
            return;
        }
        let Some(data) = stream
            .decompressed_content()
            .ok()
            .or_else(|| Some(stream.content.clone()))
        else {
            return;
        };
        let form_resources = stream
            .dict
            .get(b"Resources")
            .ok()
            .and_then(|value| resolve(pdf, value))
            .and_then(|object| object.as_dict().ok())
            .or(resources);
        let matrix = stream
            .dict
            .get(b"Matrix")
            .ok()
            .and_then(|value| resolve(pdf, value))
            .and_then(|object| object.as_array().ok())
            .and_then(|array| {
                let values: Vec<f32> = array.iter().map(number).collect();
                (values.len() == 6).then(|| {
                    [
                        values[0], values[1], values[2], values[3], values[4], values[5],
                    ]
                })
            })
            .unwrap_or(IDENTITY);
        let ops = lex_content(&data);
        let source = ShowSource::Form(self.form_invocations);
        self.form_invocations += 1;
        // Do behaves like q, cm Matrix, run, Q; text state is saved too.
        let saved_gs = self.gs.clone();
        let saved_stack = self.stack.len();
        let (saved_tm, saved_tlm) = (self.tm, self.tlm);
        self.gs.ctm = multiply(&matrix, &self.gs.ctm);
        self.run(&ops, source, form_resources, depth + 1);
        self.stack.truncate(saved_stack);
        self.gs = saved_gs;
        self.tm = saved_tm;
        self.tlm = saved_tlm;
    }
}

enum ShowItem<'b> {
    Bytes(&'b [u8]),
    Adjust(f32),
}

// ------------------------------------------------------------- lexer

/// Lex a content stream into operations, keeping each operator's byte offset.
pub(super) fn lex_content(data: &[u8]) -> Vec<ContentOp> {
    let mut ops = Vec::new();
    let mut operand_start = None::<usize>;
    let mut operands = Vec::new();
    let mut index = 0;
    while index < data.len() {
        skip_space_and_comments(data, &mut index);
        if index >= data.len() {
            break;
        }
        let token_start = index;
        if operands.is_empty() {
            operand_start = None;
        }
        let byte = data[index];
        if is_regular(byte) && !is_number_start(data, index) {
            let start = index;
            while index < data.len() && is_regular(data[index]) {
                index += 1;
            }
            let word = String::from_utf8_lossy(&data[start..index]).into_owned();
            match word.as_str() {
                "true" => {
                    operand_start.get_or_insert(token_start);
                    operands.push(lopdf::Object::Boolean(true))
                }
                "false" => operands.push(lopdf::Object::Boolean(false)),
                "null" => operands.push(lopdf::Object::Null),
                "BI" => {
                    // Inline image: skip to EI surrounded by whitespace.
                    skip_inline_image(data, &mut index);
                    operands.clear();
                }
                _ => {
                    ops.push(ContentOp {
                        start: operand_start.take().unwrap_or(start),
                        offset: start,
                        operator: word,
                        operands: std::mem::take(&mut operands),
                    });
                }
            }
            continue;
        }
        match parse_object(data, &mut index, 0) {
            Some(object) => {
                operand_start.get_or_insert(token_start);
                operands.push(object)
            }
            None => index += 1,
        }
    }
    ops
}

fn is_regular(byte: u8) -> bool {
    !is_pdf_delimiter(byte) && byte != 0
}

fn is_number_start(data: &[u8], index: usize) -> bool {
    match data[index] {
        b'0'..=b'9' => true,
        b'+' | b'-' | b'.' => data
            .get(index + 1)
            .is_some_and(|next| next.is_ascii_digit() || *next == b'.'),
        _ => false,
    }
}

fn skip_space_and_comments(data: &[u8], index: &mut usize) {
    while *index < data.len() {
        match data[*index] {
            byte if byte.is_ascii_whitespace() || byte == 0 => *index += 1,
            b'%' => {
                while *index < data.len() && data[*index] != b'\n' && data[*index] != b'\r' {
                    *index += 1;
                }
            }
            _ => break,
        }
    }
}

fn skip_inline_image(data: &[u8], index: &mut usize) {
    // Find "ID", then the image data ends at whitespace + "EI" + delimiter.
    while *index + 1 < data.len() && !(&data[*index..*index + 2] == b"ID") {
        *index += 1;
    }
    *index += 2;
    while *index + 2 < data.len() {
        if data[*index].is_ascii_whitespace()
            && &data[*index + 1..*index + 3] == b"EI"
            && data.get(*index + 3).is_none_or(|b| is_pdf_delimiter(*b))
        {
            *index += 3;
            return;
        }
        *index += 1;
    }
    *index = data.len();
}

fn parse_object(data: &[u8], index: &mut usize, depth: usize) -> Option<lopdf::Object> {
    use lopdf::{Object, StringFormat};
    if depth > 64 {
        return None;
    }
    skip_space_and_comments(data, index);
    let byte = *data.get(*index)?;
    match byte {
        b'/' => {
            *index += 1;
            let start = *index;
            while *index < data.len() && is_regular(data[*index]) {
                *index += 1;
            }
            Some(Object::Name(unescape_name(&data[start..*index])))
        }
        b'(' => {
            *index += 1;
            Some(Object::String(
                parse_literal(data, index),
                StringFormat::Literal,
            ))
        }
        b'<' if data.get(*index + 1) == Some(&b'<') => {
            *index += 2;
            let mut dict = lopdf::Dictionary::new();
            loop {
                skip_space_and_comments(data, index);
                if *index >= data.len() {
                    break;
                }
                if data[*index..].starts_with(b">>") {
                    *index += 2;
                    break;
                }
                let Some(Object::Name(key)) = parse_object(data, index, depth + 1) else {
                    *index += 1;
                    continue;
                };
                let value = parse_object(data, index, depth + 1).unwrap_or(Object::Null);
                dict.set(key, value);
            }
            Some(Object::Dictionary(dict))
        }
        b'<' => {
            *index += 1;
            let mut digits = Vec::new();
            while *index < data.len() && data[*index] != b'>' {
                if data[*index].is_ascii_hexdigit() {
                    digits.push(data[*index]);
                }
                *index += 1;
            }
            *index += 1;
            if digits.len() % 2 == 1 {
                digits.push(b'0');
            }
            let bytes = digits
                .chunks(2)
                .map(|pair| {
                    u8::from_str_radix(std::str::from_utf8(pair).unwrap_or("00"), 16).unwrap_or(0)
                })
                .collect();
            Some(Object::String(bytes, StringFormat::Hexadecimal))
        }
        b'[' => {
            *index += 1;
            let mut items = Vec::new();
            loop {
                skip_space_and_comments(data, index);
                if *index >= data.len() {
                    break;
                }
                if data[*index] == b']' {
                    *index += 1;
                    break;
                }
                match parse_object(data, index, depth + 1) {
                    Some(object) => items.push(object),
                    None => *index += 1,
                }
            }
            Some(Object::Array(items))
        }
        _ if is_number_start(data, *index) => {
            let start = *index;
            *index += 1;
            while *index < data.len() && (data[*index].is_ascii_digit() || data[*index] == b'.') {
                *index += 1;
            }
            let text = std::str::from_utf8(&data[start..*index]).ok()?;
            if text.contains('.') {
                text.parse::<f64>().ok().map(Object::Real)
            } else {
                text.parse::<i64>().ok().map(Object::Integer)
            }
        }
        b'{' | b'}' | b']' | b'>' | b')' => {
            *index += 1;
            None
        }
        _ => {
            // A keyword inside an array/dict (e.g. true/false/null).
            let start = *index;
            while *index < data.len() && is_regular(data[*index]) {
                *index += 1;
            }
            match &data[start..*index] {
                b"true" => Some(Object::Boolean(true)),
                b"false" => Some(Object::Boolean(false)),
                b"null" => Some(Object::Null),
                _ => None,
            }
        }
    }
}

fn unescape_name(raw: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(raw.len());
    let mut index = 0;
    while index < raw.len() {
        if raw[index] == b'#'
            && index + 3 <= raw.len()
            && let Ok(value) = u8::from_str_radix(
                std::str::from_utf8(&raw[index + 1..index + 3]).unwrap_or(""),
                16,
            )
        {
            out.push(value);
            index += 3;
        } else {
            out.push(raw[index]);
            index += 1;
        }
    }
    out
}

fn parse_literal(data: &[u8], index: &mut usize) -> Vec<u8> {
    let mut out = Vec::new();
    let mut depth = 1usize;
    while *index < data.len() {
        let byte = data[*index];
        *index += 1;
        match byte {
            b'\\' => {
                let Some(&next) = data.get(*index) else { break };
                *index += 1;
                match next {
                    b'n' => out.push(b'\n'),
                    b'r' => out.push(b'\r'),
                    b't' => out.push(b'\t'),
                    b'b' => out.push(8),
                    b'f' => out.push(12),
                    b'\r' => {
                        if data.get(*index) == Some(&b'\n') {
                            *index += 1;
                        }
                    }
                    b'\n' => {}
                    b'0'..=b'7' => {
                        let mut value = u32::from(next - b'0');
                        for _ in 0..2 {
                            match data.get(*index) {
                                Some(digit @ b'0'..=b'7') => {
                                    value = value * 8 + u32::from(digit - b'0');
                                    *index += 1;
                                }
                                _ => break,
                            }
                        }
                        out.push(value as u8);
                    }
                    other => out.push(other),
                }
            }
            b'(' => {
                depth += 1;
                out.push(byte);
            }
            b')' => {
                depth -= 1;
                if depth == 0 {
                    break;
                }
                out.push(byte);
            }
            _ => out.push(byte),
        }
    }
    out
}

// ------------------------------------------------------------- span refinement

/// Map a user-space point to displayed top-left coordinates for a page rotation.
fn displayed_point(x: f32, y: f32, width: f32, height: f32, rotation: i32) -> (f32, f32) {
    match rotation.rem_euclid(360) {
        90 => (y, x),
        180 => (width - x, y),
        270 => (height - y, width - x),
        _ => (x, height - y),
    }
}

fn same_line(previous: &ShowRecord, next: &ShowRecord) -> bool {
    let size = previous.size.max(next.size).max(1.0);
    let (dx, dy) = (
        previous.end.0 - previous.start.0,
        previous.end.1 - previous.start.1,
    );
    let horizontal = dx.abs() >= dy.abs();
    let (across, along_gap) = if horizontal {
        (
            (next.start.1 - previous.end.1).abs(),
            (next.start.0 - previous.end.0) * if dx < 0.0 { -1.0 } else { 1.0 },
        )
    } else {
        (
            (next.start.0 - previous.end.0).abs(),
            (next.start.1 - previous.end.1) * if dy < 0.0 { -1.0 } else { 1.0 },
        )
    };
    previous.source == next.source
        && previous.font_resource == next.font_resource
        && (previous.size - next.size).abs() < 0.1
        && previous.color == next.color
        && across <= (size * 0.22).max(1.5)
        && along_gap >= -1.0
        && along_gap <= (size * 0.9).max(3.0)
}

/// Group consecutive records (in stream order) that continue one line.
pub(super) fn group_records(records: &[ShowRecord]) -> Vec<std::ops::Range<usize>> {
    let mut groups: Vec<std::ops::Range<usize>> = Vec::new();
    for index in 0..records.len() {
        match groups.last_mut() {
            Some(group) if same_line(&records[group.end - 1], &records[index]) => {
                group.end = index + 1
            }
            _ => groups.push(index..index + 1),
        }
    }
    groups
}

pub(super) fn group_text(records: &[ShowRecord]) -> String {
    let mut text = String::new();
    for (index, record) in records.iter().enumerate() {
        if index > 0 {
            let previous = &records[index - 1];
            let gap = ((record.start.0 - previous.end.0).powi(2)
                + (record.start.1 - previous.end.1).powi(2))
            .sqrt();
            if gap > record.size * 0.15
                && !text.ends_with(char::is_whitespace)
                && !record.text.starts_with(char::is_whitespace)
            {
                text.push(' ');
            }
        }
        text.push_str(&record.text);
    }
    text
}

/// Correct and complete harumi-derived spans with the interpreter's view:
/// true baselines, encoding-correct text, and spans for Form XObject text.
pub(super) fn refine_spans(
    pdf: &lopdf::Document,
    page_id: lopdf::ObjectId,
    page: usize,
    page_width: f32,
    page_height: f32,
    rotation: i32,
    spans: &mut Vec<TextSpan>,
) {
    let parsed = interpret_page(pdf, page_id);
    let records = &parsed.records;
    let groups = group_records(records);

    // Page-level spans: fix baseline and per-character decoding.
    for span in spans.iter_mut() {
        let Some(group) = groups.iter().find(|group| {
            let first = &records[group.start];
            first.source == ShowSource::Page(span.id.stream_index)
                && first.offset == span.id.first_op_index
        }) else {
            continue;
        };
        let first = &records[group.start];
        if rotation == 0 {
            span.baseline =
                displayed_point(first.start.0, first.start.1, page_width, page_height, 0).1;
        }
        let ours = group_text(&records[group.clone()]);
        substitute_chars(&mut span.text, &ours);
    }

    // Form XObject spans, which the harumi pass skips.
    for group in groups {
        let first = &records[group.start];
        let ShowSource::Form(invocation) = first.source else {
            continue;
        };
        let members = &records[group.clone()];
        let text = group_text(members).trim().to_owned();
        if text.is_empty() {
            continue;
        }
        let font = parsed.fonts[first.font_id];
        let (base_font, family, kind, embedded, subset) = font_identity(pdf, font);
        let (bold, italic) = font_style(pdf, font);
        let last = &members[members.len() - 1];
        let size = first.size.max(0.1);
        let (x0, y0) = (first.start.0.min(last.end.0), first.start.1.min(last.end.1));
        let (x1, y1) = (first.start.0.max(last.end.0), first.start.1.max(last.end.1));
        // Ascent/descent approximations: 0.8 em above, 0.2 em below the baseline.
        let corners = [(x0, y0 - size * 0.2), (x1, y1 + size * 0.8)];
        let (ax, ay) = displayed_point(
            corners[0].0,
            corners[0].1,
            page_width,
            page_height,
            rotation,
        );
        let (bx, by) = displayed_point(
            corners[1].0,
            corners[1].1,
            page_width,
            page_height,
            rotation,
        );
        let rect = PdfRect::new(
            ax.min(bx),
            ay.min(by),
            (ax - bx).abs().max(1.0),
            (ay - by).abs().max(1.0),
        );
        let baseline = if rotation == 0 {
            page_height - first.start.1
        } else {
            rect.y + rect.h
        };
        spans.push(TextSpan {
            id: SpanId {
                page,
                stream_index: FORM_STREAM_BASE + invocation,
                first_op_index: first.offset,
            },
            page,
            text,
            rect,
            baseline,
            font: SpanFont {
                resource: first.font_resource.clone(),
                base_font,
                monospace: is_monospace(&family),
                serif: is_serif(&family),
                family,
                bold,
                italic,
                kind,
                embedded,
                subset,
            },
            size,
            color: Color {
                r: channel(first.color[0]),
                g: channel(first.color[1]),
                b: channel(first.color[2]),
                a: 255,
            },
        });
    }
}

/// Replace `text`'s non-whitespace characters with `ours`' when both carry the
/// same characters count; keeps the harumi spacing, fixes per-code decoding.
fn substitute_chars(text: &mut String, ours: &str) {
    let ours: Vec<char> = ours.chars().filter(|c| !c.is_whitespace()).collect();
    let count = text.chars().filter(|c| !c.is_whitespace()).count();
    if ours.len() != count || ours.contains(&'\u{FFFD}') {
        return;
    }
    let mut replacement = ours.into_iter();
    *text = text
        .chars()
        .map(|c| {
            if c.is_whitespace() {
                c
            } else {
                replacement.next().unwrap_or(c)
            }
        })
        .collect();
}

/// Spans the engine can read but must not rewrite.
/// Why a span cannot be edited, in words a reader can be shown; `None` when
/// it can. Cheap: decided from the span alone, without trying the edit.
pub(super) fn read_only_reason(span: &TextSpan) -> Option<String> {
    if span.font.kind == FontKind::Type3 {
        return Some(
            "Read-only: this text uses a Type3 font, whose letters are drawn as pictures.".into(),
        );
    }
    if span.id.stream_index >= FORM_STREAM_BASE {
        return Some("Read-only: this text is inside a reusable form object (Form XObject), so editing it here could change other places too.".into());
    }
    if span.text.trim().is_empty() {
        return Some("Read-only: this line has no visible text.".into());
    }
    None
}

pub(super) fn ensure_editable(span: &TextSpan) -> Result<()> {
    match read_only_reason(span) {
        Some(reason) => Err(FolioError::Unsupported(reason)),
        None => Ok(()),
    }
}
