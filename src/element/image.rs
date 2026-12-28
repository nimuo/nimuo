use std::path::{Path, PathBuf};

use super::{AnyElement, Element, ElementKind, IntoElement, ObjectFit};
use crate::Image;

pub type ImageElement = Element<ImageData>;

pub struct ImageData {
    pub(crate) source: ImageSource,
    pub(crate) object_fit: ObjectFit,
}

impl IntoElement for ImageElement {
    fn into_element(self) -> AnyElement {
        self.erase(ElementKind::Image)
    }
}

impl ImageElement {
    pub fn object_fit(mut self, fit: ObjectFit) -> Self {
        self.content.object_fit = fit;
        self
    }
}

pub enum ImageSource {
    Bytes(Vec<u8>),
    Path(PathBuf),
    Decoded(Image),
}

impl From<Vec<u8>> for ImageSource {
    fn from(value: Vec<u8>) -> Self {
        Self::Bytes(value)
    }
}

impl From<&[u8]> for ImageSource {
    fn from(value: &[u8]) -> Self {
        Self::Bytes(value.to_vec())
    }
}

impl<const N: usize> From<&[u8; N]> for ImageSource {
    fn from(value: &[u8; N]) -> Self {
        Self::Bytes(value.to_vec())
    }
}

impl From<PathBuf> for ImageSource {
    fn from(value: PathBuf) -> Self {
        Self::Path(value)
    }
}

impl From<&Path> for ImageSource {
    fn from(value: &Path) -> Self {
        Self::Path(value.into())
    }
}

impl From<&PathBuf> for ImageSource {
    fn from(value: &PathBuf) -> Self {
        Self::Path(value.clone())
    }
}

impl From<String> for ImageSource {
    fn from(value: String) -> Self {
        Self::Path(value.into())
    }
}

impl From<&str> for ImageSource {
    fn from(value: &str) -> Self {
        Self::Path(value.into())
    }
}

impl From<Image> for ImageSource {
    fn from(value: Image) -> Self {
        Self::Decoded(value)
    }
}

pub fn image<I: Into<ImageSource>>(source: I) -> ImageElement {
    Element::new(ImageData {
        source: source.into(),
        object_fit: ObjectFit::default(),
    })
}
