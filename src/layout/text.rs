use skia_safe::{
    FontStyle,
    font_style::{Slant, Weight, Width},
    textlayout::{Paragraph, ParagraphBuilder, ParagraphStyle, TextAlign as SkiaAlign, TextStyle},
};
use taffy::{AvailableSpace, Size};

use crate::{FontError, Fonts, Result, RichTextData, Span, TextAlign, TextData, Typography};

pub(super) fn paragraph(
    fonts: &Fonts,
    TextData {
        value: content,
        typography,
    }: TextData,
) -> Result<Paragraph> {
    Ok(paragraph_builder(fonts, &typography, content.is_empty())?
        .add_text(content)
        .build())
}

pub(super) fn rich_paragraph(
    fonts: &Fonts,
    TextData {
        value: spans,
        typography,
    }: RichTextData,
) -> Result<Paragraph> {
    let empty = spans.iter().all(|span| span.content.is_empty());
    let mut builder = paragraph_builder(fonts, &typography, empty)?;
    for span in spans {
        let style = text_style(fonts, &typography, Some(&span))?;
        if !span.content.is_empty() {
            builder.push_style(&style).add_text(span.content).pop();
        }
    }
    Ok(builder.build())
}

fn paragraph_builder(
    fonts: &Fonts,
    typography: &Typography,
    empty: bool,
) -> Result<ParagraphBuilder> {
    let collection = fonts.collection();
    if !empty && collection.font_managers_count() == 0 {
        return Err(FontError::NoFonts.into());
    }

    let text = text_style(fonts, typography, None)?;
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
    Ok(ParagraphBuilder::new(&style, collection))
}

fn text_style(fonts: &Fonts, typography: &Typography, span: Option<&Span>) -> Result<TextStyle> {
    let color = span.and_then(|s| s.color).unwrap_or(typography.color);
    let font_size = span
        .and_then(|s| s.font_size)
        .unwrap_or(typography.font_size);
    let weight = span.and_then(|s| s.weight).unwrap_or(typography.weight);
    let font_families = span
        .and_then(|s| s.font_families.as_deref())
        .unwrap_or(&typography.font_families);
    let line_height = span.and_then(|s| s.line_height).or(typography.line_height);
    let mut text = TextStyle::new();
    text.set_color(color.to_skia())
        .set_font_size(font_size)
        .set_font_style(FontStyle::new(
            Weight::from(weight as i32),
            Width::NORMAL,
            Slant::Upright,
        ));
    if !font_families.is_empty() {
        let mut families = Vec::new();
        for family in font_families.iter().chain(fonts.families()) {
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
    if let Some(height) = line_height.filter(|_| font_size > 0.0) {
        text.set_height(height / font_size)
            .set_height_override(true)
            .set_half_leading(true);
    }

    Ok(text)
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
