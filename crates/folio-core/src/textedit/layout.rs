use super::*;

#[derive(Clone)]
pub(super) struct SpanGroup {
    pub(super) first: TextFragment,
    pub(super) last: TextFragment,
    pub(super) text: String,
    pub(super) x_min: f32,
    pub(super) x_max: f32,
    pub(super) y_min: f32,
    pub(super) y_max: f32,
}

pub(super) fn channel(value: f32) -> u8 {
    (value.clamp(0.0, 1.0) * 255.0).round() as u8
}

pub(super) fn is_vertical_text(fragment: &TextFragment) -> bool {
    (fragment.rotation_degrees.abs() % 180.0 - 90.0).abs() < 1.0
}

pub(super) fn text_advance_start(fragment: &TextFragment) -> f32 {
    if is_vertical_text(fragment) && fragment.rotation_degrees.rem_euclid(360.0) < 180.0 {
        -fragment.y
    } else if is_vertical_text(fragment) {
        fragment.y
    } else {
        fragment.x
    }
}

pub(super) fn fragment_bounds(fragment: &TextFragment) -> (f32, f32, f32, f32) {
    let width = fragment.width.max(0.0);
    let height = fragment.height.max(0.0);
    if is_vertical_text(fragment) {
        if fragment.rotation_degrees.rem_euclid(360.0) < 180.0 {
            (
                fragment.x,
                fragment.x + height,
                fragment.y - width,
                fragment.y,
            )
        } else {
            (
                fragment.x - height,
                fragment.x,
                fragment.y,
                fragment.y + width,
            )
        }
    } else {
        (
            fragment.x,
            fragment.x + width,
            fragment.y,
            fragment.y + height,
        )
    }
}

pub(super) fn displayed_bounds(
    group: &SpanGroup,
    page_width: f32,
    page_height: f32,
    rotation: i32,
    fragment: &TextFragment,
) -> (f32, f32, f32, f32, f32) {
    let x0 = group.x_min;
    let y0 = group.y_min;
    let x1 = group.x_max;
    let y1 = group.y_max;
    match rotation.rem_euclid(360) {
        90 => (y0, x0, y1 - y0, x1 - x0, x0),
        180 => (page_width - x1, y0, x1 - x0, y1 - y0, y0),
        270 => (
            page_height - y1,
            page_width - x1,
            y1 - y0,
            x1 - x0,
            page_width - x1,
        ),
        _ => (
            x0,
            page_height - y1,
            x1 - x0,
            y1 - y0,
            page_height - fragment.y,
        ),
    }
}

/// Horizontal alignment of one line, used to keep its anchor when the
/// replacement text is wider or narrower than the original.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum LineAlign {
    Left,
    Center,
    Right,
}

/// Infer a line's alignment: first from neighbouring lines that share its
/// left edge, centre or right edge, then from its position on the page.
pub(super) fn detect_alignment(span: &TextSpan, spans: &[TextSpan], page_width: f32) -> LineAlign {
    let tolerance = (span.size * 0.15).max(1.5);
    let reach = span.size.max(1.0) * 4.0;
    let left = span.rect.x;
    let right = span.rect.x + span.rect.w;
    let center = span.rect.x + span.rect.w / 2.0;
    let (mut lefts, mut centers, mut rights) = (0, 0, 0);
    for other in spans {
        if other.id == span.id
            || other.text.trim().is_empty()
            || (other.baseline - span.baseline).abs() > reach
            || (other.baseline - span.baseline).abs() < span.size * 0.5
        {
            continue;
        }
        let other_left = other.rect.x;
        let other_right = other.rect.x + other.rect.w;
        if (other_left - left).abs() <= tolerance {
            lefts += 1;
        }
        if ((other_left + other_right) / 2.0 - center).abs() <= tolerance {
            centers += 1;
        }
        if (other_right - right).abs() <= tolerance {
            rights += 1;
        }
    }
    if lefts > 0 || centers > 0 || rights > 0 {
        return if lefts >= centers && lefts >= rights {
            LineAlign::Left
        } else if centers >= rights {
            LineAlign::Center
        } else {
            LineAlign::Right
        };
    }
    if page_width <= 0.0 {
        return LineAlign::Left;
    }
    let left_gap = left;
    let right_gap = page_width - right;
    if (center - page_width / 2.0).abs() <= (page_width * 0.01).max(2.0) && left_gap > span.size {
        LineAlign::Center
    } else if right_gap >= 0.0 && right_gap <= left_gap * 0.35 && left_gap > page_width * 0.4 {
        LineAlign::Right
    } else {
        LineAlign::Left
    }
}
