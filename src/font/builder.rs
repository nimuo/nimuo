use skia_safe::{
    FontMgr,
    textlayout::{FontCollection, TypefaceFontProvider},
};

use super::Fonts;
use crate::{FontError, Result};

#[derive(Clone, Debug)]
struct Font {
    name: String,
    bytes: Vec<u8>,
}

#[derive(Clone, Debug)]
pub struct FontsBuilder {
    system_fonts: bool,
    fonts: Vec<Font>,
    default_family: Option<String>,
}

impl Default for FontsBuilder {
    fn default() -> Self {
        Self {
            system_fonts: true,
            fonts: Vec::new(),
            default_family: None,
        }
    }
}

impl FontsBuilder {
    pub fn system_fonts(mut self, enabled: bool) -> Self {
        self.system_fonts = enabled;
        self
    }

    pub fn font<N: Into<String>, B: Into<Vec<u8>>>(mut self, name: N, bytes: B) -> Self {
        self.fonts.push(Font {
            name: name.into(),
            bytes: bytes.into(),
        });
        self
    }

    pub fn default_family<N: Into<String>>(mut self, name: N) -> Self {
        self.default_family = Some(name.into());
        self
    }

    pub fn build(self) -> Result<Fonts> {
        let mut families = Vec::new();
        if let Some(name) = self.default_family {
            if name.contains('\0') {
                return Err(FontError::InvalidName(name).into());
            }
            families.push(name);
        }

        let mut collection = FontCollection::new();
        let system = self.system_fonts.then(FontMgr::new);
        if let Some(manager) = &system {
            collection.set_default_font_manager(manager.clone(), None);
        } else {
            collection.disable_font_fallback();
        }

        let assets = if self.fonts.is_empty() {
            None
        } else {
            let decoder = system
                .or_else(FontMgr::custom_empty)
                .unwrap_or_else(FontMgr::new);
            let mut provider = TypefaceFontProvider::new();
            for Font { name, bytes } in self.fonts {
                if name.contains('\0') {
                    return Err(FontError::InvalidName(name).into());
                }
                let Some(face) = decoder.new_from_bytes(&bytes, None) else {
                    return Err(FontError::Load(name).into());
                };
                provider.register_typeface(face, name.as_str());
                if !families.contains(&name) {
                    families.push(name);
                }
            }
            let provider = FontMgr::from(provider);
            collection.set_asset_font_manager(provider.clone());
            Some(provider)
        };

        Ok(Fonts {
            collection,
            assets,
            families: families.into(),
        })
    }
}
