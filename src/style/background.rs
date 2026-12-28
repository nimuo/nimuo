use crate::{Color, Element};

pub(crate) enum Background {
    Solid(Color),
    Linear { angle: f32, colors: Vec<Color> },
    Radial { colors: Vec<Color> },
}

impl Background {
    fn gradient<I: IntoIterator<Item = Color>, F: FnOnce(Vec<Color>) -> Self>(
        colors: I,
        build: F,
    ) -> Option<Self> {
        let colors = colors.into_iter().collect::<Vec<_>>();
        match colors.as_slice() {
            [] => None,
            [color] => Some(Self::Solid(*color)),
            _ => Some(build(colors)),
        }
    }
}

impl<T> Element<T> {
    pub fn bg(mut self, value: Color) -> Self {
        self.paint.background = Some(Background::Solid(value));
        self
    }

    pub fn bg_linear<A: Into<f64>, I: IntoIterator<Item = Color>>(
        mut self,
        angle: A,
        colors: I,
    ) -> Self {
        self.paint.background = Background::gradient(colors, |colors| {
            let angle = angle.into();
            let angle = if angle.is_finite() {
                angle.rem_euclid(360.0) as f32
            } else {
                0.0
            };
            Background::Linear { angle, colors }
        });
        self
    }

    pub fn bg_radial<I: IntoIterator<Item = Color>>(mut self, colors: I) -> Self {
        self.paint.background =
            Background::gradient(colors, |colors| Background::Radial { colors });
        self
    }
}
