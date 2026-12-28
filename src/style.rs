mod background;
pub(crate) use background::Background;

use crate::{Color, Element};
pub use taffy::style::{
    AlignContentKeyword as JustifyContent, AlignItemsKeyword as AlignItems, Display, FlexDirection,
    FlexWrap, Position,
};
use taffy::{
    Rect,
    style::{LengthPercentage, LengthPercentageAuto},
};

#[derive(Clone, Copy, Debug)]
pub struct Length(pub(crate) LengthPercentage);

impl<N: Into<f64>> From<N> for Length {
    fn from(value: N) -> Self {
        Self(LengthPercentage::length(value.into() as f32))
    }
}

pub fn percent<N: Into<f64>>(value: N) -> Length {
    Length(LengthPercentage::percent((value.into() / 100.) as f32))
}

#[derive(Clone, Copy, Debug)]
pub struct LengthAuto(pub(crate) LengthPercentageAuto);

impl<L: Into<Length>> From<L> for LengthAuto {
    fn from(value: L) -> Self {
        Self(value.into().0.into())
    }
}

impl From<Auto> for LengthAuto {
    fn from(_: Auto) -> Self {
        Self(LengthPercentageAuto::auto())
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Auto;

pub const fn auto() -> Auto {
    Auto
}

#[derive(Clone, Copy, Debug)]
pub struct Shadow {
    pub x: f32,
    pub y: f32,
    pub blur: f32,
    pub spread: f32,
    pub color: Color,
}

pub(crate) struct PaintStyle {
    pub(crate) background: Option<Background>,
    pub(crate) border_color: Color,
    pub(crate) radius: f32,
    pub(crate) backdrop_blur: f32,
    pub(crate) opacity: f32,
    pub(crate) clip: bool,
    pub(crate) shadow: Option<Shadow>,
}

impl Default for PaintStyle {
    fn default() -> Self {
        Self {
            background: None,
            border_color: Color::BLACK,
            radius: 0.,
            backdrop_blur: 0.,
            opacity: 1.,
            clip: false,
            shadow: None,
        }
    }
}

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
            Self::Px(value) => value,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FontSize {
    Xs,
    Sm,
    Md,
    Lg,
    Xl,
    Xxl,
    Px(f32),
}

impl<N: Into<f64>> From<N> for FontSize {
    fn from(value: N) -> Self {
        Self::Px(value.into() as f32)
    }
}

impl FontSize {
    pub(super) fn pixels(self) -> f32 {
        match self {
            Self::Xs => 12.0,
            Self::Sm => 14.0,
            Self::Md => 16.0,
            Self::Lg => 18.0,
            Self::Xl => 20.0,
            Self::Xxl => 24.0,
            Self::Px(value) => value,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[repr(u16)]
pub enum FontWeight {
    Thin = 100,
    ExtraLight = 200,
    Light = 300,
    #[default]
    Normal = 400,
    Medium = 500,
    SemiBold = 600,
    Bold = 700,
    ExtraBold = 800,
    Black = 900,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TextAlign {
    Left,
    Center,
    Right,
    Justify,
    #[default]
    Start,
    End,
}

pub(crate) struct Typography {
    pub(crate) font_size: f32,
    pub(crate) weight: FontWeight,
    pub(crate) color: Color,
    pub(crate) font_families: Vec<String>,
    pub(crate) line_height: Option<f32>,
    pub(crate) max_lines: Option<usize>,
    pub(crate) ellipsis: bool,
    pub(crate) align: TextAlign,
}

impl Default for Typography {
    fn default() -> Self {
        Self {
            font_size: 16.,
            weight: FontWeight::Normal,
            color: Color::BLACK,
            font_families: Vec::new(),
            line_height: None,
            max_lines: None,
            ellipsis: false,
            align: TextAlign::Start,
        }
    }
}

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

    pub fn p<V: Into<Length>>(mut self, value: V) -> Self {
        self.layout.padding = uniform(value.into().0);
        self
    }

    pub fn px<L: Into<Length>>(mut self, value: L) -> Self {
        let value = value.into().0;
        self.layout.padding.left = value;
        self.layout.padding.right = value;
        self
    }

    pub fn py<L: Into<Length>>(mut self, value: L) -> Self {
        let value = value.into().0;
        self.layout.padding.top = value;
        self.layout.padding.bottom = value;
        self
    }

    pub fn m<V: Into<LengthAuto>>(mut self, value: V) -> Self {
        self.layout.margin = uniform(value.into().0);
        self
    }

    pub fn mx<L: Into<LengthAuto>>(mut self, value: L) -> Self {
        let value = value.into().0;
        self.layout.margin.left = value;
        self.layout.margin.right = value;
        self
    }

    pub fn my<L: Into<LengthAuto>>(mut self, value: L) -> Self {
        let value = value.into().0;
        self.layout.margin.top = value;
        self.layout.margin.bottom = value;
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

    pub fn border<V: Into<f64>>(mut self, value: V) -> Self {
        self.layout.border = uniform(LengthPercentage::length(value.into() as f32));
        self
    }

    pub fn border_color(mut self, value: Color) -> Self {
        self.paint.border_color = value;
        self
    }

    pub fn rounded<R: Into<Radius>>(mut self, value: R) -> Self {
        self.paint.radius = value.into().pixels();
        self
    }

    pub fn backdrop_blur<V: Into<f64>>(mut self, value: V) -> Self {
        let value = value.into() as f32;
        self.paint.backdrop_blur = if value.is_finite() { value.max(0.) } else { 0. };
        self
    }

    pub fn opacity(mut self, value: f32) -> Self {
        self.paint.opacity = value.clamp(0., 1.);
        self
    }

    pub fn clip(mut self, value: bool) -> Self {
        self.paint.clip = value;
        self
    }

    pub fn shadow(mut self, value: Shadow) -> Self {
        self.paint.shadow = Some(value);
        self
    }
}

fn uniform<T: Copy>(value: T) -> Rect<T> {
    Rect {
        left: value,
        right: value,
        top: value,
        bottom: value,
    }
}
