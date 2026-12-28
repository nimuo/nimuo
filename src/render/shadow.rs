use skia_safe::{BlurStyle, Canvas, ClipOp, MaskFilter, Paint, RRect, Rect};

use crate::{PaintStyle, Shadow};

use super::geometry::rounded;

pub(super) fn draw_outer(canvas: &Canvas, outer: RRect, bounds: Rect, style: &PaintStyle) {
    for shadow in style.shadows.iter().rev() {
        let area = bounds
            .with_outset((shadow.spread, shadow.spread))
            .with_offset((shadow.x, shadow.y));
        if !area.is_empty() {
            let saved = canvas.save();
            canvas.clip_rrect(outer, ClipOp::Difference, true);
            canvas.draw_rrect(
                rounded(area, style.radius.map(|r| r + shadow.spread)),
                &shadow_paint(shadow),
            );
            canvas.restore_to_count(saved);
        }
    }
}

pub(super) fn draw_inner(canvas: &Canvas, inner: RRect, shadow: &Shadow) {
    let hole = inner
        .with_inset((shadow.spread, shadow.spread))
        .with_offset((shadow.x, shadow.y));
    let saved = canvas.save();
    canvas.clip_rrect(inner, None, true);
    if hole.is_empty() {
        canvas.draw_color(shadow.color.to_skia(), None);
    } else {
        let margin = shadow.blur.max(0.0) * 2.0 + 1.0;
        let area = Rect::join2(inner.rect(), hole.rect()).with_outset((margin, margin));
        canvas.draw_drrect(RRect::new_rect(area), hole, &shadow_paint(shadow));
    }
    canvas.restore_to_count(saved);
}

fn shadow_paint(shadow: &Shadow) -> Paint {
    let mut paint = Paint::default();
    paint.set_anti_alias(true).set_color(shadow.color.to_skia());
    if shadow.blur > 0.0 {
        paint.set_mask_filter(MaskFilter::blur(BlurStyle::Normal, shadow.blur * 0.5, true));
    }
    paint
}
