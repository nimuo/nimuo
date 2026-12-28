use super::{AnyElement, Element, ElementKind, IntoElement};
use crate::{Color, FontSize, FontWeight, TextData, Typography};

pub type RichText = Element<RichTextData>;

pub type RichTextData = TextData<Vec<Span>>;

impl IntoElement for RichText {
    fn into_element(self) -> AnyElement {
        self.erase(ElementKind::RichText)
    }
}

impl RichText {
    pub fn child<S: Into<Span>>(mut self, child: S) -> Self {
        self.content.value.push(child.into());
        self
    }

    pub fn children<I>(mut self, children: I) -> Self
    where
        I: IntoIterator,
        I::Item: Into<Span>,
    {
        self.content
            .value
            .extend(children.into_iter().map(Into::into));
        self
    }
}

pub fn rich_text() -> RichText {
    Element::new(RichTextData {
        value: Vec::new(),
        typography: Typography::default(),
    })
}

pub struct Span {
    pub(crate) content: String,
    pub(crate) font_size: Option<f32>,
    pub(crate) weight: Option<FontWeight>,
    pub(crate) color: Option<Color>,
    pub(crate) font_families: Option<Vec<String>>,
    pub(crate) line_height: Option<f32>,
}

impl From<String> for Span {
    fn from(content: String) -> Self {
        span(content)
    }
}

impl From<&str> for Span {
    fn from(content: &str) -> Self {
        span(content)
    }
}

impl Span {
    pub fn font_size<S: Into<FontSize>>(mut self, value: S) -> Self {
        self.font_size = Some(value.into().pixels());
        self
    }

    pub fn font_weight(mut self, value: FontWeight) -> Self {
        self.weight = Some(value);
        self
    }

    pub fn text_color(mut self, value: Color) -> Self {
        self.color = Some(value);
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
        self.font_families = Some(families.into_iter().map(Into::into).collect());
        self
    }

    pub fn line_height<V: Into<f64>>(mut self, value: V) -> Self {
        self.line_height = Some(value.into() as f32);
        self
    }
}

pub fn span<S: Into<String>>(content: S) -> Span {
    Span {
        content: content.into(),
        font_size: None,
        weight: None,
        color: None,
        font_families: None,
        line_height: None,
    }
}
