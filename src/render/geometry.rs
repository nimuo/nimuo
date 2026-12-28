use skia_safe::{RRect, Rect, Vector};
use taffy::Rect as Edges;

pub(super) fn rounded(bounds: Rect, radius: [f32; 4]) -> RRect {
    RRect::new_rect_radii(bounds, &radius.map(|r| Vector::new(r.max(0.0), r.max(0.0))))
}

fn inset(outer: RRect, bounds: Rect, edges: Edges<f32>) -> RRect {
    if bounds.is_empty() {
        return RRect::default();
    }
    let Edges {
        left,
        right,
        top,
        bottom,
    } = edges;
    let mut radii = *outer.radii_ref();
    for (r, (x, y)) in
        radii
            .iter_mut()
            .zip([(left, top), (right, top), (right, bottom), (left, bottom)])
    {
        r.x = (r.x - x).max(0.0);
        r.y = (r.y - y).max(0.0);
    }
    RRect::new_rect_radii(bounds, &radii)
}

pub(super) fn content_clip(
    bounds: Rect,
    radius: [f32; 4],
    border: Edges<f32>,
    padding: Edges<f32>,
) -> RRect {
    let edges = Edges {
        left: border.left + padding.left,
        right: border.right + padding.right,
        top: border.top + padding.top,
        bottom: border.bottom + padding.bottom,
    };
    let outer = Rect::new(
        bounds.left - edges.left,
        bounds.top - edges.top,
        bounds.right + edges.right,
        bounds.bottom + edges.bottom,
    );
    inset(rounded(outer, radius), bounds, edges)
}

pub(super) fn inner_rect(outer: RRect, bounds: Rect, border: Edges<f32>) -> RRect {
    inset(
        outer,
        Rect::new(
            bounds.left + border.left,
            bounds.top + border.top,
            bounds.right - border.right,
            bounds.bottom - border.bottom,
        ),
        border,
    )
}
