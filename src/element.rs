mod canvas;
pub use canvas::{Canvas, CanvasData, canvas};

mod image;
pub use image::{ImageData, ImageElement, ImageSource, image};

mod rich_text;
pub use rich_text::{RichText, RichTextData, Span, rich_text, span};

mod svg;
pub use svg::{Svg, SvgData, SvgSource, svg};

mod text;
pub use text::{Text, TextData, text};

mod view;
pub use view::{View, ViewData, view};

use crate::PaintStyle;
use taffy::Style;

pub struct Element<T> {
    pub(crate) layout: Style,
    pub(crate) paint: PaintStyle,
    pub(crate) content: T,
}

impl<T> Element<T> {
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
