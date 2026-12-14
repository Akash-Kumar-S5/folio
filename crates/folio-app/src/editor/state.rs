use folio_core::{Annotation, Color, PdfRect};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Tool {
    Select,
    EditText,
    AddText,
    Sign,
    Highlight,
    Draw,
    Rectangle,
    Ellipse,
    Line,
    Whiteout,
    Image,
    TextField,
    Checkbox,
}

impl Tool {
    pub const ALL: [Self; 13] = [
        Self::Select,
        Self::EditText,
        Self::AddText,
        Self::Sign,
        Self::Highlight,
        Self::Draw,
        Self::Rectangle,
        Self::Ellipse,
        Self::Line,
        Self::Whiteout,
        Self::Image,
        Self::TextField,
        Self::Checkbox,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Select => "Select",
            Self::EditText => "Edit text",
            Self::AddText => "Add text",
            Self::Sign => "Sign",
            Self::Highlight => "Highlight",
            Self::Draw => "Draw",
            Self::Rectangle => "Rectangle",
            Self::Ellipse => "Ellipse",
            Self::Line => "Line",
            Self::Whiteout => "Whiteout",
            Self::Image => "Image",
            Self::TextField => "Text field",
            Self::Checkbox => "Checkbox",
        }
    }
}

pub(super) fn rect_between(a: (f32, f32), b: (f32, f32)) -> PdfRect {
    PdfRect::new(
        a.0.min(b.0),
        a.1.min(b.1),
        (a.0 - b.0).abs(),
        (a.1 - b.1).abs(),
    )
}

pub(super) fn bounds(annotation: &Annotation) -> PdfRect {
    match annotation {
        Annotation::Text { rect, .. }
        | Annotation::Whiteout { rect, .. }
        | Annotation::Highlight { rect, .. }
        | Annotation::Rect { rect, .. }
        | Annotation::Ellipse { rect, .. }
        | Annotation::Image { rect, .. }
        | Annotation::FormField { rect, .. } => *rect,
        Annotation::Line { from, to, .. } => {
            let mut r = rect_between(*from, *to);
            r.w = r.w.max(4.0);
            r.h = r.h.max(4.0);
            r
        }
        Annotation::Ink { strokes, .. } => {
            let mut points = strokes.iter().flatten();
            let Some(&(x, y)) = points.next() else {
                return PdfRect::default();
            };
            let (mut x1, mut y1, mut x2, mut y2) = (x, y, x, y);
            for &(x, y) in points {
                x1 = x1.min(x);
                y1 = y1.min(y);
                x2 = x2.max(x);
                y2 = y2.max(y);
            }
            PdfRect::new(x1, y1, (x2 - x1).max(4.0), (y2 - y1).max(4.0))
        }
    }
}

pub(super) fn set_bounds(annotation: &mut Annotation, new: PdfRect) {
    let old = bounds(annotation);
    let transform = |p: &mut (f32, f32)| {
        p.0 = new.x + (p.0 - old.x) * new.w / old.w.max(0.001);
        p.1 = new.y + (p.1 - old.y) * new.h / old.h.max(0.001);
    };
    match annotation {
        Annotation::Text { rect, .. }
        | Annotation::Whiteout { rect, .. }
        | Annotation::Highlight { rect, .. }
        | Annotation::Rect { rect, .. }
        | Annotation::Ellipse { rect, .. }
        | Annotation::Image { rect, .. }
        | Annotation::FormField { rect, .. } => *rect = new,
        Annotation::Line { from, to, .. } => {
            transform(from);
            transform(to);
        }
        Annotation::Ink { strokes, .. } => {
            for point in strokes.iter_mut().flatten() {
                transform(point);
            }
        }
    }
}

pub(super) fn set_page(annotation: &mut Annotation, new_page: usize) {
    match annotation {
        Annotation::Text { page, .. }
        | Annotation::Whiteout { page, .. }
        | Annotation::Highlight { page, .. }
        | Annotation::Rect { page, .. }
        | Annotation::Ellipse { page, .. }
        | Annotation::Line { page, .. }
        | Annotation::Ink { page, .. }
        | Annotation::Image { page, .. }
        | Annotation::FormField { page, .. } => *page = new_page,
    }
}

pub(super) fn rotate_clockwise(annotation: &mut Annotation, page_height: f32) {
    let rotate = |point: &mut (f32, f32)| *point = (page_height - point.1, point.0);
    match annotation {
        Annotation::Text { rect, .. }
        | Annotation::Whiteout { rect, .. }
        | Annotation::Highlight { rect, .. }
        | Annotation::Rect { rect, .. }
        | Annotation::Ellipse { rect, .. }
        | Annotation::Image { rect, .. }
        | Annotation::FormField { rect, .. } => {
            *rect = PdfRect::new(page_height - rect.y - rect.h, rect.x, rect.h, rect.w);
        }
        Annotation::Line { from, to, .. } => {
            rotate(from);
            rotate(to);
        }
        Annotation::Ink { strokes, .. } => {
            for point in strokes.iter_mut().flatten() {
                rotate(point);
            }
        }
    }
}

pub(super) fn set_color(annotation: &mut Annotation, value: Color) {
    match annotation {
        Annotation::Text { color, .. }
        | Annotation::Highlight { color, .. }
        | Annotation::Line { color, .. }
        | Annotation::Ink { color, .. } => *color = value,
        Annotation::Rect { stroke, .. } | Annotation::Ellipse { stroke, .. } => *stroke = value,
        Annotation::Whiteout { .. } | Annotation::Image { .. } | Annotation::FormField { .. } => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ink_move_and_resize_uses_page_coordinates() {
        let mut a = Annotation::Ink {
            page: 0,
            strokes: vec![vec![(10., 20.), (30., 40.)]],
            color: Color::BLACK,
            width: 1.,
        };
        set_bounds(&mut a, PdfRect::new(50., 60., 40., 10.));
        assert_eq!(bounds(&a), PdfRect::new(50., 60., 40., 10.));
    }
    #[test]
    fn rectangle_normalizes_drag_direction() {
        assert_eq!(
            rect_between((20., 25.), (10., 5.)),
            PdfRect::new(10., 5., 10., 20.)
        );
    }

    #[test]
    fn rotation_preserves_ink_points() {
        let mut a = Annotation::Ink {
            page: 0,
            strokes: vec![vec![(10., 20.), (30., 40.)]],
            color: Color::BLACK,
            width: 1.,
        };
        rotate_clockwise(&mut a, 100.);
        assert_eq!(bounds(&a), PdfRect::new(60., 10., 20., 20.));
    }
}
