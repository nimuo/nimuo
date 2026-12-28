use skia_safe::{
    BlendMode, Blender, BlurStyle, Canvas, ClipOp, FilterMode, MaskFilter, Paint, PictureRecorder,
    RRect, Rect, Size, TileMode,
    canvas::{SaveLayerFlags, SaveLayerRec},
    image_filters,
};
use taffy::{Display, NodeId, TaffyTree, TraversePartialTree};

use crate::{
    ObjectFit, Result,
    layout::{Content, Media, NodeContext},
    style::PaintStyle,
};

pub(super) fn paint_node(
    tree: &mut TaffyTree<NodeContext>,
    id: NodeId,
    canvas: &Canvas,
) -> Result<()> {
    if tree.style(id)?.display == Display::None {
        return Ok(());
    }
    let layout = *tree.layout(id)?;
    let Some(NodeContext { paint, content }) = tree.get_node_context_mut(id) else {
        return Ok(());
    };
    if paint.opacity <= 0.0 {
        return Ok(());
    }
    let count = canvas.save();
    canvas.translate((layout.location.x, layout.location.y));
    if paint.opacity < 1.0 {
        save_opacity_layer(canvas, paint);
    }
    let bounds = Rect::from_wh(layout.size.width, layout.size.height);
    if !bounds.is_empty() {
        paint_box(canvas, bounds, paint, layout.border.left);
    }
    if paint.clip {
        canvas.clip_rrect(rounded(bounds, paint.radius), None, true);
    }
    let rect = Rect::from_wh(layout.content_box_width(), layout.content_box_height());
    if !rect.is_empty() && !matches!(content, Content::View) {
        let saved = canvas.save();
        canvas.translate((
            layout.border.left + layout.padding.left,
            layout.border.top + layout.padding.top,
        ));
        if matches!(content, Content::Media(..) | Content::Canvas(_)) {
            canvas.clip_rrect(rounded(rect, paint.radius - layout.border.left), None, true);
        }
        match content {
            Content::Text(paragraph) => {
                paragraph.layout(rect.width());
                paragraph.paint(canvas, (0.0, 0.0));
            }
            Content::Canvas(data) => {
                let mut recorder = PictureRecorder::new();
                (data.draw)(recorder.begin_recording(rect, false), rect);
                if let Some(picture) = recorder.finish_recording_as_picture(None) {
                    canvas.draw_picture(picture, None, None);
                }
            }
            Content::Media(media, fit) => paint_media(canvas, media, *fit, rect),
            Content::View => {}
        }
        canvas.restore_to_count(saved);
    }
    let result = (0..tree.child_count(id)).try_for_each(|index| {
        let child = tree.get_child_id(id, index);
        paint_node(tree, child, canvas)
    });
    canvas.restore_to_count(count);
    result
}

fn save_opacity_layer(canvas: &Canvas, style: &PaintStyle) {
    let opacity = style.opacity;
    if style.backdrop_blur > 0.0
        && let Some(blender) = Blender::arithmetic(0., opacity, 1. - opacity, 0., true)
    {
        let mut paint = Paint::default();
        paint.set_blender(blender);
        canvas.save_layer(
            &SaveLayerRec::default()
                .paint(&paint)
                .flags(SaveLayerFlags::INIT_WITH_PREVIOUS),
        );
    } else {
        canvas.save_layer_alpha_f(None, opacity);
    }
}

fn rounded(rect: Rect, radius: f32) -> RRect {
    let radius = radius.max(0.0);
    RRect::new_rect_xy(rect, radius, radius)
}

fn paint_box(canvas: &Canvas, bounds: Rect, style: &PaintStyle, border: f32) {
    let outer = rounded(bounds, style.radius);
    let sigma = style.backdrop_blur;
    if sigma > 0.0
        && let Some(filter) = image_filters::blur((sigma, sigma), TileMode::Clamp, None, None)
    {
        let count = canvas.save();
        canvas.clip_rrect(outer, None, true);
        let mut paint = Paint::default();
        paint.set_blend_mode(BlendMode::Src);
        canvas.save_layer(
            &SaveLayerRec::default()
                .paint(&paint)
                .backdrop(&filter)
                .backdrop_tile_mode(TileMode::Clamp),
        );
        canvas.restore_to_count(count);
    }
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    if let Some(shadow) = style.shadow {
        let area = bounds
            .with_outset((shadow.spread, shadow.spread))
            .with_offset((shadow.x, shadow.y));
        if !area.is_empty() {
            let saved = canvas.save();
            canvas.clip_rrect(outer, ClipOp::Difference, true);
            paint.set_color(shadow.color.to_skia());
            if shadow.blur > 0.0 {
                paint.set_mask_filter(MaskFilter::blur(BlurStyle::Normal, shadow.blur * 0.5, true));
            }
            canvas.draw_rrect(rounded(area, style.radius + shadow.spread), &paint);
            paint.set_mask_filter(None);
            canvas.restore_to_count(saved);
        }
    }
    if let Some(color) = style.background {
        canvas.draw_rrect(outer, paint.set_color(color.to_skia()));
    }
    if border > 0.0 {
        paint.set_color(style.border_color.to_skia());
        let inner = bounds.with_inset((border, border));
        if inner.is_empty() {
            canvas.draw_rrect(outer, &paint);
        } else {
            canvas.draw_drrect(outer, rounded(inner, style.radius - border), &paint);
        }
    }
}

fn paint_media(canvas: &Canvas, media: &mut Media, fit: ObjectFit, rect: Rect) {
    let size = media.natural_size().unwrap_or_else(|| rect.size());
    let dst = fitted_rect(size, fit, rect);
    if dst.is_empty() || !dst.is_finite() {
        return;
    }
    match media {
        Media::Image(image) => {
            canvas.draw_image_rect_with_sampling_options(
                image,
                None,
                dst,
                FilterMode::Linear,
                &Paint::default(),
            );
        }
        Media::Svg(dom, _) => {
            let sx = dst.width() / size.width;
            let sy = dst.height() / size.height;
            if !sx.is_finite() || !sy.is_finite() {
                return;
            }
            dom.set_container_size(size);
            canvas.clip_rect(dst, None, true);
            canvas.translate((dst.left, dst.top));
            canvas.scale((sx, sy));
            dom.render(canvas);
        }
    }
}

fn fitted_rect(size: Size, fit: ObjectFit, rect: Rect) -> Rect {
    let sx = rect.width() / size.width;
    let sy = rect.height() / size.height;
    let scale = match fit {
        ObjectFit::Fill => None,
        ObjectFit::Contain => Some(sx.min(sy)),
        ObjectFit::Cover => Some(sx.max(sy)),
        ObjectFit::None => Some(1.0),
        ObjectFit::ScaleDown => Some(sx.min(sy).min(1.0)),
    };
    match scale {
        Some(scale) => rect.with_inset((
            (rect.width() - size.width * scale) * 0.5,
            (rect.height() - size.height * scale) * 0.5,
        )),
        None => rect,
    }
}
