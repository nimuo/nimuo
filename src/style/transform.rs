use super::finite;
use crate::{Element, Length, percent};

pub(crate) struct Transform {
    pub(crate) rotation: f32,
    pub(crate) scale: f32,
    pub(crate) translation: (f32, f32),
    pub(crate) origin: (Length, Length),
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            rotation: 0.,
            scale: 1.,
            translation: (0., 0.),
            origin: (percent(50), percent(50)),
        }
    }
}

impl<T> Element<T> {
    pub fn rotate<V: Into<f64>>(mut self, degrees: V) -> Self {
        self.transform_mut().rotation = finite(degrees, 0.);
        self
    }

    pub fn scale<V: Into<f64>>(mut self, factor: V) -> Self {
        self.transform_mut().scale = finite(factor, 1.);
        self
    }

    pub fn translate<X: Into<f64>, Y: Into<f64>>(mut self, x: X, y: Y) -> Self {
        self.transform_mut().translation = (finite(x, 0.), finite(y, 0.));
        self
    }

    pub fn transform_origin<X: Into<Length>, Y: Into<Length>>(mut self, x: X, y: Y) -> Self {
        self.transform_mut().origin = (origin(x.into()), origin(y.into()));
        self
    }
}

impl<T> Element<T> {
    fn transform_mut(&mut self) -> &mut Transform {
        self.paint.transform.get_or_insert_default()
    }
}

fn origin(value: Length) -> Length {
    if value.0.into_raw().value().is_finite() {
        value
    } else {
        percent(50)
    }
}
