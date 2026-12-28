use crate::Color;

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
    pub(crate) fn pixels(self) -> f32 {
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
