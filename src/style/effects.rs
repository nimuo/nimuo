use super::sigma;
use crate::{Color, Element};

impl<T> Element<T> {
    pub fn backdrop_blur<V: Into<f64>>(mut self, value: V) -> Self {
        self.paint.backdrop_blur = sigma(value);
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

    pub fn blur<V: Into<f64>>(mut self, value: V) -> Self {
        self.paint.blur = sigma(value);
        self
    }

    pub fn glow<V: Into<f64>>(mut self, color: Color, value: V) -> Self {
        let blur = sigma(value);
        self.paint.glow = (blur > 0.).then_some((color, blur));
        self
    }

    pub fn z_index(mut self, value: i32) -> Self {
        self.paint.z_index = value;
        self
    }
}
