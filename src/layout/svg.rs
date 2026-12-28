use std::fs;

use skia_safe::{
    FontMgr, FontStyleSet, Size as SkSize,
    svg::{Dom, Length, LengthUnit},
    textlayout::TypefaceFontProvider,
};

use super::Media;
use crate::{FontError, Fonts, ImageError, Result, SvgSource};

pub(super) fn decode(source: SvgSource, fonts: &Fonts) -> Result<Media> {
    let bytes = match source {
        SvgSource::Bytes(bytes) => bytes,
        SvgSource::Path(path) => fs::read(path)?,
    };
    let bytes = bytes.trim_ascii_start();
    let bytes = bytes
        .strip_prefix(b"\xef\xbb\xbf")
        .unwrap_or(bytes)
        .trim_ascii_start();
    let manager = font_manager(bytes, fonts)?;
    let dom = Dom::from_bytes(bytes, manager).map_err(|_| ImageError::SvgDecode)?;
    let size = svg_size(&dom)?;
    Ok(Media::Svg(dom, size))
}

fn font_manager(bytes: &[u8], fonts: &Fonts) -> Result<FontMgr> {
    let preferred = fonts
        .families()
        .iter()
        .find_map(|name| fonts.family(name).map(|styles| (name, styles)));
    let Some((name, styles)) = preferred else {
        if let Some(system) = fonts.system() {
            return Ok(system);
        }
        if let Some(document) = text_document(bytes, false)
            && document.descendants().any(|node| {
                node.is_text()
                    && node.text().is_some_and(|text| !text.trim().is_empty())
                    && node.ancestors().any(|parent| parent.has_tag_name("text"))
            })
        {
            return Err(FontError::NoFonts.into());
        }
        return Ok(FontMgr::empty());
    };

    let mut provider = TypefaceFontProvider::new();
    register(&mut provider, name, styles);
    if let Some(document) = text_document(bytes, true) {
        for node in document.descendants().filter(|node| node.is_element()) {
            if let Some(name) = node.attribute("font-family") {
                register_family(&mut provider, fonts, name.trim());
            }
            if let Some(style) = node.attribute("style") {
                for (property, value) in style.split(';').filter_map(|item| item.split_once(':')) {
                    if property.trim().eq_ignore_ascii_case("font-family") {
                        register_family(&mut provider, fonts, value.trim());
                    }
                }
            }
        }
    }
    Ok(provider.into())
}

fn text_document(bytes: &[u8], require_family: bool) -> Option<roxmltree::Document<'_>> {
    let svg = std::str::from_utf8(bytes).ok()?;
    if !(svg.contains("<text") || svg.contains(":text"))
        || (require_family && !svg.contains("font-family"))
    {
        return None;
    }
    roxmltree::Document::parse(svg).ok()
}

fn register(provider: &mut TypefaceFontProvider, name: &str, mut styles: FontStyleSet) {
    for index in 0..styles.count() {
        if let Some(face) = styles.new_typeface(index) {
            provider.register_typeface(face, name);
        }
    }
}

fn register_family(provider: &mut TypefaceFontProvider, fonts: &Fonts, name: &str) {
    if name.contains('\0') || provider.match_family(name).count() != 0 {
        return;
    }
    if let Some(styles) = fonts.family(name) {
        register(provider, name, styles);
    }
}

fn svg_size(dom: &Dom) -> Result<Option<SkSize>> {
    let root = dom.root();
    let width = root.width();
    let height = root.height();
    if [width, height]
        .iter()
        .any(|length| !length.value.is_finite() || length.value <= 0.0)
    {
        return Err(ImageError::SvgDecode.into());
    }
    let view_box = root.view_box();
    if view_box.is_some_and(|rect| !rect.is_finite() || rect.is_empty()) {
        return Err(ImageError::SvgDecode.into());
    }
    let intrinsic = root.intrinsic_size();
    let size = if !intrinsic.is_empty() {
        intrinsic
    } else if let Some(view_box) = view_box {
        let fixed = |length: &Length| matches!(length.unit, LengthUnit::Number | LengthUnit::PX);
        let scale = if fixed(width) {
            width.value / view_box.width()
        } else if fixed(height) {
            height.value / view_box.height()
        } else {
            1.0
        };
        SkSize::new(view_box.width() * scale, view_box.height() * scale)
    } else {
        return Ok(None);
    };
    if size.width.is_finite() && size.height.is_finite() && !size.is_empty() {
        Ok(Some(size))
    } else {
        Err(ImageError::SvgDecode.into())
    }
}
