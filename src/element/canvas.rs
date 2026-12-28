use super::{AnyElement, Element, ElementKind, IntoElement};

pub type Canvas = Element<CanvasData>;

type Draw = dyn Fn(&skia_safe::Canvas, skia_safe::Rect);

pub struct CanvasData {
    pub(crate) draw: Box<Draw>,
}

impl IntoElement for Canvas {
    fn into_element(self) -> AnyElement {
        self.erase(ElementKind::Canvas)
    }
}

pub fn canvas<F: Fn(&skia_safe::Canvas, skia_safe::Rect) + 'static>(draw: F) -> Canvas {
    Element::new(CanvasData {
        draw: Box::new(draw),
    })
}
