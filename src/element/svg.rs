use std::path::{Path, PathBuf};

use super::{AnyElement, Element, ElementKind, IntoElement, ObjectFit};

pub type Svg = Element<SvgData>;

pub struct SvgData {
    pub(crate) source: SvgSource,
    pub(crate) object_fit: ObjectFit,
}

impl IntoElement for Svg {
    fn into_element(self) -> AnyElement {
        self.erase(ElementKind::Svg)
    }
}

impl Svg {
    pub fn object_fit(mut self, fit: ObjectFit) -> Self {
        self.content.object_fit = fit;
        self
    }
}

pub enum SvgSource {
    Bytes(Vec<u8>),
    Path(PathBuf),
}

impl From<Vec<u8>> for SvgSource {
    fn from(value: Vec<u8>) -> Self {
        Self::Bytes(value)
    }
}

impl From<&[u8]> for SvgSource {
    fn from(value: &[u8]) -> Self {
        Self::Bytes(value.to_vec())
    }
}

impl<const N: usize> From<&[u8; N]> for SvgSource {
    fn from(value: &[u8; N]) -> Self {
        Self::Bytes(value.to_vec())
    }
}

impl From<PathBuf> for SvgSource {
    fn from(value: PathBuf) -> Self {
        Self::Path(value)
    }
}

impl From<&Path> for SvgSource {
    fn from(value: &Path) -> Self {
        Self::Path(value.into())
    }
}

impl From<&PathBuf> for SvgSource {
    fn from(value: &PathBuf) -> Self {
        Self::Path(value.clone())
    }
}

impl From<&Vec<u8>> for SvgSource {
    fn from(value: &Vec<u8>) -> Self {
        Self::Bytes(value.clone())
    }
}

impl From<String> for SvgSource {
    fn from(value: String) -> Self {
        if value
            .trim_start_matches(|c: char| c.is_whitespace() || c == '\u{feff}')
            .starts_with('<')
        {
            Self::Bytes(value.into_bytes())
        } else {
            Self::Path(value.into())
        }
    }
}

impl From<&str> for SvgSource {
    fn from(value: &str) -> Self {
        Self::from(value.to_owned())
    }
}

impl From<&String> for SvgSource {
    fn from(value: &String) -> Self {
        Self::from(value.as_str())
    }
}

pub fn svg<S: Into<SvgSource>>(source: S) -> Svg {
    Element::new(SvgData {
        source: source.into(),
        object_fit: ObjectFit::default(),
    })
}
