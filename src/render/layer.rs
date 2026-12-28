use skia_safe::{
    BlendMode, Blender, Canvas, Paint, RRect, TileMode,
    canvas::{SaveLayerFlags, SaveLayerRec},
    image_filters,
};

use crate::PaintStyle;

pub(super) fn save_opacity_layer(canvas: &Canvas, style: &PaintStyle) {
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

pub(super) fn paint_backdrop(canvas: &Canvas, outer: RRect, style: &PaintStyle) {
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
}

pub(super) fn save_foreground_layer(canvas: &Canvas, style: &PaintStyle) {
    let mut filter = None;
    if let Some((color, sigma)) = style.glow.filter(|&(_, sigma)| sigma > 0.0) {
        filter = image_filters::drop_shadow(
            (0.0, 0.0),
            (sigma, sigma),
            color.to_skia(),
            None,
            None,
            None,
        );
    }
    let sigma = style.blur;
    if sigma > 0.0 {
        filter = image_filters::blur((sigma, sigma), TileMode::Decal, filter, None);
    }
    if let Some(filter) = filter {
        let mut paint = Paint::default();
        paint.set_image_filter(filter);
        canvas.save_layer(&SaveLayerRec::default().paint(&paint));
    }
}
