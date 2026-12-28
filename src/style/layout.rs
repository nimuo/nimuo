use crate::{AlignSelf, Element, LengthAuto, Position, percent};
use taffy::{
    style::AlignmentSafety,
    style_helpers::{auto, span},
};

impl<T> Element<T> {
    pub fn w<V: Into<LengthAuto>>(mut self, value: V) -> Self {
        self.layout.size.width = value.into().0.into();
        self
    }

    pub fn h<V: Into<LengthAuto>>(mut self, value: V) -> Self {
        self.layout.size.height = value.into().0.into();
        self
    }

    pub fn min_w<V: Into<LengthAuto>>(mut self, value: V) -> Self {
        self.layout.min_size.width = value.into().0;
        self
    }

    pub fn min_h<V: Into<LengthAuto>>(mut self, value: V) -> Self {
        self.layout.min_size.height = value.into().0;
        self
    }

    pub fn max_w<V: Into<LengthAuto>>(mut self, value: V) -> Self {
        self.layout.max_size.width = value.into().0;
        self
    }

    pub fn max_h<V: Into<LengthAuto>>(mut self, value: V) -> Self {
        self.layout.max_size.height = value.into().0;
        self
    }

    pub fn size<W: Into<LengthAuto>, H: Into<LengthAuto>>(self, width: W, height: H) -> Self {
        self.w(width).h(height)
    }

    pub fn size_full(self) -> Self {
        self.size(percent(100), percent(100))
    }

    pub fn aspect_ratio<V: Into<f64>>(mut self, ratio: V) -> Self {
        let ratio = ratio.into() as f32;
        self.layout.aspect_ratio = (ratio.is_finite() && ratio > 0.).then_some(ratio);
        self
    }

    pub fn flex_grow<V: Into<f64>>(mut self, value: V) -> Self {
        self.layout.flex_grow = value.into() as f32;
        self
    }

    pub fn flex_shrink<V: Into<f64>>(mut self, value: V) -> Self {
        self.layout.flex_shrink = value.into() as f32;
        self
    }

    pub fn flex_basis<L: Into<LengthAuto>>(mut self, value: L) -> Self {
        self.layout.flex_basis = value.into().0.into();
        self
    }

    pub fn align_self(mut self, value: AlignSelf) -> Self {
        self.layout.align_self = Some(taffy::style::AlignSelf {
            keyword: value,
            safety: AlignmentSafety::Default,
        });
        self
    }

    pub fn col_span(mut self, count: u16) -> Self {
        self.layout.grid_column = if count == 0 { auto() } else { span(count) };
        self
    }

    pub fn row_span(mut self, count: u16) -> Self {
        self.layout.grid_row = if count == 0 { auto() } else { span(count) };
        self
    }

    pub fn position(mut self, value: Position) -> Self {
        self.layout.position = value;
        self
    }

    pub fn left<V: Into<LengthAuto>>(mut self, value: V) -> Self {
        self.layout.inset.left = value.into().0;
        self
    }

    pub fn top<V: Into<LengthAuto>>(mut self, value: V) -> Self {
        self.layout.inset.top = value.into().0;
        self
    }

    pub fn right<V: Into<LengthAuto>>(mut self, value: V) -> Self {
        self.layout.inset.right = value.into().0;
        self
    }

    pub fn bottom<V: Into<LengthAuto>>(mut self, value: V) -> Self {
        self.layout.inset.bottom = value.into().0;
        self
    }
}
