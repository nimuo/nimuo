use skia_safe::{
    FontStyle,
    font_style::{Slant, Weight, Width},
    textlayout::{
        FontCollection, Paragraph, ParagraphBuilder, ParagraphStyle, TextAlign as SkiaAlign,
        TextStyle,
    },
};
use taffy::{AvailableSpace, Size};

use crate::{FontError, Fonts, Result, RichTextData, Span, TextAlign, TextData, Typography};

pub(crate) struct TextLayout {
    original: Paragraph,
    overflow: Option<Box<Overflow>>,
}

struct Overflow {
    style: ParagraphStyle,
    collection: FontCollection,
    runs: Vec<(String, TextStyle)>,
    truncated: Option<Paragraph>,
}

impl TextLayout {
    pub(crate) fn layout(&mut self, width: f32) -> &Paragraph {
        self.original.layout(width);
        if let Some(overflow) = &mut self.overflow
            && self.original.did_exceed_max_lines()
            && let Some(last) = self.original.line_number().checked_sub(1)
            && let Some(line) = self.original.get_line_metrics_at(last)
            && line.end_including_newline > line.end_index
        {
            let end = self.original.get_actual_text_range(last, true).end;
            if let Some(mut paragraph) = overflow.prefix(end) {
                paragraph.layout(width);
                return overflow.truncated.insert(paragraph);
            }
        }
        &self.original
    }
}

impl Overflow {
    fn prefix(&self, mut end: usize) -> Option<Paragraph> {
        let mut builder = ParagraphBuilder::new(&self.style, self.collection.clone());
        let mut previous = None;
        for (text, style) in &self.runs {
            if end <= text.len() {
                let prefix = text.get(..end)?;
                let prefix = prefix.strip_suffix('\r').unwrap_or(prefix);
                let style = if prefix.is_empty() {
                    previous.unwrap_or(style)
                } else {
                    style
                };
                builder.push_style(style).add_text(prefix).add_text("…");
                return Some(builder.build());
            }
            builder.push_style(style).add_text(text).pop();
            previous = Some(style);
            end -= text.len();
        }
        None
    }
}

fn has_line_break(text: &str) -> bool {
    text.contains([
        '\n', '\r', '\u{000b}', '\u{000c}', '\u{0085}', '\u{2028}', '\u{2029}',
    ])
}

pub(super) fn paragraph(
    fonts: &Fonts,
    TextData {
        value: content,
        typography,
    }: TextData,
) -> Result<TextLayout> {
    let retain = typography.ellipsis && has_line_break(&content);
    let (mut builder, mut overflow) =
        paragraph_builder(fonts, &typography, content.is_empty(), retain)?;
    builder.add_text(&content);
    if let Some(data) = &mut overflow {
        data.runs.push((content, data.style.text_style().clone()));
    }
    Ok(TextLayout {
        original: builder.build(),
        overflow,
    })
}

pub(super) fn rich_paragraph(
    fonts: &Fonts,
    TextData {
        value: spans,
        typography,
    }: RichTextData,
) -> Result<TextLayout> {
    let empty = spans.iter().all(|span| span.content.is_empty());
    let retain = typography.ellipsis && spans.iter().any(|span| has_line_break(&span.content));
    let (mut builder, mut overflow) = paragraph_builder(fonts, &typography, empty, retain)?;
    for span in spans {
        let style = text_style(fonts, &typography, Some(&span))?;
        if !span.content.is_empty() {
            builder.push_style(&style).add_text(&span.content).pop();
            if let Some(data) = &mut overflow {
                data.runs.push((span.content, style));
            }
        }
    }
    Ok(TextLayout {
        original: builder.build(),
        overflow,
    })
}

fn paragraph_builder(
    fonts: &Fonts,
    typography: &Typography,
    empty: bool,
    retain: bool,
) -> Result<(ParagraphBuilder, Option<Box<Overflow>>)> {
    let collection = fonts.collection();
    if !empty && collection.font_managers_count() == 0 {
        return Err(FontError::NoFonts.into());
    }

    let text = text_style(fonts, typography, None)?;
    let mut style = ParagraphStyle::new();
    style
        .set_apply_rounding_hack(false)
        .set_text_style(&text)
        .set_max_lines(typography.max_lines.or(typography.ellipsis.then_some(1)))
        .set_text_align(match typography.align {
            TextAlign::Left => SkiaAlign::Left,
            TextAlign::Center => SkiaAlign::Center,
            TextAlign::Right => SkiaAlign::Right,
            TextAlign::Justify => SkiaAlign::Justify,
            TextAlign::Start => SkiaAlign::Start,
            TextAlign::End => SkiaAlign::End,
        });
    if typography.ellipsis {
        style.set_ellipsis("…");
    }
    if !retain {
        return Ok((ParagraphBuilder::new(&style, collection), None));
    }
    let builder = ParagraphBuilder::new(&style, collection.clone());
    let overflow = Box::new(Overflow {
        style,
        collection,
        runs: Vec::new(),
        truncated: None,
    });
    Ok((builder, Some(overflow)))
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

pub(super) fn measure(text: &mut TextLayout, available: AvailableSpace) -> Size<f32> {
    let width = match available {
        AvailableSpace::Definite(width) => width.max(0.0),
        AvailableSpace::MaxContent => f32::INFINITY,
        AvailableSpace::MinContent => text.layout(f32::INFINITY).min_intrinsic_width().ceil(),
    };
    let paragraph = text.layout(width);
    Size {
        width: paragraph.max_intrinsic_width().ceil().min(width),
        height: paragraph.height(),
    }
}
