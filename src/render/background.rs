use skia_safe::{
    Canvas, Color, Color4f, Paint, Point, RRect, Rect, TileMode,
    gradient::{Colors, Gradient, Interpolation, shaders},
};

use crate::style::Background;

pub(super) fn draw(canvas: &Canvas, outer: RRect, bounds: Rect, background: &Background) {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    let (colors, angle) = match background {
        Background::Solid(color) => {
            canvas.draw_rrect(outer, paint.set_color(color.to_skia()));
            return;
        }
        Background::Linear { angle, colors } => (colors, Some(*angle)),
        Background::Radial { colors } => (colors, None),
    };
    let colors = colors
        .iter()
        .map(|color| Color4f::from(color.to_skia()))
        .collect::<Vec<_>>();
    let gradient = Gradient::new(
        Colors::new_evenly_spaced(&colors, TileMode::Clamp, None),
        Interpolation::default(),
    );
    let center = bounds.center();
    let shader = if let Some(angle) = angle {
        let (sin, cos) = angle.to_radians().sin_cos();
        let half = (sin.abs() * bounds.width() + cos.abs() * bounds.height()) * 0.5;
        let offset = Point::new(sin * half, -cos * half);
        shaders::linear_gradient((center - offset, center + offset), &gradient, None)
    } else {
        let radius = bounds.width().hypot(bounds.height()) * 0.5;
        shaders::radial_gradient((center, radius), &gradient, None)
    };
    if let Some(shader) = shader {
        paint.set_color(Color::WHITE).set_shader(shader);
        canvas.draw_rrect(outer, &paint);
    }
}
