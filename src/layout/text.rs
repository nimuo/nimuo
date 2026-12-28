use skia_safe::{
    FontStyle,
    font_style::{Slant, Weight, Width},
    textlayout::{Paragraph, ParagraphBuilder, ParagraphStyle, TextAlign as SkiaAlign, TextStyle},
};
use taffy::{AvailableSpace, Size};

use crate::{FontError, Fonts, Result, TextAlign, TextData};

pub(super) fn paragraph(
    fonts: &Fonts,
    TextData {
        content,
        typography,
    }: TextData,
) -> Result<Paragraph> {
    let collection = fonts.collection();
    if !content.is_empty() && collection.font_managers_count() == 0 {
        return Err(FontError::NoFonts.into());
    }

    let mut text = TextStyle::new();
    text.set_color(typography.color.to_skia())
        .set_font_size(typography.font_size)
        .set_font_style(FontStyle::new(
            Weight::from(typography.weight as i32),
            Width::NORMAL,
            Slant::Upright,
        ));
    if !typography.font_families.is_empty() {
        let mut families = Vec::new();
        for family in typography.font_families.iter().chain(fonts.families()) {
            if family.contains('\0') {
                return Err(FontError::InvalidName(family.clone()).into());
            }
            if !families.contains(&family) {
                families.push(family);
            }
        }
        text.set_font_families(&families);
    } else if !fonts.families().is_empty() {
        text.set_font_families(fonts.families());
    }
    if let Some(height) = typography
        .line_height
        .filter(|_| typography.font_size > 0.0)
    {
        text.set_height(height / typography.font_size)
            .set_height_override(true)
            .set_half_leading(true);
    }

    let mut style = ParagraphStyle::new();
    style
        .set_apply_rounding_hack(false)
        .set_text_style(&text)
        .set_text_align(match typography.align {
            TextAlign::Left => SkiaAlign::Left,
            TextAlign::Center => SkiaAlign::Center,
            TextAlign::Right => SkiaAlign::Right,
            TextAlign::Justify => SkiaAlign::Justify,
            TextAlign::Start => SkiaAlign::Start,
            TextAlign::End => SkiaAlign::End,
        });
    Ok(ParagraphBuilder::new(&style, collection)
        .add_text(content)
        .build())
}

pub(super) fn measure(paragraph: &mut Paragraph, available: AvailableSpace) -> Size<f32> {
    let width = match available {
        AvailableSpace::Definite(width) => width.max(0.0),
        AvailableSpace::MaxContent => f32::INFINITY,
        AvailableSpace::MinContent => {
            paragraph.layout(f32::INFINITY);
            paragraph.min_intrinsic_width().ceil()
        }
    };
    paragraph.layout(width);
    Size {
        width: paragraph.max_intrinsic_width().ceil().min(width),
        height: paragraph.height(),
    }
}
