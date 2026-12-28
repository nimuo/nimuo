pub use skia_safe as skia;

mod color;
pub use color::{Color, rgb, rgba};

mod element;
pub use element::*;

mod error;
pub use error::{Error, FontError, ImageError, RenderError};

mod font;
pub use font::{Fonts, FontsBuilder};

mod image;
pub use image::Image;

mod options;
pub use options::{AutoSize, RenderOptions};

mod style;
pub use style::*;

mod layout;

mod render;
pub use render::render;

pub type Result<T> = std::result::Result<T, Error>;
