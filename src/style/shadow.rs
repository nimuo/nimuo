use super::sigma;
use crate::{Color, Element};

#[derive(Clone, Copy, Debug)]
pub struct Shadow {
    pub x: f32,
    pub y: f32,
    pub blur: f32,
    pub spread: f32,
    pub color: Color,
}

impl Shadow {
    pub fn glow<V: Into<f64>>(color: Color, blur: V) -> Self {
        Self {
            x: 0.,
            y: 0.,
            spread: 0.,
            blur: sigma(blur),
            color,
        }
    }
}

impl<T> Element<T> {
    pub fn shadow(self, value: Shadow) -> Self {
        self.shadows([value])
    }

    pub fn shadows<I: IntoIterator<Item = Shadow>>(mut self, values: I) -> Self {
        self.paint.shadows = values.into_iter().collect::<Vec<_>>();
        self
    }

    pub fn inner_shadow(mut self, value: Shadow) -> Self {
        self.paint.inner_shadow = Some(value);
        self
    }
}
