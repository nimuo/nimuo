#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Color(u32);

impl From<u32> for Color {
    fn from(argb: u32) -> Self {
        Self::new(argb)
    }
}

impl Color {
    pub const TRANSPARENT: Self = Self(0);
    pub const BLACK: Self = rgb(0x000000);
    pub const DARK_GRAY: Self = rgb(0x444444);
    pub const GRAY: Self = rgb(0x888888);
    pub const LIGHT_GRAY: Self = rgb(0xcccccc);
    pub const WHITE: Self = rgb(0xffffff);
    pub const RED: Self = rgb(0xff0000);
    pub const GREEN: Self = rgb(0x00ff00);
    pub const BLUE: Self = rgb(0x0000ff);
    pub const YELLOW: Self = rgb(0xffff00);
    pub const CYAN: Self = rgb(0x00ffff);
    pub const MAGENTA: Self = rgb(0xff00ff);

    pub const fn new(argb: u32) -> Self {
        Self(argb)
    }

    pub const fn from_rgb(r: u8, g: u8, b: u8) -> Self {
        Self::from_argb(255, r, g, b)
    }

    pub const fn from_argb(a: u8, r: u8, g: u8, b: u8) -> Self {
        Self(u32::from_be_bytes([a, r, g, b]))
    }

    pub const fn a(self) -> u8 {
        self.0.to_be_bytes()[0]
    }

    pub const fn r(self) -> u8 {
        self.0.to_be_bytes()[1]
    }

    pub const fn g(self) -> u8 {
        self.0.to_be_bytes()[2]
    }

    pub const fn b(self) -> u8 {
        self.0.to_be_bytes()[3]
    }

    pub const fn with_a(self, a: u8) -> Self {
        Self::from_argb(a, self.r(), self.g(), self.b())
    }

    pub(crate) fn to_skia(self) -> skia_safe::Color {
        skia_safe::Color::new(self.0)
    }
}

pub const fn rgb(value: u32) -> Color {
    Color::new(value | 0xff000000)
}

pub const fn rgba(value: u32) -> Color {
    Color::new(value.rotate_right(8))
}
