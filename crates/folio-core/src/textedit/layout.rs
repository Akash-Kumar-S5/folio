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
