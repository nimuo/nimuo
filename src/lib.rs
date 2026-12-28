pub use skia_safe as skia;

mod color;
pub use color::{Color, rgb, rgba};

mod element;
pub use element::*;

mod error;
pub use error::{Error, FontError, ImageError, RenderError};

mod style;
pub use style::*;

mod image;
pub use image::Image;

mod font;
pub use font::{Fonts, FontsBuilder};

mod options;
pub use options::{AutoSize, RenderFonts, RenderOptions};

mod layout;
mod render;

pub type Result<T> = std::result::Result<T, Error>;

fn physical_pixels(logical: f64, scale: f32) -> Result<i32> {
    if !logical.is_finite() || logical <= 0.0 {
        return Err(RenderError::InvalidDimensions.into());
    }
    let scaled = logical * f64::from(scale);
    let nearest = scaled.round();
    let pixels = if (nearest / logical) as f32 == scale {
        nearest
    } else {
        scaled.ceil()
    };
    if !(1.0..=f64::from(i32::MAX)).contains(&pixels) {
        return Err(RenderError::InvalidDimensions.into());
    }
    Ok(pixels as i32)
}

fn validate_size(width: i32, height: Option<i32>) -> Result<()> {
    let row_bytes = width.checked_mul(4).ok_or(RenderError::InvalidDimensions)?;
    if height.is_some_and(|height| i64::from(row_bytes) * i64::from(height) > isize::MAX as i64) {
        return Err(RenderError::InvalidDimensions.into());
    }
    Ok(())
}

pub fn render<E: IntoElement, O: Into<RenderOptions>>(element: E, options: O) -> Result<Image> {
    let options = options.into();
    let scale = options.scale_factor;
    if !scale.is_finite() || scale <= 0.0 {
        return Err(RenderError::InvalidScale.into());
    }
    let (width, height) = match options.auto_size {
        AutoSize::None => (Some(options.width), Some(options.height)),
        AutoSize::Width => (None, Some(options.height)),
        AutoSize::Height => (Some(options.width), None),
        AutoSize::Both => (None, None),
    };
    let fixed = |value: u32| physical_pixels(f64::from(value), scale);
    let pixel_width = width.map(fixed).transpose()?;
    let pixel_height = height.map(fixed).transpose()?;
    if let Some(width) = pixel_width {
        validate_size(width, pixel_height)?;
    }
    let fonts = match options.fonts {
        RenderFonts::Prepared(fonts) => fonts,
        RenderFonts::OneShot(builder) if options.system_fonts => builder.build()?,
        RenderFonts::OneShot(builder) => builder.system_fonts(false).build()?,
    };
    let (mut tree, root) = layout::layout(element.into_element(), width, height, &fonts)?;
    let layout = tree.layout(root)?;
    let margin = layout.margin.sum_axes();
    let resolve = |fixed: Option<i32>, intrinsic: f32| match fixed {
        Some(pixels) => Ok(pixels),
        None => physical_pixels(f64::from(intrinsic), scale),
    };
    let width = resolve(pixel_width, layout.size.width + margin.width)?;
    let height = resolve(pixel_height, layout.size.height + margin.height)?;
    validate_size(width, Some(height))?;
    let mut surface = skia_safe::surfaces::raster_n32_premul((width, height))
        .ok_or(RenderError::SurfaceAllocation)?;
    let canvas = surface.canvas();
    canvas.clear(skia_safe::Color::TRANSPARENT);
    canvas.scale((scale, scale));
    render::paint_node(&mut tree, root, canvas)?;
    Ok(Image(surface.image_snapshot()))
}
