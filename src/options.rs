use crate::{Auto, Fonts, FontsBuilder, Result};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AutoSize {
    #[default]
    None,
    Width,
    Height,
    Both,
}

#[derive(Clone, Debug)]
pub enum RenderFonts {
    Prepared(Fonts),
    OneShot(FontsBuilder),
}

#[derive(Clone, Debug)]
pub struct RenderOptions {
    pub width: u32,
    pub height: u32,
    pub auto_size: AutoSize,
    pub scale_factor: f32,
    pub fonts: RenderFonts,
    pub system_fonts: bool,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self {
            width: 640,
            height: 360,
            auto_size: AutoSize::None,
            scale_factor: 1.0,
            fonts: RenderFonts::OneShot(Fonts::builder()),
            system_fonts: true,
        }
    }
}

impl From<(u32, u32)> for RenderOptions {
    fn from((width, height): (u32, u32)) -> Self {
        Self {
            width,
            height,
            ..Default::default()
        }
    }
}

impl From<(u32, Auto)> for RenderOptions {
    fn from((width, _): (u32, Auto)) -> Self {
        Self {
            width,
            auto_size: AutoSize::Height,
            ..Default::default()
        }
    }
}

impl From<(Auto, u32)> for RenderOptions {
    fn from((_, height): (Auto, u32)) -> Self {
        Self {
            height,
            auto_size: AutoSize::Width,
            ..Default::default()
        }
    }
}

impl From<Auto> for RenderOptions {
    fn from(_: Auto) -> Self {
        Self {
            auto_size: AutoSize::Both,
            ..Default::default()
        }
    }
}

impl From<(Auto, Auto)> for RenderOptions {
    fn from((auto, _): (Auto, Auto)) -> Self {
        auto.into()
    }
}

impl RenderOptions {
    pub fn font<N: Into<String>, B: Into<Vec<u8>>>(mut self, name: N, bytes: B) -> Self {
        let builder = match self.fonts {
            RenderFonts::OneShot(builder) => builder,
            RenderFonts::Prepared(_) => Fonts::builder(),
        };
        self.fonts = RenderFonts::OneShot(builder.font(name, bytes));
        self
    }

    pub fn fonts(mut self, fonts: &Fonts) -> Self {
        self.fonts = RenderFonts::Prepared(fonts.clone());
        self
    }

    pub(super) fn into_fonts(self) -> Result<Fonts> {
        match self.fonts {
            RenderFonts::Prepared(fonts) => Ok(fonts),
            RenderFonts::OneShot(builder) if self.system_fonts => builder.build(),
            RenderFonts::OneShot(builder) => builder.system_fonts(false).build(),
        }
    }
}
