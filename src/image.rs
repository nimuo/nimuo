use std::{fs, path::Path};

use skia_safe::{AlphaType, ColorType, Data, EncodedImageFormat, ImageInfo, image::CachingHint};

use crate::{ImageError, Result};

#[derive(Clone, Debug)]
pub struct Image(pub(crate) skia_safe::Image);

impl Image {
    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self> {
        Self::from_bytes(fs::read(path)?)
    }

    pub fn from_bytes<B: Into<Vec<u8>>>(bytes: B) -> Result<Self> {
        let image = Self::from_encoded(bytes.into())?;
        Ok(Self(
            image
                .make_raster_image(None, CachingHint::Disallow)
                .ok_or(ImageError::Decode)?,
        ))
    }

    pub fn width(&self) -> u32 {
        self.0.width() as u32
    }

    pub fn height(&self) -> u32 {
        self.0.height() as u32
    }

    pub fn to_png(&self) -> Result<Vec<u8>> {
        Ok(self.png_data()?.as_bytes().to_vec())
    }

    pub fn save_png<P: AsRef<Path>>(&self, path: P) -> Result<()> {
        Ok(fs::write(path, self.png_data()?.as_bytes())?)
    }

    pub fn to_rgba(&self) -> Result<Vec<u8>> {
        let info = ImageInfo::new(
            self.0.dimensions(),
            ColorType::RGBA8888,
            AlphaType::Unpremul,
            None,
        );
        let row_bytes = info.min_row_bytes();
        let mut pixels = vec![0; row_bytes * self.height() as usize];
        if !self
            .0
            .read_pixels(&info, &mut pixels, row_bytes, (0, 0), CachingHint::Disallow)
        {
            return Err(ImageError::PixelRead.into());
        }
        Ok(pixels)
    }

    pub(crate) fn from_encoded(bytes: Vec<u8>) -> Result<skia_safe::Image> {
        Ok(
            skia_safe::Image::from_encoded(Data::new_with_owner(bytes))
                .ok_or(ImageError::Decode)?,
        )
    }

    fn png_data(&self) -> Result<Data> {
        Ok(self
            .0
            .encode(None, EncodedImageFormat::PNG, None)
            .ok_or(ImageError::PngEncode)?)
    }
}
