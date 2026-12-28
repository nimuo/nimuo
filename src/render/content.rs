use skia_safe::{Canvas, FilterMode, Paint, PictureRecorder, Rect, Size};
use taffy::Layout;

use crate::{
    ObjectFit, PaintStyle,
    layout::{Content, Media},
};

use super::geometry;

pub(super) fn draw(canvas: &Canvas, content: &mut Content, layout: &Layout, paint: &PaintStyle) {
    let rect = Rect::from_wh(layout.content_box_width(), layout.content_box_height());
    if !rect.is_empty() && !matches!(content, Content::View) {
        let saved = canvas.save();
        canvas.translate((
            layout.border.left + layout.padding.left,
            layout.border.top + layout.padding.top,
        ));
        if matches!(content, Content::Media(..) | Content::Canvas(_)) {
            canvas.clip_rrect(
                geometry::content_clip(rect, paint.radius, layout.border, layout.padding),
                None,
                true,
            );
        }
        match content {
            Content::Text(paragraph) => {
                paragraph.layout(rect.width()).paint(canvas, (0.0, 0.0));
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
