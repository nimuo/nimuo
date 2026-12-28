mod background;
pub(crate) use background::Background;

mod border;
pub use border::Radius;

mod effects;
mod layout;

mod length;
pub use length::{Auto, Length, LengthAuto, auto, percent};

mod shadow;
pub use shadow::Shadow;

mod spacing;

mod transform;
pub(crate) use transform::Transform;

mod typography;
pub(crate) use typography::Typography;
pub use typography::{FontSize, FontWeight, TextAlign};

use crate::Color;
use taffy::Rect;
pub use taffy::style::{
    AlignContentKeyword as AlignContent, AlignContentKeyword as JustifyContent,
    AlignItemsKeyword as AlignSelf, AlignItemsKeyword as AlignItems, Display, FlexDirection,
    FlexWrap, Position,
};

pub(crate) struct PaintStyle {
    pub(crate) background: Option<Background>,
    pub(crate) border_color: Rect<Color>,
    pub(crate) radius: [f32; 4],
    pub(crate) backdrop_blur: f32,
    pub(crate) opacity: f32,
    pub(crate) clip: bool,
    pub(crate) shadows: Vec<Shadow>,
    pub(crate) inner_shadow: Option<Shadow>,
    pub(crate) z_index: i32,
    pub(crate) blur: f32,
    pub(crate) glow: Option<(Color, f32)>,
    pub(crate) transform: Option<Box<Transform>>,
}

impl Default for PaintStyle {
    fn default() -> Self {
        Self {
            background: None,
            border_color: uniform(Color::BLACK),
            radius: [0.; 4],
            backdrop_blur: 0.,
            opacity: 1.,
            clip: false,
            shadows: Vec::new(),
            inner_shadow: None,
            z_index: 0,
            blur: 0.,
            glow: None,
            transform: None,
        }
    }
}

fn finite<V: Into<f64>>(value: V, fallback: f32) -> f32 {
    let value = value.into() as f32;
    if value.is_finite() { value } else { fallback }
}

fn sigma<V: Into<f64>>(value: V) -> f32 {
    finite(value, 0.).max(0.)
}

fn uniform<T: Copy>(value: T) -> Rect<T> {
    Rect {
        left: value,
        right: value,
        top: value,
        bottom: value,
    }
}
