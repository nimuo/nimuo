use super::{AnyElement, Element, ElementKind, IntoElement};
use crate::{Color, FontSize, FontWeight, TextAlign, Typography};

pub type Text = Element<TextData>;

pub struct TextData<T = String> {
    pub(crate) value: T,
    pub(crate) typography: Typography,
}

impl IntoElement for Text {
    fn into_element(self) -> AnyElement {
        self.erase(ElementKind::Text)
    }
}

impl<T> Element<TextData<T>> {
    pub fn font_size<S: Into<FontSize>>(mut self, value: S) -> Self {
        self.content.typography.font_size = value.into().pixels();
        self
    }

    pub fn font_weight(mut self, value: FontWeight) -> Self {
        self.content.typography.weight = value;
        self
    }

    pub fn text_color(mut self, value: Color) -> Self {
        self.content.typography.color = value;
        self
    }

    pub fn font_family<V: Into<String>>(self, value: V) -> Self {
        self.font_families([value])
    }

    pub fn font_families<I>(mut self, families: I) -> Self
    where
        I: IntoIterator,
        I::Item: Into<String>,
    {
        self.content.typography.font_families = families.into_iter().map(Into::into).collect();
        self
    }

    pub fn line_height<V: Into<f64>>(mut self, value: V) -> Self {
        self.content.typography.line_height = Some(value.into() as f32);
        self
    }

    pub fn max_lines(mut self, value: usize) -> Self {
        self.content.typography.max_lines = (value > 0).then_some(value);
        self
    }

    pub fn ellipsis(mut self, value: bool) -> Self {
        self.content.typography.ellipsis = value;
        self
    }

    pub fn text_align(mut self, value: TextAlign) -> Self {
        self.content.typography.align = value;
        self
    }
}

impl IntoElement for String {
    fn into_element(self) -> AnyElement {
        text(self).into_element()
    }
}

impl IntoElement for &str {
    fn into_element(self) -> AnyElement {
        text(self).into_element()
    }
}

pub fn text<S: Into<String>>(content: S) -> Text {
    Element::new(TextData {
        value: content.into(),
        typography: Typography::default(),
    })
}
