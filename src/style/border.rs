use super::uniform;
use crate::{Color, Element};
use taffy::style::LengthPercentage;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Radius {
    None,
    Xs,
    Sm,
    Md,
    Lg,
    Xl,
    Xxl,
    Px(f32),
}

impl<N: Into<f64>> From<N> for Radius {
    fn from(value: N) -> Self {
        Self::Px(value.into() as f32)
    }
}

impl Radius {
    fn pixels(self) -> f32 {
        match self {
            Self::None => 0.0,
            Self::Xs => 2.0,
            Self::Sm => 4.0,
            Self::Md => 8.0,
            Self::Lg => 12.0,
            Self::Xl => 16.0,
            Self::Xxl => 24.0,
            Self::Px(value) => nonnegative(value),
        }
    }
}

impl<T> Element<T> {
    pub fn border<V: Into<f64>>(mut self, value: V) -> Self {
        self.layout.border = uniform(border_width(value));
        self
    }

    pub fn border_top<V: Into<f64>>(mut self, value: V) -> Self {
        self.layout.border.top = border_width(value);
        self
    }

    pub fn border_right<V: Into<f64>>(mut self, value: V) -> Self {
        self.layout.border.right = border_width(value);
        self
    }

    pub fn border_bottom<V: Into<f64>>(mut self, value: V) -> Self {
        self.layout.border.bottom = border_width(value);
        self
    }

    pub fn border_left<V: Into<f64>>(mut self, value: V) -> Self {
        self.layout.border.left = border_width(value);
        self
    }

    pub fn border_color(mut self, value: Color) -> Self {
        self.paint.border_color = uniform(value);
        self
    }

    pub fn border_top_color(mut self, value: Color) -> Self {
        self.paint.border_color.top = value;
        self
    }

    pub fn border_right_color(mut self, value: Color) -> Self {
        self.paint.border_color.right = value;
        self
    }

    pub fn border_bottom_color(mut self, value: Color) -> Self {
        self.paint.border_color.bottom = value;
        self
    }

    pub fn border_left_color(mut self, value: Color) -> Self {
        self.paint.border_color.left = value;
        self
    }

    pub fn rounded<R: Into<Radius>>(mut self, value: R) -> Self {
        self.paint.radius = [value.into().pixels(); 4];
        self
    }

    pub fn rounded_tl<R: Into<Radius>>(mut self, value: R) -> Self {
        self.paint.radius[0] = value.into().pixels();
        self
    }

    pub fn rounded_tr<R: Into<Radius>>(mut self, value: R) -> Self {
        self.paint.radius[1] = value.into().pixels();
        self
    }

    pub fn rounded_br<R: Into<Radius>>(mut self, value: R) -> Self {
        self.paint.radius[2] = value.into().pixels();
        self
    }

    pub fn rounded_bl<R: Into<Radius>>(mut self, value: R) -> Self {
        self.paint.radius[3] = value.into().pixels();
        self
    }
}

fn border_width<V: Into<f64>>(value: V) -> LengthPercentage {
    LengthPercentage::length(nonnegative(value.into() as f32))
}

fn nonnegative(value: f32) -> f32 {
    if value.is_finite() { value.max(0.) } else { 0. }
}
