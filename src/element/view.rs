use taffy::{Size, style::AlignmentSafety, style_helpers::evenly_sized_tracks};

use super::{AnyElement, Element, ElementKind, IntoElement};
use crate::{AlignContent, AlignItems, Display, FlexDirection, FlexWrap, JustifyContent, Length};

pub type View = Element<ViewData>;

pub struct ViewData {
    pub(crate) children: Vec<AnyElement>,
}

impl IntoElement for View {
    fn into_element(self) -> AnyElement {
        self.erase(ElementKind::View)
    }
}

impl View {
    pub fn child<E: IntoElement>(mut self, child: E) -> Self {
        self.content.children.push(child.into_element());
        self
    }

    pub fn children<I>(mut self, children: I) -> Self
    where
        I: IntoIterator,
        I::Item: IntoElement,
    {
        self.content
            .children
            .extend(children.into_iter().map(IntoElement::into_element));
        self
    }

    pub fn gap<L: Into<Length>>(mut self, value: L) -> Self {
        let value = value.into().0;
        self.layout.gap = Size {
            width: value,
            height: value,
        };
        self
    }

    pub fn gap_x<V: Into<Length>>(mut self, value: V) -> Self {
        self.layout.gap.width = value.into().0;
        self
    }

    pub fn gap_y<V: Into<Length>>(mut self, value: V) -> Self {
        self.layout.gap.height = value.into().0;
        self
    }

    pub fn display(mut self, value: Display) -> Self {
        self.layout.display = value;
        self
    }

    pub fn grid_cols(mut self, count: u16) -> Self {
        self.layout.display = Display::Grid;
        self.layout.grid_template_columns = if count == 0 {
            Vec::new()
        } else {
            evenly_sized_tracks(count)
        };
        self
    }

    pub fn grid_rows(mut self, count: u16) -> Self {
        self.layout.display = Display::Grid;
        self.layout.grid_template_rows = if count == 0 {
            Vec::new()
        } else {
            evenly_sized_tracks(count)
        };
        self
    }

    pub fn flex_direction(mut self, value: FlexDirection) -> Self {
        self.layout.flex_direction = value;
        self
    }

    pub fn flex_wrap(mut self, value: FlexWrap) -> Self {
        self.layout.flex_wrap = value;
        self
    }

    pub fn align_items(mut self, value: AlignItems) -> Self {
        self.layout.align_items = taffy::style::AlignItems {
            keyword: value,
            safety: AlignmentSafety::Default,
        };
        self
    }

    pub fn align_content(mut self, value: AlignContent) -> Self {
        self.layout.align_content = taffy::style::AlignContent {
            keyword: value,
            safety: AlignmentSafety::Default,
        };
        self
    }

    pub fn justify_content(mut self, value: JustifyContent) -> Self {
        self.layout.justify_content = taffy::style::JustifyContent {
            keyword: value,
            safety: AlignmentSafety::Default,
        };
        self
    }
}

pub fn view() -> View {
    let mut view = Element::new(ViewData {
        children: Vec::new(),
    });
    view.layout.display = Display::Flex;
    view.layout.flex_direction = FlexDirection::Column;
    view.layout.align_items = taffy::style::AlignItems::STRETCH;
    view
}
