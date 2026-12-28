use std::fs;

use skia_safe::{Data, Image, Size as SkSize, svg::Dom};
use taffy::{AvailableSpace, Size};

use crate::{ImageError, ImageSource, Result};

pub(crate) enum Media {
    Image(Image),
    Svg(Dom, Option<SkSize>),
}

impl Media {
    pub(crate) fn natural_size(&self) -> Option<SkSize> {
        match self {
            Self::Image(image) => Some(image.dimensions().into()),
            Self::Svg(_, size) => *size,
        }
    }

    pub(super) fn measure(
        &self,
        known: Size<Option<f32>>,
        available: Size<AvailableSpace>,
        style: &taffy::Style,
    ) -> Size<f32> {
        let Some(SkSize { width, height }) = self.natural_size() else {
            return Size::ZERO;
        };
        let scale = match (available.width, available.height) {
            (AvailableSpace::Definite(w), _)
                if known.width.is_some() || !style.size.width.is_auto() =>
            {
                w.max(0.0) / width
            }
            (_, AvailableSpace::Definite(h))
                if known.height.is_some() || !style.size.height.is_auto() =>
            {
                h.max(0.0) / height
            }
            _ => 1.0,
        };
        let width = width * scale;
        let height = height * scale;
        if width.is_finite() && height.is_finite() {
            Size { width, height }
        } else {
            Size::ZERO
        }
    }
}

pub(super) fn decode(source: ImageSource) -> Result<Image> {
    let bytes = match source {
        ImageSource::Bytes(bytes) => bytes,
        ImageSource::Path(path) => fs::read(path)?,
        ImageSource::Decoded(image) => return Ok(image.0),
    };
    Ok(Image::from_encoded(Data::new_with_owner(bytes)).ok_or(ImageError::Decode)?)
}
