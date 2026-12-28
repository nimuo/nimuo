mod canvas;
pub(super) use canvas::CanvasData;
pub use canvas::{Canvas, canvas};

mod image;
use image::ImageData;
pub use image::{ImageElement, ImageSource, image};

mod rich_text;
pub(super) use rich_text::RichTextData;
pub use rich_text::{RichText, Span, rich_text, span};

mod svg;
use svg::SvgData;
pub use svg::{Svg, SvgSource, svg};

mod text;
pub(super) use text::TextData;
pub use text::{Text, text};

mod view;
use view::ViewData;
pub use view::{View, view};

use crate::PaintStyle;
use taffy::Style;

pub struct Element<T> {
    pub(crate) layout: Style,
    pub(crate) paint: PaintStyle,
    pub(crate) content: T,
}

impl<T> Element<T> {
    pub fn map<F: FnOnce(Self) -> Self>(self, f: F) -> Self {
        f(self)
    }

    pub fn when<F: FnOnce(Self) -> Self>(self, condition: bool, f: F) -> Self {
        if condition { f(self) } else { self }
    }

    pub fn when_some<V, F: FnOnce(Self, V) -> Self>(self, value: Option<V>, f: F) -> Self {
        match value {
            Some(value) => f(self, value),
            None => self,
        }
    }

    fn new(content: T) -> Self {
        Self {
            layout: Style::default(),
            paint: PaintStyle::default(),
            content,
        }
    }

    fn erase(self, kind: fn(T) -> ElementKind) -> AnyElement {
        AnyElement(Element {
            layout: self.layout,
            paint: self.paint,
            content: kind(self.content),
        })
    }
}

pub trait IntoElement: Sized {
    fn into_element(self) -> AnyElement;
}

pub struct AnyElement(pub(crate) Element<ElementKind>);

impl IntoElement for AnyElement {
    fn into_element(self) -> AnyElement {
        self
    }
}

pub(crate) enum ElementKind {
    View(ViewData),
    Text(TextData),
    RichText(RichTextData),
    Canvas(CanvasData),
    Image(ImageData),
    Svg(SvgData),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ObjectFit {
    Fill,
    #[default]
    Contain,
    Cover,
    None,
    ScaleDown,
}
